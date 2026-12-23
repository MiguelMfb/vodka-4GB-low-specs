# VODKA LOW SPECS — MSI 4.6 (Fase 1): Arquitectura de Memoria y Telemetría

## 1. Principios de diseño

1. **Coordinación sobre duplicación:** En lugar de introducir un controlador independiente que compita con `cardmem::Pressure::step`, `heaps::ram_pressure`, `ram::Relief`, `pager::Caps::settle` o `host::msi_bind_level`, **`msi_governor.rs`** actúa como un snapshot compartido y máquina de estados coordinadora.
2. **Aislamiento total mediante feature flags:** Toda optimización nueva de Fase 1 es opt-in (`MSI_MEMORY_PHASE1=0` por defecto), garantizando que el comportamiento MSI 4.5 permanezca 100 % intacto cuando está desactivada.
3. **Detección explícita de hardware (sin castigar GPUs de 6/8+ GB ni PCs de 24/32+ GB):**
   - `VramTier`: `Vram4Gb` (`<= 4.5 GiB`), `Vram6Gb` (`<= 6.5 GiB`), `Vram8Gb` (`<= 9.5 GiB`), `VramHigh` (`> 9.5 GiB`).
   - `RamTier`: `Ram16Gb` (`<= 18 GiB`), `Ram24Gb` (`<= 26 GiB`), `Ram32Plus` (`> 26 GiB`).
4. **Cero doble contabilidad de Frame Generation / NGX:** El governor consume directamente `cardmem::Figures::target()`, que ya incorpora `configured_fg_headroom()`, y nunca altera `feature_reserve_bytes`, `copy_placement_cap`, resolución, DLSS, RT, FG, HLSL ni claves de caché (`25,904` programas preservados).

---

## 2. Subfase 1A — Telemetría extendida no bloqueante (`host/msi.rs` + `msi_governor.rs`)

### Garantías de ejecución
- **Zero-blocking en el present/render thread:** `Sampler::record` solo lee atómicos `Relaxed`/`Acquire`, `LOOK.try_lock()` y envía a un `mpsc::sync_channel::<Row>(1024)` con `try_send`. Si el canal se llena, incrementa `discarded` (`lost`) sin bloquear jamás.
- **Cero syscalls por frame:** `GlobalMemoryStatusEx`, `K32GetProcessMemoryInfo` y el refresco no local DXGI se muestrean a 1 Hz en `heaps::second()` (o al refrescar `cardmem::fresh_figures()`) y se publican en atómicos lock-free.
- **Cero conversión silenciosa de ausentes a cero:** Cada fila V3 incluye `sample_id` monotónico y `valid_mask` (máscara de bits por grupo). Las columnas extendidas sin muestra válida se serializan como **celda CSV vacía `""`**.
- **Semántica estricta de contadores:**
  - `system_budget_bytes` (`Figures.system`): presupuesto DXGI **local** sin cap (`DXGI_MEMORY_SEGMENT_GROUP_LOCAL`).
  - `nonlocal_budget_bytes` / `nonlocal_used_bytes`: segmento DXGI **no local / compartido** (`DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL`), nunca mezclado con VRAM física ni con `Figures.system`.
  - `page_faults_soft_and_hard_delta`: delta de `PROCESS_MEMORY_COUNTERS::PageFaultCount` (fallos blandos + duros combinados; **NO equivale a `HardFaultCount`**).
  - `fps_base_x100`: FPS base reales (`100_000_000 / dt_us`), nunca mezclados con FPS generados por FG.

### Bits de `valid_mask`
| Bit | Constante | Grupo de datos |
|---:|---|---|
| 0 (`1`) | `VALID_DXGI_LOCAL` | `budget_bytes`, `used_bytes`, `system_budget_bytes` |
| 1 (`2`) | `VALID_DXGI_NONLOCAL` | `nonlocal_budget_bytes`, `nonlocal_used_bytes` |
| 2 (`4`) | `VALID_HOST_RAM` | `ram_free_bytes`, `commit_free_bytes` |
| 3 (`8`) | `VALID_PROCESS_MEM` | `working_set_bytes`, `private_commit_bytes`, `page_faults_soft_and_hard_delta` |
| 4 (`16`) | `VALID_POOLS` | `pool_vram_bytes`, `pool_pc_bytes` |
| 5 (`32`) | `VALID_DSTORAGE` | `dstorage_wait_us`, `dstorage_max_wait_us` + contadores de reintentos/reclamos |
| 6 (`64`) | `VALID_GOVERNOR` | `MSI_MEMORY_GOVERNOR` activo |
| 7 (`128`) | `VALID_DRIVERCACHE` | Telemetría `drivercache.rs` registrada |

### Dirección de dependencias (`larp-hle` → `larp-gpu`)
`larp-hle` depende de `larp-gpu`, nunca al revés. DirectStorage empuja métricas lock-free (`record_dstorage_status_wait`, `record_dstorage_alloc_fail`, `record_dstorage_alloc_retry`, `record_dstorage_io_retry`, `record_dstorage_reclaim`) hacia `larp_gpu::msi_governor` sin introducir dependencias circulares ni tocar el mutex `stats::WAITS`.

---

## 3. Subfase 1B — MSI Memory Governor (`crates/larp-gpu/src/msi_governor.rs`)

```mermaid
stateDiagram-v2
    [*] --> Normal
    Normal --> Pressure: Presión sostenida >= 1.5s\no ram::giving() activo
    Normal --> Critical: RAM/commit < 1 GiB\no VRAM > budget >= 1.0s
    Pressure --> Critical: RAM/commit < 1 GiB\no VRAM > budget >= 1.0s
    Pressure --> Recovery: Calmo (con histéresis) >= 3.0s
    Critical --> Pressure: Sale de crítico tras cooldown 1.0s\n(aún con presión)
    Critical --> Recovery: Calmo (con histéresis) >= 3.0s\ntras cooldown 1.0s
    Recovery --> Pressure: Regresa presión tras cooldown 1.0s
    Recovery --> Critical: RAM/commit < 1 GiB\no VRAM > budget >= 1.0s
    Recovery --> Normal: Estable en Recovery >= 4.0s
```

### Protecciones incorporadas
- **Protección contra muestras obsoletas (`STALE_SAMPLE_MS = 5_000 ms`):** si las muestras tienen >5 s o `budget == 0`, no se escala ni desescala a ciegas; se conserva el estado actual.
- **Anti-expulsión por pico aislado:** `Normal → Pressure` exige `1_500 ms` sostenidos (`PRESSURE_ENTER_MS`); `VRAM > budget → Critical` exige `1_000 ms` sostenidos (`CRITICAL_VRAM_HOLD_MS`). Solo RAM/commit `< 1 GiB` (umbral upstream de `ram::CRITICAL`) escala de inmediato a `Critical`.
- **Histéresis y recuperación gradual:**
  - VRAM: banda de histéresis de `128 MiB` en 4/6 GB y `256 MiB` en 8+ GB.
  - RAM: `2.25 GiB` entrada / `3.25 GiB` salida en hosts `<= 18 GiB` (16 GB RAM); `2.0 GiB` / `3.0 GiB` upstream en 24/32+ GB; `1.0 GiB` / `1.5 GiB` crítico.
  - `Recovery` mantiene durante `4_000 ms` límites intermedios antes de reabrir el crecimiento especulativo completo en `Normal`.

### Tabla de coordinación por hardware y estado

| Política coordinada | `Vram4Gb + Ram16Gb` (`Normal / Recov / Press / Crit`) | `Vram6Gb + Ram16Gb` (`Normal / Recov / Press / Crit`) | `Vram8Gb+` o `Ram24/32Gb+` (`Normal / Recov / Press / Crit`) |
|---|---|---|---|
| `heaps::UPLOAD_SPARES` (64 MiB c/u) | `4 / 2 / 1 / 0` (máx 256 MiB) | `6 / 3 / 1 / 0` (máx 384 MiB) | `8 / 4 / 1 / 0` (stock 512 MiB) |
| `list/thin::WORDS` objetivo (`1C`) | `8 / 4 / 2 / 1 MiB` | `8 / 4 / 2 / 1 MiB` | `8 / 4 / 4 / 1 MiB` |
| `list/thin::TLS_WORDS` máx bufs/cap (`1C`) | `8(48K) / 4(12K) / 2(6K) / 0` | `8(48K) / 4(12K) / 2(6K) / 0` | `8(48K) / 4(12K) / 2(6K) / 0` |
| `mips::POOL` techo de admisión (`1E`) | `128 / 48 / 16 / 0 MiB` | `128 / 48 / 16 / 0 MiB` | `128 / 96 / 32 / 0 MiB` |
| `mips::Store` suelo de `kept_limit` (`1E`) | `64 MiB` | `96 MiB` | `128 MiB` (stock) |
| `heaps::msi_room()` coordinado (`1B`) | Cap `<=1` en `low_ram`/`Pressure`/`Recovery`, `0` en `Critical` | Igual | Igual |

---

## 4. Subfases 1C–1F — Concurrencia e invariantes de seguridad

- **1C (`list/thin.rs`):** `Pool::trim_to` mueve buffers excedentes (priorizando buffers crecidos `>5 KiB`) a un `Vec` local y los destruye **fuera del mutex `WORDS`**, preservando `MIN_WORD_RESERVE_BYTES = 1 MiB` contra churn. `TLS_WORDS` responde mediante un `WORD_TRIM_EPOCH: AtomicU64` (`Relaxed`) sin ningún lock adicional en el hot path.
- **1D (`dstorage/*`):** `release_decoded()` hace snapshot de `Arc<Mutex<Spares>>` y poda `Weak` muertos bajo `WORKER_SPARES`, suelta `WORKER_SPARES`, y libera `Spares` y shards fuera de ambos locks. Añade coalescencia O(1) (`CACHED_BYTES`/`SPARE_TOTAL_BYTES` + `RECLAIM_IN_FLIGHT`), evita retención de `scratch::POOL` y `Store::queue` bajo `UNDER_PRESSURE` sin invalidar ningún `Arc` ni buffer con `live > 0`, y corrige el `vec![0; len]` infalible de `retry_archive`.
- **1E (`mips/*`, `mip_limits.rs`, `pager.rs`):** Sin nueva política competidora de mips. Preserva todas las barreras, lifetimes, orden de fences, versiones de descriptores, readback y manejo de `device-removed`, además de los deadlines síncronos `1 ms / 3 ms`. Solo frena la amplificación 4× temprana de `mip_limits`, limita el relleno de `mips::POOL` bajo presión, evita crédito de huecos bajo `over_budget()`, y regula `Caller::Worker` ante ráfagas activas de DirectStorage (`!at_budget`).
- **1F (`drivercache.rs`):** Conserva intacto `LOW_RAM_PROBE = 6 GiB` y todos los cooldowns. Añade desglose de tiempos y deltas antes/después de `avail_phys` y `WorkingSetSize`, elimina 256 asignaciones `String` por vista de 16 GiB en `take_out`, y evita armar el cooldown de 5 s cuando `inspect` se omitió por `PROBING`.

---

## 5. Variables de entorno (Feature Flags)

| Variable | Valores | Por defecto | Alcance |
|---|---|---|---|
| `MSI_MEMORY_PHASE1` | `0` / `1` | `0` | Interruptor maestro de Fase 1 (`0` = MSI 4.5 puro) |
| `MSI_MEMORY_GOVERNOR` | `0` / `1` | Sigue a `MSI_MEMORY_PHASE1` | Subfase 1B (`heaps`, `cardmem`, `observed`) |
| `MSI_THIN_POOL_TRIM` | `0` / `1` | Sigue a `MSI_MEMORY_PHASE1` | Subfase 1C (`list/thin.rs` recorte activo + TLS epoch) |
| `MSI_DSTORAGE_COALESCE` | `0` / `1` | Sigue a `MSI_MEMORY_PHASE1` | Subfase 1D (`inflate_cache`, `scratch`, `store`, `dstorage`) |
| `MSI_MIPS_MAINTENANCE` | `0` / `1` | Sigue a `MSI_MEMORY_PHASE1` | Subfase 1E (`mip_limits`, `mips`, `maintenance`, `pager`) |
| `MSI_DRIVERCACHE_TELEMETRY` | `0` / `1` | Sigue a `MSI_MEMORY_PHASE1` | Subfase 1F (`drivercache.rs` instrumentación + `BurstTimer`) |
| `MSI_TELEMETRY_V3` | `0` / `1` | `1` (cuando hay captura CSV) | Columnas V3 en `host/msi.rs` (`0` = 23 columnas legacy) |
