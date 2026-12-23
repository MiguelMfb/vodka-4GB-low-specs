# Validación técnica · VODKA LOW SPECS 0.9.1 (MSI 4.5)

- **Fecha:** 2026-12-23
- **Etiqueta:** `v0.9.1-low-specs`
- **Base upstream oficial:** VODKA `v0.9.1` (commit `b97d1a94`, https://git.vodka.build/skuza/vodka)
- **Licencia:** GPL-3.0-or-later (código fuente completo adjunto en `VODKA-LOW-SPECS-0.9.1-source.zip` y parche en `msi-4.5-v0.9.1.patch`)
- **Equipo de compilación y pruebas:** MSI Thin 15 B13UC · Intel Core i5-13420H · NVIDIA GeForce RTX 3050 Laptop 4 GB · 16 GB RAM · Windows x64

## 1. Cambios fusionados sobre VODKA v0.9.1 oficial

### Heredados de VODKA v0.9.1
- Streaming de texturas más rápido al conducir (colas FIFO + protección de trabajadores de lectura).
- Protección gradual bajo poca RAM en equipos `<= 16 GiB` (`Caps` en dos etapas + hilo dedicado `larp-stream-trim`).
- Correcciones de vida útil de VRAM y recursos (`#5186`, `#5237`, `#5407`, `#5432`, `#5377`, `#5129`).
- Reflejos sin filtrar (*Raw reflections*, desactivado por defecto) y guías mejoradas para DLSS Ray Reconstruction.
- Correcciones de carreteras y 6 reemplazos actualizados en `shader-replace` (183 archivos totales), parpadeo de vidrio nocturno (`#5123`), guardas de crashes en misiones de historia y lanzador `v0.9.1`.

### Personalizaciones MSI 4.5 (LOW SPECS)
- Priorización adaptativa de pipelines (`msi_priority.rs`, `pipeline/make.rs`) con semillas locales e historial acotado.
- Control suave de memoria física/commit (`msi_warm_cap` integrado sobre `Caps::settle` de `v0.9.1`) y recorte adaptativo por margen de memoria (`heaps.rs`, `pager.rs`, `list/thin.rs`).
- Tercer trabajador traductor dinámico en ráfagas (`msi_burst_pool`) solo cuando hay margen holgado de RAM.
- Recorte acelerado de spares de VRAM cuando se supera el presupuesto (`host.rs`).
- Adaptación de PR `#5439` (xauBeats / Mapa GTA VI): `ProbeOnWorkers` acotado a 6 GiB para caché NVIDIA bajo poca RAM sobre el inventario `#4984` de `v0.9.1`.
- Adaptación de PR `#5441` (Ibn-batutta): reutilización de *fences* de paginación completados (`residency.rs`).
- Lectura única opcional de render targets (`MSI_V41_VIEWS=1`, `draw.rs`) y telemetría CSV opcional (`host/msi.rs`, `cardmem.rs`).
- Menú F10 y overlay en español (`es_msi.rs`, `draw.rs`, `layout.rs`), incluyendo las opciones nuevas de `v0.9.1`.

## 2. Verificaciones ejecutadas

| Comprobación | Resultado |
|---|---|
| `cargo test -p larp-gpu --lib` | **2,769 pasadas**, 0 fallos, 83 omitidas |
| `cargo test -p larp-hle --lib` | **746 pasadas**, 0 fallos, 6 omitidas |
| `cargo test -p larp-overlay --lib` | **48 pasadas**, 0 fallos |
| **Total pruebas unitarias** | **3,563 pasadas, 0 fallos** |
| `vodka.exe --version` (binario stripped) | `vodka 0.9.1` |
| Exports COFF D3D12 Agility SDK | `D3D12SDKVersion` y `D3D12SDKPath` (2/2) |
| `shader-key --diff` (`v0.9.1`) | `key manifest 50b0c247e2849ec4` · `25,904` programas |
| `nvidia.digests` vs MSI 4.4 / 0.9.0 | **100 % idéntico** (`b68e5279...cc5773`) — sin recompilación completa en NVIDIA |
| Instalador `VODKA-LOW-SPECS-0.9.1.exe --selftest` | **OK (exit 0)** |
| Instalador `VODKA-LOW-SPECS-0.9.1.exe --verificar` | **OK (exit 0)** |

## 3. Hashes SHA-256

- `VODKA-LOW-SPECS-0.9.1.exe`: `55afafc6a41a42511501d1738c3202d16b3307f80722f0bcb3ad8d62c668cbbc`
- `vodka-win64.zip`: `1d1cbc158676d0f1f0a1408b6580e98a45591383519a71bce4488d2b01c83a5f`
- `VODKA-LOW-SPECS-0.9.1-source.zip`: `14651c10a488843316f46066a60d8d8362e139a9431cae672df9b02ca9b27b67`
- `vodka.exe` (dentro del paquete): `525c4586215cbd189e477308a9572393df44935deef26e63c501a86896621754`
- `vodka-launcher.exe` (v0.9.1 oficial verificado): `5b6c144fad206eb7d7ad7be08bff07b97ede90a575627a0dbac125fa06f0ef38`

## 4. Alcance y límites

Las pruebas unitarias, de empaquetado, compatibilidad de caché y migración del instalador se ejecutaron en Windows x64 nativo. Una comparativa A/B controlada de FPS (promedio, 1 % low y p99) frente a VODKA 0.9.1 estándar queda pendiente de medición dedicada.