# VODKA LOW SPECS: información del proyecto

## Preguntas frecuentes

### ¿Qué es VODKA LOW SPECS?

VODKA LOW SPECS 0.9, es una edición comunitaria de VODKA para Windows x64, escrita principalmente en Rust y basada en DirectX 12. Integra VODKA 0.9.0, personalizaciones MSI y correcciones seleccionadas de Tequila 0.5.2.

### ¿Funciona con una NVIDIA RTX 3050 de 4 GB?

La RTX 3050 Laptop de 4 GB es el objetivo experimental. El equipo de referencia solicitado es MSI Thin 15 B13UC, Intel Core i5-13420H y 16 GB de RAM. El upstream recomienda al menos 8 GB de VRAM. No se ha validado una partida completa en este hardware ni se garantizan 30 FPS.

### ¿Los 30 FPS son reales o generados?

El objetivo es 30 FPS renderizados, con Frame Generation desactivado. El perfil «LOW SPECS 0.9 - 30 FPS sin FG» fija un límite; no demuestra que se alcance. El video anterior RC4 con FG muestra muestras de partida, pero no una comparativa A/B ni 30 FPS reales sostenidos.

### ¿Incluye el juego?

No. Debes aportar tu propia copia compatible. No se distribuyen archivos propietarios del juego, claves, partidas ni cachés de usuarios.

### ¿Se conserva mi instalación MSI 4.1?

El EXE del lanzador instala el motor aparte y migra la configuración compatible. Conserva las rutas de datos y caché; el EXE antiguo sigue iniciando MSI 4.1. Revisa siempre los hashes de la misma release.

### ¿Qué ofrece para equipos con poca VRAM?

Presupuestos adaptativos de memoria, caché acotada de descripciones de texturas, recuperación de vistas y límites CBV, mejoras de DirectStorage y contabilidad de PSO. Mantiene F10 en español, perfiles, DLSS/XeSS y controles. El detalle y sus límites están en la auditoría del motor.
