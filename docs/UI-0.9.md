# Inicio de VODKA LOW SPECS 0.9

Nombre visible: VODKA LOW SPECS 0.9. Subtítulo: 6 GB – 4 GB VRAM SPECS. Se conservan los identificadores técnicos de perfiles/rutas MSI de versiones anteriores para preservar migración y datos; no son el nombre comercial actual.

Inicio accesible después de configurar: novedades, acceso a ajustes y revisión del equipo, ficha de hardware objetivo y galería manual de 17 vistas. Sin animación automática ni temporizadores nuevos. Imágenes WebP locales, sin peticiones remotas. Todas están marcadas como demostración y muestran fixtures, no una partida real.

Verificación: 402 tests frontend, TypeScript/Vite, prueba headless de las 17 imágenes, carga diferida/liberación, ampliación, Escape, retorno de foco y ausencia de overflow a 820/1040/1440 px. No se abrió el lanzador nativo ni el juego. No se midió RAM real o FPS. La matriz HARDWARE.md enlaza especificaciones de fabricantes y separa candidatos de hardware validado.

Reproducción en launcher/capture/README.md. Los binarios de releases anteriores conservan su marca anterior; un cambio en fuentes no modifica esos ejecutables publicados.

El instalador 0.9 usa LOW-SPECS-0.9 aparte; detecta configuración de MSI-V5 cuando existe, o MSI-4.1 como fallback. No reemplaza un payload anterior con hashes distintos.

El inicio documenta ocho diferencias frente a 0.9.0 normal y separa cambios implementados de beneficios de rendimiento todavía no medidos. No publica estimaciones de FPS sin una comparación A/B real.

El inicio también identifica VODKA/LarpCity/Tequila/MiguelMfb y sus aportaciones, resultados de tests y dos recortes del contador del video RC4 con FG. Los recortes son picos seleccionados con FPS reales visibles y carga diferida; no son una comparativa del motor actual. Véase PRUEBA-VIDEO.md.
