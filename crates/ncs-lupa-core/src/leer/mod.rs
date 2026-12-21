// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Lectores de formatos: convierten un archivo en `Fragmento`s para los detectores.
//!
//! Los mensajes de `Motivo::Ilegible` son siempre razones técnicas fijas: nunca contienen
//! texto del documento.

mod docx;
mod pdf;
mod planilla;
mod texto;

use crate::modelo::{Fragmento, Motivo, Ubicacion};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

/// Límite de tamaño: 200 MB.
pub const LIMITE_BYTES: u64 = 200 * 1024 * 1024;
/// Largo máximo de un fragmento de texto corrido (párrafos y líneas).
pub(crate) const MAX_FRAGMENTO: usize = 2000;
/// Firma de un contenedor OLE2/CFB: así se guardan los Office cifrados.
const FIRMA_OLE: [u8; 4] = [0xD0, 0xCF, 0x11, 0xE0];

#[derive(Debug)]
pub enum Lectura {
    Texto { fragmentos: Vec<Fragmento>, paginas_sin_texto: Vec<u32> },
    NoAnalizado(Motivo),
    NoSoportado,
}

pub(crate) fn ilegible(razon: &str) -> Lectura {
    Lectura::NoAnalizado(Motivo::Ilegible(razon.to_string()))
}

/// Lee `ruta` según su extensión (sin distinguir mayúsculas). No entra en pánico.
pub fn leer(ruta: &Path) -> Lectura {
    let ext = ruta.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    if !matches!(ext.as_str(), "pdf" | "docx" | "xlsx" | "xlsm" | "xls" | "ods" | "csv" | "txt") {
        return Lectura::NoSoportado;
    }
    let meta = match std::fs::metadata(ruta) {
        Ok(m) if m.is_file() => m,
        Ok(_) => return ilegible("no es un archivo"),
        Err(_) => return ilegible("no se pudo acceder al archivo"),
    };
    if meta.len() > LIMITE_BYTES {
        return Lectura::NoAnalizado(Motivo::DemasiadoGrande);
    }
    // Office moderno cifrado con clave: contenedor OLE2 en vez de ZIP.
    if matches!(ext.as_str(), "docx" | "xlsx" | "xlsm" | "ods") && empieza_con_ole(ruta) {
        return Lectura::NoAnalizado(Motivo::Protegido);
    }
    if matches!(ext.as_str(), "docx" | "xlsx" | "xlsm" | "ods") && expandido_de_mas(ruta) {
        return ilegible(MSG_EXPANDIDO);
    }
    let r = catch_unwind(AssertUnwindSafe(|| match ext.as_str() {
        "pdf" => pdf::leer(ruta),
        "docx" => docx::leer(ruta),
        "xlsx" | "xlsm" | "xls" | "ods" => planilla::leer(ruta, &ext),
        "csv" => texto::leer_csv(ruta),
        _ => texto::leer_txt(ruta),
    }));
    r.unwrap_or_else(|_| ilegible("fallo interno del lector"))
}

/// Tope de lo que se descomprime de un contenedor ZIP (suma de entradas).
pub(crate) const MAX_EXPANDIDO: u64 = 256 * 1024 * 1024;
/// Razón fija para contenedores que se expanden de más.
pub(crate) const MSG_EXPANDIDO: &str = "archivo demasiado expandido";

/// Revisa los tamaños declarados del ZIP antes de que un lector lo infle en memoria:
/// suma > 256 MB, o una entrada de 1 MB o más con razón descomprimido/comprimido > 100.
fn expandido_de_mas(ruta: &Path) -> bool {
    let Ok(f) = std::fs::File::open(ruta) else { return false };
    let Ok(mut zip) = zip::ZipArchive::new(f) else { return false };
    let mut suma = 0u64;
    for i in 0..zip.len() {
        let Ok(e) = zip.by_index_raw(i) else { continue };
        let (u, c) = (e.size(), e.compressed_size());
        suma = suma.saturating_add(u);
        if suma > MAX_EXPANDIDO || (u >= 1024 * 1024 && u / c.max(1) > 100) {
            return true;
        }
    }
    false
}

fn empieza_con_ole(ruta: &Path) -> bool {
    use std::io::Read;
    let mut b = [0u8; 4];
    std::fs::File::open(ruta).and_then(|mut f| f.read_exact(&mut b)).is_ok() && b == FIRMA_OLE
}

/// `"Enc1: v1 | Enc2: v2"`; omite celdas vacías. `None` si la fila no tiene contenido.
pub(crate) fn fila_a_texto(encabezados: &[String], celdas: &[String]) -> Option<String> {
    let mut partes = Vec::new();
    for (i, c) in celdas.iter().enumerate() {
        let v = c.trim();
        if v.is_empty() {
            continue;
        }
        match encabezados.get(i).map(|h| h.trim()).filter(|h| !h.is_empty()) {
            Some(h) => partes.push(format!("{h}: {v}")),
            None => partes.push(v.to_string()),
        }
    }
    if partes.is_empty() { None } else { Some(partes.join(" | ")) }
}

/// Agrupa elementos numerados consecutivos en fragmentos de hasta `MAX_FRAGMENTO` caracteres,
/// unidos con salto de línea. La ubicación es la del primer elemento del grupo.
pub(crate) fn agrupar(items: Vec<(u32, String)>, ubic: fn(u32) -> Ubicacion) -> Vec<Fragmento> {
    let mut out = Vec::new();
    let mut idx = 0u32;
    let mut buf = String::new();
    let mut largo = 0usize;
    let vaciar = |out: &mut Vec<Fragmento>, buf: &mut String, largo: &mut usize, idx: u32| {
        if !buf.is_empty() {
            out.push(Fragmento { ubicacion: ubic(idx), texto: std::mem::take(buf) });
            *largo = 0;
        }
    };
    for (n, t) in items {
        let t = t.trim();
        if t.is_empty() {
            continue;
        }
        // Un solo elemento más largo que el límite se parte en trozos.
        let chars: Vec<char> = t.chars().collect();
        for trozo in chars.chunks(MAX_FRAGMENTO) {
            let l = trozo.len();
            if !buf.is_empty() && largo + 1 + l > MAX_FRAGMENTO {
                vaciar(&mut out, &mut buf, &mut largo, idx);
            }
            if buf.is_empty() {
                idx = n;
            } else {
                buf.push('\n');
                largo += 1;
            }
            buf.extend(trozo);
            largo += l;
        }
    }
    vaciar(&mut out, &mut buf, &mut largo, idx);
    out
}

/// Parte el texto de una fila en trozos de hasta `MAX_FRAGMENTO` caracteres. Cada trozo conserva
/// la ubicación de la fila: no se mezclan filas distintas en un mismo fragmento.
pub(crate) fn trocear_fila(ubicacion: &Ubicacion, texto: String, out: &mut Vec<Fragmento>) {
    if texto.chars().take(MAX_FRAGMENTO + 1).count() <= MAX_FRAGMENTO {
        out.push(Fragmento { ubicacion: ubicacion.clone(), texto });
        return;
    }
    let mut resto = texto.as_str();
    while !resto.is_empty() {
        let corte = resto.char_indices().nth(MAX_FRAGMENTO).map_or(resto.len(), |(i, _)| i);
        let (trozo, sigue) = resto.split_at(corte);
        out.push(Fragmento { ubicacion: ubicacion.clone(), texto: trozo.to_string() });
        resto = sigue;
    }
}
