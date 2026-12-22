#!/usr/bin/env bash
# Ejecutar en Git Bash desde la rama de preparación de un clon limpio.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
if [[ -n "$(git status --porcelain)" ]]; then
    echo "El árbol de trabajo no está limpio. Guarda tus cambios y vuelve a intentar." >&2
    exit 1
fi
source_commit="$(git rev-parse HEAD)"
base=e71f45ab581e2a6e4562e3dd4413ee72a29add5b
branch=engine/msi-v090-tequila052
for p in msi-4.1.patch msi-4.1-v090.patch tequila-0.5.2-shape-cache.patch INTEGRACION-0.9.0.md importar-motor.sh; do
    git cat-file -e "$source_commit:$p"
done
if git show-ref --verify --quiet "refs/heads/$branch"; then
    echo "La rama $branch ya existe. No la voy a sobreescribir." >&2
    exit 1
fi
git fetch --no-tags https://github.com/skuza-oss/vodka.git refs/tags/v0.9.0
actual="$(git rev-parse 'FETCH_HEAD^{commit}')"
[[ "$actual" == "$base" ]] || { echo "La referencia upstream no coincide: $actual" >&2; exit 1; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
# Extrae los artefactos antes de cambiar el árbol de trabajo.
for p in msi-4.1-v090.patch tequila-0.5.2-shape-cache.patch; do
    git show "$source_commit:$p" > "$tmp/$p"
done
git switch -c "$branch" "$base"
# Los dos historiales quedan conectados, pero el árbol base es VODKA estable.
git merge --no-ff --allow-unrelated-histories -s ours "$source_commit" -m "Preserve MSI project history on VODKA 0.9.0"
git checkout "$source_commit" -- profiles presets msi-4.1.patch msi-4.1-v090.patch tequila-0.5.2-shape-cache.patch INTEGRACION-0.9.0.md
mkdir -p docs
git show "$source_commit:README.md" > docs/MSI-4GB-README.md
git add -f docs/MSI-4GB-README.md
git commit -m "Preserve MSI profiles, presets, previous patch and integration notes"
git apply --check "$tmp/msi-4.1-v090.patch"
git apply --index "$tmp/msi-4.1-v090.patch"
git diff --cached --check
git commit -m "Rebase MSI 4.1 customizations onto VODKA 0.9.0"
if [[ "${MSI_SKIP_TEQUILA:-0}" != 1 ]]; then
    git apply --check "$tmp/tequila-0.5.2-shape-cache.patch"
    git apply --index "$tmp/tequila-0.5.2-shape-cache.patch"
    git diff --cached --check
    git commit -m "Port bounded texture shape cache from Tequila 0.5.2" -m "Adapted from recompdev/tequila@0f20cf2f1f34d1109984d48d7e28a13db1862260 (GPLv3)."
fi
printf '\nRama local creada: %s\nAún no compilada ni publicada; sigue INTEGRACION-0.9.0.md.\n' "$branch"
