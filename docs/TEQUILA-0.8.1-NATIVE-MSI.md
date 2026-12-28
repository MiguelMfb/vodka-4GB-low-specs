# VODKA LOW SPECS · Tequila v0.8.1 Native Edition (MSI 4–6 GB)

Migración completa del motor de renderizado y la interfaz de **VODKA LOW SPECS** sobre la base oficial de **[Tequila `v0.8.1`](https://github.com/recompdev/tequila)** (commit `7a1051a`, publicado el `2026-12-28`), manteniendo el motor **Classic `v0.8.1`** intacto como respaldo automático y enfocando todas las optimizaciones MSI en el **Motor Nativo PC (`native/crates/tequila-pc`)** + **Launcher Tauri v2 personalizado**.

---

## 1. Hardware objetivo

- **Equipo principal de pruebas:** MSI Thin 15 B13UC · Intel Core i5-13420H (4 P-Cores + 4 E-Cores, 12 hilos, AVX2 sin AVX-512) · NVIDIA GeForce RTX 3050 Laptop (**4 GB VRAM** con ReBAR BAR1 completo) · **16 GB RAM** · Windows 11 24H2.
- **Hardware adicional cubierto:** RTX 3050 Ti Laptop 4 GB, RTX 3050 / 3060 / 4050 Laptop 6 GB (16/24/32 GB RAM).
- **Garantía cero regresiones en GPUs grandes:** las tarjetas con `> 6.5 GiB` de VRAM (`Vram8Gb` / `VramHigh`) conservan al **100 %** los parámetros stock de Tequila `v0.8.1`.

> **Nota sobre caché de shaders:** el motor **Nativo** compila los shaders una vez en `native\render.pack` y pipelines nativos propios; no reutiliza el archivo `nvidia.digests` de VODKA Classic.

---

## 2. Optimizaciones MSI 4–6 GB en el Motor Nativo (`native/crates/tequila-pc`)

Módulo central: `native/crates/tequila-pc/src/render/msi_lowspec.rs`

| Área | Archivo(s) | Tequila `v0.8.1` Stock | VODKA LS · Tier 4 GB (`<= 4.5 GiB`) | VODKA LS · Tier 6 GB (`<= 6.5 GiB`) | Rollback env var |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Margen VRAM `IS_SHORT` / `Tight`** | `render/card.rs`, `render/limit.rs` | `768 MiB` (`1024 MiB` con FG) | **`384 MiB`** (`512 MiB` con FG) | **`512 MiB`** (`640 MiB` con FG) | `MSI_NATIVE_MARGINS=0` |
| **Histéresis salida `Tight`** | `render/card.rs` | `256 MiB` | **`128 MiB`** | **`192 MiB`** | `MSI_NATIVE_MARGINS=0` |
| **Umbral spill `beside` (L0 RAM)** | `render/limit.rs` | `FREE = 512 MiB` | **`320 MiB`** | **`448 MiB`** | `MSI_NATIVE_MARGINS=0` |
| **Reserva RAM libre (16 GB host)** | `render/limit.rs` | `2,048 MiB` | **`1,536 MiB`** | **`1,792 MiB`** | `MSI_NATIVE_MARGINS=0` |
| **Auto-activación spill `beside`** | `render/card.rs` | Off por defecto | **Auto-ON en 4 GB** (salvo `LARP_RRB` explícito) | Off | `MSI_NATIVE_AUTO_BESIDE=0` |
| **Heaps de texturas grandes (`HEAP[1]`)** | `render/files_card.rs` | `32 MiB` | **`16 MiB`** (mitad de holgura/fragmentación) | **`16 MiB`** | `MSI_NATIVE_TINY_TEXHEAP=0` |
| **Chunks de staging (`16 MiB` c/u)** | `render/files_card.rs` | `16` (`256 MiB`) | **`8`** (`128 MiB` en 16 GB RAM) | **`12`** (`192 MiB`) | `MSI_NATIVE_TINY_TEXHEAP=0` |
| **Pacing subida (`AT_ONCE` / `FINER_A_FRAME`)** | `render/files_card.rs` | `64 MiB` / `48 MiB` | **`32 MiB` / `24 MiB`** | **`48 MiB` / `32 MiB`** | `MSI_NATIVE_TINY_TEXHEAP=0` |
| **Holgura retorno de spill (`COMFORT`)** | `render/files_card.rs` | `512 MiB` | **`256 MiB`** | **`384 MiB`** | `MSI_NATIVE_TINY_TEXHEAP=0` |
| **Reserva heaps de buffers (`space.rs`)** | `render/space.rs` | `16 / 24 MiB` | **`8 / 16 MiB`** (en `Tight` / `Small`) | **`12 / 20 MiB`** | `MSI_NATIVE_SPACE_TUNE=0` |
| **Tope buffers locales (`rr_local`)** | `render/space.rs` | `1,792 MiB` | **`1,024 MiB`** | **`1,408 MiB`** | `MSI_NATIVE_SPACE_TUNE=0` |
| **CPU híbrida 4P+4E (`<= 12` hilos)** | `engine/threads.rs` | Hasta 7 workers | **Tope 6 workers** en `<= 12T` (respeta `LARP_SUBRENDER_WORKERS`) | Igual | `MSI_NATIVE_HYBRID_CPU=0` |

### Interruptor maestro de rollback instantáneo (sin recompilar)

```powershell
$env:MSI_NATIVE_LOWSPEC = "0"   # Desactiva TODAS las optimizaciones MSI 4-6 GB (100 % stock Tequila v0.8.1)
$env:MSI_NATIVE_UI_ES = "0"     # Vuelve el menú in-game F10 al inglés stock
```

---

## 3. UI personalizada VODKA LOW SPECS (Launcher + Overlay in-game)

### Launcher Tauri v2 (`launcher/`)
- **Motor por defecto:** `ENGINE_NATIVE` (`launcher/src-tauri/src/config.rs`), con conmutador inmediato a Classic `v0.8.1` en la vista Jugar.
- **Identidad visual VODKA Vice:** tema neón rosa/cian (`launcher/src/vodka-ui.css`, `launcher/src/palette.ts`), monograma **"V"** en cabecera, hero y pantalla de bienvenida ligera (sin carga WebGL2 al arranque).
- **Idioma español por defecto** (`launcher/src/i18n.ts`), manteniendo los 15 idiomas seleccionables en Apariencia → Idioma.
- **Tarjeta de Perfiles MSI 4–6 GB de un clic** (`launcher/src/msi-presets.js` + `launcher/src/main.ts`):
  - **`MSI 4 GB · Base 720p`:** Motor Nativo · Series S · `1280×720` · DLSS Rendimiento (`l-perf`) · FG Off · Tope `3,200 MiB` VRAM · Texturas 2 niveles menos.
  - **`MSI 4 GB · Fluido FG 2×`:** misma base 4 GB + DLSS Frame Generation `2×` + MFG-Unlocker + Reflex.
  - **`MSI 6 GB · Equilibrado 1080p`:** Motor Nativo · Series S · `1920×1080` · DLSS Equilibrado (`l-qual`) + FG `2×` · Tope `5,120 MiB` VRAM · Texturas 1 nivel menos.
- **Indicador de tier GPU en vivo:** muestra `MSI 4 GB ACTIVO`, `MSI 6 GB ACTIVO` o `8 GB · STOCK TEQUILA`.
- **Conserva intactos todos los módulos de Tequila `v0.8.1`:** Mods, Marketplace, Trofeos, Sonido, búsqueda global `Ctrl+K`, Preparar Shaders nativo y Reportar problema.

### Overlay y Menú in-game (`native/crates/tequila-pc/src/panels/`)
- **Menú F10 en español** (`panels/tequila/es.rs` + `panels/tequila/menu.rs`): cabecera `VODKA LS · Ajustes`, pestañas `[Imagen] [HDR y FX] [Pruebas] [Controles] [Nativo]`, etiquetas de ajustes en español, ayudas de navegación en español y badge en vivo del estado MSI (`MSI 4GB · OK · SPILL` / `LOW` / `TIGHT`).
- **HUD F9** (`panels/overlay/mod.rs`): fila `VODKA LS` bajo el bloque de memoria en GPUs 4–6 GB mostrando el tier y la presión VRAM en tiempo real.

---

## 4. Licencia y atribuciones (GPL-3.0-or-later)

- **[Tequila `v0.8.1`](https://github.com/recompdev/tequila)** (`recompdev` y contribuyentes): motor clásico, motor nativo PC (`tequila-pc`), launcher Tauri v2 y herramientas de compilación. Ver `ATTRIBUTION.md` y `LICENSE`.
- **VODKA LOW SPECS (`MiguelMfb`)**: perfiles y políticas adaptativas MSI 4–6 GB / 16 GB RAM, localización F10 en español y personalización de UI Vice.
