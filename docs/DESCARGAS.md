# Descargas de VODKA LOW SPECS

[![Descargas del EXE MSI V5](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/v5.0.0-msi-rc.1/VODKA-LOW-SPECS-MSI-V5.exe?label=EXE%20MSI%20V5&color=blue)](https://github.com/MiguelMfb/vodka-4GB-low-specs/releases/tag/v5.0.0-msi-rc.1)
[![Descargas totales de archivos](https://img.shields.io/github/downloads/MiguelMfb/vodka-4GB-low-specs/total?label=Descargas%20de%20archivos&color=green)](docs/DESCARGAS.md)

Los indicadores consultan las estadísticas públicas de assets de GitHub Releases mediante Shields.io. Se actualizan automáticamente con caché; no son contadores instantáneos.

- **EXE MSI V5:** descargas de `VODKA-LOW-SPECS-MSI-V5.exe` en `v5.0.0-msi-rc.1`.
- **Total:** suma de descargas de archivos adjuntos de todas las releases, incluidos ZIP, fuentes, hashes y manifiestos.
- Una persona puede descargar varias veces o varios archivos. Los bots y las verificaciones también pueden sumar. **No equivale a personas únicas, instalaciones ni jugadores activos.** GitHub no proporciona ese dato a partir de este contador.
- Las descargas de comprobación de esta publicación están incluidas; no se descuentan ni se inventan usuarios.
- No se añade telemetría al ejecutable ni seguimiento al jugador. Shields.io recibe consultas de las imágenes de las insignias.

## Ver el número exacto por archivo

Consulta la [API pública de releases](https://api.github.com/repos/MiguelMfb/vodka-4GB-low-specs/releases) y el campo `assets[].download_count`. El siguiente comando usa GitHub CLI e incluye paginación:

```powershell
gh api --paginate repos/MiguelMfb/vodka-4GB-low-specs/releases --jq '.[] | .tag_name as $tag | .assets[] | {release: $tag, archivo: .name, descargas: .download_count}'
```

GitHub no incluye los ZIP/TAR de código fuente generados automáticamente como assets de este contador. Los ZIP de fuentes subidos expresamente a una release sí cuentan.
