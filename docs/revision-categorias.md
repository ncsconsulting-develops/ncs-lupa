# Revisión legal de categorías — NCS Lupa

Fecha de la revisión: 2026-12-21 · Preparada por Priscilla (Legal, NCS IA) · Revisión inicial; no es asesoría legal firmada.

Texto cotejado: Ley 21.719 (Diario Oficial 13-dic-2024), artículo primero, que reemplaza y agrega artículos de la Ley 19.628. Fuente: XML oficial de leychile.cl (BCN), `idNorma=1209272`, descargado el 2026-12-21 (versión consolidada marcada 2026-02-05). Los artículos que cita Lupa (2 f, 2 g, 16, 16 bis, 16 ter, 16 quáter) son artículos de la **Ley 19.628 tal como la modifica la 21.719**; así deben citarse en textos públicos.

## 1. Hechos de NCS reverificados

| Hecho | Resultado |
|---|---|
| Vigencia el 15-oct-2027 | **Confirmado.** Artículo primero transitorio de la Ley 21.719 (BCN): las modificaciones a las leyes 19.628, 20.285 y 19.496 «entrarán en vigencia el 15 de octubre de 2027». Garrigues informa que la Ley 21.855 (D.O. 23-nov-2026) la postergó desde el 1-dic-2026. [A VERIFICAR] el texto de la Ley 21.855 en bcn.cl/diariooficial: no se obtuvo (BCN bloquea `idNorma` de otras leyes; el D.O. devuelve 403 a descargas automáticas). La fecha sí consta en la consolidada de la BCN. |
| Interés vital en art. 16 c) y 16 bis a) | **Confirmado.** Art. 16 c): tratamiento «indispensable para salvaguardar la vida, salud o integridad física o psíquica del titular o de otra persona». Art. 16 bis a): igual para salud y perfil biológico. |

## 2. Categoría → base legal → veredicto

Veredictos: respaldada (nombre y alcance coinciden con la ley), matizar (la ley lo cubre pero el nombre o el alcance difiere), quitar.

| # | Categoría Lupa | Base legal (cita breve) | Veredicto |
|---|---|---|---|
| 1 | RUT | Art. 2 f): identificable por «el número de cédula de identidad». Es dato personal, no sensible. | Respaldada |
| 2 | Correo electrónico | Art. 2 f): «cualquier información vinculada o referida a una persona natural identificada o identificable». | Respaldada |
| 3 | Teléfono | Art. 2 f), misma definición. | Respaldada |
| 4 | Tarjeta de pago | Art. 2 f). La ley **no** lo califica de sensible. Art. 13 a) regula datos de «obligaciones de carácter económico, financiero, bancario o comercial» (Título III). | Matizar (es dato personal; el riesgo «alto» es criterio de Lupa, no categoría legal) |
| 5 | Cuenta bancaria | Ídem. | Matizar (igual que 4) |
| 6 | Dirección | Art. 2 f). | Respaldada |
| 7 | Fecha de nacimiento | Art. 2 f). | Respaldada |
| 8 | Nombre | Art. 2 f): «el nombre» es identificador expreso. | Respaldada |
| 9 | Patente | Art. 2 f) si permite identificar a una persona con medios razonables («todos los medios y factores objetivos que razonablemente se podrían usar»). Depende del contexto. | Respaldada (confianza media ya es la correcta) |
| 10 | Salud | Art. 2 g): «los datos relativos a la salud»; art. 16 bis. | Respaldada |
| 11 | Biométricos | Art. 2 g): «los datos biométricos» y «perfil biológico humano»; art. 16 ter: datos «obtenidos a partir de un tratamiento técnico específico… que permitan o confirmen la identificación única». Art. 16 bis: perfil biológico = «datos genéticos, proteómicos o metabólicos». | Matizar (ADN y «perfil genético» son perfil biológico, no biométrico en sentido del art. 16 ter; una mención textual a «huella» no es un dato biométrico) |
| 12 | Origen étnico | Art. 2 g): «el origen étnico o racial». | Matizar (nombre: agregar «o racial») |
| 13 | Vida sexual | Art. 2 g): «la información relativa a la vida sexual, a la orientación sexual y a la identidad de género». | Matizar (nombre incompleto: la ley incluye orientación e identidad de género) |
| 14 | Afiliación sindical | Art. 2 g): «la afiliación política, sindical o gremial». | Matizar (agregar «o gremial») |
| 15 | Opiniones políticas | Art. 2 g): «la afiliación política» y «las convicciones ideológicas o filosóficas». La ley chilena **no** dice «opiniones políticas» (eso es lenguaje del RGPD). | Matizar (renombrar; el término «opinion politica» del vocabulario puede quedar como pista) |
| 16 | Creencias religiosas | Art. 2 g): «las creencias religiosas». | Respaldada |
| 17 | Situación socioeconómica | Art. 2 g): «la situación socioeconómica» es sensible (se resuelve el pendiente del diseño). Pero art. 13 a) permite tratar sin consentimiento datos de obligaciones económicas, «incluidos los datos referidos a la situación socioeconómica del titular», según el Título III. | Matizar (Dicom, boletín comercial y «deudor moroso» caen en ese régimen especial; no afirmar que son «sensibles» sin matiz) |
| 18 | Niños, niñas o adolescentes | Art. 16 quáter: niños = menores de 14; adolescentes = mayores de 14 y menores de 18. Datos sensibles de menores de 16 requieren consentimiento de padres o representantes. No son «sensibles» por sí mismos. | Respaldada (el texto «edad < 18» del diseño coincide) |

Total: **10 respaldadas** (RUT, correo, teléfono, dirección, fecha de nacimiento, nombre, patente, salud, creencias religiosas, NNA), **8 matizar** (tarjeta, cuenta, biométricos, origen étnico, vida sexual, sindical, política, socioeconómica), **0 quitar**.

## 3. Afirmaciones a corregir

**A. Todas las categorías sensibles: detectar una palabra no prueba un dato sensible.** La ley define dato sensible como dato personal que «revela» el rasgo (art. 2 g). Una palabra como «diabetes» o «católico» en un documento solo es un indicio. Texto propuesto en `categoria` de es.json, o en una nota fija bajo el resumen:

> «Los datos sensibles se detectan por palabras clave. Una coincidencia es un indicio que usted debe revisar, no una conclusión sobre una persona.»

**B. Nombres visibles (`es.json` → `categoria`, `modelo.rs` → `Categoria::nombre()`, y por ende `riesgo.rs`):**

| Clave | Actual | Propuesto |
|---|---|---|
| Biometrico | biométricos | biométricos o perfil biológico |
| OrigenEtnico | origen étnico | origen étnico o racial |
| VidaSexual | vida sexual | vida sexual, orientación sexual o identidad de género |
| Sindical | afiliación sindical | afiliación sindical o gremial |
| Politica | opiniones políticas | afiliación política o convicciones ideológicas |
| Socioeconomico | situación socioeconómica | situación socioeconómica |
| Nna | niños, niñas o adolescentes | niños, niñas o adolescentes (sin cambio) |

Nota: `riesgo.rs` arma el motivo con `Categoria::nombre()`, así que el cambio se propaga solo.

**C. Nivel de riesgo.** Tarjeta, cuenta y NNA suben a «alto» por criterio de Lupa, no porque la ley los llame sensibles. Texto propuesto para el pie del informe y la pantalla «Motivo del nivel» (clave `resultados.regla` o una nueva):

> «El nivel de riesgo es un criterio de NCS Lupa para ordenar la revisión. No es una clasificación legal.»

Y reemplazar en `riesgo.rs` el motivo «Contiene datos de niños, niñas o adolescentes» por: «Posibles datos de niños, niñas o adolescentes (art. 16 quáter de la Ley 19.628)» si se quiere citar artículo; si no, queda como está.

**D. Situación socioeconómica.** Texto propuesto para el motivo de nivel cuando solo hay vocabulario crediticio (Dicom, boletín comercial, deudor moroso):

> «Datos de situación socioeconómica u obligaciones económicas: la ley los trata con reglas propias.»

**E. Diseño, sección 4, línea «situación socioeconómica (cuando la ley la incluya; confirmar con el texto vigente)».** Corregir a: «situación socioeconómica (art. 2 g; confirmado)».

**F. Diseño, sección 2 «borrador de inventario … como punto de partida del registro de actividades de tratamiento».** En el texto de la Ley 21.719 descargado **no se encontró** un «registro de actividades de tratamiento» (término del art. 30 del RGPD). No presentarlo como obligación legal chilena. Propuesto: «borrador de inventario de datos personales por archivo».

**G. README y `lema`.** «según la Ley 21.719» es aceptable. Precisión opcional: «según las categorías de la Ley 19.628 modificada por la Ley 21.719». La frase «No reemplaza la revisión de una persona ni constituye asesoría legal» queda bien. Si se menciona vigencia en el sitio o en la app: «La ley modificada rige desde el 15 de octubre de 2027.»

**H. Vocabulario (no legal, pero de riesgo de falso positivo).** «adn», «lgbt», «rsh», «dicom», «mormon+» y «judio*» generan coincidencias sueltas; una religión o pueblo nombrado en un texto histórico no es dato sensible de nadie. Cubierto por el texto A.

## 4. Fuentes

| Fuente | URL | Consulta |
|---|---|---|
| Ley 21.719, texto consolidado oficial (XML BCN) | https://www.bcn.cl/leychile/consulta/obtxml?opt=7&idNorma=1209272 | 2026-12-21 |
| Ficha en leychile.cl | https://www.bcn.cl/leychile/navegar?idNorma=1209272 | 2026-12-21 (la página no cargó por JavaScript; se usó el XML) |
| Garrigues, aplazamiento a oct-2027 (Ley 21.855, D.O. 23-nov-2026) | https://www.garrigues.com/es_ES/noticia/chile-aplaza-octubre-2027-entrada-vigencia-nueva-ley-proteccion-datos-personales-modifica | 2026-12-21 |
| Diario Constitucional, publicación de la Ley 21.855 | https://www.diarioconstitucional.cl/estudios-juridicos/se-publica-ley-que-posterga-la-entrada-en-vigencia-de-la-ley-de-proteccion-de-datos-personales-al-15 | 2026-12-21 (solo en resultados de búsqueda) |
| Diario Oficial 13-dic-2024 (PDF) | https://www.diariooficial.interior.gob.cl/publicaciones/2024/12/13/44023/01/2583630.pdf | 2026-12-21: HTTP 403, no se pudo leer |

## 5. No verificado

- [A VERIFICAR] Texto literal de la Ley 21.855 en fuente oficial (bcn.cl / Diario Oficial). La fecha 15-oct-2027 se verificó en la consolidada de la BCN y en Garrigues, no en la ley modificatoria misma.
- [A VERIFICAR] Si Dicom, boletín comercial y «deudor moroso» se consideran «situación socioeconómica» sensible o solo dato económico del Título III. El art. 13 a) los nombra dentro del régimen especial; la interpretación final depende de la Agencia o de la jurisprudencia. Por eso el veredicto es matizar.
- [A VERIFICAR] Si una patente, tarjeta o cuenta es dato personal en un caso concreto: depende de que la persona sea identificable (art. 2 f).
- [A VERIFICAR] La parte de la versión consolidada marcada 2026-02-05 (artículo transitorio ubicado en `idParte=10527473`): no se leyó qué modificó esa versión.
- No se revisó el reglamento ni circulares de la Agencia de Protección de Datos Personales que puedan afectar categorías.

Esta es una revisión inicial elaborada con apoyo de IA. No es asesoría legal firmada.
