<div align="center">

# VODKA LOW SPECS NATIVE 1.0

**Motor de renderizado Nativo de Tequila `v0.8.1` + optimizaciones adaptativas MSI para portátiles y PCs con 4–6 GB de VRAM y 16 GB de RAM + interfaz personalizada VODKA Vice en español.**

[![Descargar VODKA LOW SPECS NATIVE 1.0](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/v1.0.0/total?label=Descargar%20NATIVE%201.0%20%C2%B7%20Descargas&color=ff4d9e&cacheSeconds=300&style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v1.0.0/VODKA-LOW-SPECS-NATIVE-1.0-win64.zip)
[![Descargas totales acumuladas](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/total?label=Descargas%20Totales%20Repo&color=5cebff&cacheSeconds=300&style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases)

[![Ver todas las releases](https://img.shields.io/badge/Releases-Todas_las_versiones-30363d?style=flat-square)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases)
[![Motor base Tequila v0.8.1](https://img.shields.io/badge/Motor_Base-Tequila_v0.8.1_Native-ff4d9e?style=flat-square)](https://github.com/recompdev/tequila)
[![Licencia GPL-3.0-or-later](https://img.shields.io/badge/Licencia-GPL_3.0_or_later-30363d?style=flat-square)](LICENSE)

[Qué es y qué cambia](#que-es) · [Instalación y primer arranque](#instalacion) · [Perfiles MSI 4–6 GB](#perfiles) · [Optimizaciones técnicas](#optimizaciones) · [Requisitos](#hardware) · [Rollback sin recompilar](#rollback) · [Dudas frecuentes](#faq) · [Compilación y créditos](#tecnica)

</div>

---

<a id="que-es"></a>
## 1. ¿Qué es VODKA LOW SPECS NATIVE 1.0 y qué hace diferente?

**VODKA LOW SPECS NATIVE 1.0** reemplaza por completo el antiguo motor clásico de VODKA (`0.9.x`) y su launcher por el **motor de renderizado Nativo de Tequila `v0.8.1`** (la última versión publicada el `2026-12-28`, commit `7a1051a`), manteniendo el motor **Classic `v0.8.1`** intacto como respaldo automático, e integrando encima nuestras optimizaciones específicas para **GPUs NVIDIA de 4–6 GB VRAM y 16 GB RAM** junto a una **UI VODKA Vice personalizada en español**.

### ¿Por qué dar el salto al Motor Nativo de Tequila `v0.8.1`?
- **Cero traducción de comandos en tiempo real:** el motor nativo (`native/crates/tequila-pc`) intercepta directamente las 84 funciones gráficas del motor del juego y emite llamadas nativas Direct3D 12 sin traducir listas de consola en cada fotograma.
- **ReBAR (`GPU_UPLOAD`) nativo desde el diseño:** aprovecha directamente el acceso BAR1 completo (como los 4,096 MiB del MSI Thin 15 RTX 3050) y los heaps de buffers de **1 MiB** introducidos en Tequila `v0.8.1` para reducir fragmentación de VRAM.
- **Shaders precompilados una sola vez (`native\render.pack`):** elimina la traducción de shaders durante la partida, mejora el *frame pacing* y evita bloqueos en conducción rápida.
- **Recuperación automática de texturas desalojadas (`MOVED OUT`):** detecta por PDH cuando Windows expulsa texturas de VRAM y las devuelve automáticamente cuando hay margen estable.
- **Todas las novedades modernas de Tequila `v0.8.1` intactas:** Mods, Marketplace, Trofeos, ajustes de Sonido nativos, búsqueda global con **`Ctrl+K`**, RenoDX HDR, filtro cálido, DLSS 5 Neural Rendering y reporte de problemas en 1 clic.

### ¿Qué añade nuestra capa VODKA LOW SPECS MSI 4–6 GB?
Tequila `v0.8.1` de serie está calibrado para tarjetas de **8–16 GB VRAM** (con márgenes fijos de `768–1024 MiB`, heaps de texturas de `32 MiB` y hasta `256 MiB` en staging). En una GPU de 4 GB (~3,350 MiB de presupuesto DXGI), esos valores mantenían la tarjeta en estado `Tight` casi constantemente. **VODKA LOW SPECS NATIVE 1.0** resuelve esto mediante clasificación automática de hardware (`msi_lowspec.rs`):

- **Tier 4 GB (`<= 4.5 GiB` VRAM):** márgenes proporcionales (`384 MiB` sin FG / `512 MiB` con FG 2×), histéresis de `128 MiB`, **auto-activación de spill ordenado (`beside`)** de texturas de archivos a RAM L0 antes de que Windows expulse render targets o estructuras de ray tracing, heaps de texturas de **`16 MiB`** (la mitad de holgura y fragmentación), staging acotado a **8 chunks (`128 MiB`)** en 16 GB RAM, pacing suave de subidas (`32 MiB` por lista / `24 MiB` de mejoras de mip por frame) y reservas de buffers compactas en `space.rs`.
- **Tier 6 GB (`<= 6.5 GiB` VRAM):** perfil intermedio calibrado (`512/640 MiB`, heaps `16 MiB`, 12 chunks, pacing `48/32 MiB`).
- **GPUs de 8 GB o más:** **0 cambios** — corren 100 % con los valores stock de Tequila `v0.8.1`.
- **CPU híbrida 4P+4E (`<= 12` hilos, ej. i5-13420H):** tope conservador a **6 workers** automáticos para evitar contención en los P-cores junto a los hilos de carga de texturas.
- **UI VODKA Vice personalizada + Menú F10 en español:** launcher en español por defecto, estética neón rosa/cian VODKA Vice, **Motor Nativo activado por defecto**, pantalla de bienvenida ligera sin sobrecarga WebGL2, tarjeta de **3 perfiles MSI de un clic**, badge en vivo del tier GPU en launcher y HUD **F9**, y menú in-game **F10 en español**.

---

<a id="instalacion"></a>
## 2. Cómo instalar y jugar (paso a paso)

> **Importante:** Este proyecto es **100 % open-source (GPL-3.0-or-later)** y **no incluye archivos del juego, claves, partidas ni DLLs propietarias**. Necesitas tu propia copia legítima del juego.

### Paso 1 · Descarga y extracción
1. Descarga **`VODKA-LOW-SPECS-NATIVE-1.0-win64.zip`** desde la sección [Releases](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v1.0.0).
2. Descomprime la carpeta en una unidad SSD/NVMe con al menos **10 GB libres** (necesarios para generar `native\render.pack` y caché de pipelines la primera vez).
   - No sobrescribas tu antigua carpeta de VODKA `0.9.x` si quieres conservar esa instalación aparte; usa una carpeta limpia como `C:\Juegos\VODKA-LS-Native-1.0\`.

### Paso 2 · Abrir el launcher y seleccionar tu copia del juego
1. Ejecuta **`tequila-launcher.exe`** (verás el título **VODKA LOW SPECS NATIVE 1.0** y la interfaz en español).
2. Ve a **Ajustes → Juego y rutas** (o usa la guía de primer arranque en **Jugar**) y selecciona la carpeta de **tu copia legítima del juego**.
3. Abre la pestaña **Runtimes** y verifica o instala los runtimes necesarios (especialmente **NVIDIA Streamline / DLSS** y **MFG-Unlocker** si vas a usar Frame Generation `2×` en RTX 3050).
4. En **Configuración de PC (PC Setup)** revisa que tengas:
   - **Resizable BAR** activo (necesario para el máximo rendimiento del Motor Nativo; en Windows 10 o Windows 11 anterior a 24H2 activa también el **Modo de desarrollador**).
   - **Archivo de paginación (Pagefile)** suficiente en tu SSD si tienes 16 GB de RAM.

### Paso 3 · Elegir tu perfil MSI de un clic
En la pestaña **Jugar**, arriba verás la tarjeta **Perfiles VODKA LOW SPECS · Motor Nativo Tequila 0.8.1** y tu badge de hardware (`MSI 4 GB ACTIVO` / `MSI 6 GB ACTIVO`):
- Pulsa **`MSI 4 GB · Fluido FG 2×`** para jugar fluido en RTX 3050 4 GB a 720p (~40 FPS visuales con DLSS Rendimiento + FG 2× + Reflex).
- O pulsa **`MSI 4 GB · Base 720p`** si quieres medir FPS reales nativos sin Frame Generation.
- Si tienes **6 GB VRAM**, pulsa **`MSI 6 GB · Equilibrado 1080p`**.

### Paso 4 · Primer inicio (preparación única del Motor Nativo)
1. Asegúrate de que el interruptor **Motor Nativo PC** esté en **Nativo** (ya viene activado por defecto).
2. Pulsa **Jugar** (o **Preparar Shaders** primero si prefieres compilar todo antes de entrar):
   - **Fase 1:** convierte los shaders de tu copia del juego a `native\render.pack` (solo ocurre **una vez**, ~8–15 min según CPU).
   - **Fase 2:** compila los pipelines nativos. Puedes pulsar **Jugar ahora** para entrar y dejar el resto al cerrar, o esperar a que termine para tener menos tirones desde el minuto 1.
   - Puedes pulsar **Cancelar** en cualquier momento: todo lo generado se guarda y el siguiente inicio continúa donde lo dejó.
3. **Controles útiles dentro del juego:**
   - **`F10`**: abre el menú de ajustes **VODKA LS en español** (funciona con teclado, ratón y mando).
   - **`F9`**: cicla el HUD de rendimiento (barra fina → panel completo con VRAM, RAM, `MOVED OUT` y badge `VODKA LS · MSI 4GB` → oculto).
   - **`F11`**: descarta avisos de rendimiento.

---

<a id="perfiles"></a>
## 3. Perfiles MSI 4–6 GB incluidos de un clic

| Perfil | Motor | Consola | Resolución | Escalador / DLSS INT8 | Frame Gen | Tope VRAM (`cardBudget`) | Texturas / GI / Dibujado |
| :--- | :--- | :--- | :--- | :--- | :--- | ---: | :--- |
| **`MSI 4 GB · Base 720p`** | **Nativo** | Series S | `1280×720` | DLSS Rendimiento (`l-perf`) | **Off** *(FPS reales)* | **`3,200 MiB`** | 2 niveles menos · Bajo · 40 % |
| **`MSI 4 GB · Fluido FG 2×`** | **Nativo** | Series S | `1280×720` | DLSS Rendimiento (`l-perf`) | **DLSS FG `2×`** + Reflex | **`3,200 MiB`** | 2 niveles menos · Bajo · 40 % |
| **`MSI 6 GB · Equilibrado 1080p`** | **Nativo** | Series S | `1920×1080` | DLSS Equilibrado (`l-qual`) | **DLSS FG `2×`** + Reflex | **`5,120 MiB`** | 1 nivel menos · Medio · 60 % |

*(También se conservan en [`profiles/`](profiles/) y [`presets/`](presets/) los perfiles históricos MSI V1/V2/Combate.)*

---

<a id="optimizaciones"></a>
## 4. Resumen técnico de optimizaciones nativas (`msi_lowspec.rs`)

| Mecanismo | Tequila `v0.8.1` Stock | VODKA LS Native (4 GB) | VODKA LS Native (6 GB) | Variable de rollback |
| :--- | :--- | :--- | :--- | :--- |
| Margen VRAM `IS_SHORT` / `Tight` | `768 MiB` (`1024` FG) | **`384 MiB`** (`512` FG) | **`512 MiB`** (`640` FG) | `MSI_NATIVE_MARGINS=0` |
| Histéresis salida `Tight` | `256 MiB` | **`128 MiB`** | **`192 MiB`** | `MSI_NATIVE_MARGINS=0` |
| Umbral spill `beside` (`spill_at`) | `512 MiB` | **`320 MiB`** | **`448 MiB`** | `MSI_NATIVE_MARGINS=0` |
| Reserva RAM host (16 GB) | `2,048 MiB` | **`1,536 MiB`** | **`1,792 MiB`** | `MSI_NATIVE_MARGINS=0` |
| Spill automático de texturas a L0 | Off | **Auto-ON** en 4 GB | Off | `MSI_NATIVE_AUTO_BESIDE=0` |
| Heaps de texturas grandes (`HEAP[1]`) | `32 MiB` | **`16 MiB`** | **`16 MiB`** | `MSI_NATIVE_TINY_TEXHEAP=0` |
| Chunks de staging (`16 MiB` c/u) | `16` (`256 MiB`) | **`8`** (`128 MiB` en 16 GB) | **`12`** (`192 MiB`) | `MSI_NATIVE_TINY_TEXHEAP=0` |
| Pacing subida (`AT_ONCE` / `FINER_A_FRAME`) | `64 / 48 MiB` | **`32 / 24 MiB`** | **`48 / 32 MiB`** | `MSI_NATIVE_TINY_TEXHEAP=0` |
| Holgura retorno de spill (`COMFORT`) | `512 MiB` | **`256 MiB`** | **`384 MiB`** | `MSI_NATIVE_TINY_TEXHEAP=0` |
| Reserva heaps de buffers (`space.rs`) | `16 / 24 MiB` | **`8 / 16 MiB`** | **`12 / 20 MiB`** | `MSI_NATIVE_SPACE_TUNE=0` |
| Tope buffers locales (`rr_local`) | `1,792 MiB` | **`1,024 MiB`** | **`1,408 MiB`** | `MSI_NATIVE_SPACE_TUNE=0` |
| Workers CPU híbrida (`<= 12T`) | Hasta 7 | **Máx. 6** (auto) | **Máx. 6** (auto) | `MSI_NATIVE_HYBRID_CPU=0` |
| Menú F10 in-game en español | Inglés | **Español (VODKA LS)** | **Español (VODKA LS)** | `MSI_NATIVE_UI_ES=0` |

Documentación técnica completa en [docs/TEQUILA-0.8.1-NATIVE-MSI.md](docs/TEQUILA-0.8.1-NATIVE-MSI.md).

---

<a id="hardware"></a>
## 5. Requisitos y hardware objetivo

- **Sistema operativo:** Windows 11 24H2 x64 recomendado (también Windows 10 / 11 anterior con **Modo de desarrollador** + **Resizable BAR** activo) y CPU `x86-64-v3 / AVX2`.
- **RAM:** desde **16 GB** (también 24 / 32 GB+).
- **Tarjetas gráficas priorizadas:**
  - **NVIDIA RTX 3050 Laptop (4 GB)** *(equipo principal de pruebas: MSI Thin 15 B13UC · i5-13420H · 16 GB RAM · BAR1 4,096 MiB)*
  - **NVIDIA RTX 3050 Ti Laptop (4 GB)**
  - **NVIDIA RTX 3050 / 3060 / 4050 Laptop (6 GB)**
  - **NVIDIA RTX 8–24 GB:** totalmente compatible (usa valores stock de Tequila `v0.8.1` sin restricciones de 4–6 GB).
  - **AMD Radeon / Intel Arc:** soporte temprano heredado de Tequila `v0.8.1` (NVIDIA RTX sigue siendo la opción recomendada).

> Si tu PC **no tiene Resizable BAR**, el lanzador detecta la situación y te permite usar el **Motor Clásico (`v0.8.1`)** como respaldo automático. Consulta [docs/HARDWARE.md](docs/HARDWARE.md).

---

<a id="rollback"></a>
## 6. Variables de rollback instantáneo (sin recompilar)

Si quieres hacer pruebas A/B o desactivar cualquier ajuste MSI 4–6 GB desde PowerShell antes de lanzar el juego:

```powershell
# Rollback total: vuelve al comportamiento 100 % stock de Tequila v0.8.1
$env:MSI_NATIVE_LOWSPEC = "0"

# O desactivar módulos de forma individual:
$env:MSI_NATIVE_MARGINS = "0"       # Restaura márgenes 768/1024 MiB y spill 512 MiB
$env:MSI_NATIVE_TINY_TEXHEAP = "0"  # Restaura heaps de texturas de 32 MiB y 16 chunks
$env:MSI_NATIVE_AUTO_BESIDE = "0"   # Desactiva auto-spill L0 en 4 GB
$env:MSI_NATIVE_SPACE_TUNE = "0"    # Restaura reservas de buffers stock en space.rs
$env:MSI_NATIVE_HYBRID_CPU = "0"    # Restaura workers automáticos stock
$env:MSI_NATIVE_UI_ES = "0"         # Cambia el menú in-game F10 a inglés
```

---

<a id="faq"></a>
## 7. Dudas frecuentes

- **¿Sirve mi caché de shaders `nvidia.digests` de VODKA `0.9.x` / `LS 1.0`?**  
  No para el **Motor Nativo**: el Motor Nativo genera su propio archivo `native\render.pack` y caché de pipelines nativos a partir de tu copia del juego (se hace una sola vez). Tus partidas guardadas y `settings.ini` sí se pueden importar sin problema.
- **¿Por qué tarda el primer arranque en modo Nativo?**  
  Porque convierte los shaders de consola a programas PC nativos una sola vez. A partir del segundo arranque entra directo y mucho más estable.
- **¿Puedo seguir descargando las versiones clásicas (`0.9.1`, `0.9.2 RC2`, `VODKA LS 1.0`)?**  
  Sí, todas siguen disponibles en la pestaña [Releases](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases).
- **¿Qué pasa si quiero cambiar el idioma del launcher?**  
  Aunque **VODKA LOW SPECS NATIVE 1.0** abre en español por defecto, puedes elegir cualquiera de los 15 idiomas en **Ajustes → Apariencia → Idioma**.

---

<a id="tecnica"></a>
## 8. Compilación desde código fuente y créditos (GPL-3.0-or-later)

<details>
<summary><strong>Desplegar comandos de compilación, tests y atribuciones GPL-3.0-or-later</strong></summary>

### Requisitos de compilación (Windows x64)
Rust (`x86_64-pc-windows-msvc`), Visual Studio Build Tools C++, Windows SDK (`dxc.exe`) y Node.js 22+.

```powershell
# 1. Tests del motor nativo (incluyendo msi_lowspec y F10 en español)
Push-Location native
cargo test --locked -p tequila-pc --lib
Pop-Location

# 2. Tests y build del frontend del launcher
Push-Location launcher
npm ci
npm test
npm run build
Pop-Location

# 3. Tests del backend Tauri del launcher
Push-Location launcher\src-tauri
cargo test --locked
Pop-Location

# 4. Compilar paquete completo portable Windows x64 (motor Classic + Nativo + Launcher)
.\scripts\build-release.ps1 -Lto thin -SkipInstaller -AllowDirty
```

### Atribuciones y licencias
- **[Tequila `v0.8.1`](https://github.com/recompdev/tequila)** (`7a1051a` · `recompdev` y contribuyentes): motor clásico, motor nativo PC (`native/crates/tequila-pc`), launcher Tauri v2 y herramientas. Ver [ATTRIBUTION.md](ATTRIBUTION.md) y [CHANGELOG.md](CHANGELOG.md).
- **LarpCity / VODKA / Darner / Hustler / LarpSandwich Native / Leila / JAXE / Clancy / Daru / `larp-more-better`**: ascendencia técnica y referencias de optimización reconocidas en [ATTRIBUTION.md](ATTRIBUTION.md) y `docs/`.
- **VODKA LOW SPECS (`MiguelMfb`)**: políticas adaptativas MSI 4–6 GB / 16 GB RAM, perfiles 4–6 GB, localización F10 en español y personalización de UI VODKA Vice.

Licencia principal **GPL-3.0-or-later** ([LICENSE](LICENSE)). Edición comunitaria independiente; no afiliada a `recompdev`, `skuza-oss`, NVIDIA ni MSI.

</details>
