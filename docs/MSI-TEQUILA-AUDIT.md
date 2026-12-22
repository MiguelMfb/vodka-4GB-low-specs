# VODKA MSI V5: procedencia y límites de la integración

Esta auditoría distingue una corrección portada de una optimización todavía no
validada. No demuestra mejoras de FPS, calidad visual ni estabilidad en el juego.

## Referencias

- Base completa: [VODKA 0.9.0](https://github.com/skuza-oss/vodka/commit/e71f45ab581e2a6e4562e3dd4413ee72a29add5b).
- Personalizaciones MSI: rama experimental, commit
  `720ab326d2830097a8aecf2774ccdf6cb5d0d11e`, importadas mediante el script original.
- Donante fijado: [Tequila 0.5.2](https://github.com/recompdev/tequila/commit/109f766b574ed70a5b62734f1cc83845d7c7177a),
  autor de los cambios examinados: recompdev. Licencia GPL-3.0-or-later;
  se conserva LICENSE y la atribución en cada adaptación.

Los historiales completos de ambos repositorios se examinaron localmente. El
árbol donante fijado, no su rama principal posterior, define el alcance. Se
contrastaron parches, productores y consumidores; compartir un objetivo de
rendimiento no implica equivalencia de código.

## Memoria, mantenimiento y diagnóstico

| Cambio Tequila | Decisión | Evidencia en VODKA |
| --- | --- | --- |
| `0f20cf2f1f34d1109984d48d7e28a13db1862260` caché de Shape | Adaptado por la rama experimental | `texevents.rs`: FIFO de 4096 claves, resultados negativos incluidos; las texturas vivas conservan su Arc. Construcción fuera del mutex, segunda consulta tras una carrera, destrucción del retirado después de soltar el mutex. |
| `e4d58639d25b8f82fdff92905ae4351539cc4f7c` deadline de cold mips | Diferido: el mecanismo que corrige no existe aquí | No hay `cardmem/trim.rs`, `AT_ONCE`, tiers ni `Figures::trim_cold`. VODKA hace mantenimiento por frame en `mips/maintenance.rs`, con cola acotada y fallback no bloqueante; `Store::release` aplica `trim` en cada inserción y `trim_at` vuelve a muestrear al cambiar frame o muestra DXGI. No se importó una segunda política de presupuestos, ni la excepción del donante para tarjetas de más de 12 GiB. |
| `8dc460009cb306581722ab217a9a49da58e1631c` PSO retenidos | Adaptado | F9 y `cardmem` usaban `MADE + LOADED`, que incluye warmups descartados. Ahora usan las tres clases retenidas de `Pending::make`; `host_counts` conserva su semántica histórica para otros consumidores. |
| `8dc46000` memoria compartida | Ya cubierto por otra implementación | `overlay/perf.rs` conserva presupuesto y uso no local separados de VRAM local; `larp-overlay/src/perf/layout.rs` dice “Shared memory”, sin inferir que todo uso compartido es VRAM evictada. `hostmem.rs` también distingue ambos grupos DXGI. |
| `8dc46000` neutral texture y Frame Warp NoPool | Diferido | El donante exige `NoPoolKind`, `nopool_committed` y `nopool_hint`, ausentes en VODKA. No se inventó doble contabilidad de recursos ya incluidos en pools; importar solo llamadas no compilaría. |

La adaptación de PSO no copia los contadores de hidratación ni resta evicciones
de Tequila: VODKA no tiene esas rutas. Sus publicaciones quedan en `SHARED` y en
`Pending::made` durante el proceso. Se inspeccionaron las publicaciones y los
incrementos de `KEPT_FOR_DRAWS`, `KEPT_PRELOADED`, `KEPT_COMPUTE`; los fallos no
incrementan y los warmups descartados usan `RELEASED`. El muestreo atómico es
aproximado durante una publicación concurrente, como los contadores existentes,
y no se utiliza como presupuesto ni sincronización.

## Optimización anterior de Tequila 0.5.1

## DirectStorage y descriptores

| Donante | Decisión | Adaptación y límites |
| --- | --- | --- |
| `5f62b8b32cdfad6b824b3ecb1a58e6eda0aa79b4` | Adaptado en `f75ff9f` y `1f6d5df` | Se cobra el intermediario zlib→BCPack mayor que el límite de retención, incluso con fuente prestada. Ante una allocation fallida, se liberan buffers idle y copias opcionales del escritor y se reintenta una sola vez. Se preservan fuentes vivas, Arcs decodificados activos, reservas del batch del escritor, formatos persistentes y backoff de lecturas VODKA. |
| `ff4b9ef5255a735cdae7c3566526b74cacb5395f` de 0.5.1 | Adaptado parcialmente en `2374348` | La caché decodificada usa una entrada HashMap por búsqueda y reserva según el prefijo verificado; conserva reciclaje de spares y presión RAM VODKA. Se difiere la máscara de batches del escritor: VODKA separa segmentos zlib, compactación sparse y `append_zlib`, mientras el donante parte de otro modelo de pares de archivos. No existe `prefetch.rs` aquí; no se reintrodujo. |
| `e05e4e283cbea1a742e66bf5e06858cbbace6482` de 0.5.1 | Adaptado parcialmente en `6ecefb1` | Se indexan destinos tras liberar el mutex del batch productor; una terminación sin staging no consume su despertar pendiente; estados consecutivos reutilizan el primer read y evitan dividir errores inexistentes. Se conserva el cálculo de presión por frentes y la prioridad de barreras VODKA, sin importar la contabilidad escalar incremental del donante. |
| `bf175f3e95e19a7517764c7e87e00fec88261457` | Adaptado en `748a340` | Los descriptores fallback por lista verifican la versión del handle mip antes de reutilizarlos. Los slots y recursos ya nombrados por draws anteriores siguen retenidos; no se modifican sus descriptores. |
| `80ebc6ce1b813a84d147aa0336dc92c9ce33095e` | Adaptado en `82183f5`; rechazo de replay UAV ya presente | Se revalida toda la época tras resolver bindings, manteniendo las guardas ResolveOnce y contenido VODKA. Sus rutas quick, fast y staged ya deshabilitan replay estable de UAV. |
| `24d09388c9af23aef3d84a4e2c4ad7c5551bf8b1` | Adaptado en `df9fe68` | Si una lectura fija excede el descriptor CBV, se crea un snapshot con cola cero sin reutilizar la copia corta. Mantiene snapshots prelude de frame heaps, orden de GPU writes y límite de lectura CPU de upload blocks VODKA. No cambia shaders ni la metadata del traductor. |
| `8451a731df932fb348cb1529f992e9d9c4c78402` | Diferido: el fallo concreto no existe en esta base | VODKA tiene `IDLE_FRAMES = 4`, touch monotónico y `claim_idle` que revalida publicación y usos tardíos. No tiene `LARP_STAGE_FAST`, ventana coarsened de ocho frames ni acortamiento por presión VRAM del donante. No se añadió una política paralela ni flags sin consumidor. |

Las regresiones nuevas cubren staging de intermediarios para fuentes de archivo
y prestadas, reintento único y conservación de la fuente activa, descarte de
copias pendientes sin perder el batch activo, estados consecutivos con errores
fuera de orden y despertares de staging. La caché conserva las pruebas existentes
de churn, referencias activas y carreras entre decodificaciones. Ningún cambio
activa escrituras zlib persistentes por defecto ni altera los límites de RAM.

Una revisión independiente de fuentes de los tres commits de descriptores no
encontró defectos bloqueantes. Se contrastaron los consumidores de las versiones
mip, invalidación `PUBLISHED`, placeholders, caché de vistas tipadas, snapshots
prelude y relleno CBV. Las pruebas de código no sustituyen una ejecución real
de streaming concurrente ni de rendering; su estado de ejecución lo registra el
coordinador en la validación del candidato.

## Concurrencia anterior de Tequila 0.5.1

| Donante | Decisión | Prerrequisitos y solapamientos |
| --- | --- | --- |
| `d33dea598170a419a3b6e24db981dab153bfee81` reset por reaper y excedentes afines | Diferido | El donante parte de pools TLS afines con referencias Weak, límites por tipo y estado de reset diferido. VODKA usa `Home`, `Taken`, leases y `free` con reset tras devolver la última lease; la carrera de fence está protegida por su propio historial (`08a579b`, `c859a81`). No sustituir `allocators.rs` ni mover Reset por nombre de hilo sin portar y comprobar el protocolo completo. |
| `6edf4e942cbd377f9e421801039ec7d54d58f0a7` work-stealing de heap pass | Diferido | Añade un pool persistente, trabajos con punteros prestados, barrera de terminación incluso con unwind, buffers de resultados y nuevas reglas de aplicación de Picks. VODKA tiene `heap_buffers`, PassRun y cachés por lista distintos; copiarlo requeriría una integración amplia de concurrencia y pruebas de teardown/pánicos. |
| `29c6767d7ff2ce09c45026cbb8caecfa2b3b7491` QoS/chunks de heap workers | Diferido | Los workers nuevos de `6edf4e9` no existen aquí. VODKA ya evita EcoQoS por su propia ruta; eso no prueba equivalencia de los workers de Tequila. No añadir un pool adicional ni elevar prioridades sin medir contención en el i5 híbrido. |
| `29c6767` activar `LARP_COPY_MEMO` | Diferido | El TLS weak memo del donante no existe en esta base. VODKA ya tiene cachés por lista y otras optimizaciones en `0089284e784b51ff0acb7b5d16dc4fdb459cb30b`; no añadir un flag sin consumidor ni activar un camino sin comparar invalidaciones. |
| `dfd35e59dd239c31e1372d3474a0427d7e648169` cold mips anteriores | Diferido salvo comportamiento existente | Mezcla presión, worker periódico, retiro por edad y caches con modelos diferentes. VODKA ya limita el Store por presupuesto compartido, aplica mantenimiento por frame y hace compaction fuera del submit por defecto. La equivalencia es funcional y parcial, no un cherry-pick heredado. |

VODKA ya incorpora la integración común `24c529afd3fe0e34f643decd720616e5eb516d9`
(CPU, streaming, RT, QoS y descriptor hot paths) y correcciones posteriores como
`7e9185a` (no esperar un stamp completado) y `0089284`. Se preservaron. Ninguna
de las optimizaciones diferidas se atribuye como implementada ni como mejora
medida. Hace falta una comparación A/B independiente antes de incorporarlas.

## Revisión independiente de Shape

La revisión de lectura del parche existente no encontró un defecto bloqueante:
las claves incluyen descripción, primer mip y tipo de handle; las entradas
negativas también consumen el límite; una carrera de inserción devuelve la
entrada canónica y no duplica la FIFO. Retirar una entrada reduce únicamente
la propiedad de la caché, sin invalidar las referencias Arc de texturas vivas.
El test `shape_churn_bounds_negative_entries_and_releases_only_cache_ownership`
cubre churn, entradas negativas y conservación de la referencia viva. Esta
revisión no reemplaza su ejecución ni una prueba de streaming concurrente.

## Validación y caché

El coordinador registra compilación y pruebas ejecutadas en la documentación de
validación del candidato. Esta auditoría por sí sola es revisión de fuentes:
no ejecuta el juego ni simula métricas de hardware. El test de F9 debe distinguir
14 creaciones históricas de 3 PSO retenidos y mantener la saturación de la cola.

Los cambios de esta auditoría no modifican shaders, traductor, claves de caché,
contenidos de perfiles ni calidad gráfica. Se conservan las cachés del usuario.
Un binario distinto puede cambiar la identidad del manifiesto de arranque;
eso no autoriza a borrar DXIL ni blobs de driver compatibles. La preparación
Full y un reinicio warm real siguen pendientes sin archivos del juego.
