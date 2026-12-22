# RC2: herramientas para RTX Laptop 4/6 GB e Intel híbrido

Este candidato incorpora herramientas independientes; **no cambia por defecto la planificación, resolución, texturas, presupuestos ni afinidad del motor**. Objetivo solicitado: MSI Thin 15 B13UC, i5-13420H, RTX 3050 Laptop 4 GB y 16 GB RAM. El equipo de compilación es distinto: Ryzen 5 7535HS. Sin juego en este PC, las pruebas físicas se harán después.

## Perfiles optativos y reversibles

`scripts/performance_profiles.py` exporta cuatro perfiles a una carpeta nueva a partir de un perfil JSON independiente (no launcher-config.json):

```powershell
python scripts/performance_profiles.py --base "profiles/MSI V5 - 30 FPS sin FG.json" --out perfiles-evaluacion
```

- LOW SPEC 4GB: escalado Performance, límite 30, FG y Frame Warp OFF.
- BALANCED: escalado Balanced, límite 30, FG y Frame Warp OFF.
- QUALITY: escalado Quality, límite 30, FG y Frame Warp OFF.
- CUSTOM: copia íntegra de opciones del perfil base, cambiando solo el nombre.

Conservan resolución, texturas, iluminación, sombras y controles del archivo de entrada. Los nombres expresan modos de escalado, no certificación de calidad ni que vayan a alcanzar el límite. No se importan ni activan solos. Una carpeta de salida existente se rechaza. Mantén el original para volver atrás.

## Experimento Beddie sin cambiar el motor

`scripts/performance_experiment.py` permite comparar el comportamiento existente de traducción de listas con su alternativa inline. No copia la implementación de Beddie ni cambia la opción por defecto de VODKA.

```powershell
python scripts/performance_experiment.py --mode control -- RUTA/vodka.exe run RUTA/juego.exe --execute
python scripts/performance_experiment.py --mode inline -- RUTA/vodka.exe run RUTA/juego.exe --execute
```

Los comandos se ejecutan solo si los invocas. Usa las mismas opciones, datos, configuración y caché que en tu ejecución habitual; una orden CLI sin ellas no reproduce necesariamente tu perfil del launcher. El modo control conserva el entorno recibido; inline cambia únicamente `LARP_DEFER_LISTS=0` en el proceso hijo. No uses el launcher como proceso hijo: este sanea variables administradas. No modifica variables globales, archivos ni afinidad. Es una hipótesis A/B, no una mejora garantizada: puede empeorar el promedio o los tirones.

## Diagnóstico y benchmarking

Consultar `scripts/diagnostics/README.md` y `scripts/performance/README.md`. Los campos sin sensor o evidencia se registran como no disponibles. La memoria compartida no sustituye a la VRAM física y un presupuesto DXGI no equivale a capacidad.

El uso total de CPU no basta para descartar un cuello de botella por hilo. Una caída de frecuencia no demuestra thermal throttling: hacen falta indicadores térmicos fiables. Las herramientas no activan afinidades ni cambian el plan energético. No garantizan que un E-core sea peor que un P-core para un trabajo determinado.

Los cambios de herramientas y el instalador del RC2 no tocan shaders, formatos, claves ni el driver cache. Se reutilizan motor y launcher de 146a7d046f03f36c6fa688ec8603537f51c94f67 con su Build ID original; no se recompilan innecesariamente. Cambios posteriores del usuario en driver, hardware o gráficos aún pueden requerir creación de PSO o entradas nuevas: no se promete que nunca compile nada durante una partida.
