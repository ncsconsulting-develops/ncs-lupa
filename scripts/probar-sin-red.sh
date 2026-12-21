#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 NCS Developer
# Prueba empírica: el sandbox de macOS corta la red (TCP de Rust y WKWebView).
# Uso: scripts/probar-sin-red.sh [--sin-carpetas]
#   --sin-carpetas  omite (c) (carpeta elegida con el diálogo y arrastrada), que necesita a una persona.
# Firma ad hoc (sin Developer ID, sin notarización, sin Keychain).
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
source "$RAIZ/scripts/entorno.sh"
CARPETAS=1
[ "${1:-}" = "--sin-carpetas" ] && CARPETAS=0

ID="cl.ncsconsulting.lupa"
ENT="$RAIZ/app/src-tauri/Entitlements.plist"
CONTENEDOR="$HOME/Library/Containers/$ID/Data/tmp"
SALIDA_CONTROL="$(mktemp -d)"
APP_SANDBOX="$CARGO_TARGET_DIR/prueba-red/sandbox/NCS Lupa.app"
APP_CONTROL="$CARGO_TARGET_DIR/prueba-red/control/NCS Lupa.app"
APP_PROD="$CARGO_TARGET_DIR/prueba-red/exploratorio/NCS Lupa.app"
ENT_2CLAVES="$(mktemp -d)/Entitlements-2-claves.plist"

# La CSP se relaja solo en este build (por --config, nunca en tauri.conf.json): el bloqueo lo debe dar el sistema.
echo "== Compilando con la feature prueba-red (CSP relajada solo aquí) =="
(cd "$RAIZ/app" && npm run tauri -- build --features prueba-red --bundles app \
  --config '{"app":{"security":{"csp":null}}}' >&2)
APP_BUILD="$(ls -d "$CARGO_TARGET_DIR"/release/bundle/macos/*.app | head -1)"

rm -rf "$CARGO_TARGET_DIR/prueba-red"; mkdir -p "$(dirname "$APP_SANDBOX")" "$(dirname "$APP_CONTROL")" "$(dirname "$APP_PROD")"
cp -R "$APP_BUILD" "$APP_SANDBOX"; cp -R "$APP_BUILD" "$APP_CONTROL"; cp -R "$APP_BUILD" "$APP_PROD"

echo "== Firma ad hoc: con sandbox (hardened runtime) =="
echo "== Firma ad hoc: control SIN sandbox (hardened runtime, sin entitlements) =="
codesign --force --deep -s - --options runtime "$APP_CONTROL"

# Variante de demostración: solo las dos claves originales (sin network.client). La vista web no arranca así.
# La de producción es Entitlements.plist (tres claves, con network.client).
awk '/network.client/{getline; next} {print}' "$ENT" > "$ENT_2CLAVES"
codesign --force --deep -s - --options runtime --entitlements "$ENT_2CLAVES" "$APP_SANDBOX"
codesign --force --deep -s - --options runtime --entitlements "$ENT" "$APP_PROD"

echo; echo "== codesign -d --entitlements - (sandbox de 2 claves) =="
codesign -d --entitlements - "$APP_SANDBOX" 2>&1 || true
echo; echo "== codesign -d --entitlements - (producción, 3 claves) =="
codesign -d --entitlements - "$APP_PROD" 2>&1 || true

correr() { # $1 = app, $2 = archivo de resultado, resto = variables extra
  local app="$1" salida="$2"; shift 2
  rm -f "$salida"
  env LUPA_PRUEBA_RED=1 LUPA_PRUEBA_CARPETAS="$CARPETAS" "$@" "$app/Contents/MacOS/ncs-lupa" >"$salida.log" 2>&1 &
  local pid=$!
  if [ "$CARPETAS" = 1 ]; then
    echo ">> Elija una carpeta con archivos en el diálogo y luego arrastre una carpeta a la ventana (máx. 3 min)."
  fi
  local limite=$(( CARPETAS == 1 ? 180 : 25 ))
  for _ in $(seq "$limite"); do [ -f "$salida" ] && break; sleep 1; done
  sleep 1; kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true
  [ -f "$salida" ] && cat "$salida" || echo "SIN RESULTADO (ver $salida.log)"
  echo; echo "-- registro --"; cat "$salida.log"
}

mkdir -p "$CONTENEDOR"
echo; echo "== Resultado CON sandbox, 2 claves (sin network.client) =="
correr "$APP_SANDBOX" "$CONTENEDOR/resultado-red.json"
echo; echo "== Resultado SIN sandbox (control) =="
correr "$APP_CONTROL" "$SALIDA_CONTROL/resultado-red.json" LUPA_PRUEBA_SALIDA="$SALIDA_CONTROL"
echo; echo "== Resultado PRODUCCION (sandbox + network.client) =="
rm -f "$CONTENEDOR/resultado-red.json"
correr "$APP_PROD" "$CONTENEDOR/resultado-red.json"
