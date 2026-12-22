# Importador de benchmarks y Performance Coach offline

Herramienta independiente en Python 3.11+ con biblioteca estándar. Lee CSV y JSON, no abre el motor, no captura datos, no cambia perfiles, afinidad o archivos del juego y no descarga ejecutables.

## Uso

Captura con una copia de PresentMon obtenida de su distribución oficial, con versión/hash documentados. Selecciona el proceso del motor, la swap chain del juego y una escena reproducible; excluye menús y calentamiento antes de exportar el CSV. No uses `--exclude_dropped` para estudiar todos los intervalos de presentación: eliminar filas puede sesgar la distribución. El importador no verifica por sí solo que una escena sea gameplay ni que la captura sea continua.

Documentación oficial del esquema y opciones: [PresentMon Console Application](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md). No se incorpora código de PresentMon ni se ejecuta su binario desde esta herramienta.

1. Copia `metadata.example.json` fuera del repositorio y completa condiciones, Build ID y `gameplay` según la prueba real. Confirma FG y Frame Warp como `"off"` solo si estaban desactivados durante toda la captura.
2. Analiza cada captura:

```powershell
python -I -B scripts/performance/benchmark.py analyze captura.csv --metadata condiciones.json --process-id 1234 --swap-chain 0x123 --json-out resultado.json --csv-out resultado.csv
python -I -B scripts/performance/benchmark.py compare control.json candidato.json --json-out comparacion.json --csv-out comparacion.csv
python -B -m unittest discover -s scripts/performance -p 'test_*.py'
```

Los selectores filtran valores exactos tal como figuran en el CSV. Sin ellos se rechazan capturas que mezclen proceso, aplicación o swap chain. Las rutas de entrada no se escriben en los informes. Los resultados pueden contener las condiciones que hayas suministrado; no subas datos privados.

## Métricas y límites

Se aceptan `MsBetweenPresents`, su variante antigua `msBetweenPresents`, `CPUFrameTime` de CSV 2.x y `MsBetweenAppStart`. `--frame-column` permite elegir si existe más de una. Son intervalos de la aplicación, no duraciones GPU ni tiempo en pantalla; no se deducen FPS mostrados/generados. El esquema actual y los antiguos difieren: un esquema no reconocido se rechaza, no se adivina una columna.

- FPS = número de intervalos válidos / suma de sus duraciones. No se promedian FPS instantáneos.
- 1% y 0,1% low = 1000 / media de los intervalos más lentos, tomando `ceil(N × fracción)`, mínimo uno. No equivalen al inverso de p99/p99,9. Capturas cortas generan lows poco representativos.
- P95/P99 usan interpolación lineal en la posición `(N−1) × p` de los intervalos ordenados.
- Se cuentan frames estrictamente por encima de `1000/30 ms` y 50 ms. Se informan fracción de frames y fracción de tiempo: son medidas diferentes.
- Valores ausentes, cero, negativos y no finitos se excluyen con contador explícito; si se excluyó alguno no se permite la etiqueta de FPS nativos. No se recortan picos válidos.
- La elegibilidad de FPS nativos requiere metadata explícita FG OFF, Frame Warp OFF y gameplay, sin filas inválidas. Si hay `FrameType`, solo se reconoce conservadoramente `Application`; cualquier otra etiqueta bloquea esa conclusión. La ausencia de FrameType no demuestra FG OFF: se confía en la declaración del operador. FG activado/desconocido deja `native_fps = null`; no se divide por dos.
- La suma de intervalos es el tiempo representado por las muestras, no una duración de sesión verificada independientemente. CSV, metadata e informe quedan vinculados por SHA-256 del CSV.

La comparación solo calcula deltas si coinciden las once condiciones completas del ejemplo, ambas capturas son elegibles y usan la misma columna. No modifica ajustes para hacerlas coincidir. Un par de capturas no acredita una ganancia: repetir recorridos y revisar calidad visual y estabilidad por separado. Picos seleccionados de un contador no sirven como entrada de un benchmark.

## Telemetría y recomendaciones

Opcionalmente completa `telemetry` con mediciones correlacionadas de la misma ventana: `local_usage_bytes`, `local_budget_bytes`, `ram_used_bytes`, `ram_total_bytes`, `gpu_utilization_percent`, `busiest_logical_processor_percent` y `thermal_throttle_active` (booleano explícito del sensor). Son datos aportados, no sensores implementados aquí. No se equipara uso local/presupuesto con capacidad física de VRAM y no se suma memoria compartida como VRAM adicional.

El coach informa señales y la métrica que las respalda. Utilización alta no prueba un cuello de botella, temperatura alta no demuestra throttling y un sensor ausente permanece desconocido. No predice porcentajes de mejora ni aplica cambios. JSON conserva campos adicionales de telemetría sin interpretarlos.

Cada archivo de salida se reemplaza atómicamente mediante temporal en la misma carpeta, `fsync` y `os.replace`; JSON+CSV no constituyen una transacción conjunta. Se protegen las entradas frente a sobreescritura. Los tests usan datos sintéticos, no resultados de juego.

Código original para VODKA LOW SPECS, GPL-3.0-or-later, sin dependencia de runtime adicional a Python.
