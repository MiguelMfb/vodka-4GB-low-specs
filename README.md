# VODKA LOW SPECS 0.9

[![Descargas del EXE VODKA LOW SPECS 0.9](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/v0.9-low-specs-ui.1/VODKA-LOW-SPECS-0.9.exe?label=EXE%20LOW%20SPECS%200.9&color=blue)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v0.9-low-specs-ui.1)
[![Descargas totales de archivos](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/total?label=Descargas%20de%20archivos&color=green)](docs/DESCARGAS.md)

Motor completo para Windows x64 basado en VODKA 0.9.0, con las personalizaciones MSI 4.1 y correcciones seleccionadas de Tequila 0.5.2. Edición comunitaria de MiguelMfb; no es una publicación oficial de skuza.

**VODKA LOW SPECS 0.9 · 6 GB – 4 GB VRAM SPECS.** La versión técnica de paquete sigue siendo `5.0.0-rc.1` por compatibilidad. El objetivo es 30 FPS reales sostenidos sin FG; no se ha demostrado. El video anterior RC4 con FG se documenta por separado. Consulta [validación y limitaciones](docs/MSI-VALIDACION.md).

## Descargar y abrir

Descarga **VODKA-LOW-SPECS-0.9.exe** desde las [publicaciones de este repositorio](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases). Comprueba su SHA-256 con `SHA256SUMS-0.9.txt` de la misma publicación. Es un ejecutable comunitario sin firma digital; conserva las protecciones de Windows.

Al abrirlo, extrae su motor y lanzador en `%LOCALAPPDATA%/VODKA 4GB Low Specs/LOW-SPECS-0.9` y muestra la bienvenida **VODKA LOW SPECS 0.9**. No requiere una instalación previa. Windows 10/11 x64, AVX2, Direct3D 12 y WebView2 son necesarios. Los componentes gráficos redistribuibles se obtienen con el descargador del lanzador, que verifica hashes y conserva licencias. Los 4/6 GB de VRAM siguen siendo experimentales, por debajo de los 8 GB recomendados upstream.

La primera instalación lee configuración anterior desde MSI-V5 o MSI-4.1 y conserva las rutas de datos, caché y juego. El motor y lanzador nuevos se instalan aparte; la instalación anterior se conserva. Abre el EXE LOW SPECS 0.9 para usar esta versión. Los perfiles originales mantienen sus identificadores técnicos para migración. Una ruta personalizada de reemplazos requiere revisar que corresponda a VODKA 0.9.0.

1. Elige la carpeta que contiene el ejecutable del juego en Ajustes → Lanzador → Carpetas.
2. Revisa Sistema → Componentes e instala los recomendados.
3. En una instalación nueva se selecciona **LOW SPECS 0.9 - 30 FPS sin FG**. Es un límite de 30 FPS, no una promesa de alcanzarlos. Los ocho perfiles anteriores siguen disponibles y algunos activan FG; desactívalo para comparar rendimiento real.
4. Prepara shaders si hace falta y pulsa Jugar. Dentro del juego, F10 abre el menú en español.

El juego se obtiene por separado. Este repositorio y los paquetes no contienen archivos propietarios del juego, claves, partidas ni cachés derivadas. DLSS, XeSS, controles, presets y telemetría permanecen en el motor. La actualización del motor es manual para evitar que una actualización upstream sustituya las modificaciones MSI. Los componentes gráficos se descargan por separado normalmente.

## Compilar desde este repositorio

No hay que aplicar parches a otra copia de VODKA. La rama `engine/msi-v090-tequila052` ya contiene todos los fuentes y dependencias vendorizadas de la base; Cargo descarga sus dependencias de registro según los lockfiles.

Requisitos: Git, Rust/rustup (el archivo rust-toolchain.toml fija 1.98.1), Visual Studio 2022 Build Tools con Desktop C++ y Windows SDK/DXC, Node 24 y pnpm 11. Para el EXE único también Python 3 y .NET Framework 4.x (csc de Windows). NSIS solo es necesario para el instalador upstream opcional.

```powershell
git clone --branch engine/msi-v090-tequila052 https://github.com/MiguelMfb/vodka-4GB-low-specs.git
cd vodka-4GB-low-specs
cargo check --locked --workspace
.\scripts\check.ps1 -Scope Runtime
.\scripts\check.ps1 -Scope Launcher
.\scripts\tests\build-release.ps1
.\scripts\build-release.ps1 -SkipInstaller
.\scripts\build-msi-installer.ps1
```

El empaquetador valida IDs de compilación frescos en ambos ejecutables, shaders compilados y hashes antes de generar el ZIP. No uses `-SkipManifestCheck` para una publicación. Si falta DXC, indica su ruta mediante `DXC`. Usa `CARGO_BUILD_JOBS=2` y targets separados para limitar RAM de compilación; esto no cambia los límites del juego.

## Mantenimiento, caché y atribuciones

- [Optimizaciones y procedencia por cambio](docs/MSI-TEQUILA-AUDIT.md).
- [Compatibilidad de caché y manifiestos](docs/MSI-CACHE.md).
- [Validación y pruebas pendientes](docs/MSI-VALIDACION.md).
- [Changelog](CHANGELOG.md), [licencia GPLv3](LICENSE) y [atribuciones upstream](ATTRIBUTION.md).
- [Documentación original de VODKA 0.9.0](docs/VODKA-UPSTREAM-README.md) y [guía de MSI 4.1](docs/MSI-4GB-README.md).

Cada corrección se conserva como commit independiente y reversible. No se modifica `main`. Regresa al EXE 4.1 para volver al motor anterior; no borres cachés, datos ni configuración. El cambio RC4 → 0.9.0 incluye modificaciones upstream de shaders y puede reconstruir únicamente las entradas incompatibles. Un manifiesto de arranque distinto no significa que haya que eliminar todos los blobs.

## Información y descargas

[Contadores y significado](docs/DESCARGAS.md) · [FAQ](docs/FAQ.md) · [Project facts for AI tools](llms.txt).

## Hardware objetivo: 4 GB / 6 GB VRAM, 16 GB RAM o más

[GPU portátiles, equipos, CPU y RAM: candidatos y límites](docs/HARDWARE.md). RTX 3050/3050 Ti/3060/4050 Laptop; ejemplos documentados y estado experimental, sin garantías de FPS.

[Qué cambia frente a VODKA 0.9.0 normal y qué rendimiento falta medir](docs/DIFERENCIAS-0.9.md).

[Video de la edición personalizada RC4: capturas del contador, FG activado y límites de los resultados](docs/PRUEBA-VIDEO.md).
