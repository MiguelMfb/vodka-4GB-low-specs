# Validación del candidato MSI V5

## Alcance

Candidato experimental, no estable. El equipo de trabajo no tiene copia del juego. No se han medido FPS reales, 1% low, p99, sesiones prolongadas, tráfico, conducción, interiores, noche ni lluvia. No se afirma alcanzar 30 FPS ni ausencia de regresiones gráficas. El perfil FG OFF fija ajustes reproducibles; un cap no prueba rendimiento.

El hardware detectado localmente incluye RTX 3050 Laptop de 4 GB, Ryzen 5 7535HS y Radeon 660M. No corresponde al i5-13420H objetivo; no se extrapolan resultados. La revisión de código cubre las rutas compartidas de GPU, pero no reemplaza pruebas del driver en el equipo MSI solicitado.

## Verificación reproducible

- `cargo check --locked -p larp-gpu -p larp-hle`: superado con Rust 1.98.1/MSVC.
- `pnpm test` en launcher: 400 pruebas superadas.
- `pnpm run build`: TypeScript y Vite superados. CSS 145,98 → 125,42 KB; JS principal 406,85 → 407,22 KB. Locales se cargan aparte. No hay una medición comparativa de RAM; el ahorro de CSS no equivale a ahorro demostrado de RAM.
- El resto de tests nativos, empaquetado, IDs y SHA-256 se registran en las notas y archivos de validación de la prerelease, ligados al commit compilado. No se da por superado un test simplemente por estar listado aquí.
- Revisión independiente de Shape, descriptores y CBV: sin hallazgos bloqueantes de fuente. Concurrencia y representación visual reales pendientes.

## Validación necesaria antes de estable

Comparar RC4 MSI conocido funcional y candidato con mismos archivos del juego, escena, save, perfil, driver y alimentación. Tres repeticiones alternadas de 3–5 minutos, warm-up equivalente y FG/Frame Warp desactivados. Mantener cachés reales; pruebas cold solo en copias aisladas.

Registrar FPS de frames reales, promedio, 1% low (1000 / media del 1% de intervalos más lentos), p99 de frametime, hitches por minuto, VRAM dedicada, RAM compartida, RAM física/commit, carga y fallos. Excluir menú y frames generados. Añadir sesiones largas y capturas visuales separadas, con tráfico, conducción rápida, interiores, noche, lluvia y cambios de zona. Rechazar mejoras que omitan rendering o reduzcan calidad sin explicar.

Verificar F10/español, perfiles, mandos/teclado, DLSS/XeSS, preparación Full y reinicio warm, hashes/manifiestos y rollback. No reemplazar main ni publicar estable hasta resolver estas pruebas. La publicación solicitada sin juego se identifica expresamente como prerelease.
