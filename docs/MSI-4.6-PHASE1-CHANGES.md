# VODKA LOW SPECS — MSI 4.6 (Fase 1): Registro de Cambios y Verificación

- **Rama experimental:** `experimental/msi-4.6-memory-phase1`
- **Base inmutable (`main` / `v0.9.1-low-specs-baseline`):** `f070ab5` (fuente verificada `VODKA-LOW-SPECS-0.9.1-source.zip`, SHA-256 `14651c10a488843316f46066a60d8d8362e139a9431cae672df9b02ca9b27b67`)
- **Licencia:** GPL-3.0-or-later (conservada íntegramente junto a `LICENSE` y atribuciones upstream)

---

## 1. Commits atómicos de Fase 1

| Commit | Alcance | Descripción |
|---|---|---|
| `8d60c6d` | Subfases 1A, 1B, 1C | Nuevo módulo `msi_governor.rs`, telemetría CSV V3 no bloqueante en `host/msi.rs`, coordinación de hardware y presión en `heaps.rs`/`cardmem.rs`/`ram.rs`/`observed.rs`, contador de PSO stalls en `pipeline/make.rs`, fix de ordenación en `msi_priority.rs`, recorte activo fuera de mutex + epoch TLS en `list/thin.rs`. |
| `82f215a` | Subfases 1E, 1F | Pacing de `larp-mip-compaction` bajo ráfagas DirectStorage, límite de admisión en `mips::POOL`, bypass de `credits_holes` bajo `over_budget()`, protección temprana en `mip_limits.rs`, pausa `SWEEP_PAUSE` en `pager::reclaim_kept`, e instrumentación + micro-fixes seguros en `drivercache.rs` (sin tocar el límite de 6 GiB). |
| `aa1456a` | Subphase 1D | Coalescencia O(1) en `inflate_cache::release_decoded()`, liberación fuera de `WORKER_SPARES` con poda de `Weak` muertos, fix de `vec![0; len]` infalible en `retry_archive`, drenado de `scratch::POOL` bajo presión, frenado de `Store::queue`/`write_buf` bajo presión y empuje lock-free de latencia DirectStorage hacia `larp-gpu`. |

---

## 2. Archivos y funciones modificados

### `crates/larp-gpu`
- `src/msi_governor.rs` *(nuevo)*: feature flags (`MSI_MEMORY_PHASE1` y sub-flags), `HardwareProfile::classify` (4/6/8+ GB VRAM × 16/24/32+ GB RAM), `GovernorMachine::step` (`Normal`/`Pressure`/`Critical`/`Recovery` con histéresis, cooldowns, marcas temporales monotónicas y protección de muestras obsoletas), `coordinate_msi_room`, y snapshot lock-free de telemetría V3 (`snapshot_for_frame`, `record_dstorage_*`, `record_drivercache_*`).
- `src/lib.rs`: expone `pub mod msi_governor;`.
- `src/host/msi.rs`: columnas V3 compatibles hacia atrás (0..23 intactas + 24 nuevas con `sample_id`, `valid_mask`, celdas vacías `""` para datos ausentes, DXGI no local separado de `Figures.system`, RAM/commit, working set, `page_faults_soft_and_hard_delta`, DirectStorage, pools, memoria recuperada, trims, rechazos y PSO stalls).
- `src/host.rs`: `Meter::frame` muestrea `prep_copies` también cuando `self.msi.active()`.
- `src/ram.rs`: nueva `process_stats()` comprobando el retorno de `K32GetProcessMemoryInfo` y leyendo `PageFaultCount`; `ram::gave()` informa a `msi_governor::note_reclaimed()`.
- `src/cardmem.rs`: `fresh_figures()` publica también `[shared_budget, shared_used]` (no local); `may_grow_after` y `may_place` evitan fallo cerrado ante `budget == 0` bajo `MSI_MEMORY_GOVERNOR=1`; `Look::room` descuenta crecimiento intra-frame de `texheap`; `add(PAST_TARGET)` notifica `note_alloc_refusal()`.
- `src/cardmem/observed.rs`: umbral adaptativo `(f.system / 2).min(3500 MiB)` bajo `MSI_MEMORY_GOVERNOR=1` para no descartar todas las muestras en GPUs de 4 GB.
- `src/heaps.rs`: `second()` alimenta `msi_governor` a 1 Hz, aplica techo `upload_spare_cap` por hardware/estado, coordina `msi_room()` y llama a `list::trim_word_pool_on_pressure()`.
- `src/list/thin.rs` & `src/list.rs`: `Pool::trim_to` fuera de mutex con reserva mínima `1 MiB`, `WORD_TRIM_EPOCH` lock-free para `TLS_WORDS`, `trim_word_pool_on_pressure()`, y `stream_pressure_code()`.
- `src/frame/mip_limits.rs`: `under_pressure()` reacciona de inmediato ante exceso de VRAM bajo `MSI_MIPS_MAINTENANCE=1`.
- `src/mips.rs`: `Pool::give_within` limita relleno bajo `ram::giving()`/presión; `Store::trim_at` omite `credits_holes` estrictamente con `over_budget()`; `kept_limit` usa suelo por tier VRAM (`64/96/128 MiB`).
- `src/mips/maintenance.rs` & `src/mips/maintenance/tests.rs`: `Limits::for_pass_with_backlog` regula `Caller::Worker` ante ráfagas activas de DirectStorage salvo `at_budget`, y evita `MIPS.write()` bloqueante en `BELOW_NORMAL` durante ráfagas.
- `src/pager.rs`: `reclaim_kept` usa `SWEEP_PAUSE` (16 ms) cuando `sweep_kept` encuentra `STATE` ocupado bajo `MSI_MIPS_MAINTENANCE=1`.
- `src/drivercache.rs`: desglose `probe_ms`/`trim_ms` y deltas de `avail_phys`/`WorkingSetSize`, contadores en `on_low_ram`, comparación stack-allocated `mapped_path_matches` sin 256 `String` heap por vista de 16 GiB, y protección en `BurstTimer::wait` ante pases saltados por `PROBING` (**conservando intacto `LOW_RAM_PROBE = 6 GiB`**).
- `src/pipeline/make.rs`: `wait_for` registra `note_pso_stall()` en stalls `>= 50 ms`.
- `src/pipeline/msi_priority.rs`: `merge_hot` ordena por coste descendente antes de `.take(32)`, fast-path cuando el mapa está vacío en `score()`, y slice sin memmove de 4 MiB en `with_history`.

### `crates/larp-hle`
- `src/modules/dstorage/inflate_cache.rs`: snapshot + poda de `Weak` muertos bajo `WORKER_SPARES` y liberación fuera de locks, coalescencia O(1) con `CACHED_BYTES`/`SPARE_TOTAL_BYTES`/`RECLAIM_IN_FLIGHT`, `try_reserve_exact` en `retry_archive` (elimina `vec!` infalible), y métricas de retry/OOM/reclaim hacia `larp-gpu`.
- `src/modules/dstorage/scratch.rs`: `Scratch::drain_idle()` respetando `live > 0` y liberación de idle en `Drop` bajo presión cuando `MSI_DSTORAGE_COALESCE=1`.
- `src/modules/dstorage/store.rs`: salta encolado especulativo (`keep`/`keep_shared`) y libera `write_buf` ocioso bajo presión cuando `MSI_DSTORAGE_COALESCE=1`.
- `src/modules/dstorage.rs`: registra handler de presión bajo `MSI_DSTORAGE_COALESCE=1`, suelta `lanes` antes de `work.notify_one()`, drena `Scratch` en `reclaim_zlib`, y empuja latencia de status e I/O retries a `larp_gpu::msi_governor`.

---

## 3. Resultados verificados de pruebas unitarias (Windows 11 x64 nativo)

| Suite | Base MSI 4.5 (`f070ab5`) | MSI 4.6 Fase 1 (`aa1456a`) | Nuevos tests | Fallos |
|---|---:|---:|---:|---:|
| `cargo test --locked -p larp-overlay --lib` | 48 pasadas | **48 pasadas** | 0 | **0** |
| `cargo test --locked -p larp-hle --lib` | 746 pasadas (6 omitidas) | **747 pasadas** (6 omitidas) | +1 | **0** |
| `cargo test --locked -p larp-gpu --lib` | 2,771 pasadas (83 omitidas) | **2,780 pasadas** (83 omitidas) | +9 | **0** |
| **Total** | **3,565 pasadas** | **3,575 pasadas** | **+10** | **0** |

### Nuevos tests añadidos en Fase 1
1. `msi_governor::tests::hardware_classification_covers_target_laptops_and_desktops`
2. `msi_governor::tests::governor_ignores_single_spike_and_transitions_with_hysteresis_and_recovery`
3. `msi_governor::tests::governor_protects_against_stale_samples_and_escalates_critical_ram`
4. `msi_governor::tests::governor_zero_budget_vram_treated_as_unavailable`
5. `host::msi::missing_optional_metrics_serialize_as_empty_not_zero`
6. `list::thin::msi46_word_pool_tests::reducing_budget_with_full_cache_reclaims_oversized_first_and_keeps_reserve`
7. `list::thin::msi46_word_pool_tests::pressure_change_during_return_and_tls_epoch_trim_work_and_recover`
8. `list::thin::msi46_word_pool_tests::concurrent_workers_trim_without_deadlock_underflow_or_data_corruption`
9. `mips::maintenance::tests::msi46_worker_compaction_paces_under_dstorage_backlog_unless_at_budget`
10. `modules::dstorage::scratch::tests::msi46_drain_idle_preserves_active_borrows_and_frees_idle_buffers`

---

## 4. Efecto sobre caché NVIDIA, shaders y calidad visual

- **Archivos HLSL / `shaders/` / `crates/larp-shader/` modificados:** **0** (`git diff main -- shaders crates/larp-shader` vacío).
- **Impacto en caché NVIDIA (`25,904` programas):** **Ninguno** — compatibilidad 100 % preservada.
- **Impacto en calidad visual / resolución / DLSS / FG / RT:** **Ninguno** — ninguna política altera ajustes visuales del usuario.
- **Benchmark A/B en partida real:** **PENDIENTE** (ver `docs/MSI-4.6-BENCHMARK.md`).
