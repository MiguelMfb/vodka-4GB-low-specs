# Auditoría de Beddie 2.0

Referencia fijada: [faernn/beddie-port, 29333c13af363c0f88dd4cb9842a3fbac313a861](https://github.com/faernn/beddie-port/tree/29333c13af363c0f88dd4cb9842a3fbac313a861). Comparación inicial local: `1554bdcbaac2a6b82b7beaae52aec86bc9c7696f`, rama derivada de VODKA estable 0.9.0. Árbol e historial completos clonados para inspección; no se ejecutaron instaladores donantes. Se verificó disponibilidad de repositorio, BEDDIE-CHANGES.md y página de Releases.

Beddie 2.0 corresponde al commit `da2e7aae3b72e2694a24986523350c0f66a4fd43`, autor Git registrado Beddie. Su documentación identifica como base VODKA 0.7.6 `0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc`; ese commit es ancestro comprobado del árbol donante. Es un derivado de una base anterior a nuestra 0.9.0, con backports selectivos. No se debe tratar cada diferencia como mejora nueva ni importar archivos completos.

## Procedencia e introducción de los diez archivos

Los commits de introducción son el primer `git log --diff-filter=A` observable para cada ruta en ese historial, no una afirmación de autoría original de todo su contenido. La licencia raíz es GPLv3; se mantienen además las atribuciones internas indicadas. Las cadenas de crédito del donante no sustituyen una verificación independiente de cada fuente original antes de copiar código.

| Ruta real donante | Primer commit de la ruta | Procedencia adicional registrada |
| --- | --- | --- |
| `crates/larp-gpu/src/list/thin.rs` | `a6ec2224bf3268a44305d62939ee0afccbf0660e` | Thin lists atribuidas a ReVictory; cambios Beddie de topología en `9d768765f3697692ca98362884f62315f1f03ea0`; política de desactivación en 2.0 basada en observaciones Tequila. |
| `crates/larp-gpu/src/pipeline/created.rs` | `ce75e9b696e159f76ac6d45427e4dc7a2c90056f` | Commit inicial identifica upstream cnf `67a25de`. Cap adaptado de ka1qux/clancy-larp 1.9.2; cambios en `1e23e7c` y `b4fc55a`. |
| `crates/larp-gpu/src/residency.rs` | `a3afc7a9efc494d1eb05b530003071f0ca55211d` | Paging atribuido a iPixzl/larp `a0267cf`; prioridades a larp-more-better v0.5.1; ampliación en `b4fc55a`. |
| `crates/larp-gpu/src/drivercache.rs` | `b7669275c4dc27c9e1a93ff6dfdb7a3cd4fe6192` | Base VODKA; política quiet de Beddie en `503971f`; warm guard/backports en `da2e7aa`. |
| `crates/larp-gpu/src/frame.rs` | `ce75e9b696e159f76ac6d45427e4dc7a2c90056f` | Pacing previo VIda-LARP/Zelbrad vía vodka-rdna, reemplazado en 2.0 por VODKA 0.9.0; créditos @MiB119 y otros en BEDDIE-CHANGES.md. |
| `crates/larp-gpu/src/cardmem/share.rs` | `c3de8f2bb85a9f0343a5a11559bf6fdd2b05fd5f` | funkyraptorzz/funk-larp, desde larpcity/larpcity-neo según aviso interno; GPLv3. |
| `crates/larp-gpu/src/bufahead.rs` | `c3de8f2bb85a9f0343a5a11559bf6fdd2b05fd5f` | cnf-extras / larp-more-better v0.5.3 y RicerBoy/DropItLikeItsHot; medida externa atribuida a larp-dilih. |
| `crates/larp-gpu/src/uihalf.rs` | `af943de867b118265edf845c0a6e151ab7abca45` | MorizBrasco/amer, desde LarpCity, GPL-3.0-or-later según aviso. |
| `crates/larp-gpu/src/load.rs` | `9d768765f3697692ca98362884f62315f1f03ea0` | Diagnóstico Beddie, construido sobre contadores existentes de overlay/stall. |
| `launcher/src/play-advice.ts` | `c0d2d0870a9fdc21e0a9a57b41fa99ffd8f75fdf` | Consejos Beddie con evolución en `af943de` y `1f128b9`; parámetros de heurística no equivalen a evidencia de causalidad. |

## Función, dependencias, comparación y decisión

### list/thin.rs — listas diferidas y trabajadores

Graba comandos y sus snapshots para traducirlos en workers; submit espera la traducción y determinadas operaciones fuerzan drenaje. Depende de `list`, `queue`, `host`, topología, tablas, root views y protocolos de snapshots. Beddie 2.0 deja la ruta diferida apagada por defecto y permite `LARP_DEFER_LISTS=1/auto`. Para 4P+4E introduce cuatro traductores cuando esa ruta está activa.

Nuestra base ya tiene listas diferidas, política de prioridades/topología más extensa, overrides y mitigaciones posteriores. La política Beddie no es una corrección universal: el propio comentario de VODKA cita resultados favorables para ON en otro caso. **Adaptar solo como experimento explícito, reversible y aislado de proceso mediante el flag existente**. Sin cambiar defaults ni afinidad. Riesgo: menos paralelismo o menor regularidad en escenas/hardware distintos. No altera shaders por sí mismo.

### pipeline/created.rs — historial y precarga de PSO

Persiste creaciones, shaders asociados, variantes y claves dibujadas. Beddie añade cap de retención por defecto de 6.000 claves salvo RAM/GPU amplias, historial por uso reciente y compactación de duplicados. Depende de `pipeline/make.rs`, lectura/replay de shaders, escritor de blobs y ficheros persistentes. El cap no es un límite global de PSO activos.

Nuestra base lee todo `drawn-pipelines.txt` y comparte su snapshot `prior_draws()` con creaciones concurrentes, replay, variantes y selección de siblings. **Diferir**. No copiar cap ni recencia: cambia residencia de PSO y puede provocar recreación de pipelines en el primer draw. No cambiar traductor no significa garantizar cero recompilación del driver. Una alternativa experimental debe limitar únicamente precarga con evidencia y no reescribir historia existente. El usuario pide preservar caché; no se justifica modificar estos inputs en este candidato.

### residency.rs — paging y prioridades WDDM

Beddie añade HIGH para RT/depth y heaps de buffers, RAISED para UAV/estructuras escritas. Aplica prioridades a objetos committed/heaps, no a recursos placed. Depende de hostmem, heaps, creación de recursos y device1. Nuestra base ya tiene prioridades en `poolheap.rs` y una ruta opt-in `resource/idle.rs` para texturas committed, con restauración y protección de carreras. **Diferir la nueva política general**: no son equivalentes y sumarlas puede perjudicar streaming bajo presión. Se necesita revisar cada allocation y medir en 4 GB.

### drivercache.rs — mapas DXCache y presión física

Worker de baja actividad inspecciona/recorta páginas file-backed del working set NVIDIA; no elimina la caché. Beddie añade política quiet: en juego recorta cuando RAM física libre está por debajo de 2 GiB; cambia warm-up a partir de VODKA 0.9.0. Depende de pipeline notifications, cache mappings, memoria del sistema y worker/cooldowns.

Nuestra 0.9.0 ya incluye WarmMode, detección de presión física, startup hold, vista de archivos no mapeados, cooldown compartido y solicitudes críticas comprobadas. **Ya presente en parte; diferir quiet policy**. Volver al archivo anterior puede perder fixes de #4984. Una pausa de recorte también puede elevar presión; una recarga de páginas no equivale a recompilar shaders, pero puede causar IO/stutter.

### frame.rs — pacing

Aplica límites de frame y pacing; Beddie 2.0 reemplaza su controlador previo por el de VODKA 0.9.0, con timer por hilo y margen final de 600 µs. Nuestra base ya tiene `frame/framepace.rs`, timer de alta resolución y controles FG. **Ya presente**. No superponer otro controlador; interacciones con Reflex/FG/fences invalidan un port parcial. Ganancias de simulación del controlador retirado no prueban una mejora de nuestra versión actual.

### cardmem/share.rs — reserva DXGI

Usa SetVideoMemoryReservation y vuelve a pedir cuando presupuesto cambia al menos 256 MiB; limita al target, presupuesto y disponibilidad informada; deja de intentar después de rechazo. Depende de `host.video_memory_groups`, nuevo método de reserva y tick de cardmem. No existe esta ruta en nuestro árbol. **Diferir** por cadena de procedencia pendiente y falta de A/B. La reserva no crea VRAM ni garantiza un presupuesto fijo; un cambio de prioridades/reserva afecta a otros procesos.

### bufahead.rs — copias anticipadas

Encola rangos escritos para que un worker prepare host shadows antes del draw. Límites: 32 MiB/32 trabajos por frame, hasta 4.096 pendientes, dedup temporal y techo de copias idle dependiente de margen VRAM. Depende de `shadow`, `pieces`, `regions`, sitios de escritura de vistas, mantenimiento y presupuestos. Ausente como módulo en nuestra base; nuestras cachés de listas/shadows no equivalen a este mecanismo. **Diferir**: requiere prueba de versiones de memoria, escrituras tardías, lifetimes y no duplicar copias. Aumenta memoria potencial en 4 GB; no basta con copiar el worker.

### uihalf.rs — targets de interfaz

Identifica ciertos targets 3840×2160 y crea copias 1920×1080 en GPU con presupuesto <10 GB y salida <=1080p. Adapta viewport, scissor/rectángulos y estado de listas. Depende de creación de texturas, descripción de recursos, planos de presentación y comandos directos/indirectos. Ausente en nuestra base. **Diferir**: es un cambio de rendering y calidad de interfaz aunque no cambie HLSL. El ahorro aproximado de 100 MB del donante es cálculo de tamaños, no VRAM observada aquí. Hay que revisar teléfono, mapas, HUD, resize y resolución dinámica.

### load.rs — diagnóstico CPU

Toma GetProcessTimes/GetSystemTimes y snapshot de hilos cada diez segundos en worker de baja prioridad. Agrupa nombres, acumula thin-wait y lee hard faults mediante la utilidad donante de proceso. Depende de `overlay::perf::own_threads`, `stall::name_of` y hooks de thin waits. No existe esta ruta en nuestra base. La telemetría CPU del overlay ya existe, pero no el mismo registro longitudinal. **Adaptar la idea en herramienta independiente**. No inferir throttling térmico a partir de carga, ni confundir PageFaultCount público con HardFaultCount del snapshot donante. El contador de hilos es de consumo de CPU, no tiempo de bloqueo por sí solo.

### play-advice.ts — recomendaciones

Parser puro acumula muestras de logs y estima presión VRAM; descarta muestras con pocos draws o muchas compilaciones; recomienda menor resolución/detalle/rayos o límite de FPS. Depende de formatos de log, `pc-looks`, `play-coach` y heurísticas. Beddie permite aplicar automáticamente ciertos cambios desde el consumidor. Ausente como archivo en nuestra UI, que ya tiene consejos de otros tipos. **Adaptar el diagnóstico, rechazar autoaplicación para este candidato**: nuestras preferencias/presets deben mantenerse. Los umbrales draws>=2000, compilaciones<=50 no certifican gameplay y pueden excluir escenas reales. Una coincidencia de presión no demuestra por sí sola el cuello de botella.

## Evidencia y límites

BEDDIE-CHANGES.md declara explícitamente que las novedades 2.0 no se midieron en juego. Recoge medidas externas de Tequila, larp-dilih, LarpCity Neo y clancy-larp; no son benchmarks reproducidos en Beddie ni en nuestro fork ni en el hardware solicitado. Entre ellas: menos hitches con defer OFF, menos frames >50 ms con buffer-ahead y costes estimados de PSO sobre RX 7800 XT. No trasladar esos números a RTX 3050 ni presentarlos como mejora de este RC.

No se ha ejecutado el juego ni probado calidad, estabilidad prolongada, FPS o VRAM del donante. No hay base para prometer rendimiento igual o superior. Se conservan los ajustes actuales y la opción de comparar comportamiento con flag aislado. La rama puede contener herramientas nuevas del coordinador; los resultados concretos pertenecen al informe de pruebas, no a esta revisión de fuentes.

## Reproducción del inventario

```powershell
git -C <donante> rev-parse HEAD
git -C <donante> log --diff-filter=A --format='%H %s' -- <ruta>
git -C <donante> log --oneline -- <ruta>
git -C <donante> merge-base HEAD 0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc
git diff <base-local> -- <rutas-de-inputs-de-caché>
```

Para verificar caché con nuestro inventario: `python -I -B scripts/msi-cache-audit.py --check docs/msi-cache-manifest.json`. Hay que ejecutar el verificador sobre el candidato final y comprobar hashes del paquete; este documento no sustituye esa ejecución.
