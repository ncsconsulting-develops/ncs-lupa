// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Fecha de nacimiento: fecha válida con contexto de nacimiento.

use super::{hay_contexto, huella};
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::{normalizar, Reglas};
use regex::Regex;
use std::sync::OnceLock;

const MESES: [&str; 12] = [
    "enero", "febrero", "marzo", "abril", "mayo", "junio",
    "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre",
];

fn dmy() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b(\d{1,2})[/.-](\d{1,2})[/.-](\d{4})\b").unwrap())
}

fn ymd() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b(\d{4})-(\d{1,2})-(\d{1,2})\b").unwrap())
}

fn literal() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)\b(\d{1,2})\s+de\s+([a-záéíóú]+)\s+(?:de|del)\s+(\d{4})\b").unwrap()
    })
}

fn valida(d: u32, m: u32, a: u32, tope: u32) -> bool {
    let dias = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if a.is_multiple_of(4) && (!a.is_multiple_of(100) || a.is_multiple_of(400)) => 29,
        2 => 28,
        _ => return false,
    };
    (1900..=tope).contains(&a) && (1..=dias).contains(&d)
}

/// Año civil actual (UTC) desde el reloj del sistema; sin red ni dependencias.
fn anio_actual() -> u32 {
    let dias = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400) as i64;
    let z = dias + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    u32::try_from(yoe + era * 400 + i64::from(mes <= 2)).unwrap_or(2026).max(2026)
}

fn mes_de(nombre: &str) -> Option<u32> {
    let n = normalizar(nombre);
    let n = if n == "setiembre" { "septiembre".to_string() } else { n };
    MESES.iter().position(|x| *x == n).map(|i| i as u32 + 1)
}

pub fn detectar(fr: &Fragmento, reglas: &Reglas, salida: &mut Vec<Hallazgo>) {
    let mut fechas: Vec<(usize, u32, u32, u32)> = Vec::new(); // (inicio, d, m, a)
    let num = |s: &str| s.parse::<u32>().ok();
    for c in dmy().captures_iter(&fr.texto) {
        if let (Some(d), Some(m), Some(a)) = (num(&c[1]), num(&c[2]), num(&c[3])) {
            fechas.push((c.get(0).map_or(0, |x| x.start()), d, m, a));
        }
    }
    for c in ymd().captures_iter(&fr.texto) {
        if let (Some(a), Some(m), Some(d)) = (num(&c[1]), num(&c[2]), num(&c[3])) {
            fechas.push((c.get(0).map_or(0, |x| x.start()), d, m, a));
        }
    }
    for c in literal().captures_iter(&fr.texto) {
        if let (Some(d), Some(m), Some(a)) = (num(&c[1]), mes_de(&c[2]), num(&c[3])) {
            fechas.push((c.get(0).map_or(0, |x| x.start()), d, m, a));
        }
    }
    let tope = anio_actual();
    for (ini, d, m, a) in fechas {
        if valida(d, m, a, tope) && hay_contexto(&fr.texto, ini, 40, &[&reglas.contexto_nacimiento]) {
            let norm = format!("{a:04}-{m:02}-{d:02}");
            salida.push(Hallazgo {
                categoria: Categoria::FechaNacimiento,
                confianza: Confianza::Alta,
                ubicacion: fr.ubicacion.clone(),
                muestra: enmascarar(Categoria::FechaNacimiento, &norm),
                huella: huella(&norm),
            });
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::valida;

    #[test]
    fn tope_inyectable() {
        assert!(valida(3, 4, 2027, 2030));
        assert!(valida(3, 4, 2030, 2030));
        assert!(!valida(3, 4, 2031, 2030));
        assert!(!valida(3, 4, 1899, 2030));
    }
}
