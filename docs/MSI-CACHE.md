# Caché de shaders: inventario y compatibilidad de MSI V5

La actualización conserva las rutas de caché del usuario. No elimina, mueve ni
reescribe su caché para forzar una preparación en frío. Esta auditoría utiliza
solo fuentes públicos del repositorio; no contiene shaders extraídos del juego,
partidas, datos personales ni blobs de driver.

## Verificación reproducible

Desde la raíz, con Python 3.11+ y los objetos Git de las bases disponibles:

```powershell
python -I -B scripts/msi-cache-audit.py --check docs/msi-cache-manifest.json
```

Para registrar una revisión nueva después de examinar cualquier diferencia:

```powershell
python -I -B scripts/msi-cache-audit.py --output docs/msi-cache-manifest.json
```

El script lee blobs Git canónicos y calcula SHA-256 por archivo. Comprueba que
los inputs seleccionados del árbol de trabajo coincidan con la revisión
candidata antes de compararlos. Una edición pendiente de esos inputs hace
fallar la auditoría; no queda ocultada por leer HEAD. Los finales CRLF del
checkout no alteran los blobs canónicos. El inventario incluye el traductor y
sus tablas, las fuentes de reemplazos, la implementación de caché, los módulos
que construyen claves/formatos de pipelines y las configuraciones de compilación
seleccionadas. El JSON enumera todos los archivos incluidos.

**Este SHA-256 de inventario no es la clave BLAKE3 de caché del motor.** Tampoco
es un manifiesto de arranque ni un test de aceptación de blobs del driver.
El JSON no registra rutas de máquina ni marcas de tiempo.

## Comparación contra VODKA 0.9.0

Base exacta: `e71f45ab581e2a6e4562e3dd4413ee72a29add5b`.

Los fuentes de `crates/larp-shader`, sus tablas de traducción, `shaders`,
`shader_cache.rs`, los formatos de caché y las implementaciones de claves de
blobs conservan los bytes de esa base. El grafo resuelto de dependencias del
traductor también coincide. La auditoría compara los paquetes y sus aristas,
no solo el conjunto de nombres: incluye dependencias opcionales y de build.

Hay tres diferencias de archivo dentro del inventario:

- `Cargo.lock`: cambia la versión del ejecutable `larp` a `5.0.0-rc.1`.
  Ese paquete no pertenece al cierre de dependencias de `larp-shader`, por lo
  que no cambia su grafo canónico. No se ignora todo el lockfile.
- `apps/larp/build.rs`: conserva el compilador y las opciones HLSL de 0.9.0;
  añade exports de Agility para GNU y corrige la ubicación de staging de los
  reemplazos. Los resultados DXIL reales deben verificarse después de compilar
  con el DXC de publicación; el código fuente igual no certifica ese resultado.
- `pipeline/make.rs`: añade prioridades MSI y contabilidad de PSO retenidos.
  La revisión de los cambios conserva `key_of` y `quad_key`, el formato de
  blobs y las descripciones de pipeline. No se atribuye igualdad completa de
  ese archivo: aparece expresamente como modificado en el manifiesto.

Por tanto, estas adaptaciones no introducen una invalidación deliberada de
traducciones ni un nuevo formato de blobs respecto a 0.9.0. Una traducción
solo se reutiliza cuando pasan las validaciones existentes del motor.

## Comparación con MSI 4.1 / RC4

Base RC4 exacta: `2c103816123d2fb1e4d79acba11674e3e5d9d4dc`.

Entre esa RC4 y 0.9.0, el inventario detecta seis archivos modificados:
`Cargo.lock` y `pipeline/{blobs,host,make,manifest,samplers}.rs`.
En este límite exacto de versiones no cambian los fuentes de reemplazos ni
el traductor. Esto no garantiza que todos los PSO de RC4 sean reutilizables:
las descripciones, la selección de variantes, las opciones, el adaptador,
la versión del driver y la compatibilidad que verifica D3D12 también importan.
No se debe confundir esta comparación con el salto desde VODKA 0.8.1 descrito
por el changelog upstream, que sí enumera actualizaciones de shaders.

## Tres capas distintas

| Capa | Compatibilidad y evidencia necesaria |
| --- | --- |
| Traducción CPU | Fuentes, grafo de dependencias, tabla verificada, container y ajustes; confirmar hits/misses reales en Full y Play. |
| Blobs del driver | Descripción/DXIL, adaptador, driver y aceptación D3D12; contar cargas aceptadas y refusals. |
| Manifiesto de arranque | Incluye el hash del ejecutable, reemplazos, ajustes y entorno; recompilar puede producir otra identidad aunque las traducciones y blobs sigan siendo compatibles. |

El usuario debe conservar la caché de MSI 4.1. El arranque de V5 puede crear su
propio manifiesto o reconstruir entradas que no cumplan las guardas existentes.
Esto no justifica borrar toda la caché ni prometer cero recompilaciones.
Los perfiles originales mantienen sus ajustes; cambiar a un perfil nuevo,
el escalador o las opciones gráficas puede cambiar las claves aplicables.

## Validación pendiente

No hay archivos del juego en este PC. Quedan pendientes una preparación Full
con containers reales, un arranque de preparación, un reinicio warm distinto,
los hashes DXIL de los resultados compilados y la aceptación del driver del
paquete final. El inventario de fuentes no sustituye esas pruebas.

El coordinador ejecuta las pruebas de compatibilidad existentes del repositorio
cuando la compilación y el empaquetado están listos. Consulta
[validación del candidato](MSI-VALIDACION.md) y la
[política upstream](development/shader-cache.md).
