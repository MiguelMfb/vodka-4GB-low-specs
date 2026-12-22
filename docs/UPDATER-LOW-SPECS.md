# Actualización opcional dentro del lanzador LOW SPECS

Desde **0.9.1 RC1**, Windows consulta únicamente las publicaciones de `MiguelMfb/vodka-4GB-low-specs`. La comprobación de metadatos ocurre al iniciar el lanzador; no descarga ni instala el motor sin pulsar «Actualizar y reiniciar» en la confirmación. Cuando hay una versión superior, el modal opcional se ofrece una vez en la sesión al quedar listo el lanzador y sin operaciones activas ni otro modal. Cancelar o pulsar Escape aplaza el aviso hasta otro inicio; el acceso manual desde el menú y Ajustes → Versión sigue disponible en cualquier momento.

Una versión ya distribuida con actualización manual (`0.9`, `RC2` o anteriores) no puede adquirir esta función remotamente: requiere instalar **0.9.1 RC1** una vez. Linux conserva actualización manual.

## Contrato de publicaciones admitidas

- Etiquetas exactas `v{major}.{minor}.{patch}-low-specs-rc.{N}` (con `N` entero canónico `>= 1`) o estables `v{major}.{minor}.{patch}-low-specs`, siempre con versión `>= 0.9.1 RC1`.
- Paquete propio `VODKA-LOW-SPECS-{major}.{minor}.{patch}-RC{N}.exe` (o `VODKA-LOW-SPECS-{major}.{minor}.{patch}.exe` en estables).
- Manifiesto `SHA256SUMS-{major}.{minor}.{patch}-RC{N}.txt` (o `SHA256SUMS-{major}.{minor}.{patch}.txt` en estables), con una única línea SHA-256 válida para ese EXE.
- Publicación no borrador, con URL de página y assets exactas de nuestro repositorio. Se admiten tanto prereleases como publicaciones estables.
- Comparación semántica numérica: `0.9.1 RC1 < 0.9.1 RC2 < 0.9.1 RC12 < 0.9.1 < 0.9.2 RC1`. La versión técnica del lanzador (`0.9.1-rc.1`, `0.9.1`, etc.) identifica la versión instalada.
- Las etiquetas antiguas (`v0.9-low-specs-ui.1`, `v0.9-low-specs-rc.2`, `v5.0.0-msi-rc.1`, `v4.1-msi`), las de upstream y formatos no canónicos se omiten.
- Se consulta la primera página de 100 publicaciones, no todo el historial. Si el catálogo supera esa ventana, el mantenedor deberá ampliar la paginación.
- Una publicación admitida con metadatos/URLs/archivos incorrectos hace fallar la comprobación de forma cerrada. No se sustituye por otro host ni por un paquete de upstream.

## Instalación y recuperación

El IPC de comprobación/instalación se dirige exclusivamente a `updater::fork`. El actualizador ZIP heredado continúa desautorizado; no hay fallback a `skuza-oss` ni a sus mirrors. La descarga comienza en una URL exacta del repositorio y solo sigue HTTPS hacia el propio repositorio o los hosts CDN oficiales de GitHub (`release-assets.githubusercontent.com`, `objects.githubusercontent.com`), con límite de saltos.

Tras la aprobación se vuelve a obtener la versión elegida y se conserva esa selección aunque aparezca otra mientras se guardan ajustes. El backend serializa la operación, rechaza un juego activo y drena escrituras de configuración. La descarga tiene límite de tamaño, se compara con el tamaño publicado y se verifica contra SHA-256 antes de ejecutar el bootstrap. Un checksum no constituye una firma independiente del autor; metadatos y manifiesto proceden de la misma publicación de confianza bajo HTTPS.

El EXE verificado queda en `%LOCALAPPDATA%/VODKA 4GB Low Specs/updates/` con un nombre temporal exclusivo. Se invoca con `--migrate-from <carpeta actual>` y `--wait-for-pid <PID del lanzador>`. El bootstrap instala en una carpeta de versión separada y migra la configuración mediante las reglas del instalador; no parchea los archivos que el bootstrap antiguo verifica mediante su manifiesto inmutable. Espera la salida del lanzador anterior antes de abrir el nuevo. El lanzador viejo solo solicita salir después de que Windows acepte crear el proceso del bootstrap.

Si falla red, tamaño, hash o creación del proceso, el lanzador conserva su instalación, recupera la edición y no marca esa versión como descartada. Si el bootstrap falla más tarde, el directorio anterior sigue disponible para reabrirlo. Los datos, perfiles y rutas de caché se preservan por la migración del instalador; la actualización no borra la caché ni fuerza recompilación de shaders.

## Pruebas

- Frontend (`launcher/tests/rollback.test.mjs`): modal opcional al iniciar, aplazamiento mientras el proceso o la configuración están activos, cancelación por sesión, versión aprobada fijada durante una escritura pendiente y recuperación limpia sin descartar ante error de descarga.
- Backend (`launcher/src-tauri/src/updater/fork.rs`): orden semántico RC/estable (`RC1 < RC2 < RC12 < 0.9.1 < 0.9.2 RC1`), rechazo de etiquetas antiguas o no canónicas, rechazo de URLs de upstream/mirror o página ajena, duplicados, tamaños inválidos, borradores y manifiestos SHA-256 inválidos o ambiguos.
- La prueba en vivo de actualización de extremo a extremo desde `0.9.1 RC1` hacia `0.9.1 RC2` o `0.9.1` estable se validará al publicar una versión posterior y ejecutar el lanzador en el equipo del usuario.
