# Volver atrás desde RC2

El instalador RC2 usa `%LOCALAPPDATA%/VODKA 4GB Low Specs/LOW-SPECS-0.9-RC2`. Lee configuración compatible de LOW-SPECS-0.9 cuando existe, con fallback a MSI-V5 y MSI-4.1. Conserva perfiles y convierte rutas relativas según el origen; mantiene la instalación anterior. No se ha probado migración sobre una configuración real del usuario, solo fixtures.

Para volver, cierra el juego y abre tu EXE anterior. No borres cachés, datos o partidas. La carpeta RC2 no sustituye las instalaciones anteriores. Si una entrada personalizada de shaderReplace no corresponde al pack 0.9.0, revisa su compatibilidad sin borrar la caché general.

Las herramientas se ejecutan aparte y no están en el arranque. Retira sus archivos para dejar de usarlas. El experimento inline afecta un solo proceso: al finalizar, el entorno global y el modo normal siguen iguales. Los perfiles exportados son candidatos separados; no cambian activeProfile ni archivos originales. Si los importas manualmente, vuelve al perfil que tenías antes.

Cada cambio queda en un commit independiente. No se mezcló la rama de auditoría en main ni se movió la release normal actual. El RC es experimental y necesita comparación física antes de recomendar cambios de valores por defecto.
