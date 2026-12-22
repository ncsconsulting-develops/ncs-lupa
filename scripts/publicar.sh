#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 NCS Developer
#
# Publica en GitHub el instalador que armó `NOTARIZAR=1 bash scripts/empaquetar.sh` y lo respalda en iCloud.
# Se corre después de empaquetar, sin cambios de por medio. Se detiene ante cualquier duda; nada se pisa:
#   - el .dmg tiene que ser del commit actual (línea «commit» de SHA256SUMS) y estar notarizado (spctl + stapler);
#   - la versión de Cargo.toml tiene que ser la primera entrada de CHANGELOG.md;
#   - main local tiene que coincidir con origin/main después del push, y la etiqueta vX.Y.Z no puede existir.
# Deja en $SALIDA (por omisión ~/ncs-build/ncs-lupa/publicar-<v>) el .dmg con nombre apto para URL, SHA256SUMS y
# notas.md, y copia eso a <repo en iCloud>/instaladores/<v>/. El sitio se actualiza aparte (ncs-website: lupa.php y
# herramientas/subir-descarga.sh).
# Uso: bash scripts/publicar.sh            (muestra lo que haría)
#      PUBLICAR=1 bash scripts/publicar.sh (publica)
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"
source scripts/entorno.sh

repo_gh="ncsconsulting-develops/ncs-lupa"
icloud="$HOME/Desktop/NCS CONSULTING/Proyectos/ncs-lupa"
falla() { echo "✗ $*" >&2; exit 1; }

git diff --quiet && git diff --cached --quiet || falla "Hay cambios sin confirmar."
commit="$(git rev-parse HEAD)"
v="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
v_log="$(sed -n 's/^## \([0-9][^ ]*\) .*/\1/p' CHANGELOG.md | head -1)"
[[ -n "$v" && "$v" == "$v_log" ]] || falla "Cargo.toml dice $v y CHANGELOG.md dice $v_log."

dmg_dir="$CARGO_TARGET_DIR/release/bundle/dmg"
dmg="$dmg_dir/NCS Lupa_${v}_aarch64.dmg"
[[ -f "$dmg" ]] || falla "No está $dmg: corra NOTARIZAR=1 bash scripts/empaquetar.sh."
grep -qx "commit $commit" "$dmg_dir/SHA256SUMS" || falla "El .dmg no es del commit actual ($commit): vuelva a empaquetar."
(cd "$dmg_dir" && shasum -a 256 -c <(head -1 SHA256SUMS) >/dev/null) || falla "El .dmg no coincide con su SHA256SUMS."
spctl -a -t open --context context:primary-signature -v "$dmg" 2>&1 | grep -q "source=Notarized Developer ID" \
  || falla "Gatekeeper no reconoce el .dmg como notarizado."
xcrun stapler validate "$dmg" >/dev/null || falla "El .dmg no tiene el ticket de notarización engrapado."

git ls-remote --exit-code --tags origin "refs/tags/v$v" >/dev/null 2>&1 && falla "La etiqueta v$v ya existe en GitHub."
git rev-parse -q --verify "refs/tags/v$v" >/dev/null && falla "La etiqueta v$v ya existe localmente."

nombre="NCS-Lupa_${v}_aarch64.dmg"
salida="${SALIDA:-$HOME/ncs-build/ncs-lupa/publicar-$v}"
echo "Versión $v · commit $commit"
echo "Instalador notarizado: $dmg"
echo "Salida: $salida/$nombre · respaldo: $icloud/instaladores/$v/"
if [[ "${PUBLICAR:-}" != 1 ]]; then
  echo "Simulación: para publicar, PUBLICAR=1 bash scripts/publicar.sh"
  exit 0
fi

[[ -e "$salida" ]] && falla "Ya existe $salida: muévalo o bórrelo antes."
mkdir -p "$salida"
cp "$dmg" "$salida/$nombre"
(cd "$salida" && { shasum -a 256 "$nombre"; echo "commit $commit"; } > SHA256SUMS)
# Notas: la entrada de CHANGELOG.md de esta versión, más cómo verificar la descarga.
{
  awk -v v="$v" '$0 ~ "^## "v" " {on=1; next} /^## / && on {exit} on' CHANGELOG.md
  echo
  echo "**Requisitos:** macOS 12 o posterior, con Apple Silicon (M1 o posterior). Firmada con Developer ID y notarizada por Apple."
  echo
  echo "Verifique la descarga con \`shasum -a 256 $nombre\` y compare con \`SHA256SUMS\`."
} > "$salida/notas.md"

git push -q origin HEAD:main
git tag -a "v$v" -m "NCS Lupa $v" "$commit"
git push -q origin "v$v"
[[ "$(git ls-remote origin refs/heads/main | cut -f1)" == "$commit" ]] || falla "origin/main no quedó en $commit."
gh release create "v$v" --repo "$repo_gh" --title "NCS Lupa $v" --notes-file "$salida/notas.md" \
  "$salida/$nombre" "$salida/SHA256SUMS"

# Comprobación: lo que quedó en GitHub es byte a byte lo publicado.
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
gh release download "v$v" --repo "$repo_gh" --pattern "$nombre" --dir "$tmp"
cmp -s "$tmp/$nombre" "$salida/$nombre" || falla "El .dmg descargado de GitHub no coincide."

mkdir -p "$icloud/instaladores/$v"
cp "$salida/$nombre" "$salida/SHA256SUMS" "$salida/notas.md" "$icloud/instaladores/$v/"
(cd "$icloud/instaladores/$v" && shasum -a 256 -c <(head -1 SHA256SUMS) >/dev/null) || falla "El respaldo en iCloud no coincide."

echo "✓ Publicado v$v en https://github.com/$repo_gh/releases/tag/v$v"
echo "  SHA-256: $(cut -d' ' -f1 <(head -1 "$salida/SHA256SUMS"))  ·  peso: $(du -h "$salida/$nombre" | cut -f1)"
echo "  Falta el sitio: subir-descarga.sh lupa \"$salida/$nombre=$nombre\" \"$salida/SHA256SUMS=SHA256SUMS\","
echo "  actualizar \$lupaVersion, \$lupaArchivo, \$lupaPeso y \$lupaSha256 en lupa.php y desplegar."
