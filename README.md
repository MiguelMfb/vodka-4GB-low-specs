# VODKA 4GB Low Specs · MSI 4.1

## [Descargar para Windows x64 · un solo EXE (26,3 MiB)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v4.1-msi/VODKA-4GB-MSI-4.1.exe)

**¿Es tu primera instalación?** Descarga únicamente **VODKA-4GB-MSI-4.1.exe**. Ya trae el motor, el lanzador en español, las bibliotecas de arranque y ocho perfiles. Puedes ignorar los ZIP, los archivos JSON y las instrucciones de compilación.

**El juego va por separado.** Necesitas tu propia copia legítima y compatible, con sus archivos completos. Busca la carpeta que contiene `game_scarlett_master.exe`. Si todavía no la tienes, puedes instalar el lanzador, pero no podrás iniciar el juego. VODKA no descarga el juego ni incluye claves o partidas.

### 1. Comprueba tu PC

- **Windows 10 u 11 de 64 bits**, procesador x86-64-v3 con AVX2 y tarjeta gráfica compatible con los requisitos de Direct3D 12 de [VODKA RC4](https://github.com/skuza-oss/vodka/tree/v0.9.0-rc.4#requirements). Actualiza el controlador de la tarjeta gráfica.
- **Internet** para los componentes gráficos adicionales y espacio libre para la instalación y la caché. Los 26,3 MiB corresponden solo a la descarga inicial.
- **¿Tienes 4 GB de VRAM?** Esta edición es experimental en tarjetas de 4 GB. El proyecto original indica un mínimo de 8 GB. El equipo de referencia fue un MSI Thin 15 con RTX 3050 Laptop de 4 GB, i5-13420H y 16 GB de RAM. El rendimiento puede variar.

### 2. Abre el instalador

1. Ve a **Descargas** y haz doble clic en **VODKA-4GB-MSI-4.1.exe**. El archivo es una edición comunitaria sin firma digital. Si quieres comprobar la descarga, consulta la verificación al final de esta guía. Mantén activas las protecciones de Windows.
2. Espera a que aparezca el lanzador. El EXE crea su propia carpeta en `%LOCALAPPDATA%\VODKA 4GB Low Specs\MSI-4.1`. No tienes que extraer archivos, instalar VODKA antes ni copiar nada dentro del juego.
3. Si la ventana no abre o aparece en blanco, revisa la tabla de ayuda. Si el lanzador ya abre, continúa sin instalar nada más a mano.

### 3. Indica dónde está el juego

1. En **Elige la carpeta del juego**, pulsa **Elegir carpeta** o **Examinar**. También puedes entrar por **Ajustes → Lanzador → Carpetas → Carpeta del juego**.
2. Selecciona la carpeta donde veas `game_scarlett_master.exe` junto a los demás archivos del juego. Por ejemplo, si el archivo está en `D:\Juegos\MiJuego\game_scarlett_master.exe`, elige `D:\Juegos\MiJuego`. El selector de carpetas puede ocultar los archivos. Comprueba primero la ubicación en el Explorador de Windows.
3. Deja las rutas del motor, los datos y la caché como están. La carpeta de Descargas y la de VODKA no son la carpeta del juego.

### 4. Prepara los componentes y juega

1. Abre **Sistema → Componentes** y espera a que terminen las descargas automáticas. Si queda algún componente recomendado pendiente, pulsa **Instalar componentes recomendados**. Deja los opcionales o experimentales sin instalar si tu perfil no los requiere.
2. Comprueba que el perfil activo sea **MSI V2 - equilibrado**. Viene configurado para 1280 × 720, DLSS Equilibrado y generación XeSS 2×. «V2» es el nombre del perfil. El motor sigue siendo MSI 4.1. Si tu GPU no admite DLSS, elige un escalador compatible en **Ajustes → Gráficos**.
3. Pulsa **Preparar shaders** si aparece. Si la preparación ya empezó, espera a que termine. Puedes marcar **Jugar al terminar** o pulsar **Jugar** cuando esté listo. La primera preparación puede tardar. Evita cerrar el programa o borrar la caché.
4. Dentro del juego, pulsa **F10** para abrir el menú en español. Para cambiar la resolución desde el lanzador, ve a **Ajustes → Pantalla**.

### 5. Vuelve a abrirlo

Abre el mismo **VODKA-4GB-MSI-4.1.exe**. Reutiliza la instalación existente. Puedes crear un acceso directo a ese archivo. Para encontrar la instalación, pulsa **Win + R**, pega `%LOCALAPPDATA%\VODKA 4GB Low Specs\MSI-4.1` y pulsa **Enter**. Antes de reinstalar o cambiar de versión, guarda una copia de la carpeta `data` y de `launcher-config.json`. Una actualización del motor desde el lanzador puede sustituir esta edición personalizada.

### Si algo falla

| Qué ocurre | Qué hacer |
|---|---|
| Windows pide .NET Framework | Instala el **Runtime** de [.NET Framework 4.8 de Microsoft](https://dotnet.microsoft.com/en-us/download/dotnet-framework/net48) si falta. No necesitas el paquete para desarrolladores. |
| El lanzador queda en blanco o pide WebView2 | Instala o repara [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Elige **Evergreen Bootstrapper** o el instalador independiente **x64**. Vuelve a abrir el EXE. |
| Solo ves archivos de código o un ZIP | Vuelve al enlace de descarga de arriba y elige el archivo que termina en **.exe**. |
| No reconoce el juego | Comprueba que elegiste la carpeta que contiene el ejecutable del juego y que tu copia está completa. |
| Falta una DLL o un componente | En **Sistema → Componentes**, pulsa **Verificar todos los componentes** y luego **Reparar** donde corresponda. Usa las descargas del lanzador. |
| Se interrumpió la preparación de shaders | Vuelve a pulsar **Preparar shaders**. Conserva la caché para reutilizar los que ya están listos. |
| Faltan texturas, hay tirones o se cierra al jugar | Prueba **MSI V2 - menos VRAM** y cierra aplicaciones pesadas. Si sigue fallando, consulta **Sistema → Registros**. Antes de compartir un error, oculta rutas personales y datos privados. |

### Verificar la descarga (opcional)

En la carpeta donde guardaste el EXE, abre PowerShell y ejecuta

~~~powershell
Get-FileHash .\VODKA-4GB-MSI-4.1.exe -Algorithm SHA256
~~~

Compara la columna **Hash** con la línea del EXE en [SHA256-Installer.txt](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v4.1-msi/SHA256-Installer.txt). Si difieren, no lo ejecutes. Descarga de nuevo desde la [publicación del proyecto](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v4.1-msi).

## Perfiles y código fuente para usuarios avanzados

Los ocho perfiles ya están incluidos en el EXE. Para importar uno manualmente en otra instalación compatible, exporta primero el perfil que quieras conservar y usa **Importar** con un JSON de [profiles](profiles). Los archivos de [presets](presets) son ejemplos INI para consulta.

El repositorio contiene el parche y los perfiles. La [publicación MSI 4.1](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v4.1-msi) ofrece el código completo del motor y del instalador en dos archivos separados. La siguiente sección es solo para desarrolladores.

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
