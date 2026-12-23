# NCS Lupa

Programa de escritorio libre y gratuito para macOS, Windows y Linux que revisa documentos y señala dónde hay datos personales según
categorías de la Ley 21.719 de Chile (RUT, contacto, direcciones, datos financieros, datos sensibles, entre otros).
Hecho por **NCS Developer**. Licencia AGPL-3.0-or-later.

Versiones compiladas:

- **macOS 12 o posterior**: Apple Silicon (aarch64) e Intel (x64), firmadas con Developer ID y notarizadas por Apple.
  La de Intel se arma con `ARQ=x86_64 NOTARIZAR=1 bash scripts/empaquetar.sh`.
- **Windows 10 y 11** (64 bits): instalador `.exe`, todavía sin certificado de firma de código. En Windows 11 para ARM
  funciona por emulación (mupdf no compila para Windows ARM64 con MSVC).
- **Linux** x86_64 y ARM64: `.deb` (Ubuntu/Debian) y AppImage. Requiere WebKitGTK 4.1.

Los instaladores de Windows y Linux los compila GitHub Actions (`.github/workflows/multiplataforma.yml`); el de macOS
se arma, firma y notariza en local con `scripts/empaquetar.sh`.

NCS Lupa es una ayuda de revisión: marca coincidencias y las ordena por nivel de riesgo. No reemplaza la revisión de
una persona ni constituye asesoría legal.

## Qué hace

- Analiza carpetas y archivos PDF, Word (.docx), planillas (.xlsx, .xlsm, .xls, .ods), .csv y .txt.
- Detecta datos personales y los clasifica por categoría y nivel de riesgo. Los ejemplos que muestra van enmascarados.
- Entrega un inventario por archivo y exporta el informe a HTML, PDF y CSV.
- Funciona sin conexión: no necesita internet (comprobado el 2026-12-22 con el Wi-Fi apagado: analiza y exporta igual).

## Privacidad: lo que se puede verificar

Lo siguiente está respaldado por pruebas y por el código fuente (detalle en `docs/privacidad-verificada.md`):

- **No hay código de red.** No hay crates de red ni plugins de Tauri de red; `scripts/verificar-privacidad.sh` lo
  comprueba y falla si aparece alguno. El único uso de `std::net` está en una sonda de pruebas que no se compila en la
  versión que se distribuye.
- **La interfaz no puede contactar orígenes externos:** la política de contenido (CSP) solo admite `ipc:` y
  `http://ipc.localhost`, y la interfaz no usa `fetch`, `XMLHttpRequest` ni `WebSocket`.
- **El sandbox de macOS limita el acceso a archivos** a lo que usted elige con el diálogo o arrastra a la ventana (a confirmar en la prueba de humo: la carpeta elegida por diálogo y por arrastre aún no se probó).
- **Código abierto:** cualquiera puede revisarlo.

Lo que **no** se afirma: que el sistema operativo bloquee la red de la app. La app lleva el permiso
`com.apple.security.network.client` porque WebKit no arranca sin él, y con ese permiso macOS permite conexiones
salientes. La garantía descansa en la ausencia de código de red, en la CSP y en la auditoría del código, no en el
sandbox.

### Cómo verificarlo usted mismo

1. Permisos de la app instalada:

   ```bash
   codesign -d --entitlements - "/Applications/NCS Lupa.app"
   ```

   Deben aparecer exactamente tres: `com.apple.security.app-sandbox`,
   `com.apple.security.files.user-selected.read-write` y `com.apple.security.network.client`.
2. Firma: `codesign --verify --deep --strict --verbose=2 "/Applications/NCS Lupa.app"`.
3. Tráfico: con un cortafuegos de aplicaciones como [LuLu](https://objective-see.org/products/lulu.html), abra NCS
   Lupa y analice documentos; no debería aparecer ningún intento de conexión de NCS Lupa.
4. Fuentes: `bash scripts/verificar-privacidad.sh` (y `bash scripts/verificar-privacidad.sh "ruta/a/NCS Lupa.app"`
   para la app compilada) imprime `PRIVACIDAD OK` o lista cada falla.

## Compilar (macOS)

Requisitos: Rust 1.100+, Node 22+, Xcode Command Line Tools y `cargo-deny` (`cargo install cargo-deny --locked`).

```bash
source scripts/entorno.sh   # compila en ~/ncs-build/ncs-lupa/target (fuera de iCloud: allí la firma se rompe)
cargo test --workspace
cd app && npm install && npx tauri dev
```

La primera compilación de MuPDF tarda varios minutos.

### Instalador firmado

```bash
bash scripts/empaquetar.sh
```

Ejecuta, en orden: licencias, `cargo test --workspace`, vitest, `verificar-privacidad.sh`, `tauri build`,
`verificar-privacidad.sh` sobre la `.app`, `codesign --verify --deep --strict`, `spctl` y `SHA256SUMS`. El `.dmg`
queda en `$CARGO_TARGET_DIR/release/bundle/dmg/`. No publica nada.

Firma y notarización: si el Llavero tiene un certificado «Developer ID Application», la `.app` se firma con él; si no,
la firma es ad hoc. Para notarizar con Apple:

```bash
xcrun notarytool store-credentials "ncs-pdf-notarizacion"   # una sola vez; pide la cuenta y una contraseña específica de app
NOTARIZAR=1 bash scripts/empaquetar.sh
```

El script usa solo el perfil de `notarytool` (`--keychain-profile`): ninguna contraseña pasa por la línea de comandos.
Sin `NOTARIZAR=1` el resultado queda sin notarizar y Gatekeeper lo rechaza.

## Prueba de humo

El corpus de prueba es ficticio y se genera con un test marcado `#[ignore]`:

```bash
source scripts/entorno.sh
cargo test -p ncs-lupa-core --test corpus_humo -- --ignored   # escribe tests/corpus-humo/
```

Procedimiento manual (requiere a una persona): instalar el `.dmg` en `/Applications`, apagar el Wi-Fi, abrir NCS Lupa,
analizar la carpeta `tests/corpus-humo/` (por el diálogo y arrastrándola) y exportar el informe. Después, repetir
`scripts/probar-sin-red.sh` contra la app firmada y anotar el resultado en `docs/privacidad-verificada.md`.

Además, con LuLu instalado: analizar y exportar; cero intentos de conexión de NCS Lupa ni de WebKit Networking.

**La prueba de humo es una puerta obligatoria: ningún `.dmg` se distribuye antes de completarla y registrar el resultado.**

## Cómo se publica una versión

1. Subir la versión en `Cargo.toml`, `app/package.json` y `app/src-tauri/tauri.conf.json`, y agregar su entrada al
   comienzo de `CHANGELOG.md`. `empaquetar.sh` se detiene si no coinciden.
2. Confirmar los cambios y armar: `NOTARIZAR=1 bash scripts/empaquetar.sh`. Corre las pruebas y la guardia de
   privacidad, notariza la app y el `.dmg`, y registra el commit en `SHA256SUMS`.
3. Simular y publicar: `bash scripts/publicar.sh` y luego `PUBLICAR=1 bash scripts/publicar.sh`. Comprueba que el
   `.dmg` sea del commit actual y esté notarizado, crea la etiqueta y la versión en GitHub, verifica lo subido
   byte a byte y lo respalda en `instaladores/<versión>/` de la copia del repositorio en iCloud.
4. Sitio: subir el `.dmg` y `SHA256SUMS` con `herramientas/subir-descarga.sh` de ncs-website y actualizar
   versión, archivo, peso y SHA-256 en `lupa.php` y la versión del catálogo de developers.

## Licencia

AGPL-3.0-or-later (texto completo en `LICENSE`). Componentes de terceros: `THIRD-PARTY-NOTICES.md`.
