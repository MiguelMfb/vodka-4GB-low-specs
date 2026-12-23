# VODKA LOW SPECS 0.9.2 RC2 — Cambios MSI 4.7 Multiport y Compatibilidad

- **Rama experimental:** `experimental/msi-4.7-multiport` (sobre `0.9.2 RC1` = `bf13b40`).
- **Tag pre-release:** `v0.9.2-low-specs-rc.2` (NO sustituye `v0.9.1-low-specs` estable).
- **Licencia:** GPL-3.0-or-later conservada íntegramente con atribuciones por commit.

## Historial de commits por optimización

| Commit | Origen / Atribución | Archivos | Cambio exacto | Flag / Control |
| --- | --- | --- | --- | --- |
| `6a695c2` | Daru v1.1.1 / AMER 6.0.1 (`2cb51c9`, GPL-3.0) | `msi_governor.rs`, `fsrfg.rs` | Flags `MSI_47_*` y `meters: 1.0` en FSR 3.1.x FG para corregir desoclusión de profundidad | `MSI_47_FSR_METERS` (ON) |
| `d56d15a` | `larp-more-better` v0.8.1 (`82a3657`, GPL-3.0) | `directslab.rs` | `exported: AtomicBool` para cuarentena de slices exportados sin captura hasta vaciar el slab de 4 MiB | Siempre activo (fix seguridad) |
| `0e847b8` | JAXE PR #577 (`9f9a88e`, GPL-3.0) | `barriers.rs`, `host.rs`, `watch.rs` | `Batch::join_texture` para colapsar barreras `COMMON` de una textura + `set_blocks` agrupado en `watch::protect_aliases` | `MSI_47_BARRIER_JOIN` (ON), `MSI_47_BATCH_ALIASES` (ON) |
| `92a8242` | Clancy v2.0.1 (`9d0e073`) + Leila v2.2 (`8c58ecf`) + Daru/AMER 6.0.1 | `mips.rs`, `texheap.rs`, `cardmem.rs` | Curva conservadora `hybrid_burst_workers` (12T: 3 → **1** hilo) + bloques D3D12MA de `16 MiB` bajo `7 GiB` (`TINY_CARD_UNDER`) | `MSI_47_HYBRID_HELPERS` (ON), `LARP_TEXTURE_HELPERS=<N>`, `MSI_47_TINY_TEXBLOCK` (ON) |
| `c2dc222` | Leila v2.2 (`8c58ecf`, GPL-3.0) | `pager/relief.rs`, `pager.rs` | Controlador adaptativo de alivio de VRAM (`Relief`, histéresis 10 s / recuperación 60 s / backoff anti-thrash) | `MSI_47_STREAM_RELIEF=1` (opt-in OFF) |
| `813f92b` | Tequila v0.5.2 (`6edf4e9`, GPL-3.0) | `draw.rs` | `Picks::update` + `shift_span` in-place cuando el `Arc<Shadow>` no cambia (sin `HeapPassPool`) | Siempre activo (invariantes idénticos) |
| *(RC2 upstream)* | VODKA `v0.9.2` (`2fd4ae3d`, `c3945f6a`, GPL-3.0) | `dlss/nr.rs`, `larp-hle/src/settings.rs` | `RELAPSE_FRAMES = 600` (evita thrash DLSS-NR en 4 GB) + `LARP_FRAME_GENERATOR=3` (XeSS FG numérico) | Siempre activo (fixes upstream) |
| `3d1fc25` | Branding RC2 | `launcher/index.html`, `installer/Starter.cs` | Etiqueta `0.9.2 RC2` conservando icono "V" rosa Vice City y UI simplificada | — |

## Compatibilidad de caché de shaders (25.904 programas NVIDIA)

- **Diff en `shaders/` y `crates/larp-shader/` respecto a `main` (`v0.9.1-low-specs`):** **VACÍO (0 líneas)**.
- **Shaders a regenerar:** **0**.
- **Cambios en tabla de traducción / digest / claves PSO:** **0**.
- **Nota sobre `shader-replace/*`:** se conservan intactos todos los archivos validados contra `SHADER_PACK_SHA256` (`2368ea39ed70fb2c6f4e12965f16099215d3f209ba8ff9193e3a84f54ccba535`).

## Compilación optimizada para Intel Core i5-13420H (AVX2, sin AVX-512)

`scripts/build-release.ps1` ya incorpora:
- `-C target-cpu=x86-64-v3` (habilita **AVX2, BMI1, BMI2, FMA, F16C**, **sin AVX-512** — exacto para i5-13420H).
- `CARGO_PROFILE_RELEASE_LTO = 'fat'` y `CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'`.
- Soporte nativo `-PgoProfdata <ruta\merged.profdata>` para `vodka.exe` con verificación `llvm-profdata.exe show`.

### Flujo reproducible de entrenamiento PGO (cuando se disponga del juego en el i5-13420H)

1. Compilar instrumentado (`-C profile-generate=<dir>` con `target-cpu=x86-64-v3`).
2. Ejecutar sesiones representativas: conducción en Vice City, tráfico denso, combate, streaming de texturas, interiores y exteriores.
3. Fusionar perfiles: `llvm-profdata merge -o merged.profdata <dir>/*.profraw`.
4. Recompilar release con `.\scripts\build-release.ps1 -PgoProfdata merged.profdata`.
5. Comparar A/B contra el binario sin PGO antes de promoverlo.
