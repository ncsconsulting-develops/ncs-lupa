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
        // Un solo elemento más largo que el límite se parte en trozos, en bordes naturales.
        for trozo in partir(t) {
            let l = trozo.chars().count();
            if !buf.is_empty() && largo + 1 + l > MAX_FRAGMENTO {
                vaciar(&mut out, &mut buf, &mut largo, idx);
            }
            if buf.is_empty() {
                idx = n;
            } else {
                buf.push('\n');
                largo += 1;
            }
            buf.push_str(trozo);
            largo += l;
        }
    }
    vaciar(&mut out, &mut buf, &mut largo, idx);
    out
}

/// Ventana (en caracteres) al final del trozo donde se busca un borde natural de corte.
const VENTANA_CORTE: usize = 300;

/// Parte `texto` en trozos de a lo sumo `MAX_FRAGMENTO` caracteres sin perder ni repetir nada
/// (concatenados reproducen la entrada). El corte se busca hacia atrás dentro de los últimos
/// `VENTANA_CORTE` caracteres: primero tras un separador de celda `" | "`, luego tras un salto de
/// línea y luego tras cualquier espacio en blanco; si no hay ninguno, corta duro. Así un valor
/// (RUT, correo) no queda partido en dos trozos y sin detectar.
pub(crate) fn partir(texto: &str) -> Vec<&str> {
    let mut piezas = Vec::new();
    let mut resto = texto;
    while !resto.is_empty() {
        let Some((fin, _)) = resto.char_indices().nth(MAX_FRAGMENTO) else {
            piezas.push(resto);
            break;
        };
        let desde = resto.char_indices().nth(MAX_FRAGMENTO - VENTANA_CORTE).map_or(0, |(i, _)| i);
        let ventana = &resto[desde..fin];
        let corte = ventana
            .rfind(" | ")
            .map(|i| i + 3)
            .or_else(|| ventana.rfind('\n').map(|i| i + 1))
            .or_else(|| ventana.char_indices().rev().find(|(_, c)| c.is_whitespace()).map(|(i, c)| i + c.len_utf8()))
            .map_or(fin, |i| desde + i);
        let (pieza, sigue) = resto.split_at(corte);
        piezas.push(pieza);
        resto = sigue;
    }
    piezas
}

/// Parte el texto de una fila en trozos de hasta `MAX_FRAGMENTO` caracteres. Cada trozo conserva
/// la ubicación de la fila: no se mezclan filas distintas en un mismo fragmento.
pub(crate) fn trocear_fila(ubicacion: &Ubicacion, texto: String, out: &mut Vec<Fragmento>) {
    if texto.chars().take(MAX_FRAGMENTO + 1).count() <= MAX_FRAGMENTO {
        out.push(Fragmento { ubicacion: ubicacion.clone(), texto });
        return;
    }
    for trozo in partir(&texto) {
        out.push(Fragmento { ubicacion: ubicacion.clone(), texto: trozo.to_string() });
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn verificar(t: &str) -> Vec<&str> {
        let ps = partir(t);
        assert_eq!(ps.concat(), t);
        assert!(ps.iter().all(|p| !p.is_empty() && p.chars().count() <= MAX_FRAGMENTO));
        ps
    }

    #[test]
    fn corto_y_vacio() {
        assert!(partir("").is_empty());
        assert_eq!(verificar("hola"), vec!["hola"]);
    }

    #[test]
    fn corta_en_espacio_multibyte() {
        let t = "ñandú árbol ".repeat(600);
        let ps = verificar(&t);
        assert!(ps.len() >= 3);
        assert!(ps.iter().take(ps.len() - 1).all(|p| p.ends_with(' ')));
    }

    #[test]
    fn prefiere_separador_de_celda_y_luego_salto() {
        let a = format!("{} | {}", "a".repeat(1900), "b ".repeat(300));
        assert!(verificar(&a)[0].ends_with(" | "));
        let b = format!("{}\n{}", "a b".repeat(600), "c d".repeat(600));
        let ps = verificar(&b);
        assert!(ps[0].ends_with(' ') || ps[0].ends_with('\n'));
        let c = format!("{}\n{} {}", "a".repeat(1850), "b".repeat(100), "c".repeat(500));
        assert!(verificar(&c)[0].ends_with('\n'));
    }

    #[test]
    fn separador_en_el_borde_de_la_ventana_y_al_final() {
        // " | " que empieza justo en el carácter 1700 (inicio de la ventana).
        let a = format!("{}{}{}", "a".repeat(MAX_FRAGMENTO - VENTANA_CORTE), " | ", "b".repeat(1000));
        let ps = verificar(&a);
        assert_eq!(ps[0].chars().count(), MAX_FRAGMENTO - VENTANA_CORTE + 3);
        assert!(ps[0].ends_with(" | "));
        // Separador que termina exactamente en el carácter 2000.
        let b = format!("{}{}{}", "a".repeat(MAX_FRAGMENTO - 3), " | ", "b".repeat(1000));
        let ps = verificar(&b);
        assert_eq!(ps[0].chars().count(), MAX_FRAGMENTO);
        assert!(ps[0].ends_with(" | "));
    }

    #[test]
    fn sin_espacios_corta_duro() {
        let t = "ñ".repeat(5000);
        let ps = verificar(&t);
        assert_eq!(ps.len(), 3);
        assert_eq!(ps[0].chars().count(), MAX_FRAGMENTO);
    }
}
