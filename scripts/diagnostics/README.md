# Diagnóstico opcional de Windows x64

Herramienta independiente, Python 3.11+ x64, sin paquetes externos. No inicia el juego ni el lanzador, no cambia afinidad, prioridades, energía, perfiles, registro, antivirus o caché de shaders. Las consultas abren identificadores de solo lectura. Los resultados pueden identificar adaptadores y PID/hilos; no los publiques sin revisarlos.

```powershell
python scripts/diagnostics/hardware_monitor.py --samples 30 --interval 1 --output "$env:TEMP\vodka-diag-001"
# Para observar hilos de un proceso ya abierto, añade --process-id NUMERO.
python -m unittest discover -s scripts/diagnostics -p test_*.py -v
```

El prefijo debe ser nuevo. Exporta `.json` con topología, muestras, hilos y adaptadores; `.csv` con las series de CPU, RAM y memoria DXGI. Cada archivo se publica completo mediante enlace exclusivo en el mismo volumen; nunca sobrescribe resultados anteriores. Si falla el segundo archivo, el primero permanece para revisión; el par no constituye una transacción indivisible. Se necesita un sistema de archivos que permita hard links (por ejemplo NTFS). Tiempo máximo de espera por muestra: 60 s; Ctrl+C detiene el muestreo.

## Qué significan las mediciones

- **CPU:** diferencia de `GetSystemTimes`, descontando idle del kernel; en equipos con varios grupos cubre el grupo primario de este hilo, no necesariamente todos los procesadores. No es IPC ni rendimiento normalizado por frecuencia.
- **Topología:** `GetSystemCpuSetInformation`, respetando tamaños variables y grupos. En hardware heterogéneo las clases numéricas mayores indican procesadores más rápidos/menos eficientes. Etiqueta clases relativas; no presupone que cualquier CPU sea Intel o que los valores absolutos correspondan universalmente a P/E. En un i5 híbrido sirven para distinguir las clases que presenta Windows; la prueba real de Intel queda pendiente.
- **Hilos del PID elegido:** diferencia de tiempo de kernel+usuario por hilo y tiempo de pared. Un CPU lógico ocupado todo el intervalo equivale al 100%. Solo se incluyen hilos legibles presentes en ambos extremos; los que nacen/terminan entre muestras pueden faltar. No muestra en qué core se ejecutaron y una media alta no demuestra por sí sola el cuello de botella. La hora de creación evita mezclar IDs de hilo reciclados. Un PID incorrecto, terminado o sin acceso puede producir una lista vacía.
- **RAM:** `GetPerformanceInfo`, con tamaño de página para convertir a bytes: física total/disponible y commit total/límite. Commit no equivale a RAM residente.
- **GPU física y memoria compartida:** `IDXGIAdapter1::GetDesc1` da capacidad dedicada y capacidad compartida, no uso. Esta última es un límite/capacidad, no VRAM extra. Se enumeran todos los adaptadores, incluido software, con su bandera.
- **Presupuesto y uso local/no local DXGI:** `IDXGIAdapter3::QueryVideoMemoryInfo` devuelve **el uso y presupuesto DEL PROCESO DE DIAGNÓSTICO**, no del juego ni del adaptador completo. Se etiqueta ese alcance en JSON y CSV. Consultar desde fuera de `vodka.exe` no permite atribuir sus números al juego. Para presión real del motor se requieren sus propios contadores DXGI o telemetría por PID proporcionada por Windows. Las series permiten observar variación del ámbito consultado, no certificar evicciones o residencia de otro proceso.
- **Temperatura, throttling, frecuencia efectiva y uso GPU:** `null`, explícitamente no disponibles. El programa no convierte `CurrentClockSpeed`, parking o uso alto en una falsa medición de temperatura/throttling. No incorpora un driver ni administra NVML. Una extensión futura podría cargar NVML oficial opcionalmente para sensores GPU soportados; no todas las métricas estarán disponibles en WDDM.

## Validación

Seis tests unitarios: semántica de idle, contador de hilo, clasificación relativa, registros variables/desconocidos/corruptos, preservación de archivos y CSV con sensores ausentes. Smoke local de dos muestras en Windows sobre Ryzen 5 7535HS/RTX 3050 Laptop, sin juego y sin GUI: API de topología, CPU, memoria y DXGI ejecutadas correctamente. No prueba de juego, de Intel híbrido, de cargas prolongadas o de rendimiento del monitor. El muestreo añade trabajo y debe compararse con y sin monitor antes de usarlo en una medición formal.

## Fuentes oficiales

- [CPU sets y EfficiencyClass](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-system_cpu_set_information).
- [GetSystemTimes e inclusión de idle](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes).
- [GetThreadTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getthreadtimes).
- [GetPerformanceInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getperformanceinfo).
- [GetDesc1](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiadapter1-getdesc1).
- [QueryVideoMemoryInfo: presupuesto y uso por proceso](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo).

Implementación propia en la licencia del repositorio. No se importa código Beddie ni ninguna dependencia binaria.
