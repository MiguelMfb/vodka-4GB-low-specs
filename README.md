<div align="center">

# VODKA LOW SPECS 0.9.1 (MSI 4.5)

**Nueva versión estable [0.9.1 · MSI 4.5](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v0.9.1-low-specs):** compilada sobre el lanzamiento oficial **`VODKA v0.9.1`** (`b97d1a94`) con todas las mejoras de **MSI 4.5** fusionadas (streaming FIFO más rápido al conducir, protección gradual de poca RAM en equipos ≤ 16 GB, correcciones de VRAM/recursos, caché NVIDIA `#5439` acotada a 6 GiB, reutilización de fences `#5441`, priorización adaptativa de pipelines, menú F10 en español actualizado y los 6 reemplazos de shaders de `v0.9.1`). Conserva tu caché de shaders NVIDIA sin recompilación completa (**3,563 pruebas unitarias pasadas, 0 fallos**). [Informe de validación](docs/VALIDACION-0.9.1.md).

**6 GB – 4 GB VRAM SPECS · Portátiles NVIDIA RTX · RAM desde 16 GB**

Motor comunitario basado en VODKA 0.9.1 oficial, con ajustes de memoria, streaming y menú F10 en español.

[![Release](https://img.shields.io/badge/Versión-LOW_SPECS_0.9.1_(MSI_4.5)-30363d?style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v0.9.1-low-specs) [![GPL](https://img.shields.io/badge/Licencia-GPL_3.0_or_later-30363d?style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/main/LICENSE)

[![Descargar EXE · descargas totales acumuladas](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/total?label=Descargar%20EXE%200.9.1%20%C2%B7%20total%20acumulado&color=f58220&cacheSeconds=300&style=for-the-badge)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9.1-low-specs/VODKA-LOW-SPECS-0.9.1.exe)


<sub>Total de descargas de archivos de todas las versiones.</sub>

[Rendimiento](#rendimiento-demostrado) · [Hardware](#hardware) · [Cambios](#cambios) · [Interfaz](#interfaz) · [Instalación](#instalacion) · [Compilación](#compilacion) · [Créditos](#creditos)

</div>

> **Estado experimental.** El objetivo a largo plazo es 30 FPS reales sostenidos sin Frame Generation. Abajo se publican las **métricas reales medidas en partida con `VODKA LOW SPECS 0.9.1 (MSI 4.5)`** (`19.85 FPS` base promedio / `~39.7 FPS` mostrados con DLSS FG 2× en una sesión de ~20 min y `23.05 FPS` base / `~46.1 FPS` con FG 2× en una sesión de ~6.6 min en una RTX 3050 Laptop 4 GB), separando siempre FPS reales del título y FPS mostrados con FG. Las GPUs de 4 y 6 GB están por debajo de los 8 GB recomendados por upstream.

## Una edición para equipos con memoria limitada

LOW SPECS 0.9.1 (MSI 4.5) conserva la base completa de **`VODKA v0.9.1` oficial** y suma presupuestos adaptativos de memoria física/commit para equipos de 16 GB, caché NVIDIA acotada (`#5439`), reutilización de fences de paginación (`#5441`), priorización adaptativa de pipelines, tercer trabajador traductor dinámico en ráfagas y menú **F10 en español** con todas las opciones nuevas de `v0.9.1`.

El inicio reúne novedades, documentación y 17 vistas del lanzador. La galería usa imágenes WebP locales, navegación manual y carga una captura al desplegarse; al cerrarla retira su fuente.

![Inicio de VODKA LOW SPECS 0.9, demostración con datos ficticios](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/inicio.webp)

<a id="rendimiento-demostrado"></a>
## RENDIMIENTO DEL JUEGO DEMOSTRADO EN:

### MSI Thin 15 B13UC

| Procesador | Tarjeta gráfica | Memoria RAM |
| :---: | :---: | :---: |
| **Intel Core i5-13420H** | **NVIDIA GeForce RTX 3050 Laptop · 4 GB VRAM** | **16 GB** |

### Nuevas pruebas reales en VODKA LOW SPECS 0.9.1 (MSI 4.5) · 23 dic 2026

Mediciones directas de los registros del motor (`larp_gpu::host` / `cardmem` / `dlssfg`, excluyendo menús y pantallas de carga `< 1,000 draws/frame`) con **`1280 × 720` · DLSS Calidad (`DLSS INT8 L-INT8`) · DLSS Frame Generation 2× · Reflex On · Frame Warp On · Texturas y GI en Medio, resto en Bajo · Tráfico y peatones 65 % · `draw_scale 30%`, `lod_scale 0.25`**:

| Métrica (juego activo) | Sesión larga (~19.7 min · 236 ventanas) | Sesión ligera (~6.6 min · 79 ventanas) |
| --- | ---: | ---: |
| **FPS base reales (promedio / mediana)** | **19.85 FPS** / **20.10 FPS** | **23.05 FPS** / **24.80 FPS** |
| **FPS base reales (mín / máx)** | 11.8 – **26.5 FPS** | 3.5 – **28.4 FPS** |
| **FPS mostrados estimados con DLSS FG 2×** | **~39.7 FPS** *(picos ~53 FPS)* | **~46.1 FPS** *(picos ~56.8 FPS)* |
| **Frametime real promedio** | **51.45 ms** | **50.51 ms** |
| **Frametime mediana / p95 / p99** | **49.2 ms** / **56.3 ms** / **60.0 ms** | **39.2 ms** / **42.6 ms** / **47.1 ms** |
| **Bloqueos de pipelines (PSO stalls)** | **0** *(0 draws perdidos)* | 57 *(carga inicial de zona)* |
| **Tirones ≥ 250 ms en toda la sesión** | **4** *(en ~20 min)* | 12 |
| **VRAM promedio (presupuesto Windows 3,367 MB)** | **2,502 MB** *(pico 4,630 MB)* | **2,316 MB** *(pico 4,058 MB)* |
| **RAM física libre promedio (mínima)** | **1,810 MB** *(mín 442 MB)* | **1,102 MB** *(mín 329 MB)* |
| **Carga media de escena** | 4,947 draws/frame | 3,632 draws/frame |

> **Transparencia:** son sesiones reales jugadas en el equipo objetivo con la build publicada `v0.9.1-low-specs` (`MSI 4.5`). Una comparativa A/B en recorrido idéntico frente a `VODKA 0.9.1` sin modificar sigue pendiente.

### Referencia histórica anterior (edición RC4 con ajustes en Medio)

Equipo confirmado por el propietario. **Edición personalizada VODKA 0.9.0-rc.4 · FG activado · DLSS 2x · resolución interna 736 × 416 → salida 1280 × 720.** Las cifras siguientes proceden de la sesión anterior de referencia:

**Estos resultados se lograron con escalado en modo Equilibrado y calidad gráfica en Medio**, según la configuración confirmada por el propietario:

| Ajuste | Configuración utilizada |
| --- | --- |
| Modo de escalado | **Equilibrado** |
| Iluminación | **Medio** |
| Texturas | **Medio** |
| Sombras | **Medio** |
| Resto de ajustes gráficos | **Medio** |
| Frame Generation | **Activado** |

### Mejores muestras seleccionadas del contador

| A pie frente a viviendas · 37 mostrados / 19 reales | Desplazamiento a pie · 36 mostrados / 18 reales |
| :---: | :---: |
| ![Contador original: 37 FPS mostrados y 19 reales](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/performance-clip/29s.webp) | ![Contador original: 36 FPS mostrados y 18 reales](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/performance-clip/30s.webp) |

Recortes exclusivos del contador, sin el área exterior de juego y sin alterar cifras. **Son picos seleccionados: no son promedios ni máximos absolutos.** Las lecturas del menú de pausa se excluyen del rendimiento de juego.

### Más lecturas para entender el contexto

| Momento | FPS mostrados, con FG | FPS reales del overlay | Frametime real |
| --- | ---: | ---: | ---: |
| Recorrido exterior · muestra 1 | 27 | 13 | 75,2 ms |
| Recorrido exterior · muestra 2 | 32 | 16 | 63,5 ms |
| A pie frente a viviendas | 37 | 19 | 53,6 ms |
| A pie junto a una furgoneta | 35 | 18 | 56,1 ms |
| Recorrido exterior · muestra 3 | 33 | 17 | 60,5 ms |
| Recorrido exterior · muestra 4 | 33 | 17 | 59,9 ms |
| Conducción por el barrio | 29 | 14 | 69,6 ms |
| Conducción por una avenida | 26 | 13 | 76,4 ms |

El overlay también muestra presión de memoria. En el momento frente a viviendas informa **VRAM llena: 4,7 GB contabilizados frente a un presupuesto de 3,3 GB**. No es una medida de capacidad física. En la muestra junto a una furgoneta indica RAM de 4,6 GB, memoria compartida de 1,0 GB, GPU al 89% y CPU al 45%. En el panel expandido se separan el límite interno de VRAM de 2,8 GB y el presupuesto Windows de 3,3 GB.

| Indicadores móviles del overlay | Junto a una furgoneta | Recorrido exterior · muestra 4 |
| --- | ---: | ---: |
| 1% low | 5 FPS | 10 FPS |
| 0,1% low | 2 FPS | 6 FPS |
| Peor frame del último minuto | 573,1 ms | 155,0 ms |

Estos indicadores pertenecen a sus ventanas móviles; **no son percentiles calculados para toda la sesión**. El peor frame tampoco es el p99. Las muestras muestran exteriores diurnos, desplazamiento a pie y conducción; no validan noche, lluvia, interiores o sesiones prolongadas.

### ¿Cuántos FPS mejora frente a VODKA 0.9.0 normal?

**Todavía no hay una ganancia A/B medida.** Esta prueba no incluye una ejecución equivalente de VODKA normal ni de la nueva build. No permite publicar un «+X FPS» o un porcentaje de mejora. Las políticas nuevas buscan reducir presión de memoria, trabajo repetido y tirones; una escena limitada por GPU puede mantener el mismo promedio o presentar regresiones.

La meta de 30 FPS reales supone unos **33,3 ms por frame**. El perfil sin FG limita a 30 FPS, pero no garantiza alcanzarlos. [Informe de la prueba con procedencia y límites](docs/PRUEBA-VIDEO.md).

<a id="hardware"></a>
## Hardware: equipo usado, objetivo y GPU candidatas

### Qué se probó y en qué equipo

| Contexto | Configuración identificada | Qué demuestra |
| --- | --- | --- |
| Equipo local de compilación y tests | **MSI Thin A15 B7UC · AMD Ryzen 5 7535HS · NVIDIA RTX 3050 Laptop · 16 GB de RAM instalados, unos 15,2 GiB visibles para Windows** | Compilación y tests de código. No se ejecutó el juego aquí durante esta actualización. |
| Prueba de juego y hardware objetivo | **MSI Thin 15 B13UC · Intel Core i5-13420H · RTX 3050 Laptop 4 GB · 16 GB RAM**, confirmado por el propietario | Sesión RC4 personalizada con FG activado y resultados anteriores. La nueva build sigue pendiente de una partida de validación en ese equipo. |

### Gráficas de portátil priorizadas para evaluar

| GPU NVIDIA GeForce de portátil | VRAM dedicada | Prioridad y estado |
| --- | --- | --- |
| **RTX 3050 Laptop GPU** | **4 GB** | Prueba de juego RC4 con FG en el MSI Thin 15 B13UC confirmado por el propietario; nueva build pendiente de validación. |
| **RTX 3050 Laptop GPU** | **6 GB**, según variante | Objetivo con mayor margen de VRAM; sin partida validada de esta edición. |
| **RTX 3050 Ti Laptop GPU** | **4 GB** | Candidata para evaluación; sin benchmark publicado de esta edición. |
| **RTX 3060 Laptop GPU** | **6 GB** | Candidata; comprobar TGP, driver y funciones D3D12. |
| **RTX 4050 Laptop GPU** | **6 GB** | Candidata; no asumir igual comportamiento que Ampere. |

Son objetivos de evaluación, **no una certificación de compatibilidad ni una recomendación de compra**. El nombre Laptop/Mobile, la variante exacta, el TGP, la refrigeración y MUX/Optimus importan. Una RTX de escritorio no equivale automáticamente a su modelo Laptop. Fuentes de especificaciones: [NVIDIA RTX 30 Laptop](https://www.nvidia.com/en-us/geforce/laptops/30-series/) y [comparador NVIDIA Laptop](https://www.nvidia.com/en-eu/geforce/laptops/compare/).

### Portátiles de referencia y configuraciones candidatas

| Equipo | Variantes de interés | Estado |
| --- | --- | --- |
| MSI Thin 15 B13UC | Core i5-13420H, RTX 3050 Laptop 4 GB, 16 GB RAM | Equipo confirmado para la prueba RC4 con FG. El SKU B13UC-1000US se documenta como referencia de fabricante. |
| Lenovo IdeaPad Gaming 3 15ACH6 | RTX 3050 Ti 4 GB o RTX 3060 6 GB | Revisar SKU y RAM instalada. |
| Lenovo LOQ 15ARP10E | RTX 3050 6 GB o RTX 4050 6 GB | Candidato, sin partida validada. |
| Lenovo LOQ 16IRH8 | RTX 3050 6 GB o RTX 4050 6 GB | Candidato, sin partida validada. |
| Acer Nitro V 15 ANV15-51 | RTX 4050 6 GB | Candidato, sin partida validada. |

Las familias incluyen configuraciones distintas. [Matriz ampliada con fuentes MSI, Lenovo PSREF y Acer](docs/HARDWARE.md).

### Procesadores y RAM

La build requiere **Windows x64 y x86-64-v3/AVX2**, además de las funciones gráficas que comprueba el motor. Ejemplos de CPU para evaluar con una GPU dedicada adecuada:

| Familia | Modelos de referencia |
| --- | --- |
| Intel Core i5 H | i5-11400H, i5-12450H, i5-12500H, **i5-13420H**, i5-13500H |
| Intel Core i7 H | i7-11800H, i7-12650H, i7-12700H, i7-13620H |
| AMD Ryzen 5 H/HS | Ryzen 5 5600H, 6600H, **7535HS**, 7640HS |
| AMD Ryzen 7 H/HS | Ryzen 7 5800H, 6800H, 7735HS, 7840HS |

**RAM de referencia: 16 GB.** También se contemplan 24, 32, 48 y 64 GB o más, sin una curva de FPS medida. DDR4/DDR5 dependen del equipo. Más RAM o memoria compartida no aumentan la VRAM dedicada. La build ajusta memoria recuperable según RAM física y margen de commit.

No se anuncian GTX 1050/1650/1660, series MX, Intel UHD/Iris Xe o Radeon integradas como compatibles por tener cierta memoria. AMD continúa experimental en upstream. La detección de funciones D3D12 y una partida real son necesarias.

<a id="cambios"></a>
## Qué cambia respecto a VODKA 0.9.0 normal

VODKA normal ya incorpora optimizaciones importantes. LOW SPECS las conserva y añade adaptaciones compatibles, sin sustituir módulos completos de Tequila.

| Área | Cambio de LOW SPECS | Finalidad y límite |
| --- | --- | --- |
| RAM y memoria comprometida | Reservas y caché de páginas adaptadas a RAM física/commit; límites e histéresis | Evitar crecimiento descontrolado y oscilaciones de presupuesto. |
| Descripciones de texturas | FIFO de **4.096 claves**, incluidos resultados negativos | Acotar la caché; mantener referencias de texturas activas. |
| Streaming y vistas de mips | Revalidación de descriptores y recuperación de vistas fallback tras cambios de handles | Reducir reutilización de vistas obsoletas; no añade VRAM física. |
| Constantes CBV | Lecturas limitadas por el descriptor y cola rellenada con ceros | Corregir lecturas fuera de rango conservando snapshots y orden de escrituras GPU. |
| DirectStorage | Contabilidad de intermediarios de descompresión, recuperación de copias opcionales y reintento único | Controlar memoria recuperable; preservar fuentes activas y formatos de caché. |
| Colas y caché decodificada | Menos búsquedas repetidas y operaciones fuera del mutex cuando la arquitectura lo permite | Reducir trabajo y contención; beneficio de FPS todavía sin medir. |
| Pipelines y telemetría | Prioridades de precarga y recuento de PSO realmente retenidos | Evitar contar warmups descartados como residentes. Corregir un contador no acelera la GPU por sí solo. |
| Caché de shaders | Formatos compatibles, hashes y manifiestos | Reutilizar entradas válidas; no borrar toda la caché por cambiar de build. |
| Experiencia de uso | F10 en español, perfiles heredados y perfil sin FG, inicio documentado y galería | Configuración más accesible; no implica una mejora de FPS por la interfaz. |

Se conservan fuentes de shaders, controles, DLSS/XeSS, presets y rutas de calidad de la base. Los perfiles pueden modificar resolución o detalle: una comparación de calidad exige los mismos ajustes. No se afirma ausencia de regresiones visuales sin una partida de validación.

### Trazabilidad Tequila: qué se adaptó y qué no

| Cambio donante | Decisión |
| --- | --- |
| `0f20cf2f` · caché de formas de textura | Adaptado por la rama experimental; FIFO acotada. |
| `5f62b8b3` · DirectStorage | Adaptado al staging y recuperación propios de VODKA. |
| `bf175f3e` · vistas durante cambios de mips | Adaptado, conservando recursos usados por draws anteriores. |
| `80ebc6ce` · validación de descriptores | Adaptado; parte del rechazo de replay UAV ya existía. |
| `24d09388` · límites de lectura CBV | Adaptado sin cambiar shaders ni metadata del traductor. |
| `8dc46000` · contabilidad | PSO retenidos adaptados; memoria compartida ya cubierta por otra implementación; otras partes diferidas. |
| `e4d58639` y `8451a731` | Diferidos: sus fallos/prerrequisitos no existen de la misma forma en esta base. |
| Tequila 0.5.1 | Partes compatibles de `ff4b9ef5` y `e05e4e28`; pools/workers y políticas incompatibles se difieren. |

Cada corrección de motor se mantiene en un commit independiente y reversible. [Auditoría completa, rutas y commits locales](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/docs/MSI-TEQUILA-AUDIT.md).

## Pruebas de código y validación pendiente

| Componente | Pruebas correctas | Omitidas | Alcance |
| --- | ---: | ---: | --- |
| GPU | 2.480 | 80 | Validación previa de la integración del motor. |
| HLE / DirectStorage | 695 | 6 | Validación previa de la integración. |
| Overlay | 47 | 0 | Validación previa de la integración. |
| Backend del lanzador | 544 | 11 | Validación previa de la integración. |
| Frontend actual | **402** | 0 | UI, lógica y contratos del frontend. |
| Caché | 4 invariantes + hashes | — | Compatibilidad de claves y reemplazos empaquetados. |
| Galería | 17 vistas | — | Headless, assets, carga diferida, Escape y retorno de foco. |
| Layout | 820 / 1040 / 1440 px | — | Sin desbordamiento horizontal de la página. |
| Recortes FPS | 2 imágenes | — | Dimensión 210 × 38, carga al abrir y liberación al cerrar. |

TypeScript y Vite correctos. El informe de la release registra el commit y Build ID exactos, empaquetado, hashes y verificaciones del instalador. Los tests automáticos **no equivalen a una prueba de rendering o FPS**. [VALIDACION del binario](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9-low-specs-ui.1/VALIDACION-0.9.txt).

**Pendiente:** comparación de VODKA normal frente a LOW SPECS con el mismo hardware, driver, perfil, resolución y caché caliente; FG/Frame Warp desactivados; promedio, 1% low y p99; tráfico, conducción, interiores, noche, lluvia, sesiones largas y revisión visual. No se ha certificado ninguna GPU para sostener 30 FPS reales con esta edición.

<a id="interfaz"></a>
## Así se ve el lanzador

Capturas generadas por código desde los componentes web reales, con **datos ficticios de demostración**. No se abrió el lanzador nativo para generarlas. No son mediciones de hardware ni capturas del juego.

### Ajustes gráficos · Inicio al comienzo del README

![Ajustes gráficos del lanzador, datos de demostración](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/graficos.webp)

<details>
<summary><strong>Ver las otras 15 vistas: bienvenida, controles, sistema, partidas y más</strong></summary>

### Bienvenida
![Bienvenida](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/bienvenida.webp)

### Primer inicio
![Primer inicio](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/primer-inicio.webp)

### Pantalla
![Pantalla](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/pantalla.webp)

### Controles
![Controles](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/controles.webp)

### Juego
![Juego](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/juego.webp)

### Lanzador
![Lanzador](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/lanzador.webp)

### Avanzado
![Avanzado](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/avanzado.webp)

### Experimental
![Experimental](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/experimental.webp)

### Teclas
![Teclas](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/teclas.webp)

### Versión
![Versión](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/version.webp)

### Benchmark
![Herramienta de benchmark, sin medición real en el fixture](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/benchmark.webp)

### Partidas
![Partidas](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/partidas.webp)

### Mods
![Mods](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/mods.webp)

### Sistema
![Sistema](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/sistema.webp)

### Registros
![Registros de demostración](https://raw.githubusercontent.com/MiguelMfb/vodka-4GB-low-specs/engine/msi-v090-tequila052/launcher/public/ui-tour/registros.webp)

</details>

<a id="instalacion"></a>
## Descargar e instalar conservando tu configuración

1. Descarga [VODKA-LOW-SPECS-0.9.exe](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9-low-specs-ui.1/VODKA-LOW-SPECS-0.9.exe) y compara su SHA-256 con [SHA256SUMS-0.9.txt](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9-low-specs-ui.1/SHA256SUMS-0.9.txt).
2. Cuando decidas abrirlo, instala en `%LOCALAPPDATA%\VODKA 4GB Low Specs\LOW-SPECS-0.9`. No requiere otra copia del motor ni parches manuales.
3. La primera instalación detecta configuración anterior y conserva rutas compatibles de datos, caché y juego. El EXE MSI 4.1 sigue usando su motor original; abre el nuevo EXE para usar LOW SPECS 0.9. La instalación antigua se conserva.
4. Selecciona la carpeta de tu copia compatible del juego en Ajustes → Lanzador → Carpetas. Revisa Sistema → Componentes; los redistribuibles se descargan con comprobación de hashes y licencias.
5. Para medir rendimiento real, usa el perfil **LOW SPECS 0.9 - 30 FPS sin FG**, prepara shaders y confirma FG/Frame Warp desactivados. Los perfiles heredados pueden activar FG.
6. F10 abre los ajustes en español durante el juego.

Windows 10/11 x64, WebView2, CPU compatible y funciones D3D12 requeridas. El ejecutable comunitario no tiene firma digital. No incluye juego, claves, partidas ni cachés privadas. No se promete funcionamiento con cualquier ejecutable o versión del juego.

### Protección de la caché

**No borres tu caché para actualizar.** Se conservan rutas, formatos compatibles, hashes y manifiestos. Una identidad de arranque nueva no implica eliminar todos los blobs. El salto desde RC4 puede reconstruir entradas que cambió VODKA upstream; no todas las entradas deben invalidarse. Una ruta de reemplazos personalizada necesita revisión de compatibilidad con 0.9.0.

Los nombres internos históricos de perfiles se conservan para migración, aunque la UI use LOW SPECS 0.9. La versión técnica de paquete sigue siendo `5.0.0-rc.1`; la marca pública es **VODKA LOW SPECS 0.9**. Las actualizaciones del motor son manuales para preservar las adaptaciones. [Detalle de caché](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/docs/MSI-CACHE.md).

<a id="compilacion"></a>
## Compilar el motor completo

`main` conserva la portada y materiales históricos. **Todo el código fuente del motor está en [`engine/msi-v090-tequila052`](https://github.com/MiguelMfb/vodka-4GB-low-specs/tree/engine/msi-v090-tequila052)**. No hay que parchear otra copia de VODKA.

Requisitos: Git, Rust/rustup (toolchain fijado en 1.98.1), Visual Studio 2022 Build Tools con C++, Windows SDK/DXC, Node 24 y pnpm 11. Para el EXE único: Python 3 y compilador C# de .NET Framework 4.x. NSIS solo se necesita para el instalador upstream opcional.

```powershell
git clone --branch engine/msi-v090-tequila052 https://github.com/MiguelMfb/vodka-4GB-low-specs.git
cd vodka-4GB-low-specs
$env:CARGO_BUILD_JOBS = '1'
cargo check --locked --workspace
.\scripts\check.ps1 -Scope Runtime
.\scripts\check.ps1 -Scope Launcher
.\scripts\tests\build-release.ps1
.\scripts\build-release.ps1 -SkipInstaller
.\scripts\build-msi-installer.ps1
```

El empaquetador exige checkout limpio, Build IDs frescos coincidentes en motor y lanzador, manifiestos y hashes de shaders. No uses `-SkipManifestCheck` en publicaciones. `CARGO_BUILD_JOBS` limita paralelismo de compilación, no la memoria o FPS del juego. Los binarios, fuentes y hashes se adjuntan a la misma release.

<a id="creditos"></a>
## Proyectos de origen, autores y licencias

| Proyecto | Autoría y referencia | Aportación |
| --- | --- | --- |
| [VODKA](https://github.com/skuza-oss/vodka) | skuza-oss y contribuyentes · 0.9.0 · `e71f45ab581e2a6e4562e3dd4413ee72a29add5b` | Base completa: runtime, traductor, rendering, streaming, UI y optimizaciones existentes. |
| LarpCity/larp | Ascendencia reconocida por VODKA | Base histórica; no se presenta como una importación nueva de esta edición. |
| [Tequila](https://github.com/recompdev/tequila) | recompdev · 0.5.2 · `109f766b574ed70a5b62734f1cc83845d7c7177a` y cambios compatibles de 0.5.1 | Adaptaciones selectivas de memoria, DirectStorage, descriptores, CBV y diagnóstico. |
| [VODKA LOW SPECS](https://github.com/MiguelMfb/vodka-4GB-low-specs) | MiguelMfb | Perfiles, personalización española, presupuestos adaptativos, telemetría e instalador comunitario. |

Licencia principal **GPL-3.0-or-later**. Se preservan avisos y atribuciones de origen. D3D12 Memory Allocator y libdeflate conservan MIT; Opus sus avisos BSD; Archivo SIL OFL, además de los avisos NIS y VI Ultrawide. Son bibliotecas/componentes, no todas donantes de los parches Tequila. [Atribuciones completas](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/ATTRIBUTION.md) · [Changelog](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/CHANGELOG.md).

Edición comunitaria independiente; no es una publicación oficial de skuza-oss, recompdev, NVIDIA o MSI. Implementación y revisión asistidas por GPT-6 mediante Codex. No se distribuyen archivos propietarios del juego.

## Documentación, descargas y aportaciones

[Hardware y fuentes](docs/HARDWARE.md) · [Diferencias técnicas](docs/DIFERENCIAS-0.9.md) · [Informe de rendimiento](docs/PRUEBA-VIDEO.md) · [FAQ](docs/FAQ.md) · [Datos del proyecto para herramientas de IA](llms.txt)

Los contadores muestran **descargas de archivos, no personas únicas**: incluyen repeticiones, bots y verificaciones. No se añade seguimiento al ejecutable. [Cómo consultar el número exacto por asset](docs/DESCARGAS.md).

Para aportar un benchmark, indica GPU y VRAM dedicada, TGP, CPU, RAM, driver, Windows, Build ID, resolución, perfil y estado de FG. Adjunta promedio, 1% low, p99 y escenas reproducibles; separa FPS reales de generados y revisión de calidad visual. No publiques archivos del juego, partidas o cachés privadas.
