# EXE único de VODKA MSI V5

`Starter.cs` adapta el instalador comunitario MSI 4.1 de MiguelMfb, publicado en `Source-Installer-MSI-4.1.zip` de la release [v4.1-msi](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v4.1-msi). Código GPL-3.0-or-later; los componentes del payload conservan sus licencias.

## Construcción

Primero genera el ZIP limpio con `scripts/build-release.ps1 -SkipInstaller`. Después:

```powershell
.\scripts\build-msi-installer.ps1
```

Requiere Windows x64 y el compilador C# de .NET Framework 4.x que incluye Windows. El script genera el manifiesto SHA-256 desde las entradas del ZIP, compila `dist/VODKA-LOW-SPECS-MSI-V5.exe` con ese ZIP como recurso y ejecuta dos verificaciones. No descarga componentes ni inicia el juego. El EXE está sin firma digital; publica el checksum junto al paquete. No se incluyen DLLs propietarios del juego.

El manifiesto vincula cada archivo distribuido y el ZIP completo al EXE. Configuración, datos y caché del usuario están excluidos del payload y de sus verificaciones posteriores. Un archivo distribuido modificado hace que el instalador rechace esa carpeta en vez de repararla destructivamente.

## Instalación y migración desde MSI 4.1

El EXE instala en `%LOCALAPPDATA%/VODKA 4GB Low Specs/MSI-V5`. La primera instalación lee `MSI-4.1/launcher-config.json` cuando existe, conserva perfiles y opciones, convierte rutas relativas de datos, juego, caché, controles, mods y DLL de FG en rutas absolutas y selecciona el motor V5 de la carpeta nueva. Una ruta de shaders que señale al pack incluido de MSI 4.1 pasa al pack V5. Las rutas de packs personalizados externos se conservan y requieren revisar su compatibilidad.

No mueve ni elimina cachés o partidas, no modifica la configuración de MSI 4.1 y no reemplaza su EXE. Si la configuración vieja es inválida, falla la migración sin dejar una instalación parcial. Un nuevo intento sobre la instalación V5 válida verifica los archivos del paquete y abre el lanzador sin modificar configuración, datos ni caché.

Sin instalación anterior, selecciona **MSI V5 - 30 FPS sin FG** y español. Se incorporan los ocho perfiles anteriores sin sustituir perfiles personales de igual nombre. Un perfil activo anterior, incluso con FG, se conserva: el usuario debe seleccionar el perfil sin FG para comparar FPS reales.

Esta carpeta identifica este candidato. Un candidato posterior con otro payload necesita su propia carpeta o un actualizador transaccional; el instalador no sobreescribe una instalación de contenido distinto.

## Pruebas aisladas

```powershell
.\dist\VODKA-LOW-SPECS-MSI-V5.exe --selftest
.\dist\VODKA-LOW-SPECS-MSI-V5.exe --verificar
```

`--selftest` usa fixtures propios en un directorio TEMP nuevo: instalación nueva, reapertura, migración de rutas/perfiles, preservación de caché/configuración, pack personalizado, configuración inválida, archivo alterado y rechazo de recorrido fuera del ZIP. Retiene los fixtures y `ok.txt` o `error.txt` para inspección. `--verificar` extrae y verifica dos veces el payload real en TEMP; nunca lee la configuración del jugador ni abre la UI. Admite `--directorio <ruta-nueva>` solamente junto con `--verificar`.

El desarrollador puede usar `-Payload <zip>` y `-Output <exe>` para fixtures con ejecutables sintéticos; estas pruebas prueban empaquetado y migración, no la compilación o ejecución del motor. `-SkipVerification` es solo para diagnóstico y no se debe usar al publicar.
