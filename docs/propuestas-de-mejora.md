# Propuestas de mejora del informe (borrador para revisión)

Sección nueva del informe (HTML y PDF) y de la pantalla de resultados, después del resumen de riesgo.
Cada propuesta aparece **solo si se cumple su condición**. Orden: el de esta lista. Tono: «usted», sin
«cumple», «certifica», «garantiza» ni menciones a abogados.

| # | Condición | Texto |
|---|-----------|-------|
| 1 | Algún archivo con hallazgos | **Arme su inventario de datos.** Use este informe como punto de partida para registrar qué datos personales tiene, dónde están, para qué los usa y quién accede a ellos. |
| 2 | Algún archivo de nivel alto | **Revise primero los archivos de nivel alto.** Confirme si todavía los necesita. La Ley 19.628 (art. 3 c) permite conservar datos personales solo mientras sean necesarios para sus fines; lo que ya no tenga una finalidad vigente, y que ninguna norma le exija conservar, conviene eliminarlo de forma segura, incluidas copias y respaldos. |
| 3 | Algún archivo de nivel alto o medio | **Limite el acceso.** Deje los archivos de nivel alto y medio en carpetas a las que solo entren las personas que los necesitan para su trabajo. |
| 4 | Alguna categoría sensible (salud, biométricos o perfil biológico, origen étnico o racial, vida sexual, orientación sexual o identidad de género, afiliación sindical o gremial, afiliación política o convicciones ideológicas, creencias religiosas) | **Proteja de forma reforzada los posibles datos sensibles.** Se detectaron por palabras clave: una coincidencia es un indicio que usted debe revisar, no una conclusión sobre una persona. Si realmente son datos sensibles, la Ley 19.628 (art. 16) los trata de forma especial: por regla general exige el consentimiento expreso del titular, con excepciones que la propia ley enumera. Revise con qué fundamento los trata, restrinja su acceso y considere cifrarlos. |
| 5 | Categoría NNA | **Cuide los posibles datos de niños, niñas y adolescentes.** La Ley 19.628 (art. 16 quáter) exige tratarlos atendiendo al interés superior del niño, niña o adolescente y a su autonomía progresiva; en general, los de menores de 14 años requieren el consentimiento de sus padres o representantes. Revise que sea necesario tenerlos y quién puede verlos. |
| 6 | Tarjeta o cuenta bancaria | **No guarde datos financieros completos en documentos sueltos.** Enmascare los números de tarjetas y cuentas, o muévalos a un sistema con control de acceso. |
| 7 | Algún archivo con 50 o más RUT distintos | **Reduzca la identificación en las planillas grandes.** Cuando un análisis no necesite saber quién es cada persona, reemplace el RUT por un código interno y guarde por separado, con acceso restringido, la tabla que lo relaciona con la persona (seudonimización, art. 2 l de la Ley 19.628). Los datos seudonimizados siguen siendo datos personales. |
| 8 | Correo o teléfono | **Verifique el origen y el uso de sus listas de contacto.** Según la Ley 19.628 (art. 3), los datos se recolectan con fines específicos e informados, solo se usan para esos fines (o para fines compatibles) y deben limitarse a lo necesario. Si no puede indicar para qué los recogió ni informó a las personas, conviene depurar la lista. |
| 9 | Algún archivo no analizado o página sin texto | **Revise a mano lo que NCS Lupa no pudo leer.** Los archivos protegidos o ilegibles y las páginas escaneadas pueden contener datos personales que este informe no muestra. |

Siempre que haya al menos una propuesta, al final de la sección:

> Estas propuestas son orientativas: se basan solo en lo que NCS Lupa detectó de forma automática y no reemplazan
> una revisión de sus procesos ni constituyen una evaluación de cumplimiento normativo. Las referencias son a la
> Ley 19.628 modificada por la Ley 21.719, cuyas modificaciones rigen desde el 15 de octubre de 2027.

Cierre de contacto (siempre, al final del informe, antes del pie):

> **¿Necesita ir más allá?** NCS Consulting realiza diagnósticos y auditorías técnicas de protección de datos
> personales en sus sistemas y procesos. Escríbanos a contacto@ncsconsulting.cl o visite www.ncsconsulting.cl.

Si se analizó al menos un archivo y ninguno tiene hallazgos, la sección muestra solo: «NCS Lupa no detectó datos personales en los archivos analizados. Puede haber datos que no reconoce (por ejemplo, en imágenes escaneadas o con formatos poco comunes). Si agrega documentos nuevos, vuelva a analizarlos.» (más la nota 9 si corresponde). Si no se analizó ningún archivo, no se muestra este texto: solo la propuesta 9 si corresponde.

## Notas de revisión legal

Revisión de Priscilla (Legal, NCS IA), 2026-12-22. Borrador de apoyo; no es asesoría legal firmada. Fuente del articulado: texto consolidado del proyecto aprobado el 29-ago-2024 (documento referencial de Carey, no oficial), cotejado con `revision-categorias.md` (XML BCN del 2026-12-21). El XML oficial de la BCN respondió 401 en esta sesión. [A VERIFICAR] que numeración y texto de los arts. 2 l, 3 b/c/g, 16 y 16 quáter coincidan literalmente con la ley publicada.

| # | Cambio | Porqué |
|---|--------|--------|
| 1 | Propuesta 2: se cita art. 3 c y se agrega «que ninguna norma le exija conservar». | El principio de proporcionalidad limita la conservación al tiempo necesario (luego, supresión o anonimización). Sin la salvedad, el texto podía inducir a borrar documentos con plazo legal (laboral, tributario). |
| 2 | Propuesta 4, condición: nombres alineados con el art. 2 g (perfil biológico, origen étnico o racial, orientación sexual e identidad de género, sindical o gremial, afiliación política o convicciones ideológicas); se agrega religión como «creencias religiosas». | Coherencia con `revision-categorias.md` §3.B. «Situación socioeconómica» queda fuera a propósito: tiene régimen propio (art. 13 a) y no debe disparar un texto de «datos sensibles». |
| 3 | Propuesta 4, texto: se agrega que son indicios por palabras clave; se reemplaza «la ley les da protección especial» por el fundamento real: art. 16 (consentimiento expreso como regla, excepciones enumeradas). | Evita afirmar que hay datos sensibles (art. 2 g exige que el dato «revele» el rasgo) y precisa el fundamento de licitud. No se listan las excepciones para no sobresimplificar. |
| 4 | Propuesta 5: «posibles datos», se confirma que es art. 16 quáter y se describe su contenido (interés superior, autonomía progresiva, consentimiento de padres o representantes para menores de 14 años). | Número de artículo confirmado en el texto consolidado y en `revision-categorias.md`. Se omite el umbral de 16 años (solo aplica a datos sensibles de adolescentes) para no extender el texto; la expresión «en general» cubre la salvedad legal (cuando la ley lo autorice o mande). |
| 5 | Propuesta 7: se explica que el código debe ir con la tabla de equivalencias separada y protegida; se cita art. 2 l; se aclara que siguen siendo datos personales. | La definición legal exige información adicional «por separado» y sujeta a medidas. Reemplazar el RUT sin separar la clave no seudonimiza, y el dato seudonimizado no es anonimizado. Sin esto el texto sugería que el riesgo desaparece. |
| 6 | Propuesta 8: se reescribe con finalidad (fines específicos, informados, compatibles), minimización y deber de información (art. 3 b, c, g). | «Las personas deben saber para qué se usan» era impreciso: la información al titular es parte del principio de transparencia, y el uso limitado a fines informados es el de finalidad. Se condiciona la depuración a que no pueda indicar finalidad. |
| 7 | Nota final: se agrega «ni constituyen una evaluación de cumplimiento normativo» y la fecha de vigencia 15-oct-2027. | Evita que el informe se lea como constancia de cumplimiento y que se lea el articulado como ya exigible. Vigencia verificada en `revision-categorias.md` §1 (Ley 21.855 aún [A VERIFICAR] en fuente oficial). |
| 8 | Cierre de contacto: se aclara entre paréntesis qué son las «auditorías» y que no son la certificación de la Agencia. | Riesgo medio: la Ley 19.628 modificada prevé que la Agencia certifique modelos de prevención de infracciones; «auditorías» sin aclaración podría confundirse con eso, o con una auditoría independiente que concluya sobre cumplimiento. [A VERIFICAR] el artículo de la certificación (en el proyecto de 2024, arts. 51 y ss.; no confirmado en el texto final). Alternativa más segura si el dueño la acepta: «revisiones y diagnósticos». |

Sin cambio, revisadas: propuestas 1, 3, 6 y 9 (no afirman contenido legal; la 1 usa «inventario» como buena práctica, sin llamarlo obligación, según `revision-categorias.md` §3.F). Cumplen las reglas de marca: sin «cumple», «certifica», «garantiza» ni «acredita»; sin precios, abogados ni asesoría; trato de «usted». El único uso de «certificación» es para negar que NCS la otorgue.


Decisión (2026-12-22): el cierre usa «auditorías técnicas» en vez del paréntesis aclaratorio; «técnicas» basta para no confundirlo con la certificación de la Agencia y deja el llamado más directo.
