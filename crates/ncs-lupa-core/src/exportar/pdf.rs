// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! PDF tamaño carta a partir del HTML, con el motor HTML de `mupdf`.
//!
//! Se usa `DocumentWriter` y no `Document::convert_to_pdf`: este último, con varias páginas,
//! corrompió la memoria de forma intermitente en las pruebas (mupdf-sys 0.8.0). `DocumentWriter`
//! escribe directo a una ruta: el PDF va solo al destino que elige el usuario, sin archivos temporales
//! (el informe es lo único que la app escribe en disco).
//!
//! Limitación: `DocumentWriter` no expone `close()` y su `Drop` ignora el error del cierre (trailer y
//! tabla xref). Por eso, tras escribir, se reabre el destino y se compara el número de páginas con el
//! del diseño de origen; si no coincide o no abre, se devuelve `Err` y se borra el archivo.

use super::*;
use mupdf::document_writer::DocumentWriter;
use mupdf::{Document, Matrix};

const ANCHO: f32 = 612.0;
const ALTO: f32 = 792.0;
const EM: f32 = 11.0;

fn escribir(doc: &Document, ruta: &Path) -> Result<(), mupdf::Error> {
    let r = ruta.to_str().ok_or_else(|| mupdf::Error::from(std::io::Error::other("ruta no válida")))?;
    let mut w = DocumentWriter::new(r, "pdf", "")?;
    for i in 0..doc.page_count()? {
        let pagina = doc.load_page(i)?;
        let disp = w.begin_page(pagina.bounds()?)?;
        pagina.run(&disp, &Matrix::IDENTITY)?;
        w.end_page(disp)?;
    }
    Ok(())
}

/// Escribe el PDF solo en `destino`. Si algo falla, no deja un archivo a medias en esa ruta.
pub fn pdf(inf: &Informe, destino: &Path) -> Result<(), String> {
    let r = generar(inf, destino);
    if r.is_err() {
        let _ = std::fs::remove_file(destino);
    }
    r
}

fn generar(inf: &Informe, destino: &Path) -> Result<(), String> {
    let fuente = super::html(inf);
    let e = |x: mupdf::Error| format!("no se pudo generar el PDF: {x}");
    let mut doc = Document::from_bytes(fuente.as_bytes(), "text/html").map_err(e)?;
    doc.layout(ANCHO, ALTO, EM).map_err(e)?;
    let esperadas = doc.page_count().map_err(e)?;
    escribir(&doc, destino).map_err(e)?;
    // El cierre del escritor ocurre en `Drop` y su error se pierde: se verifica el resultado.
    let ruta = destino.to_str().ok_or("ruta de destino no válida")?;
    let escrito = Document::open(ruta).map_err(|x| format!("el PDF escrito no se pudo reabrir: {x}"))?;
    let obtenidas = escrito.page_count().map_err(e)?;
    if obtenidas != esperadas {
        return Err(format!("el PDF escrito quedó incompleto ({obtenidas} de {esperadas} páginas)"));
    }
    Ok(())
}
