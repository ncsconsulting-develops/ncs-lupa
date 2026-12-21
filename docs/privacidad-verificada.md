# Privacidad verificada: prueba del sandbox sin red

Fecha: 2026-12-21. macOS 27.2.1 (26B131), arm64. Firma ad hoc (`codesign -s -`) con hardened runtime; sin Developer ID ni notarización.
Reproducir: `scripts/probar-sin-red.sh` (o `--sin-carpetas` para omitir (c)).

## Resultado

- **TCP desde Rust, con sandbox: bloqueado.** `connect_timeout` a 1.1.1.1:443 devuelve `Operation not permitted` (EPERM) de inmediato, no un tiempo agotado. El control sin sandbox conecta (`abierto`).
- **Vista web, con las entitlements exactas del diseño (sin `network.client`): NO MEDIBLE, la vista web no arranca.** El proceso WebContent de WebKit falla al iniciar (no hay ni evento `Started` de carga de página), de modo que la app queda con la ventana vacía. No es un «bloqueado» de la red: es una app inutilizable.
- **Vista web, exploratorio (las mismas dos claves + `com.apple.security.network.client`): abierto.** La interfaz carga, pero el `fetch` y la imagen remotos salen, y TCP también. Es decir, el permiso que hace funcionar la vista web anula el bloqueo de red.
- Control sin sandbox: `tcp` y `webview` abiertos (la sonda funciona).
- (c) Carpeta elegida con el diálogo y carpeta arrastrada: **no probado** (necesita a una persona; el código está listo). Comando: `scripts/probar-sin-red.sh`

## Qué se puede prometer hoy

- Sí: «el código de NCS Lupa no abre conexiones de red» (auditable: sin crates de red; `std::net` solo en la sonda, bajo una feature que no va en producción) y, en proceso Rust con el sandbox, el sistema lo impide (TCP EPERM).
- No, hasta resolver la vista web: «el sistema operativo bloquea toda la red de la app, incluida la interfaz». Con `app-sandbox` + `user-selected.read-write` la interfaz no corre; con `network.client` corre pero el sistema ya no bloquea nada. Las tareas 9 y 10 no deben usar esa frase.

## Salida literal (scripts/probar-sin-red.sh --sin-carpetas)

```
== codesign -d --entitlements - (con sandbox) ==
Executable=/Users/nicocuevas/ncs-build/ncs-lupa/target/prueba-red/sandbox/NCS Lupa.app/Contents/MacOS/ncs-lupa
[Dict]
	[Key] com.apple.security.app-sandbox
	[Value]
		[Bool] true
	[Key] com.apple.security.files.user-selected.read-write
	[Value]
		[Bool] true

== Resultado CON sandbox ==
SIN RESULTADO (ver /Users/nicocuevas/Library/Containers/cl.ncsconsulting.lupa/Data/tmp/resultado-red.json.log)

-- registro --
[prueba-red] tcp: Err(Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" })

== Resultado SIN sandbox (control) ==
{"carpeta_arrastre":null,"carpeta_dialogo":null,"tcp":"abierto","webview":"abierto"}
-- registro --
[prueba-red] tcp: Ok(TcpStream { addr: 192.168.1.10:65304, peer: 1.1.1.1:443, fd: 6 })
[prueba-red] pagina: Started tauri://localhost/
[prueba-red] pagina: Finished tauri://localhost/
[prueba-red] webview: abierto

== Resultado EXPLORATORIO (sandbox + network.client; solo informativo) ==
{"carpeta_arrastre":null,"carpeta_dialogo":null,"tcp":"abierto","webview":"abierto"}
-- registro --
[prueba-red] tcp: Ok(TcpStream { addr: 192.168.1.10:65305, peer: 1.1.1.1:443, fd: 6 })
[prueba-red] pagina: Started tauri://localhost/
[prueba-red] pagina: Finished tauri://localhost/
[prueba-red] webview: abierto
```
