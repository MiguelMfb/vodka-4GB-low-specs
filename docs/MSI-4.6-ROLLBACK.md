# VODKA LOW SPECS — MSI 4.6 (Fase 1): Matriz de Riesgos y Procedimiento de Rollback

## 1. Rollback instantáneo en tiempo de ejecución (sin recompilar)

Todas las políticas experimentales de Fase 1 están aisladas detrás de variables de entorno y **desactivadas por defecto**.

### Desactivar toda la Fase 1 y volver 100 % al comportamiento MSI 4.5
```powershell
$env:MSI_MEMORY_PHASE1 = "0"
```
Con `MSI_MEMORY_PHASE1=0` (o sin definir):
- Se preservan **íntegramente** todas las optimizaciones de MSI 4.5 (`msi_priority.rs`, `msi_warm_cap`, `msi_room_level`, `msi_bind_level`, `msi_burst_pool`, `ProbeOnWorkers <= 6 GiB`, PR `#5441` reutilización de fences, menú F10 español, `host/msi.rs`).
- Ninguna política nueva de Fase 1 altera los presupuestos, spares, pools o compactación.

### Desactivar subfases de forma granular (aislamiento de regresiones)
Si durante un benchmark A/B con `MSI_MEMORY_PHASE1=1` se detecta una regresión localizada, se puede desactivar una única subfase manteniendo el resto activo:

```powershell
$env:MSI_MEMORY_PHASE1 = "1"
$env:MSI_MEMORY_GOVERNOR = "0"       # Desactiva solo 1B (coordinación msi_room / upload spares por hardware / cardmem zero-budget)
$env:MSI_THIN_POOL_TRIM = "0"        # Desactiva solo 1C (recorte activo WORDS + epoch TLS_WORDS)
$env:MSI_DSTORAGE_COALESCE = "0"     # Desactiva solo 1D (coalescencia release_decoded + scratch/store bajo presión)
$env:MSI_MIPS_MAINTENANCE = "0"      # Desactiva solo 1E (mip_limits overrun guard + mips::POOL cap + over-budget holes + worker pacing)
$env:MSI_DRIVERCACHE_TELEMETRY = "0" # Desactiva solo 1F (telemetría detallada drivercache + BurstTimer skipped-probe guard)
$env:MSI_TELEMETRY_V3 = "0"          # Vuelve al CSV legacy de exactamente 23 columnas
```

---

## 2. Rollback a nivel de código fuente (Git)

La rama estable verificada de `VODKA-LOW-SPECS-0.9.1-source.zip` permanece intacta en `main` (etiqueta `v0.9.1-low-specs-baseline`).

```powershell
# Volver completamente a la base MSI 4.5 verificada
git checkout main

# O revertir únicamente un commit específico en la rama experimental
git checkout experimental/msi-4.6-memory-phase1
git revert <commit-sha>
```

---

## 3. Matriz de riesgos técnicos y mitigaciones

| Subfase | Riesgo potencial | Mitigación implementada | Cómo detectarlo en A/B |
|---|---|---|---|
| **1A Telemetría V3** | Coste de CPU o bloqueos en el hilo de presentación | Lecturas exclusivamente atómicas, `sync_channel(1024)` + `try_send`, contador `discarded`, muestreo OS/DXGI a 1 Hz en `heaps::second()` | Comparar frametime p50/p99 con captura OFF vs ON y verificar `discarded == 0` |
| **1B Governor** | Límite `UPLOAD_SPARES=4` (256 MiB) en 4 GB + 16 GB podría aumentar creación de heaps `UPLOAD` en ráfagas grandes | Solo aplica en `Vram4Gb + Ram16Gb` (6 en 6 GB, 8 stock en 8+ GB / 24+ GB RAM); recuperación progresiva vía `Recovery` (4 s) | Revisar `heaps` creados/liberados y `HITCH_PREP` en conducción rápida |
| **1C Thin Pool Trim** | Recorte excesivo podría causar churn de asignaciones de 5 KiB | Reserva mínima fija `MIN_WORD_RESERVE_BYTES = 1 MiB` (~200 streams normales), prioriza evictar buffers crecidos (>5 KiB), drop fuera de mutex | Revisar `thin_us` y `reclaimed_bytes` |
| **1D DirectStorage** | Saltar `Store::queue` bajo `UNDER_PRESSURE` reduce escrituras al caché de disco durante picos de RAM | No toca datos en uso ni `Arc` activos, no cambia formatos de caché ni descarta peticiones urgentes; se reanuda al salir de presión | Revisar `dstorage_wait_us`, `dstorage_max_wait_us` y tasa de aciertos en sesiones largas |
| **1E Mips Maintenance** | Desactivar `credits_holes` bajo `over_budget()` o bajar suelo `kept_limit` a 64 MiB en 4 GB podría incrementar lecturas repetidas al girar cámara | `skip_holes` se aplica **estrictamente** con `f.over_budget() == true` (nunca bajo presupuesto); suelo 64 MiB solo en `Vram4Gb` (128 MiB stock en 8+ GB) | Revisar `dstorage_waiting`, `mips` cache hit rate y `used_bytes` vs `budget_bytes` |
| **1F DriverCache** | Instrumentación adicional en `warm_views` / `inspect` | Solo lee `GlobalMemoryStatusEx` / `K32GetProcessMemoryInfo` 2 veces por pase de recorte (hilo `IDLE`); no cambia `LOW_RAM_PROBE = 6 GiB` ni borra cachés | Revisar `probe_ms`, `trim_ms`, `ws_reclaimed_mb` y tiempo de arranque |

---

## 4. Preservación de caché NVIDIA, perfiles y calidad visual

- **Caché de shaders / DXIL / `nvidia.digests`:** Fase 1 **no modifica** ningún archivo HLSL, shader de reemplazo (`shader-replace`), traductor `larp-shader` ni claves de caché. Los `25,904` programas verificados permanecen 100 % compatibles; **no es necesario ni se debe borrar el caché NVIDIA** al activar o desactivar Fase 1.
- **Perfiles y calidad visual:** Fase 1 no modifica resolución, DLSS/XeSS, Ray Tracing, Frame Generation, Frame Warp ni configuraciones de usuario.
