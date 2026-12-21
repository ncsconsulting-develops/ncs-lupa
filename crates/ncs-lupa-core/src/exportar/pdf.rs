// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! PDF tamaño carta a partir del HTML, con el motor HTML de `mupdf`.
//!
//! Se usa `DocumentWriter` y no `Document::convert_to_pdf`: este último, con varias páginas,
//! corrompió la memoria de forma intermitente en las pruebas (mupdf-sys 0.8.0). `DocumentWriter`
//! solo escribe a una ruta, así que el PDF pasa por un archivo temporal que se borra de inmediato.

use super::*;
use mupdf::document_writer::DocumentWriter;
use mupdf::{Document, Matrix};
use std::sync::atomic::{AtomicU64, Ordering};

const ANCHO: f32 = 612.0;
const ALTO: f32 = 792.0;
const EM: f32 = 11.0;

static CONTADOR: AtomicU64 = AtomicU64::new(0);

/// Borra el archivo temporal al salir, también si hay error.
struct Temporal(PathBuf);

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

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

pub fn pdf(inf: &Informe) -> Result<Vec<u8>, String> {
    let fuente = super::html(inf);
    let e = |x: mupdf::Error| format!("no se pudo generar el PDF: {x}");
    let mut doc = Document::from_bytes(fuente.as_bytes(), "text/html").map_err(e)?;
    doc.layout(ANCHO, ALTO, EM).map_err(e)?;
    let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
    let tmp = Temporal(std::env::temp_dir().join(format!("ncs-lupa-{}-{n}.pdf", std::process::id())));
    escribir(&doc, &tmp.0).map_err(e)?;
    std::fs::read(&tmp.0).map_err(|x| format!("no se pudo leer el PDF generado: {x}"))
}
