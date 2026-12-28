//! VODKA LOW SPECS · MSI 4–6 GB VRAM / 16 GB RAM adaptive tuning for Tequila v0.8.1 Native.
//!
//! Targets constrained dedicated GPUs (such as MSI Thin 15 B13UC · i5-13420H · RTX 3050 Laptop 4 GB ·
//! 16 GB RAM, RTX 3050 Ti 4 GB, RTX 3050/3060/4050 6 GB) without penalizing 8 GB+ GPUs or 24/32 GB+
//! hosts. Every policy can be reverted independently via environment variables without recompiling:
//!
//! - `MSI_NATIVE_LOWSPEC=0`: master rollback switch (restores 100 % stock Tequila v0.8.1 behavior).
//! - `MSI_NATIVE_MARGINS=0`: restores stock 768/1024 MiB VRAM pressure margins and 512 MiB spill floor.
//! - `MSI_NATIVE_TINY_TEXHEAP=0`: restores stock 32 MiB file texture heaps, 16 staging chunks, and 48/64 MiB pacing.
//! - `MSI_NATIVE_AUTO_BESIDE=0`: disables automatic `limit::set_beside(true)` spill protection on 4 GB cards.
//! - `MSI_NATIVE_SPACE_TUNE=0`: restores stock buffer heap reserves and RR local cap in `space.rs`.
//! - `MSI_NATIVE_HYBRID_CPU=0`: disables hybrid 4P+4E (<=12T) conservative worker cap.
//! - `MSI_NATIVE_UI_ES=0`: switches the in-game F10 menu back to stock English labels.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// Hardware VRAM tiers matching the VODKA LOW SPECS MSI 4.6–4.9.1 taxonomy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum VramTier {
    /// <= 4.5 GiB dedicated VRAM (RTX 3050 / 3050 Ti Laptop 4 GB).
    Vram4Gb = 0,
    /// <= 6.5 GiB dedicated VRAM (RTX 3050 / 3060 / 4050 Laptop 6 GB).
    Vram6Gb = 1,
    /// <= 9.5 GiB dedicated VRAM (8 GB class).
    Vram8Gb = 2,
    /// > 9.5 GiB dedicated VRAM (10–24+ GB class).
    VramHigh = 3,
}

/// Host physical RAM tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum RamTier {
    /// <= 18 GiB RAM (16 GB hosts).
    Ram16Gb = 0,
    /// <= 26 GiB RAM (24 GB hosts).
    Ram24Gb = 1,
    /// > 26 GiB RAM (32 GB+ hosts).
    Ram32Plus = 2,
}

/// Classified host hardware profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HardwareProfile {
    pub(crate) vram_bytes: u64,
    pub(crate) ram_bytes: u64,
    pub(crate) vram: VramTier,
    pub(crate) ram: RamTier,
}

impl HardwareProfile {
    /// Classify from dedicated VRAM and total physical RAM in bytes.
    pub(crate) fn classify(vram_bytes: u64, ram_bytes: u64) -> Self {
        let vram = if vram_bytes > 0 && vram_bytes <= (4_608 * MIB) {
            VramTier::Vram4Gb
        } else if vram_bytes > 0 && vram_bytes <= (6_656 * MIB) {
            VramTier::Vram6Gb
        } else if vram_bytes > 0 && vram_bytes <= (9_728 * MIB) {
            VramTier::Vram8Gb
        } else {
            VramTier::VramHigh
        };
        let ram = if ram_bytes > 0 && ram_bytes <= (18 * GIB) {
            RamTier::Ram16Gb
        } else if ram_bytes > 0 && ram_bytes <= (26 * GIB) {
            RamTier::Ram24Gb
        } else {
            RamTier::Ram32Plus
        };
        Self { vram_bytes, ram_bytes, vram, ram }
    }

    pub(crate) fn is_low_vram(self) -> bool {
        matches!(self.vram, VramTier::Vram4Gb | VramTier::Vram6Gb)
    }

    pub(crate) fn label(self) -> &'static str {
        match self.vram {
            VramTier::Vram4Gb => "MSI 4GB",
            VramTier::Vram6Gb => "MSI 6GB",
            VramTier::Vram8Gb => "8GB",
            VramTier::VramHigh => "HIGH",
        }
    }
}

/// Runtime feature flags (all default to ON; `MSI_NATIVE_LOWSPEC=0` disables everything).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Flags {
    pub(crate) master: bool,
    pub(crate) margins: bool,
    pub(crate) tiny_texheap: bool,
    pub(crate) auto_beside: bool,
    pub(crate) space_tune: bool,
    pub(crate) hybrid_cpu: bool,
    pub(crate) ui_es: bool,
}

fn env_on(name: &str, default: bool) -> bool {
    match std::env::var(name) {
        Ok(v) => !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"),
        Err(_) => default,
    }
}

impl Flags {
    fn from_env() -> Self {
        let master = env_on("MSI_NATIVE_LOWSPEC", true);
        Self {
            master,
            margins: master && env_on("MSI_NATIVE_MARGINS", true),
            tiny_texheap: master && env_on("MSI_NATIVE_TINY_TEXHEAP", true),
            auto_beside: master && env_on("MSI_NATIVE_AUTO_BESIDE", true),
            space_tune: master && env_on("MSI_NATIVE_SPACE_TUNE", true),
            hybrid_cpu: master && env_on("MSI_NATIVE_HYBRID_CPU", true),
            ui_es: env_on("MSI_NATIVE_UI_ES", true),
        }
    }
}

pub(crate) fn flags() -> &'static Flags {
    static FLAGS: OnceLock<Flags> = OnceLock::new();
    FLAGS.get_or_init(Flags::from_env)
}

/// Returns total physical RAM reported by Windows, or 0 if unavailable.
fn host_ram_bytes() -> u64 {
    // SAFETY: plain Windows memory query into a zeroed struct with dwLength set.
    unsafe {
        let mut all: MEMORYSTATUSEX = std::mem::zeroed();
        all.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut all) != 0 { all.ullTotalPhys } else { 0 }
    }
}

static PROFILE: OnceLock<HardwareProfile> = OnceLock::new();
static AUTO_BESIDE_APPLIED: AtomicBool = AtomicBool::new(false);
/// 0 = Normal, 1 = Small/Pressure, 2 = Tight/Critical
static LAST_PRESSURE: AtomicU8 = AtomicU8::new(0);

/// Called once from `card::make()` once the selected GPU adapter is known.
pub(crate) fn register_card(vram_bytes: u64) -> HardwareProfile {
    let profile = *PROFILE.get_or_init(|| HardwareProfile::classify(vram_bytes, host_ram_bytes()));
    let f = flags();
    if profile.is_low_vram() && f.master {
        tracing::info!(
            "VODKA LOW SPECS Native ({}): VRAM {} MiB ({:?}), RAM {} MiB ({:?}) — margins={}, tiny_texheap={}, auto_beside={}, space_tune={}, hybrid_cpu={}",
            profile.label(),
            profile.vram_bytes >> 20,
            profile.vram,
            profile.ram_bytes >> 20,
            profile.ram,
            f.margins,
            f.tiny_texheap,
            f.auto_beside,
            f.space_tune,
            f.hybrid_cpu,
        );
    }
    profile
}

/// Active classified profile, if the GPU device has been created.
pub(crate) fn profile() -> Option<HardwareProfile> {
    PROFILE.get().copied()
}

/// Active VRAM tier (falls back to `VramHigh` before device creation so stock behavior holds).
pub(crate) fn vram_tier() -> VramTier {
    profile().map_or(VramTier::VramHigh, |p| p.vram)
}

/// Active RAM tier.
pub(crate) fn ram_tier() -> RamTier {
    profile().map_or(RamTier::Ram32Plus, |p| p.ram)
}

/// Whether the user explicitly set `LARP_RRB` / `rrb` in the environment.
pub(crate) fn should_auto_enable_beside(profile: HardwareProfile) -> bool {
    flags().auto_beside
        && profile.vram == VramTier::Vram4Gb
        && std::env::var_os("LARP_RRB").is_none()
}

pub(crate) fn mark_auto_beside(applied: bool) {
    AUTO_BESIDE_APPLIED.store(applied, Relaxed);
}

#[allow(dead_code)]
pub(crate) fn auto_beside_applied() -> bool {
    AUTO_BESIDE_APPLIED.load(Relaxed)
}

pub(crate) fn note_pressure(code: u8) {
    LAST_PRESSURE.store(code, Relaxed);
}

/// Short status tag for the F9/F10 overlays (e.g., `"MSI 4GB · NORMAL"`).
pub(crate) fn overlay_badge() -> Option<String> {
    let p = profile()?;
    if !flags().master || !p.is_low_vram() {
        return None;
    }
    let state = match LAST_PRESSURE.load(Relaxed) {
        2 => "TIGHT",
        1 => "LOW",
        _ => "OK",
    };
    let spill = if super::limit::beside() { " · SPILL" } else { "" };
    Some(format!("{} · {state}{spill}", p.label()))
}

// ---------------------------------------------------------------------------
// 1. Proportional VRAM pressure margins (`card.rs` & `limit.rs`)
// ---------------------------------------------------------------------------

/// Margin below effective VRAM budget that marks the card as `short` / `Tight`.
///
/// On a 4 GB RTX 3050 (~3,350 MiB Windows budget), stock Tequila's 768–1024 MiB
/// leaves only ~2.3 GiB before thrashing. Scaling margins proportionally to the
/// card tier keeps ~2.8–3.0 GiB usable while still reserving headroom for FG 2x.
pub(crate) fn short_margin_for(tier: VramTier, fg: bool, enabled: bool) -> u64 {
    if !enabled {
        return if fg { 1024 * MIB } else { 768 * MIB };
    }
    match (tier, fg) {
        (VramTier::Vram4Gb, false) => 384 * MIB,
        (VramTier::Vram4Gb, true) => 512 * MIB,
        (VramTier::Vram6Gb, false) => 512 * MIB,
        (VramTier::Vram6Gb, true) => 640 * MIB,
        (_, false) => 768 * MIB,
        (_, true) => 1024 * MIB,
    }
}

/// Hysteresis exit band to prevent rapid oscillation between `Tight` and `Small`.
pub(crate) fn hysteresis_for(tier: VramTier, enabled: bool) -> u64 {
    if !enabled {
        return 256 * MIB;
    }
    match tier {
        VramTier::Vram4Gb => 128 * MIB,
        VramTier::Vram6Gb => 192 * MIB,
        _ => 256 * MIB,
    }
}

/// Minimum VRAM kept free before `beside` spills file textures into L0 system RAM.
pub(crate) fn spill_free_for(tier: VramTier, enabled: bool) -> u64 {
    if !enabled {
        return 512 * MIB;
    }
    match tier {
        VramTier::Vram4Gb => 320 * MIB,
        VramTier::Vram6Gb => 448 * MIB,
        _ => 512 * MIB,
    }
}

/// Minimum free physical/commit RAM reserved for Windows and background apps before
/// allowing L0 spill heaps. Keeps 16 GB laptops safe from paging while giving 4 GB
/// cards slightly more spill room than the stock 2 GiB reserve.
pub(crate) fn ordinary_reserve_for(vram: VramTier, ram: RamTier, enabled: bool) -> u64 {
    if !enabled {
        return 2 * GIB;
    }
    match (vram, ram) {
        (VramTier::Vram4Gb, RamTier::Ram16Gb) => 1_536 * MIB,
        (VramTier::Vram6Gb, RamTier::Ram16Gb) => 1_792 * MIB,
        _ => 2 * GIB,
    }
}

pub(crate) fn short_margin(fg: bool) -> u64 {
    short_margin_for(vram_tier(), fg, flags().margins)
}

pub(crate) fn hysteresis() -> u64 {
    hysteresis_for(vram_tier(), flags().margins)
}

pub(crate) fn spill_free() -> u64 {
    spill_free_for(vram_tier(), flags().margins)
}

pub(crate) fn ordinary_reserve() -> u64 {
    ordinary_reserve_for(vram_tier(), ram_tier(), flags().margins)
}

// ---------------------------------------------------------------------------
// 2. File texture heaps, staging chunks & upload pacing (`files_card.rs`)
// ---------------------------------------------------------------------------

/// Large file-texture heap size (`HEAP[1]`): 16 MiB on 4–6 GB cards (ported from
/// `MSI_47_TINY_TEXBLOCK` / Leila v2.2) cuts empty-heap slack and fragmentation in half.
pub(crate) fn large_tex_heap_for(tier: VramTier, enabled: bool) -> u64 {
    if !enabled {
        return 32 * MIB;
    }
    match tier {
        VramTier::Vram4Gb | VramTier::Vram6Gb => 16 * MIB,
        _ => 32 * MIB,
    }
}

/// Max concurrent 16 MiB staging chunks for laying out file texture rows.
pub(crate) fn staging_chunks_for(vram: VramTier, ram: RamTier, enabled: bool) -> usize {
    if !enabled {
        return 16;
    }
    match (vram, ram) {
        (VramTier::Vram4Gb, RamTier::Ram16Gb) => 8,  // 128 MiB cap vs 256 MiB stock
        (VramTier::Vram4Gb, _) => 10,
        (VramTier::Vram6Gb, RamTier::Ram16Gb) => 12, // 192 MiB cap
        _ => 16,
    }
}

/// Max bytes per copy list (`AT_ONCE`) and per-frame mip upgrades (`FINER_A_FRAME`).
pub(crate) fn upload_pacing_for(tier: VramTier, enabled: bool) -> (u64, u64) {
    if !enabled {
        return (64 * MIB, 48 * MIB);
    }
    match tier {
        VramTier::Vram4Gb => (32 * MIB, 24 * MIB),
        VramTier::Vram6Gb => (48 * MIB, 32 * MIB),
        _ => (64 * MIB, 48 * MIB),
    }
}

/// Headroom required before spilled (`beside`) file textures move back into VRAM.
pub(crate) fn comfort_return_for(tier: VramTier, enabled: bool) -> i64 {
    if !enabled {
        return (512 * MIB) as i64;
    }
    match tier {
        VramTier::Vram4Gb => (256 * MIB) as i64,
        VramTier::Vram6Gb => (384 * MIB) as i64,
        _ => (512 * MIB) as i64,
    }
}

/// Adaptive trim thresholds `[urgent, soon, early]` in MiB for `files_card::adaptive_interval`.
pub(crate) fn adaptive_trim_mib_for(tier: VramTier, enabled: bool) -> Option<[u64; 3]> {
    if !enabled {
        return None;
    }
    match tier {
        VramTier::Vram4Gb => Some([256, 384, 512]),
        VramTier::Vram6Gb => Some([384, 576, 768]),
        _ => None,
    }
}

pub(crate) fn tex_heap_bytes(kind: usize) -> u64 {
    if kind == 0 { 4 * MIB } else { large_tex_heap_for(vram_tier(), flags().tiny_texheap) }
}

pub(crate) fn staging_chunks_cap() -> usize {
    staging_chunks_for(vram_tier(), ram_tier(), flags().tiny_texheap)
}

pub(crate) fn at_once_bytes() -> u64 {
    upload_pacing_for(vram_tier(), flags().tiny_texheap).0
}

pub(crate) fn finer_a_frame_bytes() -> u64 {
    upload_pacing_for(vram_tier(), flags().tiny_texheap).1
}

pub(crate) fn comfort_return_bytes() -> i64 {
    comfort_return_for(vram_tier(), flags().tiny_texheap)
}

pub(crate) fn adaptive_trim_mib() -> Option<[u64; 3]> {
    adaptive_trim_mib_for(vram_tier(), flags().tiny_texheap)
}

// ---------------------------------------------------------------------------
// 3. Buffer heap reserves & RR local cap (`space.rs`)
// ---------------------------------------------------------------------------

/// Tightened `(spare_heaps, low_heaps)` for `space.rs` (1 MiB heaps) on 4–6 GB cards.
pub(crate) fn space_reserve_mib_for(tier: VramTier, tight: bool, small: bool, enabled: bool) -> Option<(usize, usize)> {
    if !enabled {
        return None;
    }
    match (tier, tight, small) {
        (VramTier::Vram4Gb, true, _) => Some((8, 4)),
        (VramTier::Vram4Gb, false, true) => Some((16, 8)),
        (VramTier::Vram6Gb, true, _) => Some((12, 6)),
        (VramTier::Vram6Gb, false, true) => Some((20, 12)),
        _ => None,
    }
}

/// Cap on individually allocated local buffer heaps before reserving room for targets/RR.
pub(crate) fn rr_local_cap_for(tier: VramTier, stock: u64, enabled: bool) -> u64 {
    if !enabled {
        return stock;
    }
    match tier {
        VramTier::Vram4Gb => stock.min(1_024 * MIB),
        VramTier::Vram6Gb => stock.min(1_408 * MIB),
        _ => stock,
    }
}

pub(crate) fn space_reserve_mib(tight: bool, small: bool) -> Option<(usize, usize)> {
    space_reserve_mib_for(vram_tier(), tight, small, flags().space_tune)
}

pub(crate) fn rr_local_cap(stock: u64) -> u64 {
    rr_local_cap_for(vram_tier(), stock, flags().space_tune)
}

// ---------------------------------------------------------------------------
// 4. Hybrid 4P+4E CPU recording worker cap (`engine/threads.rs`)
// ---------------------------------------------------------------------------

/// Caps automatic lent recording workers on <= 12-thread CPUs (such as Intel Core
/// i5-13420H 4P+4E = 12 threads) at 6 workers so P-cores are not oversubscribed
/// alongside DirectStorage / copy threads.
pub(crate) fn hybrid_worker_cap(logical_threads: usize, proposed: usize, enabled: bool) -> usize {
    if enabled && logical_threads <= 12 {
        proposed.min(6)
    } else {
        proposed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_classification_covers_msi_4gb_6gb_and_desktops() {
        let msi_4gb = HardwareProfile::classify(3_962 * MIB, 16 * GIB);
        assert_eq!(msi_4gb.vram, VramTier::Vram4Gb);
        assert_eq!(msi_4gb.ram, RamTier::Ram16Gb);
        assert!(msi_4gb.is_low_vram());
        assert_eq!(msi_4gb.label(), "MSI 4GB");

        let laptop_6gb = HardwareProfile::classify(6_000 * MIB, 16 * GIB);
        assert_eq!(laptop_6gb.vram, VramTier::Vram6Gb);
        assert_eq!(laptop_6gb.ram, RamTier::Ram16Gb);
        assert!(laptop_6gb.is_low_vram());

        let rtx_8gb = HardwareProfile::classify(8 * GIB, 32 * GIB);
        assert_eq!(rtx_8gb.vram, VramTier::Vram8Gb);
        assert_eq!(rtx_8gb.ram, RamTier::Ram32Plus);
        assert!(!rtx_8gb.is_low_vram());

        let rtx_16gb = HardwareProfile::classify(16 * GIB, 32 * GIB);
        assert_eq!(rtx_16gb.vram, VramTier::VramHigh);
        assert!(!rtx_16gb.is_low_vram());
    }

    #[test]
    fn margins_scale_for_4gb_6gb_and_preserve_8gb_stock() {
        assert_eq!(short_margin_for(VramTier::Vram4Gb, false, true), 384 * MIB);
        assert_eq!(short_margin_for(VramTier::Vram4Gb, true, true), 512 * MIB);
        assert_eq!(hysteresis_for(VramTier::Vram4Gb, true), 128 * MIB);
        assert_eq!(spill_free_for(VramTier::Vram4Gb, true), 320 * MIB);
        assert_eq!(ordinary_reserve_for(VramTier::Vram4Gb, RamTier::Ram16Gb, true), 1_536 * MIB);

        // 8 GB and 16 GB cards stay 100 % stock Tequila v0.8.1.
        for tier in [VramTier::Vram8Gb, VramTier::VramHigh] {
            assert_eq!(short_margin_for(tier, false, true), 768 * MIB);
            assert_eq!(short_margin_for(tier, true, true), 1024 * MIB);
            assert_eq!(hysteresis_for(tier, true), 256 * MIB);
            assert_eq!(spill_free_for(tier, true), 512 * MIB);
            assert_eq!(ordinary_reserve_for(tier, RamTier::Ram16Gb, true), 2 * GIB);
        }

        // Rollback flag restores stock even on 4 GB.
        assert_eq!(short_margin_for(VramTier::Vram4Gb, false, false), 768 * MIB);
        assert_eq!(short_margin_for(VramTier::Vram4Gb, true, false), 1024 * MIB);
        assert_eq!(spill_free_for(VramTier::Vram4Gb, false), 512 * MIB);
    }

    #[test]
    fn texture_heaps_and_staging_shrink_on_4gb_16gb_and_rollback_cleanly() {
        assert_eq!(large_tex_heap_for(VramTier::Vram4Gb, true), 16 * MIB);
        assert_eq!(large_tex_heap_for(VramTier::Vram6Gb, true), 16 * MIB);
        assert_eq!(large_tex_heap_for(VramTier::Vram8Gb, true), 32 * MIB);
        assert_eq!(large_tex_heap_for(VramTier::Vram4Gb, false), 32 * MIB);

        assert_eq!(staging_chunks_for(VramTier::Vram4Gb, RamTier::Ram16Gb, true), 8);
        assert_eq!(staging_chunks_for(VramTier::Vram6Gb, RamTier::Ram16Gb, true), 12);
        assert_eq!(staging_chunks_for(VramTier::Vram8Gb, RamTier::Ram16Gb, true), 16);

        assert_eq!(upload_pacing_for(VramTier::Vram4Gb, true), (32 * MIB, 24 * MIB));
        assert_eq!(comfort_return_for(VramTier::Vram4Gb, true), (256 * MIB) as i64);
        assert_eq!(adaptive_trim_mib_for(VramTier::Vram4Gb, true), Some([256, 384, 512]));
        assert_eq!(adaptive_trim_mib_for(VramTier::Vram8Gb, true), None);
    }

    #[test]
    fn space_and_hybrid_cpu_policies_protect_msi_thin_15() {
        assert_eq!(space_reserve_mib_for(VramTier::Vram4Gb, true, false, true), Some((8, 4)));
        assert_eq!(space_reserve_mib_for(VramTier::Vram4Gb, false, true, true), Some((16, 8)));
        assert_eq!(space_reserve_mib_for(VramTier::Vram8Gb, true, false, true), None);

        assert_eq!(rr_local_cap_for(VramTier::Vram4Gb, 1792 * MIB, true), 1024 * MIB);
        assert_eq!(rr_local_cap_for(VramTier::Vram8Gb, 1792 * MIB, true), 1792 * MIB);

        assert_eq!(hybrid_worker_cap(12, 7, true), 6);
        assert_eq!(hybrid_worker_cap(12, 6, true), 6);
        assert_eq!(hybrid_worker_cap(16, 7, true), 7);
        assert_eq!(hybrid_worker_cap(12, 7, false), 7);
    }
}
