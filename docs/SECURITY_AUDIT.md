# Seguridad y alcance de RC2

Herramientas de diagnóstico/benchmarking optativas, inspeccionables y con exportación local. No desactivan Defender, crean exclusiones, cambian energía, afinidad, firmware o drivers. No se ejecutó ningún instalador del donante. No se importan su actualizador, bloqueo de overlays o código de procedencia no resuelta.

El wrapper de planificación lanza únicamente la orden explícita del usuario mediante argumentos separados, sin shell; transmite el código de salida y modifica el entorno solo en el hijo. Nunca usar órdenes de fuentes desconocidas. La exportación de perfiles rechaza configuraciones del lanzador y carpetas de salida existentes.

El instalador RC2 reutiliza validación de SHA-256 de payload/entradas y rechazos de traversal, corrupción y reemplazo destructivo. Instala aparte; la actualización no sobreescribe ejecutables de una instalación anterior. Los binarios distribuidos son comunitarios, sin firma digital; SHA-256 acredita integridad frente al manifiesto, no identidad de autor por sí solo.

No se incluyen juego, claves, audio, saves, cachés ni datos personales. Diagnósticos del usuario pueden contener PID, nombres de procesos o metadatos de su equipo; revísalos antes de compartirlos. No se suben automáticamente.

No es una auditoría de seguridad exhaustiva de todas las dependencias upstream. Los tests y hashes no certifican ausencia de vulnerabilidades ni estabilidad en partida.
