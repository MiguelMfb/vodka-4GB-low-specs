# RC2: resultados observados y pruebas pendientes

## Verificado en este PC

- Base Git limpia al iniciar: 1554bdcbaac2a6b82b7beaae52aec86bc9c7696f. Donante fijado: 29333c13af363c0f88dd4cb9842a3fbac313a861.
- Frontend previo a cambios: **402 tests correctos**. No se modificó la UI del runtime en RC2.
- Perfiles y experimento de proceso hijo: **3 tests correctos**.
- Monitor independiente: **6 tests correctos**; dos muestras reales Windows con exportación JSON/CSV, sin juego. Topología, tiempos CPU, RAM/commit y DXGI consultados. El equipo local no es el Intel objetivo.
- Importador y coach: **18 tests correctos**, con datos sintéticos; fórmulas, colisiones de streams, metadatos incompletos, FG desconocido/activado, escritura atómica y comparación inválida.
- Suite de empaquetado con fixtures: correcta.
- Inventario de caché: correcto, SHA256 757f4ac078000ad715f83d6fa9d64771a548434b11a7c4fb0f7899978e6d57b2; grafo del traductor igual al estable.
- `shipped_replacements` sobre el paquete real reutilizado: **1 test correcto**.

El instalador RC2 se compila y ejecuta con `--selftest` y `--verificar` antes de distribuirlo. Estas rutas no abren ventanas ni el juego; verifican fixtures, conservación de configuración/caché, migración, contenido y hashes. El manifiesto externo de la release documenta el resultado final y SHA256 de cada artefacto.

## No medido

No hay juego en este PC y el usuario probará después. FPS, 1% low, 0,1% low, P95/P99 en partida, VRAM del juego, temperaturas, consumo y sesiones largas de este candidato están **pendientes**. Los valores de tests/smoke no son rendimiento de juego.

El monitor DXGI es otro proceso: su CurrentUsage no mide al juego. La herramienta deja sensores no implementados como null (temperatura, frecuencia efectiva, throttling y utilización GPU). La clasificación de CPU es relativa según EfficiencyClass, no una certificación de P/E físicos Intel. La comparación de planificación no modifica afinidad ni atribuye carga a una clase sin evidencia.

El analizador no captura PresentMon automáticamente: importa CSV oficiales que el usuario aporta, con condiciones explícitas. No transforma FPS con FG en FPS nativos dividiendo por dos. El coach expresa señales de presión, no causalidad ni mejoras porcentuales previstas. No se implementó monitor NVML en este RC.

## Procedimiento para la prueba posterior

1. Conserva tu instalación y perfil de control. Revisa el README del toolkit y su metadata.example.json; registra driver, energía, configuración gráfica completa, resolución, escena, estado de caché y herramienta de captura.
2. Usa la misma build del motor para control/inline, cambiando solo LARP_DEFER_LISTS. FG/Frame Warp OFF para FPS reales. Calienta una vez sin borrar cachés y registra un warm restart separado.
3. Captura sin incluir menús. Repite al menos tres recorridos de cada condición en orden alternado. Guarda todas las muestras válidas, no solo las mejores.
4. Analiza CSV con scripts/performance/benchmark.py y compara informes con condiciones equivalentes. Incluye intervalos perdidos/inválidos y no oculte tirones recortando picos.
5. Revisa visualmente tráfico, conducción, interiores, noche, lluvia y sesiones prolongadas; separa una captura visual del recorrido puntuado. Verifica F10, controles, DLSS/XeSS, perfiles y superposiciones.
6. Si inline empeora o causa fallos, vuelve al modo control: no hay cambios persistentes que deshacer. No cambies defaults ni promuevas RC2 como mejora de FPS hasta obtener esa evidencia.

Los dos recortes históricos RC4 con FG en el README no son control numérico de este experimento. Las medidas ajenas citadas por Beddie no se anuncian como resultados nuestros.
