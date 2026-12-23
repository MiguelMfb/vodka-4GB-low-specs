<div align="center">

# VODKA LOW SPECS · 0.9.1

**Edición comunitaria de VODKA para PCs y portátiles con 4–6 GB de VRAM y 16 GB de RAM.**  
Menú en español (**F10**), perfiles optimizados para poca memoria y **100 % compatible con tu caché de shaders NVIDIA**.

[![Descargar Estable 0.9.1 · descargas totales](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/total?label=Descargar%20Estable%200.9.1%20%C2%B7%20Descargas&color=f58220&cacheSeconds=300&style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9.1-low-specs/VODKA-LOW-SPECS-0.9.1.exe)
[![Probar RC2 0.9.2 MSI 4.7 · descargas RC2](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/v0.9.2-low-specs-rc.2/total?label=Probar%200.9.2%20RC2%20(MSI%204.7)&color=ff4d8d&cacheSeconds=300&style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9.2-low-specs-rc.2/VODKA-LOW-SPECS-0.9.2-RC2.exe)

<sub>Contadores en vivo de descargas totales acumuladas en GitHub Releases.</sub>

[![Ver todas las releases](https://img.shields.io/badge/Releases-Todas_las_versiones-30363d?style=flat-square)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases)
[![Licencia GPL-3.0-or-later](https://img.shields.io/badge/Licencia-GPL_3.0_or_later-30363d?style=flat-square)](LICENSE)

[Instalación rápida](#instalacion) · [Qué versión elegir](#versiones) · [Requisitos](#hardware) · [Rendimiento real](#rendimiento) · [Dudas frecuentes](#faq) · [Documentación técnica](#tecnica)

</div>

---

<a id="instalacion"></a>
## 1. Cómo instalar y jugar (4 pasos)

1. **Descarga el instalador `.exe`** desde uno de los botones de arriba (no necesitas descargar parches ni otra copia de VODKA).
2. **Abre el `.exe`** e instala en la carpeta que prefieras. Si ya tenías una versión anterior (`0.9.0` o `0.9.1`), conserva tus rutas y **no borres tu caché de shaders**.
3. En el lanzador, ve a **Ajustes → Lanzador → Carpetas** y selecciona la carpeta de **tu copia legítima del juego**.
4. Elige un perfil (recomendado: **`MSI V5 - 30 FPS sin FG`** para medir FPS reales o con **FG 2×** para más fluidez) y pulsa **Jugar**.
   - Dentro del juego, pulsa **`F10`** en cualquier momento para abrir el menú en español.

> **Importante:** Este proyecto **no incluye archivos del juego, claves, partidas ni cachés privadas**. El ejecutable es comunitario y no tiene firma digital comercial.

---

<a id="versiones"></a>
## 2. ¿Qué versión descargo?

| Versión | Estado | Para quién es | Descarga |
| :--- | :--- | :--- | :--- |
| **`0.9.1` · MSI 4.5** | **Estable (Recomendada)** | Para jugar hoy con estabilidad probada sobre la base oficial VODKA `v0.9.1`. | [VODKA-LOW-SPECS-0.9.1.exe](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9.1-low-specs/VODKA-LOW-SPECS-0.9.1.exe) |
| **`0.9.2 RC2` · MSI 4.7** | **Pre-release recomendada para pruebas** | Auditoría **Multiport** (JAXE, Clancy, Daru, `larp-mb`, Tequila, Leila) + fixes **VODKA `v0.9.2`**, **UI Vice rosa** y **0 rebuilds de shaders**. | [VODKA-LOW-SPECS-0.9.2-RC2.exe](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9.2-low-specs-rc.2/VODKA-LOW-SPECS-0.9.2-RC2.exe) |
| **`0.9.2 RC1` · MSI 4.6** | Pre-release anterior | Primera versión con **UI estilo Vice City** (icono "V" rosa) y Fase 1 de memoria (`MSI_MEMORY_PHASE1=1`). | [VODKA-LOW-SPECS-0.9.2-RC1.exe](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9.2-low-specs-rc.1/VODKA-LOW-SPECS-0.9.2-RC1.exe) |

<details>
<summary><strong>Cómo probar o revertir las opciones experimentales de RC2</strong></summary>

La **`0.9.2 RC2`** conserva el 100 % de tus shaders (25.904 programas NVIDIA). Para activar las opciones opt-in o volver exactamente a `RC1`:

```powershell
# (Opcional) Activar alivio adaptativo de VRAM (Leila v2.2) en 4 GB:
$env:MSI_47_STREAM_RELIEF = "1"
# (Opcional) Activar la Fase 1 de memoria de RC1:
$env:MSI_MEMORY_PHASE1 = "1"
# (Rollback instantáneo) Desactivar ajustes MSI 4.7 y volver a RC1:
$env:MSI_47_MULTIPORT = "0"
```

Consulta [docs/MSI-4.7-MULTIPORT-AUDIT.md](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/experimental/msi-4.7-multiport/docs/MSI-4.7-MULTIPORT-AUDIT.md) y [docs/MSI-4.7-ROLLBACK.md](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/experimental/msi-4.7-multiport/docs/MSI-4.7-ROLLBACK.md).

</details>

---

<a id="hardware"></a>
## 3. Requisitos y hardware objetivo

- **Sistema operativo:** Windows 10 / 11 x64 (con WebView2 y CPU `x86-64-v3 / AVX2`).
- **Memoria RAM recomendada:** desde **16 GB** (también soporta 24, 32 GB o más).
- **Tarjetas gráficas NVIDIA de portátil priorizadas:**
  - **RTX 3050 Laptop (4 GB)** *(equipo principal de pruebas: MSI Thin 15 B13UC · i5-13420H · 16 GB RAM)*
  - **RTX 3050 Ti Laptop (4 GB)**
  - **RTX 3050 / 3060 / 4050 Laptop (6 GB)**

> Las GPUs de 4 y 6 GB están por debajo de los 8 GB recomendados por VODKA oficial. No se garantiza funcionamiento en GTX 1050/1650, series MX ni gráficas integradas (Intel UHD/Iris Xe, Radeon integradas). Lista detallada en [docs/HARDWARE.md](docs/HARDWARE.md).

---

<a id="rendimiento"></a>
## 4. Rendimiento real medido (`0.9.1 · MSI 4.5`)

Mediciones reales de partida en **MSI Thin 15 B13UC (i5-13420H · RTX 3050 Laptop 4 GB · 16 GB RAM)** a `1280 × 720` · DLSS Calidad (`L-INT8`) · DLSS Frame Generation 2× · Texturas/GI Medio, resto Bajo:

| Métrica (juego activo, sin menús) | Sesión larga (~19.7 min) | Sesión ligera (~6.6 min) |
| --- | ---: | ---: |
| **FPS base reales (promedio / máx)** | **19.85 FPS** (máx 26.5) | **23.05 FPS** (máx 28.4) |
| **FPS mostrados con DLSS FG 2×** | **~39.7 FPS** *(picos ~53)* | **~46.1 FPS** *(picos ~56.8)* |
| **Frametime promedio / p95** | **51.45 ms** / **56.3 ms** | **50.51 ms** / **42.6 ms** |
| **Bloqueos de pipelines (PSO stalls)** | **0** | 57 *(carga inicial)* |
| **Tirones ≥ 250 ms** | **4** en toda la sesión | 12 |
| **VRAM promedio (límite Windows 3,367 MB)** | **2,502 MB** | **2,316 MB** |
| **RAM física libre mínima** | **442 MB** | **329 MB** |

> El objetivo a largo plazo es alcanzar 30 FPS reales sostenidos sin Frame Generation, pero todavía no se certifica ni se promete ese resultado. La comparativa A/B de **MSI 4.6 RC1** frente a **MSI 4.5** está pendiente de captura en partida ([ver protocolo A/B](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/experimental/msi-4.6-memory-phase1/docs/MSI-4.6-BENCHMARK.md)).

---

<a id="faq"></a>
## 5. Dudas frecuentes

- **¿Tengo que borrar mi caché de shaders al actualizar?**  
  **No.** Tanto `0.9.1 (MSI 4.5)` como `0.9.2 RC1 (MSI 4.6)` conservan intactos los **25,904 programas** de `nvidia.digests`.
- **¿Por qué no veo la RC1 en la barra lateral derecha de GitHub?**  
  GitHub solo muestra en la portada la versión marcada como `Latest` (la estable `0.9.1`). Todas las *Pre-releases* están en la pestaña [Releases](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases).
- **¿Los contadores de descargas son usuarios únicos?**  
  No, cuentan descargas totales de archivos (incluyen reintentos y verificaciones). Más detalle en [docs/DESCARGAS.md](docs/DESCARGAS.md) y [docs/FAQ.md](docs/FAQ.md).

---

<a id="tecnica"></a>
## 6. Documentación técnica, compilación y créditos

<details>
<summary><strong>Desplegar enlaces técnicos, compilación desde código fuente y licencias (GPL-3.0-or-later)</strong></summary>

### Documentación del proyecto
- **Estable 0.9.1 (MSI 4.5):** [Validación técnica](docs/VALIDACION-0.9.1.md) · [Hardware y fuentes](docs/HARDWARE.md) · [Diferencias técnicas](docs/DIFERENCIAS-0.9.md) · [Prueba de vídeo](docs/PRUEBA-VIDEO.md) · [FAQ](docs/FAQ.md)
- **Experimental 0.9.2 RC1 (MSI 4.6 Fase 1):** en la rama [`experimental/msi-4.6-memory-phase1`](https://github.com/MiguelMfb/vodka-4GB-low-specs/tree/experimental/msi-4.6-memory-phase1/docs):
  - `docs/MSI-4.6-MEMORY-AUDIT.md` (auditoría de 24+ módulos de memoria)
  - `docs/MSI-4.6-MEMORY-ARCHITECTURE.md` (telemetría V3 y MSI Memory Governor)
  - `docs/MSI-4.6-PHASE1-CHANGES.md` (cambios y 3,575+ tests unitarios)
  - `docs/MSI-4.6-BENCHMARK.md` (protocolo A/B obligatorio)
  - `docs/MSI-4.6-ROLLBACK.md` (guía de reversión instantánea)

### Código fuente y compilación
El código fuente completo se distribuye en cada release (`VODKA-LOW-SPECS-*-source.zip`, verificable por SHA-256) bajo licencia **GPL-3.0-or-later**. Requisitos en Windows x64: Git, Rust (`1.98.1`), VS 2022 Build Tools C++, Windows SDK/DXC, Node.js, Python 3 y `.NET Framework 4.x` (`csc.exe`).

```powershell
cargo test --locked -p larp-gpu --lib
cargo test --locked -p larp-hle --lib
cargo test --locked -p larp-overlay --lib
```

### Proyectos de origen y atribuciones
- **[VODKA](https://git.vodka.build/skuza/vodka)** (`v0.9.1` `b97d1a94` · skuza-oss y contribuyentes): base completa del motor, traductor, rendering, streaming y lanzador.
- **[Tequila](https://github.com/recompdev/tequila)** (`0.5.1` / `0.5.2` · recompdev): adaptaciones selectivas de memoria, DirectStorage, descriptores y diagnóstico.
- **LarpCity/larp**: ascendencia histórica reconocida por VODKA.
- **VODKA LOW SPECS** (MiguelMfb): optimizaciones de memoria 4–6 GB, UI Vice City, menú F10 en español, perfiles e instalador comunitario.

Licencia principal **GPL-3.0-or-later** ([LICENSE](LICENSE)). D3D12 Memory Allocator y libdeflate conservan MIT; Opus sus avisos BSD; Archivo SIL OFL; NIS y VI Ultrawide sus respectivos avisos. Edición comunitaria independiente; no afiliada a skuza-oss, recompdev, NVIDIA ni MSI.

</details>
