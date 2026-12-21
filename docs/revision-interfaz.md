# Revisión de interfaz · NCS Lupa v1

Revisión por lectura de código (sin captura de pantalla; no se ejecutó la app). Archivos: `app/src/App.tsx`, `estilos.css`, `pantallas/*`, `locales/es.json`. Rutas relativas a `/Users/nicocuevas/ncs-build/ncs-lupa/v1/app/src/`.

**Veredicto: APROBADO CON CAMBIOS.** Hay 1 bloqueante de texto (falsa garantía en «sin hallazgos») y 8 importantes. Contraste de texto, foco, aria básico y trato de «usted» están bien.

Conteo: Bloqueante 1 · Importante 8 · Menor 10.

---

## Contraste calculado (WCAG 2.x)

Texto normal ≥ 4,5:1; componentes y bordes de controles ≥ 3:1.

| Par | Oscuro (fondo / panel / panel-2) | Claro (fondo / panel / panel-2) |
|---|---|---|
| `--texto` | 14,63 / 13,28 / 11,69 | 13,99 / 15,71 / 16,70 |
| `--tenue` | 7,62 / 6,91 / 6,08 | 5,21 / 5,85 / 6,22 |
| `--foco` (enlaces y anillo) | 8,22 / 7,46 / 6,57 | 4,80 / 5,39 / 5,73 |
| `--ok` | 9,38 / 8,51 / 7,49 | 5,49 / 6,16 / 6,55 |
| `--alto` | 7,79 / 7,07 / 6,22 | 6,26 / 7,03 / 7,47 |
| `--medio` | 11,58 / 10,51 / 9,25 | 6,09 / 6,84 / 7,27 |
| `--bajo` | 10,06 / 9,13 / 8,03 | 6,57 / 7,38 / 7,84 |
| blanco sobre `--acento-fondo` | 5,37 | 5,30 |
| `--acento-fondo` vs fondo/panel (botón principal) | 3,31 / 3,00 | 4,44 / 4,99 |
| **`--borde` vs fondo / panel** | **1,51 / 1,37** | **1,21 / 1,36** |

Todo el texto pasa AA en ambos temas. **Falla solo el contraste no textual de `--borde`** (hallazgo I-6).

---

## Bloqueante

### B-1 · «Sin hallazgos» se lee como garantía de ausencia de datos
- `locales/es.json:61` (`sin_hallazgos_archivo`), `es.json:90` (`nivel.SinHallazgos`), `pantallas/DetalleArchivo.tsx:20`, `Resultados.tsx:70` (tarjeta «Con datos personales»).
- Qué pasa: la herramienta usa reglas y no lee imágenes. Aun así, «No se encontraron datos personales en este archivo» afirma una ausencia. En una herramienta de la Ley 21.719 eso invita a tomar el resultado como dictamen. No hay ningún aviso de alcance en Resultados.
- Arreglo:
  - `sin_hallazgos_archivo`: «NCS Lupa no detectó datos personales en este archivo con sus reglas. Esto no asegura que no los contenga.»
  - Aviso fijo bajo las tarjetas, `<p className="tenue pequeno">` (clave nueva `resultados.alcance`): «Este informe es una ayuda de revisión: detecta patrones conocidos y puede omitir datos o marcar de más. No es una evaluación de cumplimiento de la ley.»
  - Reforzar en `Exportar` (`es.json:75`) añadiendo la misma frase al informe exportado, si el generador lo permite (fuera de esta revisión).

---

## Importante

### I-1 · Carpeta sin archivos compatibles: estado vacío engañoso
- `pantallas/Resultados.tsx:138`, `es.json:52`.
- Con `informe.archivos.length === 0` la tabla muestra «Ningún archivo coincide con el filtro», aunque no hay filtro. Además los filtros y el encabezado de la tabla siguen visibles.
- Arreglo: si `informe.archivos.length === 0`, mostrar en lugar de filtros y tabla: «No se encontraron archivos que NCS Lupa pueda leer en lo que eligió. Revise los formatos admitidos (PDF, Word, Excel, CSV y texto) e intente con otra carpeta.» Botón principal «Elegir otra carpeta».

### I-2 · En ventanas angostas el detalle queda fuera de vista y sin foco
- `estilos.css:111-112` (columna única bajo 900 px), `Resultados.tsx:125` y `140`.
- A 760 px el panel «Detalle» baja bajo la tabla (hasta 420 px de alto). Al elegir un archivo nada pasa a la vista, y para lector de pantalla tampoco se anuncia el cambio.
- Arreglo: poner `tabIndex={-1}` y una `ref` en `<aside>`; en `onClick` llamar `ref.current?.focus({preventScroll:false}); ref.current?.scrollIntoView({block:"nearest"})` solo si `matchMedia("(max-width: 900px)").matches`. Añadir `aria-live="polite"` en el h3 del detalle.

### I-3 · Cancelar el análisis vuelve a Inicio sin decir nada
- `App.tsx:33` (`inf` nulo → `setPantalla("inicio")`).
- La persona no sabe si se canceló o falló, y el foco se pierde (el botón desaparece).
- Arreglo: guardar `aviso` y mostrarlo en Inicio con `role="status"`: «Análisis cancelado. No se guardó ningún resultado.» Al cambiar de pantalla, mover el foco al `<h1>` de la pantalla nueva (`tabIndex={-1}` + `ref.focus()` en `useEffect`).

### I-4 · Pasar a Privacidad durante el análisis y terminar ahí
- `App.tsx:33,47-49,67`.
- Si el análisis termina mientras está en Privacidad, la pantalla salta sola a Resultados (o a Inicio con error) sin aviso. El valor `previa = "analizando"` también queda obsoleto.
- Arreglo: no cambiar `pantalla` al terminar si está en `garantias`; guardar el destino en `previa` y mostrar en Privacidad un `role="status"`: «El análisis terminó. Vuelva para ver los resultados.» (con el botón «Volver» ya existente).

### I-5 · Exportar: sin estado de carga y diálogo sin control de errores
- `pantallas/Exportar.tsx:21-26, 45, 50-54`.
- `ocupado` solo deshabilita los botones (opacity 0,5); no hay texto de progreso y un PDF grande parece colgado. `save()` está fuera del `try`: si falla, es una promesa rechazada sin mensaje. El éxito no dice dónde quedó el archivo. El detalle del error puede venir técnico.
- Arreglo: texto «Guardando…» con `role="status"` mientras `ocupado`, y `aria-busy` en la sección. Meter `save()` dentro del `try`. Éxito: «Informe guardado en {carpeta}.» Error: «No se pudo guardar el informe. Revise que tenga espacio y permiso en esa carpeta e intente de nuevo.» (el detalle técnico, entre paréntesis y en `tenue`).

### I-6 · Bordes de controles bajo 3:1
- `estilos.css:9,30` (`--borde`), usado en `button, select` (l. 47-54), `.zona` (l. 88), `.tabla-caja`, `.detalle`.
- `select` y botones secundarios (sin relleno distinto del panel) se distinguen solo por un borde de 1,2-1,5:1: incumple 1.4.11. La zona de arrastre punteada también.
- Arreglo: oscuro `--borde-control: #6b7385` (≈3,6:1 sobre `#15181e`, 3,3:1 sobre `#1d2129`); claro `--borde-control: #7c8392` (≈3,2:1 sobre `#e9ebef`, 3,5:1 sobre `#f7f8fa`). Usarlo en `button, select` y `.zona`; dejar `--borde` para divisiones decorativas.

### I-7 · Objetivos pequeños en enlaces y orden de columnas
- `estilos.css:59-61` (`min-height:0; min-width:0; padding:0 2px`) para «Privacidad», «¿Cómo sé que no envía nada?», «Volver», nombres de archivo y cabeceras ordenables.
- Alto real ≈ 17 px: incumple el mínimo de 24 px de WCAG 2.2 (2.5.8) y es incómodo con trackpad.
- Arreglo: `min-height: 28px; padding: 4px 6px; display: inline-flex; align-items: center;` en `button.enlace, button.enlace-orden, button.enlace-fila`; `td button.enlace-fila { width: 100%; min-height: 32px; }`.

### I-8 · Garantías: copiar sin error ni anuncio, y bloque de código mal etiquetado
- `pantallas/Garantias.tsx:11-16, 20-22`.
- Si falla `navigator.clipboard` se hace `setCopiado(false)` sin avisar. El cambio «Copiar» → «Copiado» no se anuncia. El `<code tabIndex={0}>` es una parada de tabulación sin nombre.
- Arreglo: estado `fallo`; texto «No se pudo copiar. Selecciónelo y cópielo con ⌘C.» en `role="status"`. Añadir `<span className="solo-lector" role="status">{copiado ? "Copiado al portapapeles" : ""}</span>`. En `<code>`: `role="textbox" aria-readonly="true" aria-label={etiqueta}` (o quitar `tabIndex` y dejar que `user-select: all` haga el trabajo).

### I-9 · Texto de capa «sistema» presente en el catálogo
- `locales/es.json:139`, gobernado por `garantias.capa_sistema_verificada: false` (`es.json:129`, `garantias.ts:11-14`).
- Hoy no se muestra y la lógica es correcta, pero la frase prohibida «El sistema bloquea la red» vive en el archivo y se activa con un solo `true` manual.
- Arreglo: mientras no esté verificado en `docs/privacidad-verificada.md`, reemplazar el valor por una frase permitida y verificable, p. ej. «macOS permite revisar las conexiones de cada aplicación en Monitor de actividad > Red.» (confirmar antes con quien lleva la verificación) o quitar la clave y la rama de `garantias.ts`. En ningún caso usar «bloquea».

---

## Menor

1. **Lema con sabor de dictamen.** `es.json:4`: «Analizador de documentos según la Ley 21.719» → «Datos personales en sus documentos · Ley 21.719».
2. **Plurales rotos.** `es.json:59` («1 hallazgos») y `es.json:69` («páginas 1»). Usar claves `_uno`/`_otros` o formatear: «1 hallazgo, 1 distinto» / «página 1».
3. **Clave sin usar y texto crudo.** `resultados.regla` («Motivo del nivel», `es.json:57`) no se muestra: `DetalleArchivo.tsx:18` imprime `archivo.regla` sin etiqueta. Mostrar «Motivo del nivel: {regla}» y confirmar que `regla` es texto legible en español.
4. **Error de detalle persistente.** `DetalleArchivo.tsx:9,50`: el `error` queda al cambiar de archivo. Usar `<DetalleArchivo key={archivo.ruta} …>` en `Resultados.tsx:141`.
5. **Jerarquía de acciones.** `Resultados.tsx:63`: «Analizar otra carpeta» es el botón principal (rojo) y «Guardar informe» queda al final de la página con botones neutros. Hacer «Analizar otra carpeta» neutro y el primer botón de Exportar `principal`; añadir un enlace «Ir a guardar informe» (`href="#exportar-titulo"`) junto al título.
6. **Anuncios excesivos.** `Analizando.tsx:19`: `aria-live="polite"` en cada archivo satura el lector. Poner el `role="status"` en un `<span class="solo-lector">` que se actualice cada 10 % o cada 5 s; dejar el texto visible sin `aria-live`.
7. **Botón «Cancelando» pierde el foco.** `Analizando.tsx:29`: `disabled` quita el foco. Usar `aria-disabled="true"` y mantener el foco. Texto «Cancelando…».
8. **Ruta larga recortada al final.** `estilos.css:99`: `.archivo-actual` oculta el final de la ruta (lo importante). Añadir `direction: rtl; text-align: left;` o mostrar solo `nombreDe(avance.actual)`, con `title` completo.
9. **Errores técnicos al usuario.** `es.json:19,84,126`: `{detalle}` y `{razon}` llegan del Rust sin traducir. Pasar por una tabla de mensajes en español o anteponer «Detalle técnico:» en `tenue pequeno`.
10. **Jerga en Privacidad.** `es.json:133-135,142`: «sandbox», «CSP», «origenes», «Permisos de la aplicación firmados». Sugerencia: «macOS limita la aplicación a los archivos que usted elige.» / «La interfaz no puede conectarse a direcciones de internet.» / «Verifique los permisos firmados de la aplicación. Ejecute este comando en la Terminal:».

---

## Lo que está bien
- Tema claro/oscuro automático con `color-scheme` y todos los textos sobre 4,5:1; nivel de riesgo con punto + texto (no solo color).
- Foco visible global (`:focus-visible`, `--foco` ≥ 4,8:1), `prefers-reduced-motion`, `lang="es"`, `aria-sort`, `aria-pressed`, `aria-label` en tabla y botones de orden.
- Estados: error en Inicio y Exportar con `role="alert"`; vacíos de «no analizados» y «sin texto»; `progress` indeterminado antes del primer avance.
- Responsivo hasta 760 px (`minWidth` de la ventana): sin scroll horizontal; `word-break` en rutas; tarjetas con `auto-fill`.
- Microcopy en «usted» consistente, sin voseo; sin «cumple/no cumple», «certifica», abogados, OTEC/SENCE, precios ni clientes. Aviso sobre nombres sin enmascarar y ejemplos enmascarados.
