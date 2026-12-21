// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! XLSX, XLSM, XLS y ODS con `calamine`.

use super::{Lectura, fila_a_texto, ilegible};
use crate::modelo::{Fragmento, Motivo, Ubicacion};
use calamine::{Data, Ods, Reader, Xls, Xlsx, open_workbook};
use std::fmt::Display;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

fn error(e: &dyn Display) -> Lectura {
    let m = e.to_string().to_lowercase();
    if m.contains("password") || m.contains("encrypt") {
        Lectura::NoAnalizado(Motivo::Protegido)
    } else {
        ilegible("planilla ilegible o dañada")
    }
}

fn celda(d: &Data) -> String {
    match d {
        Data::Empty | Data::Error(_) => String::new(),
        Data::DateTime(e) if e.is_datetime() => {
            let (a, m, d, h, mi, ..) = e.to_ymd_hms_milli();
            if h == 0 && mi == 0 { format!("{d:02}/{m:02}/{a:04}") } else { format!("{d:02}/{m:02}/{a:04} {h:02}:{mi:02}") }
        }
        otro => otro.to_string(),
    }
}

fn recorrer<R>(mut libro: R) -> Lectura
where
    R: Reader<BufReader<File>>,
    R::Error: Display,
{
    let mut fragmentos = Vec::new();
    for hoja in libro.sheet_names() {
        let rango = match libro.worksheet_range(&hoja) {
            Ok(r) => r,
            Err(e) => return error(&e),
        };
        let Some((fila0, _)) = rango.start() else { continue };
        let mut encabezados: Option<Vec<String>> = None;
        for (i, fila) in rango.rows().enumerate() {
            let celdas: Vec<String> = fila.iter().map(celda).collect();
            if celdas.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            match &encabezados {
                None => encabezados = Some(celdas),
                Some(h) => {
                    if let Some(texto) = fila_a_texto(h, &celdas) {
                        let fila = fila0 + i as u32 + 1;
                        fragmentos.push(Fragmento { ubicacion: Ubicacion::Fila { hoja: hoja.clone(), fila }, texto });
                    }
                }
            }
        }
    }
    Lectura::Texto { fragmentos, paginas_sin_texto: vec![] }
}

pub fn leer(ruta: &Path, ext: &str) -> Lectura {
    match ext {
        "xls" => match open_workbook::<Xls<_>, _>(ruta) {
            Ok(l) => recorrer(l),
            Err(e) => error(&e),
        },
        "ods" => match open_workbook::<Ods<_>, _>(ruta) {
            Ok(l) => recorrer(l),
            Err(e) => error(&e),
        },
        _ => match open_workbook::<Xlsx<_>, _>(ruta) {
            Ok(l) => recorrer(l),
            Err(e) => error(&e),
        },
    }
}
