// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! TXT y CSV.

use super::{Lectura, agrupar, fila_a_texto, ilegible, trocear_fila};
use crate::modelo::Ubicacion;
use std::path::Path;

/// UTF-8 válido (sin BOM), UTF-16 con BOM o, si no, Windows-1252.
fn decodificar(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return encoding_rs::UTF_16LE.decode_without_bom_handling(&bytes[2..]).0.into_owned();
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return encoding_rs::UTF_16BE.decode_without_bom_handling(&bytes[2..]).0.into_owned();
    }
    let sin_bom = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(sin_bom) {
        Ok(s) => s.to_string(),
        Err(_) => encoding_rs::WINDOWS_1252.decode_without_bom_handling(sin_bom).0.into_owned(),
    }
}

fn leer_decodificado(ruta: &Path) -> Result<String, Lectura> {
    std::fs::read(ruta).map(|b| decodificar(&b)).map_err(|_| ilegible("no se pudo leer el archivo"))
}

pub fn leer_txt(ruta: &Path) -> Lectura {
    let t = match leer_decodificado(ruta) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let items: Vec<(u32, String)> = t.lines().enumerate().map(|(i, l)| (i as u32 + 1, l.to_string())).collect();
    Lectura::Texto { fragmentos: agrupar(items, Ubicacion::Linea), paginas_sin_texto: vec![] }
}

/// Separador con más apariciones (fuera de comillas) en la primera línea con contenido.
fn detectar_separador(t: &str) -> char {
    let linea = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let (mut dentro, mut pv, mut co, mut tb) = (false, 0, 0, 0);
    for c in linea.chars() {
        match c {
            '"' => dentro = !dentro,
            ';' if !dentro => pv += 1,
            ',' if !dentro => co += 1,
            '\t' if !dentro => tb += 1,
            _ => {}
        }
    }
    if pv >= co && pv >= tb && pv > 0 {
        ';'
    } else if co >= tb && co > 0 {
        ','
    } else if tb > 0 {
        '\t'
    } else {
        ','
    }
}

/// Largo (en bytes) desde el cual un campo entre comillas se da por mal cerrado: se sale del modo
/// comillas y el resto sigue en el mismo campo, para no correr las columnas siguientes. El tope
/// de memoria lo da `MAX_REGISTRO`.
const MAX_CAMPO: usize = 20_000;
/// Largo máximo (en bytes) de un registro: pasado el tope empieza otro registro.
const MAX_REGISTRO: usize = 200_000;

/// Registros CSV (RFC 4180): comillas dobles, `""` escapado, separadores y saltos dentro de comillas.
struct Registros<'a> {
    it: std::iter::Peekable<std::str::Chars<'a>>,
    sep: char,
}

impl Iterator for Registros<'_> {
    type Item = Vec<String>;
    fn next(&mut self) -> Option<Vec<String>> {
        self.it.peek()?;
        let mut campos = Vec::new();
        let mut campo = String::new();
        let mut entre_comillas = false;
        let mut total = 0usize;
        while let Some(c) = self.it.next() {
            // Topes de tamaño: una comilla suelta no puede convertir el archivo en un solo registro.
            total += c.len_utf8();
            if total > MAX_REGISTRO {
                campo.push(c);
                break;
            }
            if campo.len() >= MAX_CAMPO && entre_comillas {
                // Comilla sin cerrar: se la trata como suelta y se sigue leyendo con normalidad.
                entre_comillas = false;
            }
            if entre_comillas {
                if c == '"' {
                    if self.it.peek() == Some(&'"') {
                        self.it.next();
                        campo.push('"');
                    } else {
                        entre_comillas = false;
                    }
                } else {
                    campo.push(c);
                }
            } else if c == '"' && campo.is_empty() {
                entre_comillas = true;
            } else if c == self.sep {
                campos.push(std::mem::take(&mut campo));
            } else if c == '\n' {
                break;
            } else if c == '\r' {
                if self.it.peek() == Some(&'\n') {
                    self.it.next();
                }
                break;
            } else {
                campo.push(c);
            }
        }
        campos.push(campo);
        Some(campos)
    }
}

pub fn leer_csv(ruta: &Path) -> Lectura {
    let t = match leer_decodificado(ruta) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let sep = detectar_separador(&t);
    let registros = Registros { it: t.chars().peekable(), sep };
    let mut encabezados: Option<Vec<String>> = None;
    let mut fragmentos = Vec::new();
    // La fila es el número de registro (como la mostraría una planilla), no la línea física.
    for (i, celdas) in registros.enumerate() {
        let fila = i as u32 + 1;
        if celdas.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        match &encabezados {
            None => encabezados = Some(celdas),
            Some(h) => {
                if let Some(texto) = fila_a_texto(h, &celdas) {
                    trocear_fila(&Ubicacion::Fila { hoja: String::new(), fila }, texto, &mut fragmentos);
                }
            }
        }
    }
    Lectura::Texto { fragmentos, paginas_sin_texto: vec![] }
}
