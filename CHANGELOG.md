# Historial de versiones

## 0.1.2 — 2026-12-22

- Ahora también para Windows 10 y 11 (64 bits; en equipos ARM funciona por emulación) y para Linux (x86_64 y ARM64, en .deb y AppImage). Se compilan en GitHub Actions y se probaron en Windows 11 y Ubuntu 26.04: análisis, mismo resultado sin red e informe PDF.
- La ventana se ajusta a la pantalla al abrir: en pantallas chicas el final del informe, con los botones de «Guardar informe», quedaba fuera.
- En Windows la fecha del informe se obtiene con la función propia del sistema.
- La guardia de privacidad revisa también los destinos de Windows y Linux.
- El instalador de Windows no está firmado todavía con un certificado de código: la primera vez Windows muestra un aviso (ver la página de descarga).

## 0.1.1 — 2026-12-22

- La pantalla de garantías y el README indican que la app funciona sin conexión: se comprobó con el Wi-Fi apagado.

## 0.1.0 — 2026-12-21

- Primera versión: análisis de PDF, Word, planillas, .csv y .txt en busca de datos personales (Ley 21.719), con
  nivel de riesgo por archivo y ejemplos enmascarados.
- Informe exportable a HTML, PDF y CSV, con logo de NCS, propuestas de mejora según lo encontrado y datos de contacto.
- Ícono propio y logo de NCS en la app.
- Las filas y líneas muy largas se dividen en un borde natural (separador de celdas, salto o espacio), para no partir un dato por la mitad; las celdas CSV largas ya no corren las columnas.
- Sin código de red; interfaz con política de contenido estricta; sandbox de macOS con acceso a lo que usted elige (a confirmar en la prueba de humo).
- Instalador de macOS firmado con Developer ID, solo para Apple Silicon (aarch64); no hay versión para Intel.
