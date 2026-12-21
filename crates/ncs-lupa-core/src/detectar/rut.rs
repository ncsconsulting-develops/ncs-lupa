// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Detector de RUT de personas naturales (módulo 11).

use super::huella;
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use regex::Regex;
use std::sync::OnceLock;

fn con_guion() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\b\d{1,2}\.?\d{3}\.?\d{3}-[\dk]\b").unwrap())
}

fn sin_guion() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\b\d{1,2}\.?\d{3}\.?\d{3}[\dk]\b").unwrap())
}

fn contexto() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\b(rut|run)\b").unwrap())
}

fn dv(cuerpo: u32) -> char {
    let (mut suma, mut factor, mut n) = (0, 2, cuerpo);
    while n > 0 {
        suma += (n % 10) * factor;
        factor = if factor == 7 { 2 } else { factor + 1 };
        n /= 10;
    }
    match 11 - (suma % 11) {
        11 => '0',
        10 => 'K',
        d => char::from_digit(d, 10).unwrap_or('0'),
    }
}

/// Devuelve la forma normalizada (cuerpo + DV en mayúscula) si el RUT es de persona natural y válido.
fn normalizar(texto: &str) -> Option<String> {
    let mut c: Vec<char> = texto.chars().filter(|x| x.is_ascii_alphanumeric()).collect();
    let d = c.pop()?.to_ascii_uppercase();
    let cuerpo: String = c.into_iter().collect();
    let n: u32 = cuerpo.parse().ok()?;
    if !(1_000_000..50_000_000).contains(&n) || dv(n) != d {
        return None;
    }
    Some(format!("{cuerpo}{d}"))
}

/// ¿Aparece «rut» o «run» (palabra completa) en los 20 caracteres previos?
fn hay_contexto(texto: &str, inicio: usize) -> bool {
    let previo: Vec<char> = texto[..inicio].chars().rev().take(20).collect();
    let previo: String = previo.into_iter().rev().collect();
    contexto().is_match(&previo)
}

/// `pos` recibe el inicio (en bytes) de cada hallazgo emitido, en el mismo orden.
pub fn detectar(fr: &Fragmento, salida: &mut Vec<Hallazgo>, pos: &mut Vec<usize>) {
    let candidatos = con_guion()
        .find_iter(&fr.texto)
        .map(|m| (m, false))
        .chain(sin_guion().find_iter(&fr.texto).map(|m| (m, true)));
    for (m, requiere_contexto) in candidatos {
        if requiere_contexto {
            // Prefijo de un RUT con guion: ya lo cubre el patrón con separador.
            if fr.texto[m.end()..].starts_with('-') || !hay_contexto(&fr.texto, m.start()) {
                continue;
            }
        }
        if let Some(norm) = normalizar(m.as_str()) {
            pos.push(m.start());
            salida.push(Hallazgo {
                categoria: Categoria::Rut,
                confianza: Confianza::Alta,
                ubicacion: fr.ubicacion.clone(),
                muestra: enmascarar(Categoria::Rut, &norm),
                huella: huella(&norm),
            });
        }
    }
}
