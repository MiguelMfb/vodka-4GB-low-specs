# VODKA LOW SPECS 0.9 frente a VODKA 0.9.0 normal

LOW SPECS parte del motor completo VODKA 0.9.0 y conserva sus optimizaciones. Añade personalizaciones de memoria y experiencia de usuario, con adaptaciones selectivas de Tequila. No se copian subsistemas completos ni se atribuyen como nuevas las optimizaciones ya heredadas.

## Diferencias implementadas

- **RAM y commit:** presupuestos adaptativos y límites de reservas/cache de páginas según memoria disponible, con histéresis para evitar oscilación. No aumenta la RAM ni la VRAM física.
- **Descripciones de texturas:** FIFO de 4096 entradas, incluidas negativas; referencias de texturas vivas conservadas. Acota la propiedad de esa caché, no la memoria total del juego.
- **Vistas y bindings:** revalidación del estado completo después de resolver descriptores y recuperación de fallback tras intercambiar handles de mips.
- **CBV:** lecturas promovidas acotadas al descriptor con relleno seguro de ceros, conservando snapshots y orden de GPU writes.
- **DirectStorage:** admisión de intermediarios de descompresión en dos etapas, recuperación de copias opcionales antes de reintentar, menos búsquedas y contención compatible con la política de la base.
- **Pipelines y diagnóstico:** prioridades de precarga y telemetría opcional; contabilidad de PSO retenidos que excluye warmups descartados. Corregir la cifra mostrada no libera memoria o aumenta FPS por sí solo.
- **Caché:** formatos y fuentes de traducción preservados frente a 0.9.0, con hashes/manifiestos verificados. El manifiesto de arranque puede cambiar con la build; no justifica borrar toda la caché.
- **Interfaz:** F10 en español, perfiles heredados, perfil sin FG, nombre VODKA LOW SPECS 0.9, Inicio accesible y galería local de 17 capturas de demostración.

La base normal ya optimiza memoria, streaming, compilación y sincronización. Esta edición conserva esas rutas y adapta cambios por separado; la procedencia y los cambios diferidos están en la auditoría de integración. No modifica las fuentes de shaders ni recorta la calidad gráfica automáticamente. Los perfiles sí cambian ajustes: compara con igual resolución, escalado, detalle y FG.

## ¿Cuántos FPS mejora?

**La mejora frente a VODKA 0.9.0 normal todavía no está medida; no hay una estimación numérica publicada.** No se prometen FPS o porcentajes de mejora. Reducir trabajo repetido o presión de memoria podría suavizar tirones y tiempos de carga antes que aumentar el promedio. Una escena limitada por GPU puede no mejorar, y también son posibles regresiones.

El objetivo de 30 FPS reales sin Frame Generation equivale a unos 33,3 ms por frame. Seleccionar un límite de 30 FPS no prueba que se alcancen ni que sean sostenidos. RAM de 16/24/32/48/64 GB tampoco determina un número de FPS.

## Cómo se verificará

Comparar base 0.9.0 normal y LOW SPECS en mismo hardware, juego compatible, driver, resolución, ajustes y caché caliente, con FG y Frame Warp desactivados. Repetir tráfico, conducción, interiores, noche y lluvia. Medir promedio, 1% low, p99, VRAM/RAM, hitches y estabilidad. Revisar calidad visual aparte y excluir menú y frames generados.

La compilación y los tests de fuentes prueban propiedades distintas del rendimiento real. Sin archivos del juego no hay prueba de partida completa. Los objetivos 4/6 GB siguen siendo experimentales; upstream recomienda 8 GB.
