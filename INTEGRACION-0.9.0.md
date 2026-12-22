# MSI 4.1 — VODKA 0.9.0 + Tequila 0.5.2 (experimental)

Esta rama prepara la migración a un repositorio con el motor completo. No es una release funcional certificada. La rama main, las releases y los perfiles originales quedan intactos.

## Referencias y licencias

- MSI original: MiguelMfb/vodka-4GB-low-specs@d3381cddb1685fe19e293ee4178d733bdc835dd9.
- VODKA RC4: skuza-oss/vodka@2c103816123d2fb1e4d79acba11674e3e5d9d4dc.
- VODKA 0.9.0 estable: skuza-oss/vodka@e71f45ab581e2a6e4562e3dd4413ee72a29add5b. [27 commits / 94 archivos](https://github.com/skuza-oss/vodka/compare/v0.9.0-rc.4...v0.9.0).
- Tequila 0.5.2: recompdev/tequila@109f766b574ed70a5b62734f1cc83845d7c7177a. [15 commits / 42 archivos desde 0.5.1](https://github.com/recompdev/tequila/compare/v0.5.1...v0.5.2). Revisar además el historial anterior y patch-id para no duplicar cambios compartidos.
- VODKA y Tequila tienen el mismo archivo LICENSE GPLv3 (Git blob f288702d2fa16d3cdf0035b15a9fcbc552cd88e7). Mantener licencias, avisos y atribuciones originales, incluidos los componentes de terceros. No incluir datos del juego ni redistribuir sus archivos.

## Preparación realizada

Se leyeron los 14 archivos del repositorio MSI. Su parche de 1620 líneas afecta 16 archivos fuente. Se reconstruyeron las versiones exactas de los archivos afectados de RC4 y 0.9.0 mediante blobs verificados; el parche original pasa git apply --check sobre RC4. El merge sobre la versión estable resolvió automáticamente 14 archivos y tuvo 2 conflictos:
- host.rs: integrar las estadísticas de recuperación de frame batches de VODKA y preservar la limitación de logs MSI; conservar el registro cuando haya recuperaciones/esperas.
- settings/draw.rs: mantener la semántica de distinguir meta de VRAM y límite DXGI, incluido el fallback de meta cero, y el texto del F10 en español. Ajustar el test de anchura.

El archivo msi-4.1-v090.patch se verificó aplicándolo a una reconstrucción limpia de los archivos fuente afectados; el árbol reconstruido coincide exactamente con la resolución. Mantiene los 16 archivos, presupuestos automáticos, controles MSI, telemetría CSV, prioridades de pipeline y localización. No se han validado las cadenas nuevas de todos los menús, el compilador, el enlace ni la ejecución. 

tequila-0.5.2-shape-cache.patch adapta el commit de recompdev [0f20cf2f](https://github.com/recompdev/tequila/commit/0f20cf2f1f34d1109984d48d7e28a13db1862260) a la versión anterior de Shape de VODKA. Es independiente, opcional y aplicable al texevents.rs exacto de VODKA 0.9.0: caché FIFO de 4096 descripciones, incluidas negativas, conserva Arc de texturas vivas, resuelve carreras de inserción y libera fuera del mutex. Añade test de churn. No cambia shaders ni límites de mips. No se ha ejecutado el test; no se garantiza mejora de FPS o uso de VRAM.

## Pasos para importar el motor completo

Desde una copia local LIMPIA del repositorio, en Git Bash (Windows), hacer checkout de esta rama y ejecutar:

    bash importar-motor.sh

El script verifica la referencia exacta, conserva el historial de MSI y añade el árbol de VODKA como base de una nueva rama local engine/msi-v090-tequila052. Conserva README de ambos proyectos, perfiles y presets; aplica MSI como un commit y Tequila como otro. No hace push, no cambia main, no toca la instalación del juego ni compila. Si falla, detenerse, no aplicar con --reject ni forzar. Revisar el resultado antes de publicar. Para no aplicar todavía Tequila: MSI_SKIP_TEQUILA=1 bash importar-motor.sh.

## Orden de auditoría restante (no copiar módulos enteros)

| Donante | Función | Acción |
|---|---|---|
| VODKA b968b0ac, 759ffd0a | DXCache y manifiestos warm | Heredados, medir cache hit y arranque en frío/caliente; verificar identidad de shaders |
| VODKA 7ed0c866, fd610c0d, efeaa2a5 | zlib, recuperación de lotes, reserva FG | Heredados, no deshacer guardas de memoria |
| VODKA 7e9185a3, aaca4bfe | Evitar esperas de heaps y pacing con FG | Heredados; FG OFF principal |
| VODKA 7de8424a, f00685be, 951d0324 | Iluminación, reflejos, opciones visuales | Heredados; probar noche/cristales/agua, sin activar efectos costosos automáticamente |
| Tequila 0f20cf2f | Shape cache acotada | Parche aislado preparado; primero test |
| Tequila e4d58639 | Mantenimiento de cold mips incluso con negativas / recortes DXGI | Prioridad alta: aislar deadline; no trasladar el incremento de presupuesto para tarjetas grandes |
| Tequila 5f62b8b3 | DirectStorage inflates y reclamación | Prioridad alta: estudiar compatibilidad con reservas y límites MSI/VODKA; no restaurar disk store ni duplicar buffers |
| Tequila 80ebc6ce, 24d09388, bf175f3e, 8451a731 | Validación de staged descriptors, CBV, mip handles y vistas | Dependencias cruzadas; comparar con draw/stage/msi views; adaptar por unidad y probar concurrencia |
| Tequila 4c2fc50d, 702ab489, fd7a1c79 | Readbacks y alias/tile offsets | Corregir por separado con tests de límites, huecos y datos intactos |
| Tequila 8dc46000, e62f0c21 | Telemetría de memoria/PSO/overlay | Integrar sin doble contabilidad ni romper CSV/F10 |
| Tequila b46acf27, 6e6c3fdf | Handoff de iluminación y shader sombras | Posponer: VODKA tiene otro arreglo de iluminación; cualquier modificación de shader requiere evaluar invalidación |
| Tequila 109f766b | Versionado | No sustituir identificación MSI ni changelog base |

Auditar también allocator reaper, work-stealing, QoS y copy memo de Tequila 0.5.1; buscar su equivalente upstream antes de aplicar. Ya hay límites MSI de RAM física/commit y cachés: no añadir una segunda política incompatible.

## Puertas de validación

1. Crear respaldo de la build conocida buena, configuración y caches (sin compartir datos del juego). No sobrescribirla. Registrar commit, hardware, driver, power mode y ajustes.
2. Consultar AGENTS.md, Cargo.toml, rust-toolchain.toml, .cargo/config.toml y los workflows del upstream; usar el target Windows y toolchain documentados, las mismas dependencias y features. Ejecutar cargo check --locked y tests de los paquetes afectados usando el target correcto; incluir pruebas de pager, shape cache, menú/localización, telemetría, pipeline y overlay. Compilar y empaquetar conforme a upstream; no distribuir ejecutable sin prueba. Ajustar comandos según el workspace real.
3. Separar A/B: MSI RC4 validada vs VODKA estable + MSI vs VODKA estable + MSI + shape cache, luego un commit de Tequila cada vez. Mismos save/escena/ruta, resolución y escalado, FG OFF para medir FPS reales. Comparar 3 repeticiones de 3-5 minutos por escena con warm cache; una prueba cold separada. Registrar promedio, 1% low, p95/p99 de frametime, hitches, VRAM dedicada, shared RAM, commit, paging, tiempos de carga y PSO hits. Incluir tráfico, interiores, noche/lluvia, cambios de zona y retorno al menú. 
4. No modificar shaders ni borrar cachés por defecto. Verificar hashes/identidades y validez; si el upstream ya cambió una clave, documentar y reconstruir únicamente lo requerido, usando copia aparte. No prometer reutilización si cambió la compatibilidad.
5. No reducir calidad automáticamente. Probar ausencia de destellos, mips ausentes, paredes/texturas faltantes, crash, device removed, sonido/controles y F10. Comprobar perfiles y strings nuevos.
6. Objetivo RTX 3050 4 GB / i5-13420H / 16 GB: 30 FPS reales sostenidos (33.3 ms), sin FG. No declarar victoria con menú, FPS generados o promedio aislado; rechazar regresiones de p99/estabilidad/calidad. Mantener rollback por commit y flag experimental cuando corresponda.
7. Publicar rama engine solamente tras compilar y revisar el árbol; solicitar aprobación antes de reemplazar main o releases. Mantener la versión original accesible mediante tag o rama de respaldo.

