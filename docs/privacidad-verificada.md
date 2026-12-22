# Privacidad verificada: prueba del sandbox sin red

Fecha: 2026-12-21. macOS 27.2.1 (26B131), arm64. Firma ad hoc (`codesign -s -`) con hardened runtime; sin Developer ID ni notarización.
Reproducir: `scripts/probar-sin-red.sh` (o `--sin-carpetas` para omitir (c)).

## Resultado

- **Sandbox de 2 claves (app-sandbox + user-selected.read-write), TCP desde Rust: bloqueado** (`Operation not permitted`, EPERM).
- **Sandbox de 2 claves, vista web: no arranca.** El proceso WebContent de WebKit falla al iniciar (ni siquiera hay evento de carga de página): la ventana queda vacía. No es un «bloqueado» de la red, es una app inutilizable.
- **Configuración de producción (las 2 claves + `com.apple.security.network.client`): la interfaz carga, y TCP y webview quedan «abierto».** WebKit exige `network.client` para funcionar, y ese permiso deja salir a la red cualquier parte de la app.
- Control sin sandbox: `tcp` y `webview` abiertos (la sonda funciona).
- (c) Carpeta elegida con el diálogo y carpeta arrastrada: **no probado** (necesita a una persona; el código está listo). Comando: `scripts/probar-sin-red.sh`

## Qué se puede prometer hoy

Solo lo que se cumple en la configuración de producción (3 entitlements, con `network.client`):

- **No hay código de red.** Ningún crate de red ni plugin Tauri de red; `std::net` existe solo en la sonda (`prueba_red.rs`), compilada únicamente con la feature `prueba-red`, que no va en producción. Es auditable en el código fuente.
- **La interfaz no puede contactar orígenes externos:** la CSP no incluye ningún origen `http(s)` externo (solo `ipc:` y `http://ipc.localhost`), y no hay `fetch`/`XMLHttpRequest`/`WebSocket` en la interfaz.
- **El sandbox limita el acceso a archivos** a lo que la persona elige (diálogo o arrastre) — a confirmar en la prueba de humo: la carpeta elegida por diálogo y por arrastre no se probó.
- **Código abierto** (AGPL-3.0-or-later): cualquiera puede revisarlo.
- **Funciona en modo avión**, sin conexión — comprobado el 2026-12-22 en la versión 0.1.0 notarizada (commit d030545): con el Wi-Fi apagado analizó y exportó con normalidad. Esto muestra que no necesita la red, no que nunca intente conectarse: eso lo confirma la prueba con un cortafuegos de aplicaciones (pendiente).
- **Verificable por un tercero:** un cortafuegos de aplicaciones (por ejemplo LuLu) muestra que NCS Lupa no intenta conectarse.

**NO se promete que el sistema operativo bloquee la red de la app.** Con `network.client` (obligatorio porque WebKit no arranca sin él) macOS permite conexiones salientes; la garantía descansa en la ausencia de código de red, la CSP y la auditoría, no en el sandbox. Tampoco se promete bloqueo de red a nivel de sistema en textos, la web ni el informe.

## Salida literal (scripts/probar-sin-red.sh --sin-carpetas)

```
== codesign -d --entitlements - (sandbox de 2 claves) ==
Executable=/Users/nicocuevas/ncs-build/ncs-lupa/target/prueba-red/sandbox/NCS Lupa.app/Contents/MacOS/ncs-lupa
[Dict]
	[Key] com.apple.security.app-sandbox
	[Value]
		[Bool] true
	[Key] com.apple.security.files.user-selected.read-write
	[Value]
		[Bool] true

== codesign -d --entitlements - (producción, 3 claves) ==
Executable=/Users/nicocuevas/ncs-build/ncs-lupa/target/prueba-red/exploratorio/NCS Lupa.app/Contents/MacOS/ncs-lupa
[Dict]
	[Key] com.apple.security.app-sandbox
	[Value]
		[Bool] true
	[Key] com.apple.security.files.user-selected.read-write
	[Value]
		[Bool] true
	[Key] com.apple.security.network.client
	[Value]
		[Bool] true

== Resultado CON sandbox, 2 claves (sin network.client) ==
SIN RESULTADO (ver /Users/nicocuevas/Library/Containers/cl.ncsconsulting.lupa/Data/tmp/resultado-red.json.log)

-- registro --
[prueba-red] tcp: Err(Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" })

== Resultado SIN sandbox (control) ==
{"carpeta_arrastre":null,"carpeta_dialogo":null,"tcp":"abierto","webview":"abierto"}
-- registro --
[prueba-red] tcp: Ok(TcpStream { addr: 192.168.1.10:65387, peer: 1.1.1.1:443, fd: 6 })
[prueba-red] pagina: Started tauri://localhost/
[prueba-red] pagina: Finished tauri://localhost/
[prueba-red] webview: abierto

== Resultado PRODUCCION (sandbox + network.client) ==
{"carpeta_arrastre":null,"carpeta_dialogo":null,"tcp":"abierto","webview":"abierto"}
-- registro --
[prueba-red] tcp: Ok(TcpStream { addr: 192.168.1.10:65392, peer: 1.1.1.1:443, fd: 6 })
[prueba-red] pagina: Started tauri://localhost/
[prueba-red] pagina: Finished tauri://localhost/
[prueba-red] webview: abierto
```

## Prueba de humo (pendiente)

Pendiente de una persona: instalar el `.dmg` firmado en `/Applications`, con el Wi-Fi apagado analizar
`tests/corpus-humo/` (generado con `cargo test -p ncs-lupa-core --test corpus_humo -- --ignored`) por el diálogo y por
arrastre, y repetir `scripts/probar-sin-red.sh` contra la app firmada con Developer ID. Registrar aquí fecha, versión,
macOS y la salida literal.

Además, con LuLu instalado: analizar y exportar; cero intentos de conexión de NCS Lupa ni de WebKit Networking.

**La prueba de humo es una puerta obligatoria: ningún `.dmg` se distribuye antes de completarla y registrar el resultado.**
