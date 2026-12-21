// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Utilidades compartidas por las pruebas (datos siempre ficticios).
#![allow(dead_code)]

use ncs_lupa_core::modelo::{Fragmento, Ubicacion};

/// Dígito verificador por módulo 11.
pub fn dv(cuerpo: u32) -> char {
    let mut suma = 0;
    let mut factor = 2;
    let mut n = cuerpo;
    while n > 0 {
        suma += (n % 10) * factor;
        factor = if factor == 7 { 2 } else { factor + 1 };
        n /= 10;
    }
    match 11 - (suma % 11) {
        11 => '0',
        10 => 'K',
        d => char::from_digit(d, 10).unwrap(),
    }
}

/// RUT con DV válido y formato `12.345.678-5`.
pub fn rut_valido(cuerpo: u32) -> String {
    let s = cuerpo.to_string();
    let mut con_puntos = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            con_puntos.push('.');
        }
        con_puntos.push(c);
    }
    format!("{con_puntos}-{}", dv(cuerpo))
}

pub fn fr(texto: &str) -> Fragmento {
    Fragmento { ubicacion: Ubicacion::Parrafo(1), texto: texto.to_string() }
}
