# VODKA LOW SPECS 0.9.1 RC1: cambios del motor, calidad y actualizador opcional

RC2 mantuvo los binarios de `0.9`: aportó herramientas de diagnóstico y benchmarking sin recompilar el motor. **0.9.1 RC1** sí modifica y recompila el motor (`vodka.exe`) y el lanzador (`vodka-launcher.exe`) con un `VODKA_BUILD_ID` fresco y compartido, conservando tus perfiles, ajustes y compatibilidad de shaders. Este documento separa lo implementado y verificado en código de las pruebas de juego que quedan pendientes en el equipo del propietario (no hay copia del juego en el PC de compilación).

## 1. Copias de texturas: reutilización de scratch y reserva exacta de metadatos

Ruta: `crates/larp-gpu/src/texevents.rs`, cálculo de footprints de subrecursos con `GetCopyableFootprints`.

- **Antes:** una textura array que empezaba en un mip superior a cero creaba dos vectores temporales por slice, además del vector de rangos, y reservaba capacidad en los vectores de salida para todos los subrecursos completos aunque se recortaran mips.
- **Ahora:** conserva dos buffers scratch reutilizados entre slices, elimina el vector intermedio de rangos y reserva exactamente la cantidad de subrecursos seleccionados. Mantiene intactos cada llamada al driver, su orden, inicialización a cero, offsets, alineación de 512 bytes y resultado final. La consulta única conserva el recorrido de consumo de vectores sin overhead adicional.

| Caso sintético (`mips=8, first_mip=2`) | Asignaciones contadas antes | Después |
| --- | ---: | ---: |
| Una slice | 5 | 4 |
| Array de 6 slices | 15 | 4 |
| Array de 128 slices | 259 | 4 |

- **Qué se espera:** menos presión sobre el allocator y menos memoria CPU desperdiciada en metadatos al preparar texturas array y sus mips durante streaming. Como los footprints se cachean, no actúa en cada frame y no debe traducirse en un porcentaje de FPS inventado antes de medir en partida.
- **Pruebas:** equivalencia exacta frente a la implementación anterior en 120 combinaciones de dimensión, mip, primera slice/LOD y tamaño de array; verificación de reserva exacta en mips recortados y reutilización del mismo puntero scratch durante 128 consultas. Microbenchmark manual opcional: `benchmark_footprint_scratch_reuse`.

## 2. DirectStorage: salida temprana en ajuste exacto del pool de buffers

Ruta: `crates/larp-hle/src/modules/dstorage/inflate_cache.rs`, `Spares::take`.

- **Antes:** escaneaba todos los buffers retenidos en el pool bajo el mutex para elegir el menor tamaño admisible.
- **Ahora:** una coincidencia exacta (`capacity == size`) termina inmediatamente la búsqueda, porque ningún otro buffer puede mejorar un ajuste exacto. Sin coincidencia exacta, conserva exactamente la misma selección de menor buffer dentro del límite de 1/8 de margen y mantiene el primer empate, los límites de bytes/entradas y la contabilidad. No altera la descompresión ni los formatos persistentes.

Microcarga optimizada de 200.000 operaciones reales `take`/`put` por caso (5 pares alternados en equipo local de compilación):

| Pool | Mediana anterior | Mediana nueva |
| --- | ---: | ---: |
| 64 buffers exactos de 4 KiB | 15,733 ms | 5,513 ms |
| 16 buffers exactos de 64 KiB | 6,216 ms | 3,817 ms |
| Un buffer de 64 KiB | 3,305 ms | 3,133 ms |
| 15 buffers de 69.632 B para petición de 65.536 B | 5,095 ms | 5,002 ms |

- **Qué se espera:** menor trabajo de selección y sección crítica más corta bajo el mutex cuando DirectStorage recicla bloques del mismo tamaño durante el streaming. No elimina el mutex ni acelera por sí solo el disco o la GPU; su impacto real en frametime y 1% lows en conducción requiere prueba en partida.
- **Pruebas:** 384 escenarios sembrados de pools mixtos verificando identidad del bloque elegido, orden FIFO en empates y contabilidad exacta frente al selector anterior. Microbenchmark manual opcional: `spare_reuse_workload_benchmark`.

## 3. Calidad visual, filtrado anisotrópico ×16 y conservación de shaders

- **Filtrado anisotrópico ×16 confirmado y conservado:** ya integrado en `crates/larp-gpu/src/sampler.rs`, `crates/larp-game/src/settings.rs` (`anisotropic_filtering` / `LARP_ANISO_16`, activado por defecto) y ahora traducido explícitamente al español en el menú **F10** (`crates/larp-hle/src/settings/menu/es_msi.rs`: *«Filtrado anisotrópico ×16»*). Mantiene nítidas carreteras, suelos y paredes en ángulo sin alterar tus perfiles guardados.
- **Sin recortes ocultos de calidad:** los cambios del motor producen exactamente los mismos datos de texturas y descompresión sin tocar resolución, iluminación, sombras ni modos DLSS/XeSS.
- **Sin invalidación de shaders ni traductor:** no se modificaron archivos HLSL, reemplazos, `crates/larp-shader`, `crates/larp-pipeline` ni las claves de caché (`translator_dependency_graph_matches_stable = true` en `docs/msi-cache-manifest.json`, `SHADER_PACK_SHA256` verificado al empaquetar y prueba `shipped_replacements` correcta). El nuevo `VODKA_BUILD_ID` identifica el binario recién compilado sin borrar la caché de shaders del usuario.

## 4. Actualización opcional integrada desde este repositorio

- En Windows, el lanzador consulta únicamente las publicaciones de `MiguelMfb/vodka-4GB-low-specs` que cumplan el contrato `v{M}.{m}.{p}-low-specs-rc.{N}` o `v{M}.{m}.{p}-low-specs` (`>= 0.9.1 RC1`).
- Cuando detecta una versión superior a la instalada y el lanzador está libre, muestra una **modal opcional** con botón de cancelar o «Actualizar y reiniciar».
- Descarga el instalador EXE oficial del repositorio, verifica tamaño y **SHA-256** contra `SHA256SUMS-...txt`, instala en una carpeta paralela nueva y migra configuración, perfiles y rutas de caché sin destruir la instalación anterior (rollback directo conservando la carpeta previa).
- También incluye la corrección en **Ajustes → Versión** para abrir directamente las publicaciones del fork con «Otras versiones».
- Detalles completos en [docs/UPDATER-LOW-SPECS.md](UPDATER-LOW-SPECS.md).

## 5. Herramientas heredadas de RC2 incluidas en el toolkit

Se conserva el toolkit opcional de auditoría, diagnóstico CPU/RAM/DXGI, importador de CSV de PresentMon con Performance Coach offline, perfiles reversibles y experimento A/B de planificación (`VODKA-LOW-SPECS-0.9.1-RC1-toolkit.zip`).

## 6. Referencias contrastadas

| Referencia | Decisión tomada |
| --- | --- |
| [Beddie 2.0 (commit fijado)](https://github.com/faernn/beddie-port/tree/29333c13af363c0f88dd4cb9842a3fbac313a861) | Auditoría completa de 10 rutas documentada en `docs/BEDDIE_TECHNICAL_AUDIT.md`. Base 0.7.6 más antigua; muchas mejoras ya estaban en VODKA 0.9.0 y se descartó importar defaults sin evidencia. |
| [Tequila 0.5.2](https://github.com/recompdev/tequila/commit/109f766b574ed70a5b62734f1cc83845d7c7177a) | Adaptaciones DirectStorage y descriptores ya presentes en el fork; se evitó duplicarlas. |
| [VODKA issue #3442](https://github.com/skuza-oss/vodka/issues/3442) y [vodka-low-end](https://github.com/HaiTrieu247/vodka-low-end) | API devolvió HTTP 451 durante la auditoría; no se importó código de procedencia no verificable ni presets que oculten cambios visuales. |
| [PascalVODKA UPSTREAM](https://github.com/CheatoOfficial/pascalvodka/blob/main/UPSTREAM.md) | Usado solo para contrastar backports y evitar cambios shader o específicos de Pascal en Ampere (RTX 3050). |
