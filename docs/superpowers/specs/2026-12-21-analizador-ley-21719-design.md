# NCS Lupa — Analizador de documentos según la Ley 21.719 (diseño)

Fecha: 2026-12-21 · Estado: borrador para aprobación de Nico

## 1. Qué es y por qué

Una app de escritorio gratuita de NCS Consulting que revisa documentos de una organización (PDF, Word, Excel, CSV,
texto) y muestra qué datos personales contienen, según las categorías de la Ley 21.719. Entrega un informe con
hallazgos y un nivel de riesgo explicado.

**Por qué (Nico, 2026-12-20/21):** NCS todavía no es conocida. Una herramienta útil y gratuita da visibilidad, da tema
para LinkedIn y abre conversaciones de diagnóstico, que es lo que NCS vende (consultoría Ley 21.719, ver
`ncs-website/CLAUDE.md`). La promesa central, pedida por Nico: **no hay métricas ni se roba información, y se puede
justificar.**

**Éxito:** una persona de una pyme o un consultor la instala, analiza una carpeta y en minutos entiende dónde tiene
datos personales; puede comprobar por sí misma que nada salió del equipo; el informe la deja con ganas de un
diagnóstico.

## 2. Objetivos, no objetivos y anti objetivos

**Objetivos**
- Analizar archivos sueltos o carpetas completas (con subcarpetas) de PDF, DOCX, XLSX/XLS/ODS, CSV, TXT.
- Detectar datos personales comunes y datos sensibles (sección 4), con ejemplos **enmascarados**.
- Nivel de riesgo por archivo y global (bajo / medio / alto) con reglas visibles: el usuario ve por qué.
- Exportar el informe localmente (PDF y CSV) y un **borrador de inventario de datos** (qué archivo, qué categorías,
  cuántas apariciones) como punto de partida del registro de actividades de tratamiento.
- Garantía de privacidad demostrable (sección 5).
- Español primero; inglés después (mismo esquema que NCS PDF).

**No objetivos (v1)**
- Editar, tachar o borrar datos (eso es NCS PDF o una versión futura).
- OCR de documentos escaneados: las páginas sin texto se informan como «no analizadas (imagen)».
- Correo, bases de datos, nube, SharePoint, Google Drive.
- Cuentas de usuario, licencias, pagos.

**Anti objetivos (aunque funcione, sería un fracaso)**
- Cualquier conexión a internet, telemetría, «estadísticas anónimas», actualizador automático o reporte de errores
  que salga del equipo.
- Decir «usted cumple» o «usted no cumple la ley», o sugerir certificación. El informe describe hallazgos y riesgo; no
  es asesoría legal. No se mencionan abogados (regla del sitio).
- Guardar el contenido de los documentos: ni en caché, ni en registros, ni en el informe (solo ejemplos enmascarados).
- Mostrar un RUT, tarjeta o cuenta completos en pantalla o en el informe.
- Mencionar clientes, el canal comercial confidencial, OTEC/SENCE o precios.

## 3. Cómo se construye (decidido)

**Enfoques considerados**
1. *Función nueva dentro de NCS PDF.* Reusa todo, pero NCS PDF se conecta (actualizador, firma con sello de tiempo,
   descarga de LibreOffice): la promesa «cero conexiones» no se podría demostrar. Descartado.
2. *App aparte con la misma base técnica que NCS PDF (Tauri 2 + Rust + MuPDF).* **Elegido por Nico («dale, app
   aparte»).** Nombre propio, mensaje claro, sin ninguna conexión, y reutiliza lo aprendido: instaladores firmados y
   notarizados, CI para Windows/Linux, interfaz es/en.
3. *Herramienta web que analiza en el navegador.* Útil como gancho en el sitio, pero el usuario tendría que confiar en
   que la página no envía nada; más difícil de demostrar. Queda como idea futura (demo de un solo archivo en el sitio).

**Base técnica**
- Repositorio nuevo `Proyectos/ncs-lupa`, workspace Cargo: `crates/ncs-lupa-core` (lectura + detección + riesgo +
  informe, sin interfaz, 100 % probado) y `app/` (Tauri 2, interfaz TypeScript con Vite como NCS PDF).
- Lectura: PDF con el crate `mupdf` (texto por página); DOCX con `zip` + `quick-xml` propios (sin LibreOffice);
  XLSX/XLS/ODS con `calamine`; CSV/TXT directo con detección de codificación (UTF-8 / Windows-1252).
- Licencia **AGPL-3.0-or-later** (obligada por MuPDF) y código público en GitHub (`ncsconsulting-develops/ncs-lupa`):
  es además la base de la garantía de privacidad.
- Plataformas: macOS primero (firmada con Developer ID y notarizada, mismo equipo que NCS PDF); Windows y Linux con
  el CI de NCS PDF como modelo.

## 4. Qué detecta

Cada detector devuelve: categoría, archivo, ubicación (página / hoja y celda / línea), ejemplo enmascarado y
confianza (alta / media). Las reglas viven en un archivo de datos versionado para poder ajustarlas sin reescribir código.

**Datos personales (art. 2 letra f)**
- RUT chileno con dígito verificador válido (módulo 11), con o sin puntos y guion. Confianza alta.
- Correo electrónico. Teléfono chileno (+56, móviles 9 dígitos, fijos con código de área).
- Tarjeta de pago (Luhn válido) y cuenta bancaria (número junto a palabras como «cuenta corriente», «cta. vista»,
  nombre de banco).
- Dirección (calle / avenida / pasaje / población + número; comuna de una lista de comunas de Chile).
- Fecha de nacimiento (fecha junto a «nacimiento», «F. Nac.»).
- Nombre de persona: solo con contexto («Nombre:», encabezado de columna «Nombre», «Sr./Sra.»). Confianza media.
- Patente de vehículo chilena (formato antiguo y nuevo) junto a contexto. Confianza media.

**Datos sensibles (art. 2 letra g y categorías especiales)** — por vocabulario con contexto, confianza media:
salud (diagnósticos, licencias médicas, isapre/Fonasa con datos clínicos), biométricos (huella, reconocimiento
facial), origen racial o étnico, orientación sexual o vida sexual, afiliación sindical, opiniones políticas, creencias
religiosas o filosóficas, situación socioeconómica (cuando la ley la incluya; confirmar con el texto vigente).

**Niños, niñas y adolescentes:** datos personales junto a «alumno», «menor», «apoderado», «curso», edad < 18.
Suben el riesgo.

**Formato del ejemplo enmascarado:** RUT `12.345.***-*`, correo `j***@dominio.cl`, teléfono `+56 9 **** 12 34`,
tarjeta `**** **** **** 1234`. Nunca el valor completo.

## 5. Garantía de privacidad (cómo se justifica)

Cuatro capas, cada una comprobable por un tercero:

1. **El sistema operativo bloquea la red (macOS).** La app se firma con App Sandbox activado y **sin** el permiso
   `com.apple.security.network.client` ni `network.server`; acceso solo a lo que el usuario elige
   (`files.user-selected.read-write`: lee lo elegido y escribe solo el informe donde el usuario lo guarda; las carpetas
   se recorren con el permiso que da el diálogo o el arrastre). Cualquiera puede comprobarlo con
   `codesign -d --entitlements - "NCS Lupa.app"`.
2. **No hay código de red.** `cargo deny` prohíbe crates de red (`reqwest`, `ureq`, `hyper`, `native-tls`, `rustls`,
   `openssl`) contra el árbol real de dependencias; `tokio` lo trae Tauri y se acepta, pero una prueba revisa que no
   tenga activada la función `net`; Tauri sin plugins `http`, `updater`, `shell`, `opener` hacia URLs; CSP de la interfaz con
   `connect-src 'none'` y `default-src 'self'`. Una prueba en CI falla si aparece alguno.
3. **Código abierto (AGPL).** Repositorio público con historial completo; las versiones publicadas indican el commit y
   el SHA-256 de cada instalador.
4. **Prueba práctica.** Funciona igual en modo avión. Pantalla «¿Cómo sé que no envía nada?» dentro de la app con los
   tres puntos anteriores y los comandos para verificarlos; mismo texto en la página de descarga.

**Primero se prueba (tarea 0 del plan).** Antes de construir nada más, una versión mínima firmada y con sandbox debe
demostrar que (a) arranca y funciona, y (b) la vista web no puede cargar una URL externa (WebKit hace la red en un
proceso aparte; sin `network.client` esas cargas deben fallar). Si (b) no se cumple, la capa 1 no se anuncia y el
texto de garantías dice solo lo que quedó demostrado. Regla: **ningún texto promete algo que no se probó.**

En Windows y Linux no hay bloqueo del sistema equivalente: se dice así, con honestidad, y se apoyan en las capas 2–4
(más instrucciones para bloquearla con el firewall si el usuario quiere).

Sin actualizador: la app muestra su versión; las nuevas se descargan del sitio. Sin registros en disco del contenido
analizado; los errores se muestran en pantalla.

## 6. Riesgo (reglas visibles)

Por archivo, la regla más alta que se cumpla:
- **Alto:** algún dato sensible; o datos de niños; o tarjeta/cuenta bancaria; o ≥ 50 RUT distintos.
- **Medio:** RUT, dirección o fecha de nacimiento; o ≥ 10 personas identificables (= el mayor entre RUT distintos y
  correos distintos del archivo).
- **Bajo:** solo correos/teléfonos sueltos o nombres de confianza media.
- **Sin hallazgos.**
Global: la distribución por nivel y los 10 archivos de mayor riesgo. Cada nivel muestra la regla que lo activó.

## 7. Interfaz (v1)

Una ventana, tres estados:
1. **Inicio:** arrastrar archivos o carpeta / botón «Elegir carpeta». Debajo, el compromiso: «Todo se analiza en este
   equipo. NCS Lupa no se conecta a internet.» con enlace a la pantalla de garantías.
2. **Analizando:** barra de progreso por archivo, se puede cancelar; archivos ilegibles o protegidos con clave se
   listan aparte sin detener el análisis.
3. **Resultados:** resumen arriba (archivos, con hallazgos, por nivel, por categoría), tabla de archivos ordenable y
   filtrable, detalle por archivo con ubicación y ejemplo enmascarado, botón «Abrir en el Finder». Exportar PDF / CSV /
   borrador de inventario.

Pie del informe: «Informe generado por NCS Lupa (ncsconsulting.cl). No constituye una evaluación de cumplimiento.» y
una línea que invita a pedir un diagnóstico (texto, sin enlace activo que la app abra sola).

Estilo: el de NCS (tema oscuro y claro, AA), revisado por Fabiola antes de publicar.

## 8. Rendimiento y límites

- Análisis en hilos de fondo; la interfaz nunca se congela. Meta: 1.000 documentos de oficina típicos en < 2 min en
  una Mac M1.
- Archivos > 200 MB se omiten con aviso. PDF con clave: «protegido, no analizado».
- Nada se escribe en disco salvo el informe que el usuario exporta.

## 9. Pruebas

- `ncs-lupa-core`: corpus de documentos de prueba **ficticios** (RUT generados con DV válido, nombres inventados) por
  formato y por detector, con resultados esperados; casos negativos (números que parecen RUT con DV inválido, fechas
  que no son nacimiento) para medir falsos positivos.
- Prueba de privacidad en CI: `cargo deny` + inspección de entitlements del `.app` firmado + CSP.
- Prueba de humo de la app con un corpus mixto.
- Archivos protegidos: PDF con clave (MuPDF lo informa), Office cifrado (OLE «EncryptedPackage» detectado a mano,
  `calamine` no lo distingue) y `.xls` antiguos que `calamine` no lea: todos a la lista «no analizados» con motivo.
- **Antes de publicar:** Nico corre la app sobre una carpeta de documentos reales suyos y revisa los falsos positivos;
  los detectores de confianza media se ajustan con eso. Las categorías legales (sección 4) se verifican contra el texto
  vigente de la ley en leychile.cl (revisión como la del sitio 3.1.0); lo no verificado no entra.

## 10. Publicación

Página `lupa.php` en el sitio (es/en) con descarga, SHA-256, enlace al código y la explicación de privacidad; anuncio
en LinkedIn. Cada publicación necesita el OK de Nico.

## 11. Decisiones tomadas por Claude (revisables)

- Nombre de trabajo **NCS Lupa** (no «NCS Datos»: ese nombre ya lo usa una carpeta del servidor del sitio).
- Gratis y de código abierto, sin versión de pago en v1.
- Sin OCR en v1; macOS primero.
- MuPDF se compila desde C: el CI de Windows/Linux reutiliza el de NCS PDF (`.github/workflows/compilar.yml`), que
  ya lo resuelve.
- Umbrales de riesgo de la sección 6 (50 RUT, 10 personas) son un punto de partida.

## 12. Lo que queda al constructor

Diseño visual fino, estructura interna de módulos, formato exacto del CSV, elección de crate para codificaciones,
generación del PDF del informe (MuPDF o HTML a PDF local), lista de vocabulario sensible inicial.
