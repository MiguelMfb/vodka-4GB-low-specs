# VODKA 4GB Low Specs

Edición comunitaria MSI 4.1 para Windows sobre [VODKA 0.9.0-rc.4](https://github.com/skuza-oss/vodka/tree/2c103816123d2fb1e4d79acba11674e3e5d9d4dc). Pensada para portátiles con 4 GB de VRAM. El equipo de referencia es un MSI Thin 15 con Core i5-13420H, RTX 3050 Laptop de 4 GB y 16 GB de RAM.

Este repositorio distribuye cambios de código fuente y ajustes portátiles. Cada usuario debe aportar su propia instalación legítima y los componentes compatibles. Quedan fuera los archivos del juego, claves, partidas, cachés, controladores, DLL y ejecutables.

## Usar los perfiles

1. Exporta primero tu perfil desde el lanzador de VODKA y guarda una copia de los ajustes.
2. Descarga el JSON que prefieras de [profiles](profiles). En el selector de perfiles usa **Importar** y elige ese archivo.
3. Comprueba el escalador y los componentes disponibles antes de empezar. Las opciones locales, como rutas de DLL, idioma y contenido adicional, se gestionan en tu instalación.

El perfil activo al preparar esta edición fue [MSI V2 - equilibrado](profiles/MSI%20V2%20-%20equilibrado.json). Usa salida de 1280 × 720, DLSS en Equilibrado y generación XeSS 2×. Los nombres V1 y V2 identifican perfiles históricos. La versión del parche es MSI 4.1.

También se incluyen los perfiles original, combate, detalle cercano, menos VRAM, XeSS optimizado y dos variantes de DLSS INT8. Los dos archivos de [presets](presets) son ejemplos INI para consulta manual. No sobrescribas tus ajustes con ellos sin una copia previa.

## Compilar el parche

El parche incluye el menú F10 en español, ajustes de memoria y de planificación de listas, prioridades de pipelines, telemetría opcional y los cambios de compilación para Windows GNU. Conserva la base exacta indicada para evitar incompatibilidades. Desde la raíz de este repositorio, con Git y los requisitos de compilación de VODKA instalados, ejecuta en PowerShell

~~~powershell
git clone --depth 1 --branch v0.9.0-rc.4 https://github.com/skuza-oss/vodka.git upstream
Set-Location upstream
if ((git rev-parse HEAD) -ne '2c103816123d2fb1e4d79acba11674e3e5d9d4dc') { throw 'Revisa la versión base' }
git apply --check ../msi-4.1.patch
if ($LASTEXITCODE) { throw 'El parche no coincide' }
git apply ../msi-4.1.patch
if ($LASTEXITCODE) { throw 'Error al aplicar los cambios' }
cargo test --locked -p larp-gpu --lib
cargo build --locked --release -p larp
~~~

El ejecutable compilado requiere los componentes de ejecución compatibles de la versión original. Usa una instalación de prueba separada. La compilación del motor y la preparación de shaders son procesos distintos.

## Alcance y licencia

El 21 de diciembre de 2026 se preparó este conjunto de modificaciones para MSI 4.1. La aplicación del parche se verificó contra el árbol fuente de RC4. Los perfiles son configuraciones de partida, sin garantía de FPS ni de compatibilidad con todos los equipos. Un contador con generación de imágenes activa incluye fotogramas interpolados.

Proyecto independiente de los autores de VODKA. Créditos a los [contribuidores de VODKA](https://github.com/skuza-oss/vodka/graphs/contributors) y sus proyectos de origen. El parche se ofrece bajo [GPL-3.0-or-later](LICENSE), conforme a la licencia del código base. Se mantienen los avisos del proyecto original. Las marcas pertenecen a sus respectivos titulares.
