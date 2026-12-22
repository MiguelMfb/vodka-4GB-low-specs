# VODKA LOW SPECS 0.9 para Windows y RTX 3050 4 GB

[![Descargas del EXE VODKA LOW SPECS 0.9](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/v0.9-low-specs-ui.1/VODKA-LOW-SPECS-0.9.exe?label=EXE%20LOW%20SPECS%200.9&color=blue)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v0.9-low-specs-ui.1)
[![Descargas totales de archivos](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/total?label=Descargas%20de%20archivos&color=green)](docs/DESCARGAS.md)

**VODKA LOW SPECS 0.9** es una edición comunitaria de VODKA 0.9.0 para Windows x64, Rust y DirectX 12, con ajustes de memoria gráfica y correcciones seleccionadas de Tequila 0.5.2. Mantenida por MiguelMfb bajo GPL-3.0-or-later.

**[Descargar el EXE VODKA LOW SPECS 0.9](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9-low-specs-ui.1/VODKA-LOW-SPECS-0.9.exe)** · [Release RC1](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v0.9-low-specs-ui.1) · [Motor completo y compilación](https://github.com/MiguelMfb/vodka-4GB-low-specs/tree/engine/msi-v090-tequila052) · [Verificación de hashes](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9-low-specs-ui.1/SHA256SUMS-0.9.txt)

La publicación es una release normal de GitHub; **LOW SPECS 0.9 sigue siendo experimental para jugar**. La versión técnica interna 5.0.0-rc.1 se conserva por compatibilidad. El video anterior RC4 con FG se documenta por separado: no valida la nueva build ni demuestra 30 FPS reales sostenidos. No incluye el juego. Los 4/6 GB de VRAM son un objetivo por debajo de los 8 GB recomendados upstream.

## Descargar, preparar y jugar

1. Descarga el EXE y compara su SHA-256 con `SHA256SUMS-0.9.txt` de la misma release.
2. Abre el EXE cuando quieras instalarlo. LOW SPECS 0.9 usa una carpeta separada y conserva las rutas de datos y caché al migrar una instalación anterior.
3. Elige tu carpeta del juego y revisa los componentes recomendados en Sistema.
4. Para evaluar FPS reales, selecciona **LOW SPECS 0.9 - 30 FPS sin FG**, prepara shaders y desactiva Frame Generation. El límite de 30 FPS no garantiza alcanzarlos.
5. F10 abre los ajustes en español dentro del juego.

## Código y documentación

Esta rama `main` contiene la portada y los archivos históricos de MSI 4.1. **El motor completo y compilable está en [engine/msi-v090-tequila052](https://github.com/MiguelMfb/vodka-4GB-low-specs/tree/engine/msi-v090-tequila052)**; no hace falta aplicar parches a una copia externa.

- [Instrucciones de compilación](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/README.md).
- [Optimizaciones y procedencia](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/docs/MSI-TEQUILA-AUDIT.md).
- [Validación del binario publicado](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/v0.9-low-specs-ui.1/VALIDACION-0.9.txt) y [limitaciones](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/docs/MSI-VALIDACION.md).
- [Caché de shaders](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/docs/MSI-CACHE.md), [FAQ](docs/FAQ.md) y [estadísticas de descargas](docs/DESCARGAS.md).
- [Guía histórica MSI 4.1](docs/MSI-4.1-README.md), [licencia](LICENSE) y [atribuciones](https://github.com/MiguelMfb/vodka-4GB-low-specs/blob/engine/msi-v090-tequila052/ATTRIBUTION.md).
- [English project facts and source index](llms.txt).

Los contadores reflejan descargas de archivos, no personas únicas. Incluyen repeticiones y comprobaciones. No se añade seguimiento al programa.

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

## Hardware objetivo: 4 GB / 6 GB VRAM, 16 GB RAM o más

[GPU portátiles, equipos, CPU y RAM: candidatos y límites](docs/HARDWARE.md). RTX 3050/3050 Ti/3060/4050 Laptop; ejemplos documentados y estado experimental, sin garantías de FPS.

[Qué cambia frente a VODKA 0.9.0 normal y qué rendimiento falta medir](docs/DIFERENCIAS-0.9.md).

[Video de la edición personalizada RC4: capturas del contador, FG activado y límites de los resultados](docs/PRUEBA-VIDEO.md).
