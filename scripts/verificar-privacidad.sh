#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 NCS Developer
# Guardia de privacidad: comprueba que NCS Lupa no tiene código de red.
# Uso: bash scripts/verificar-privacidad.sh [ruta/a/NCS Lupa.app]
# Sale 0 e imprime "PRIVACIDAD OK", o sale 1 listando cada falla.
# Compatible con bash 3.2 y herramientas BSD de macOS.
set -uo pipefail

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$RAIZ" || exit 1
# shellcheck source=scripts/entorno.sh
source "$RAIZ/scripts/entorno.sh"

APP="${1:-}"
FALLAS=0

fallo() {
  FALLAS=$((FALLAS + 1))
  echo "FALLA: $*" >&2
}

sangrar() { sed 's/^/    /' >&2; }

# buscar "descripción" "patrón" ruta...: falla si falta una ruta, si grep falla (rc >= 2) o si hay coincidencias.
buscar() {
  local desc="$1" patron="$2" ruta salida rc
  shift 2
  for ruta in "$@"; do
    if [ ! -e "$ruta" ]; then
      fallo "$desc: no existe la ruta $ruta"
      return
    fi
  done
  salida="$(grep -rnE ${GREP_EXTRA:-} -e "$patron" "$@" 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    fallo "$desc:"
    printf '%s\n' "$salida" | sangrar
  elif [ "$rc" -ne 1 ]; then
    fallo "$desc: grep terminó con código $rc: $salida"
  fi
}

TAURI_DIR="app/src-tauri"
CONF="$TAURI_DIR/tauri.conf.json"
CAPDIR="$TAURI_DIR/capabilities"

# 1. cargo-deny: bans (crates y plugins de red) y licencias.
echo "[1/8] cargo deny (bans y licencias)"
if ! command -v cargo-deny >/dev/null 2>&1; then
  fallo "cargo-deny no está instalado. Instálelo con: cargo install cargo-deny --locked"
else
  if ! SALIDA="$(cargo deny check bans licenses 2>&1)"; then
    fallo "cargo deny check bans licenses falló:"
    printf '%s\n' "$SALIDA" | sangrar
  fi
fi

# 2. tokio no debe tener la feature `net` (macOS, Windows, Linux y el grafo por defecto).
echo "[2/8] tokio sin la feature net"
for destino in "" "aarch64-apple-darwin" "x86_64-apple-darwin" "x86_64-pc-windows-msvc" "aarch64-pc-windows-msvc" "x86_64-unknown-linux-gnu" "aarch64-unknown-linux-gnu"; do
  if [ -n "$destino" ]; then
    ARBOL="$(cargo tree -e features -i tokio --target "$destino" 2>&1)"
  else
    ARBOL="$(cargo tree -e features -i tokio 2>&1)"
  fi
  RC=$?
  if [ "$RC" -ne 0 ]; then
    # Si tokio no está en el grafo del destino, no hay feature que revisar.
    if printf '%s' "$ARBOL" | grep -q 'did not match any packages'; then
      continue
    fi
    fallo "cargo tree falló (${destino:-destino por defecto}): $ARBOL"
    continue
  fi
  if printf '%s\n' "$ARBOL" | grep -Eq 'tokio feature "net"'; then
    fallo "tokio tiene la feature \"net\" (${destino:-destino por defecto}); revisar con: cargo tree -e features -i tokio"
  fi
done

# 3. tauri.conf.json: sin plugins y CSP estricta (cada fuente de cada directiva en una lista cerrada).
echo "[3/8] tauri.conf.json (plugins y CSP)"
if ! SALIDA="$(python3 -I - "$CONF" <<'PY' 2>&1
import json, re, sys
conf = json.load(open(sys.argv[1], encoding="utf-8"))
errores = []
if "plugins" in conf:
    errores.append('tiene un bloque "plugins"')
seg = conf.get("app", {}).get("security", {})
# Fuentes permitidas en producción: palabras clave sin red, esquemas locales y el IPC exacto.
PERMITIDAS = {"'self'", "'unsafe-inline'", "'none'", "data:", "blob:", "ipc:", "http://ipc.localhost"}
# Solo en devCsp: el servidor de desarrollo local.
DEV = re.compile(r"^(ws|http)://localhost:[0-9]+$")
def revisar(clave, dev):
    valor = seg.get(clave)
    if valor is None:
        if clave == "csp":
            errores.append("no define app.security.csp")
        return
    if not isinstance(valor, str):
        errores.append("la CSP (%s) no es una cadena: %r" % (clave, valor))
        return
    for directiva in valor.split(";"):
        partes = directiva.split()
        if not partes:
            continue
        for fuente in partes[1:]:
            if fuente in PERMITIDAS or (dev and DEV.match(fuente)):
                continue
            errores.append("la CSP (%s) tiene una fuente no permitida en %s: %s" % (clave, partes[0], fuente))
revisar("csp", False)
revisar("devCsp", True)
for e in errores:
    print(e)
sys.exit(1 if errores else 0)
PY
)"; then
  fallo "$CONF: $SALIDA"
fi

# 4. capabilities: la unión de TODOS los archivos de capabilities/ debe ser exactamente los 4 permisos de la tarea 1,
# y tauri.conf.json no puede declarar capacidades en línea.
echo "[4/8] capabilities/*.json (unión) y sin capacidades en línea"
if ! SALIDA="$(python3 -I - "$CAPDIR" "$CONF" <<'PY'
import glob, json, os, sys
esperados = sorted(["core:default", "dialog:allow-open", "dialog:allow-save", "opener:allow-reveal-item-in-dir"])
carpeta, conf = sys.argv[1], sys.argv[2]
errores = []
archivos = sorted(glob.glob(os.path.join(carpeta, "*.json")))
otros = [f for f in sorted(os.listdir(carpeta)) if not f.endswith(".json")]
if otros:
    errores.append("archivos que no son .json en capabilities/ (Tauri también lee .toml): %s" % otros)
if not archivos:
    errores.append("no hay ningún capabilities/*.json")
reales = set()
for f in archivos:
    cap = json.load(open(f, encoding="utf-8"))
    for p in cap.get("permissions", []):
        reales.add(p if isinstance(p, str) else json.dumps(p, sort_keys=True))
if sorted(reales) != esperados:
    errores.append("la unión de permisos (%d archivo(s)) difiere de los 4 esperados. Esperados: %s. Encontrados: %s" % (len(archivos), esperados, sorted(reales)))
seg = json.load(open(conf, encoding="utf-8")).get("app", {}).get("security", {})
if "capabilities" in seg:
    errores.append("tauri.conf.json declara app.security.capabilities en línea")
if errores:
    print("; ".join(errores))
    sys.exit(1)
PY
)"; then
  fallo "$CAPDIR: $SALIDA"
fi

# 5. package.json: dependencias de ejecución dentro de la lista permitida.
echo "[5/8] app/package.json (dependencias)"
if ! SALIDA="$(python3 -I - app/package.json <<'PY'
import json, sys
permitidas = {"@tauri-apps/api", "@tauri-apps/plugin-dialog", "@tauri-apps/plugin-opener", "react", "react-dom"}
pkg = json.load(open(sys.argv[1], encoding="utf-8"))
extra = []
for seccion in ("dependencies", "optionalDependencies", "peerDependencies"):
    extra += [k for k in pkg.get(seccion, {}) if k not in permitidas]
if extra:
    print("dependencias de ejecución no permitidas: " + ", ".join(sorted(set(extra))))
    sys.exit(1)
PY
)"; then
  fallo "app/package.json: $SALIDA"
fi

# 6. Interfaz sin APIs de red.
echo "[6/8] app/src y app/index.html sin APIs de red"
buscar "la interfaz usa APIs de red" \
  '\bfetch\b|XMLHttpRequest|WebSocket|EventSource|sendBeacon|navigator\.connection' \
  app/src app/index.html

# 7. Rust sin sockets fuera de la sonda.
echo "[7/8] Rust sin std::net, core::net, net::, TcpStream, TcpListener ni UdpSocket"
GREP_EXTRA="--include=*.rs --exclude=prueba_red.rs" buscar "código Rust con sockets fuera de prueba_red.rs" \
  'std::net|core::net|\bnet::|TcpStream|TcpListener|UdpSocket' \
  "$TAURI_DIR/src" "$TAURI_DIR/build.rs" crates

# 8. Entitlements del .app firmado (solo si se pasa uno).
echo "[8/8] entitlements del .app"
if [ -z "$APP" ]; then
  echo "    (sin .app: se omite)"
elif [ ! -d "$APP" ]; then
  fallo "no existe el .app: $APP"
else
  if ! XML="$(codesign -d --entitlements :- "$APP" 2>/dev/null)" || [ -z "$XML" ]; then
    fallo "no se pudieron leer los entitlements de $APP (¿está firmado?)"
  else
    if ! SALIDA="$(printf '%s' "$XML" | plutil -convert json -o - - 2>&1 | python3 -I -c '
import json, sys
claves = set(json.load(sys.stdin).keys())
esperadas = {
    "com.apple.security.app-sandbox",
    "com.apple.security.files.user-selected.read-write",
    "com.apple.security.network.client",
}
errores = []
for k in sorted(esperadas - claves):
    errores.append("falta el entitlement " + k)
for k in sorted(claves - esperadas):
    errores.append("entitlement no permitido: " + k)
for e in errores:
    print(e)
sys.exit(1 if errores else 0)
' 2>&1)"; then
      while IFS= read -r linea; do [ -n "$linea" ] && fallo "$APP: $linea"; done <<<"$SALIDA"
    fi
  fi
fi

if [ "$FALLAS" -gt 0 ]; then
  echo "PRIVACIDAD FALLÓ: $FALLAS falla(s)" >&2
  exit 1
fi
echo "PRIVACIDAD OK"
