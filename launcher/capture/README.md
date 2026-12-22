# Capturas de demostración reproducibles

Esta página importa los componentes reales del lanzador, no main.ts. Usa mockIPC y datos sintéticos de perfil/hardware/rutas; no ejecuta procesos nativos ni toca archivos del usuario. Las pantallas de benchmark no contienen resultados inventados. Las capturas incluyen una marca de demostración.

```powershell
npm install --prefix ../ui-capture-tools playwright sharp
pnpm --dir launcher dev
# Otra terminal, desde la raíz:
node scripts/capture-ui.cjs ../ui-capture-tools
```

El script usa Microsoft Edge headless instalado en Windows, sin abrir una ventana. Escribe 17 WebP en launcher/public/ui-tour y una hoja de contacto en target. definitions.json es un fixture de etiquetas y opciones derivadas de crates/larp-game/src/settings.rs; no es el catálogo completo del backend ni una prueba de integración nativa. profile.json conserva un perfil técnico anterior solo como fixture. Ningún fixture se importa en main.ts ni se incluye como código ejecutable de la UI de producción.

Las capturas se regeneran al modificar interfaces. La galería carga una imagen solo al expandirse, no rota automáticamente y libera la imagen al cerrarse. Ampliar reutiliza el mismo elemento; Escape cierra y restaura foco. 4/6 GB son objetivos experimentales; no evidencia de FPS.
