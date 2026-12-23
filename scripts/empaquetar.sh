#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 NCS Developer
#
# Compila NCS Lupa para macOS: licencias, pruebas, guardia de privacidad (fuentes y .app), .app y .dmg firmados con
# Developer ID (si está en el Llavero; si no, firma ad hoc) y SHA256SUMS. No publica ni instala nada.
# Notarización: solo con NOTARIZAR=1 y usando el perfil de notarytool «ncs-pdf-notarizacion» (--keychain-profile; ninguna
# contraseña pasa por este script ni por la línea de comandos). Sin NOTARIZAR, el resultado queda sin notarizar.
# Uso: bash scripts/empaquetar.sh            (sin notarizar)
#      NOTARIZAR=1 bash scripts/empaquetar.sh
#      ARQ=x86_64 NOTARIZAR=1 bash scripts/empaquetar.sh   (Mac Intel; por omisión, aarch64)
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"
source scripts/entorno.sh

arq="${ARQ:-aarch64}"
case "$arq" in
  aarch64) destino=(); salida_cargo="$CARGO_TARGET_DIR/release" ;;
  x86_64) destino=(--target x86_64-apple-darwin); salida_cargo="$CARGO_TARGET_DIR/x86_64-apple-darwin/release" ;;
  *) echo "ARQ debe ser aarch64 o x86_64 (dice «$arq»)." >&2; exit 1 ;;
esac

# Un instalador solo se arma desde un árbol limpio: así el commit registrado en SHA256SUMS describe lo compilado.
if ! git diff --quiet || ! git diff --cached --quiet || [[ -n "$(git ls-files --others --exclude-standard)" ]]; then
  echo "El árbol de trabajo tiene cambios sin confirmar o archivos sin seguimiento: confirme o descarte antes de empaquetar." >&2
  git status --short >&2
  exit 1
fi
commit="$(git rev-parse HEAD)"

# La versión debe ser la misma en Cargo.toml, package.json, tauri.conf.json y la primera entrada de CHANGELOG.md.
v_cargo="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
v_npm="$(python3 -c 'import json;print(json.load(open("app/package.json"))["version"])')"
v_tauri="$(python3 -c 'import json;print(json.load(open("app/src-tauri/tauri.conf.json"))["version"])')"
v_log="$(sed -n 's/^## \([0-9][^ ]*\) .*/\1/p' CHANGELOG.md | head -1)"
if [[ -z "$v_cargo" || "$v_cargo" != "$v_npm" || "$v_cargo" != "$v_tauri" || "$v_cargo" != "$v_log" ]]; then
  echo "Versiones distintas: Cargo.toml=$v_cargo package.json=$v_npm tauri.conf.json=$v_tauri CHANGELOG.md=$v_log" >&2
  exit 1
fi
echo "→ Versión $v_cargo (commit $commit)"

export RUSTFLAGS="--remap-path-prefix=$HOME=~"
perfil="ncs-pdf-notarizacion"
notarizar="${NOTARIZAR:-}"
tmp_zip=""
tmp_prep=""
trap 'rm -rf "${tmp_zip:-}" "${tmp_prep:-}"' EXIT

echo "→ Avisos de terceros y licencias"
(cd app && npm ci --silent && npm run --silent licencias)
cargo deny check licenses

echo "→ Pruebas"
cargo test --workspace --quiet ${destino[@]+"${destino[@]}"}
(cd app && npx vitest run)
echo "→ Pruebas pesadas (release): planilla grande y estrés de mupdf"
cargo test -p ncs-lupa-core --release ${destino[@]+"${destino[@]}"} --test analizar -- --ignored
cargo test -p ncs-lupa-core --release ${destino[@]+"${destino[@]}"} --test estres_mupdf -- --ignored

echo "→ Guardia de privacidad (fuentes)"
bash scripts/verificar-privacidad.sh

echo "→ Identidad de Apple"
identidad="$(security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application: .*\)"$/\1/p' | head -1)"
firma=()
if [[ -n "$identidad" ]]; then
  echo "Firma: $identidad"
  firma=(--config "{\"bundle\":{\"macOS\":{\"signingIdentity\":\"$identidad\"}}}")
else
  echo "AVISO: no hay certificado «Developer ID Application» en el Llavero: firma ad hoc, sin notarizar."
  if [[ -n "$notarizar" ]]; then echo "NOTARIZAR=1 exige un certificado Developer ID." >&2; exit 1; fi
fi
if [[ -n "$notarizar" ]] && ! xcrun notarytool history --keychain-profile "$perfil" >/dev/null 2>&1; then
  echo "Falta el perfil de notarytool «$perfil» (ver README → «Firma y notarización»)." >&2
  exit 1
fi

echo "→ Compilación"
bundle="$salida_cargo/bundle"
rm -rf "$bundle/macos/NCS Lupa.app" "$bundle/dmg"
# Un armado interrumpido puede dejar montada la imagen temporal de Tauri (rw.*.dmg): sin desmontarla, el siguiente falla.
hdiutil info -plist | python3 -c '
import plistlib, sys
pref = sys.argv[1] + "/macos/rw."
for img in plistlib.loads(sys.stdin.buffer.read()).get("images", []):
    if img.get("image-path", "").startswith(pref):
        devs = [e["dev-entry"] for e in img.get("system-entities", []) if "dev-entry" in e]
        if devs: print(min(devs, key=len))
' "$bundle" | while IFS= read -r dev; do hdiutil detach "$dev" -force -quiet || true; done || true
rm -f "$bundle/macos/"rw.*.dmg
(cd app && npx tauri build ${destino[@]+"${destino[@]}"} ${firma[@]+"${firma[@]}"})
app="$bundle/macos/NCS Lupa.app"
dmg="$(ls -1 "$bundle/dmg/"*.dmg | head -1)"

echo "→ Guardia de privacidad (.app compilada)"
bash scripts/verificar-privacidad.sh "$app"

echo "→ Firma"
codesign --verify --deep --strict --verbose=2 "$app"
codesign -dv "$app" 2>&1 | grep -E "Authority|TeamIdentifier|flags|Timestamp" || true

if [[ -n "$notarizar" ]]; then
  echo "→ Notarización de la .app"
  tmp_zip="$(mktemp -d)"
  zip="$tmp_zip/NCS-Lupa.zip"
  ditto -c -k --keepParent "$app" "$zip"
  xcrun notarytool submit "$zip" --keychain-profile "$perfil" --wait
  xcrun stapler staple "$app"
  # El .dmg que armó Tauri contiene la .app sin engrapar: se rearma con la engrapada, se firma y se notariza.
  echo "→ Notarización del .dmg"
  rm -f "$dmg"
  tmp_prep="$(mktemp -d)"
  cp -R "$app" "$tmp_prep/"
  ln -s /Applications "$tmp_prep/Applications"
  hdiutil create -volname "NCS Lupa" -srcfolder "$tmp_prep" -ov -format UDZO "$dmg"
  codesign --force --sign "$identidad" --timestamp "$dmg"
  xcrun notarytool submit "$dmg" --keychain-profile "$perfil" --wait
  xcrun stapler staple "$dmg"
  xcrun stapler validate "$app"
  xcrun stapler validate "$dmg"
  echo "→ Verificación tras engrapar"
  codesign --verify --deep --strict --verbose=2 "$app"
  codesign --verify --verbose=2 "$dmg"
  bash scripts/verificar-privacidad.sh "$app"
fi

echo "→ Gatekeeper"
evaluacion="$(spctl -a -vv "$app" 2>&1 || true)"
echo "$evaluacion"
if [[ -n "$notarizar" ]]; then
  grep -q "source=Notarized Developer ID" <<<"$evaluacion" || { echo "La .app no quedó notarizada." >&2; exit 1; }
  spctl --assess --type open --context context:primary-signature --verbose=2 "$dmg" 2>&1 | tee /dev/stderr | grep -q "source=Notarized Developer ID"
else
  echo "Resultado: sin notarizar (NOTARIZAR=1 para notarizar); Gatekeeper lo rechaza hasta entonces."
fi

echo "→ SHA256SUMS"
(cd "$(dirname "$dmg")" && { shasum -a 256 "$(basename "$dmg")"; echo "commit $commit"; } | tee SHA256SUMS)

# El .app suelto queda indexado por Spotlight y aparece repetido en el Launchpad: lo que se entrega es el .dmg.
rm -rf "$app"
echo "$dmg"
echo "Listo."
