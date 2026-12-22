/** Public product explanation: implementation facts are separate from unmeasured benefits. */
export function renderLowSpecsNotes(): string {
  return `<div class="low-specs-notes" lang="es">
  <details><summary>¿Qué cambia frente a VODKA 0.9.0 normal?</summary>
    <h3>La misma base, con ajustes para recursos limitados</h3>
    <p>VODKA LOW SPECS 0.9 parte del código completo de VODKA 0.9.0. Conserva su traductor de shaders, las fuentes de reemplazos gráficos, los controles y las rutas de DLSS/XeSS. Añade políticas de memoria, correcciones de streaming y una experiencia de configuración orientada a portátiles con 4 o 6 GB de VRAM y RAM desde 16 GB.</p>
    <p>VODKA normal ya incluye optimizaciones de streaming, sincronización y memoria. Esta edición mantiene esas mejoras y adapta solo los cambios adicionales compatibles con su arquitectura. No se han copiado módulos completos de Tequila.</p>
    <div class="comparison-scroll" role="region" aria-label="Comparación técnica con VODKA 0.9.0" tabindex="0"><table>
    <caption>Diferencias implementadas respecto a la base 0.9.0</caption>
    <thead><tr><th scope="col">Área</th><th scope="col">VODKA 0.9.0 normal</th><th scope="col">LOW SPECS 0.9</th></tr></thead><tbody>
    <tr><th scope="row">Memoria RAM y commit</th><td>Políticas y límites generales de la base.</td><td>Ajusta las reservas y la caché de páginas según RAM física y margen de commit; limita crecimiento y usa histéresis para evitar cambios bruscos.</td></tr>
    <tr><th scope="row">Descripciones de texturas</th><td>Caché de formas sin el límite adicional de esta edición.</td><td>FIFO acotada a 4.096 descripciones, incluidas búsquedas negativas. Las texturas que siguen en uso conservan su referencia.</td></tr>
    <tr><th scope="row">Streaming y vistas</th><td>Validación y recuperación de la base.</td><td>Revalida el estado completo de los descriptores después de resolver bindings y reintenta vistas fallback cuando se intercambian handles de mips.</td></tr>
    <tr><th scope="row">Lecturas de constantes CBV</th><td>Ruta de promoción original.</td><td>Acota las lecturas al tamaño del descriptor y rellena el tramo necesario con ceros, conservando snapshots y el orden de escrituras GPU.</td></tr>
    <tr><th scope="row">DirectStorage</th><td>Staging y recuperación de cachés de la base.</td><td>Contabiliza intermediarios de descompresión en dos etapas, recupera copias opcionales antes de reintentar y reduce búsquedas y contención en colas compatibles.</td></tr>
    <tr><th scope="row">Pipelines y diagnóstico</th><td>Planificación y contadores originales.</td><td>Añade prioridades de precarga y telemetría opcional. El diagnóstico cuenta PSO retenidos, sin sumar como residentes los warmups descartados. Corregir un contador no aumenta FPS por sí solo.</td></tr>
    <tr><th scope="row">Caché de shaders</th><td>Formatos y validación de VODKA 0.9.0.</td><td>Conserva formatos y entradas de traducción compatibles; verifica hashes y manifiestos. Una nueva build puede renovar el manifiesto de arranque sin borrar toda la caché.</td></tr>
    <tr><th scope="row">Uso diario</th><td>Interfaz y ajustes upstream.</td><td>F10 en español, perfiles heredados, perfil sin FG y un inicio con novedades, ficha de hardware y 17 capturas de demostración.</td></tr>
    </tbody></table></div>
    <h3>Calidad gráfica y compatibilidad</h3>
    <p>Las correcciones del motor no cambian las fuentes de shaders ni recortan calidad gráfica automáticamente. Un perfil sí puede cambiar resolución, escalado, detalle o generación de frames: compara ambas versiones con los mismos ajustes. No se afirma ausencia de regresiones visuales sin probar una partida.</p>
  </details>
  <details><summary>FPS esperados: qué puede mejorar y qué falta medir</summary>
    <h3>Objetivo: menos tirones y un uso de memoria más predecible</h3>
    <p>Las mejoras buscan reducir trabajo repetido, presión de memoria y esperas durante la carga de texturas o pipelines. Su efecto podría verse primero en la regularidad de los frames y los tiempos de carga. Una escena limitada por la potencia de la GPU puede mantener el mismo promedio de FPS.</p>
    <p><strong>La ganancia de FPS frente a VODKA 0.9.0 normal todavía no está medida.</strong> No tenemos una comparación de partida que permita publicar un número o porcentaje esperado. La mejora puede ser nula y también pueden aparecer regresiones; los tests de código no miden rendimiento del juego.</p>
    <dl class="expected-metrics"><div><dt>Promedio de FPS</dt><dd>Pendiente de comparación A/B, sin estimación numérica.</dd></div><div><dt>1% low y p99 de frametime</dt><dd>Prioridad de la optimización: reducir caídas y picos; beneficio aún sin demostrar.</dd></div><div><dt>VRAM y RAM</dt><dd>Se acotan cachés y se adapta memoria recuperable. La cantidad física de VRAM no aumenta.</dd></div><div><dt>Meta de 30 FPS sin FG</dt><dd>Equivale a unos 33,3 ms por frame. El perfil limita a 30 FPS; no garantiza alcanzarlos ni sostenerlos.</dd></div></dl>
    <h3>Cómo se obtendrá una cifra fiable</h3>
    <p>Comparar VODKA 0.9.0 normal y LOW SPECS con el mismo juego compatible, hardware, driver, resolución, perfil y caché caliente. Desactivar Frame Generation y Frame Warp. Repetir escenas de tráfico, conducción, interiores, noche y lluvia; registrar promedio, 1% low, p99, memoria y estabilidad, con revisión visual separada. Los FPS del menú y los frames generados no cuentan como ganancia de renderizado real.</p>
  </details>
  <details class="performance-clip"><summary>Video de la edición personalizada · mejores muestras de FPS</summary>
    <p><strong>Grabación anterior: VODKA 0.9.0-rc.4 personalizado, con Frame Generation activado.</strong> El overlay indica DLSS 2x y resolución interna 736 × 416 hacia 1280 × 720. Estas capturas son picos seleccionados de una partida, no promedios ni una prueba de la compilación LOW SPECS 0.9 actual.</p>
    <div class="fps-crops"><figure><img data-fps-source="29s.webp" width="210" height="38" decoding="async" alt="37 FPS mostrados y 19 FPS reales"><figcaption>00:29,004 · 37 mostrados / 19 reales</figcaption></figure><figure><img data-fps-source="30s.webp" width="210" height="38" decoding="async" alt="36 FPS mostrados y 18 FPS reales"><figcaption>00:30,000 · 36 mostrados / 18 reales</figcaption></figure></div>
    <p>Solo se conserva el recorte del contador, sin el área exterior de juego. A los 29 s el overlay marca 53,6 ms reales y «VRAM is full», con 4,7 GB contabilizados frente a un presupuesto de 3,3 GB. Son lecturas de ese instante; no indican capacidad física ni un promedio de toda la sesión.</p>
    <p>En la muestra de 37,5 s aparecen 4,6 GB de RAM, 1,0 GB de memoria compartida y un 1% low móvil de 5 FPS. Las muestras de conducción de 87,5 y 100 s muestran 29/14 y 26/13 FPS mostrados/reales. Los 59 FPS del menú al final se excluyen del rendimiento de juego.</p>
    <p><strong>Esta grabación no demuestra 30 FPS reales sostenidos ni una mejora frente a VODKA normal.</strong> No contiene una comparación A/B, sesiones largas, noche, lluvia o interiores. El hardware exacto y el preset completo no se identifican en las muestras revisadas.</p>
  </details>
  <details><summary>Proyectos de origen y pruebas del código</summary>
    <h3>Créditos de las adaptaciones</h3>
    <ul><li><a href="https://github.com/skuza-oss/vodka">VODKA · skuza-oss y contribuyentes</a>: base completa 0.9.0, commit e71f45ab581e2a6e4562e3dd4413ee72a29add5b; traductor, rendering y optimizaciones ya existentes.</li>
    <li>LarpCity/larp: ascendencia del motor reconocida por VODKA; no se presenta como una nueva importación de esta edición.</li>
    <li><a href="https://github.com/recompdev/tequila">Tequila · recompdev</a>: referencia 0.5.2, commit 109f766b574ed70a5b62734f1cc83845d7c7177a. Adaptaciones selectivas de caché de texturas, DirectStorage, descriptores, CBV y contadores PSO; también partes compatibles de las colas y cachés de 0.5.1.</li>
    <li><a href="https://github.com/MiguelMfb/vodka-4GB-low-specs">MiguelMfb/vodka-4GB-low-specs</a>: perfiles, F10 en español, telemetría, políticas adaptativas y lanzador personalizado. Se conservan las licencias y atribuciones originales.</li></ul>
    <p>Los cambios Tequila e4d58639 y 8451a731, y partes de 8dc46000, se difieren o ya están cubiertos por mecanismos distintos de VODKA. No se cuentan como nuevas mejoras portadas. La auditoría del repositorio detalla cada decisión y commit reversible.</p>
    <h3>Resultados automáticos, separados del video</h3>
    <p>En la validación previa de la integración: GPU 2.480 pruebas correctas (80 omitidas), HLE/DirectStorage 695 (6 omitidas), overlay 47 y backend del lanzador 544 (11 omitidas). Integración de caché: cuatro invariantes y comprobación de hashes de reemplazos. Estas pruebas no ejecutan una partida ni certifican FPS.</p>
    <p>Para esta actualización: 402 pruebas frontend correctas, TypeScript/Vite y recorrido headless de las 17 capturas con carga diferida, Escape, foco y anchos de 820, 1040 y 1440 px. Las vistas de demostración usan datos ficticios; las dos capturas de FPS proceden del video del usuario. Los resultados de compilación y empaquetado de cada binario se registran en su archivo VALIDACION.</p>
  </details>
  <details><summary>Hardware objetivo · 4 GB / 6 GB VRAM y RAM desde 16 GB</summary>
    <p>Candidatas para evaluación: RTX 3050 Laptop de 4 o 6 GB, RTX 3050 Ti Laptop de 4 GB, RTX 3060 Laptop de 6 GB y RTX 4050 Laptop de 6 GB. Los modelos portátiles y de escritorio no son equivalentes. El TGP, la refrigeración, el driver y las funciones Direct3D 12 del modelo exacto importan.</p>
    <p>Referencia solicitada: MSI Thin 15 B13UC, Core i5-13420H, RTX 3050 Laptop de 4 GB y 16 GB de RAM. También se documentan configuraciones candidatas de Lenovo LOQ, IdeaPad Gaming 3 y Acer Nitro V. Ninguna lista de especificaciones sustituye una partida de validación.</p>
    <p>16 GB es la referencia de RAM. 24, 32, 48 o 64 GB pueden dar más margen de memoria física, pero no convierten una GPU de 4 GB en una de 6 u 8 GB. El procesador requiere x86-64-v3/AVX2. Las GPUs de 4 y 6 GB siguen siendo experimentales, por debajo de los 8 GB recomendados upstream.</p>
  </details></div>`
}
