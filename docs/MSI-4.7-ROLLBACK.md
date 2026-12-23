# VODKA LOW SPECS 0.9.2 RC2 — Guía de Recuperación y Rollback

## 1. Rollback instantáneo por variables de entorno (sin reinstalar)

Desactivar todos los switches de **MSI 4.7 Multiport** y volver al comportamiento exacto de `0.9.2 RC1`:

```powershell
$env:MSI_47_MULTIPORT = "0"
```

O revertir una sola optimización:

```powershell
$env:MSI_47_FSR_METERS = "0"      # vuelve a meters: 0.0 en FSR 3.1 FG
$env:MSI_47_BARRIER_JOIN = "0"    # desactiva join_texture en queue_barriers
$env:MSI_47_BATCH_ALIASES = "0"   # vuelve a VirtualProtect bloque por bloque
$env:MSI_47_HYBRID_HELPERS = "0"  # vuelve a la curva anterior (3 hilos en 12T)
$env:MSI_47_TINY_TEXBLOCK = "0"   # vuelve a bloques D3D12MA de 32 MiB
$env:MSI_47_STREAM_RELIEF = "0"   # mantiene desactivado el relief adaptativo
```

También se mantienen los flags de **MSI 4.6 Phase 1** (`MSI_MEMORY_PHASE1=0` / `MSI_TELEMETRY_V3=0`).

## 2. Rollback de versión / instalador

1. Cerrar el juego y `vodka-launcher.exe`.
2. Ejecutar el instalador o ZIP de `v0.9.2-low-specs-rc.1` (pre-release) o `v0.9.1-low-specs` (estable).
3. **No borrar la caché de shaders**: los 25.904 programas NVIDIA son 100 % compatibles entre `0.9.1`, `0.9.2 RC1` y `0.9.2 RC2`.

## 3. Rollback en Git

Cada optimización es un commit independiente en `experimental/msi-4.7-multiport`:

- `git checkout bf13b40` — estado exacto de `0.9.2 RC1` (MSI 4.6 Phase 1 + Vice UI).
- `git checkout v0.9.1-low-specs-baseline` — base estable `0.9.1` (MSI 4.5).
- `git revert <hash>` — revierte individualmente cualquier commit (`6a695c2`, `d56d15a`, `0e847b8`, `92a8242`, `c2dc222`, `813f92b`).
