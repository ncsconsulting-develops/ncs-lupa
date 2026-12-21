// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! DOCX: `word/document.xml` (párrafos y filas de tabla, en orden de documento).

use super::{Lectura, MAX_EXPANDIDO, MSG_EXPANDIDO, agrupar, ilegible};
use crate::modelo::Ubicacion;
use quick_xml::Reader;
use quick_xml::events::Event;
use std::io::Read;
use std::path::Path;


pub fn leer(ruta: &Path) -> Lectura {
    let Ok(archivo) = std::fs::File::open(ruta) else { return ilegible("no se pudo leer el archivo") };
    let Ok(mut zip) = zip::ZipArchive::new(archivo) else { return ilegible("no es un DOCX válido") };
    let Ok(entrada) = zip.by_name("word/document.xml") else { return ilegible("no es un DOCX válido") };
    let mut xml = Vec::new();
    if entrada.take(MAX_EXPANDIDO + 1).read_to_end(&mut xml).is_err() {
        return ilegible("DOCX dañado");
    }
    if xml.len() as u64 > MAX_EXPANDIDO {
        return ilegible(MSG_EXPANDIDO);
    }
    match extraer(&xml) {
        Some(items) => Lectura::Texto { fragmentos: agrupar(items, Ubicacion::Parrafo), paginas_sin_texto: vec![] },
        None => ilegible("DOCX dañado"),
    }
}

/// Elementos (párrafo o fila de tabla) numerados desde 1. `None` si el XML está dañado.
fn extraer(xml: &[u8]) -> Option<Vec<(u32, String)>> {
    let mut lector = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut items = Vec::new();
    let mut n = 0u32;
    let mut en_texto = false;
    let mut prof_p = 0u32;
    let mut parrafo = String::new();
    let mut prof_tabla = 0u32;
    let mut celda = String::new();
    let mut celdas: Vec<String> = Vec::new();
    loop {
        match lector.read_event_into(&mut buf) {
            Err(_) => return None,
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"p" => prof_p += 1,
                b"t" => en_texto = true,
                b"tbl" => prof_tabla += 1,
                b"tc" if prof_tabla == 1 => celda.clear(),
                b"tr" if prof_tabla == 1 => celdas.clear(),
                _ => {}
            },
            Ok(Event::Empty(e)) => match e.local_name().as_ref() {
                b"tab" => parrafo.push('\t'),
                b"br" | b"cr" => parrafo.push('\n'),
                _ => {}
            },
            Ok(Event::Text(t)) if en_texto => {
                let s = t.unescape().map(|c| c.into_owned()).unwrap_or_default();
                parrafo.push_str(&s);
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"t" => en_texto = false,
                b"p" => {
                    prof_p = prof_p.saturating_sub(1);
                    if prof_p == 0 {
                        let t = std::mem::take(&mut parrafo);
                        if prof_tabla > 0 {
                            if !celda.is_empty() && !t.trim().is_empty() {
                                celda.push(' ');
                            }
                            celda.push_str(t.trim());
                        } else {
                            n += 1;
                            items.push((n, t));
                        }
                    }
                }
                b"tc" if prof_tabla == 1 => celdas.push(std::mem::take(&mut celda)),
                b"tr" if prof_tabla == 1 => {
                    n += 1;
                    let fila: Vec<&str> = celdas.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).collect();
                    items.push((n, fila.join(" | ")));
                    celdas.clear();
                }
                b"tbl" => prof_tabla = prof_tabla.saturating_sub(1),
                _ => {}
            },
            _ => {}
        }
        buf.clear();
    }
    Some(items)
}
