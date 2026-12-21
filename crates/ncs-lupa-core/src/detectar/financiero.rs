// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Tarjeta de pago (Luhn) y cuenta bancaria.

use super::{hay_contexto, huella};
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::Reglas;
use regex::Regex;
use std::sync::OnceLock;

fn tarjeta() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b[3-6](?:[ -]?\d){12,18}\b").unwrap())
}

fn cuenta() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b\d{6,14}\b").unwrap())
}

fn luhn(d: &str) -> bool {
    let mut suma = 0;
    for (i, c) in d.chars().rev().enumerate() {
        let Some(mut n) = c.to_digit(10) else { return false };
        if i % 2 == 1 {
            n *= 2;
            if n > 9 {
                n -= 9;
            }
        }
        suma += n;
    }
    suma % 10 == 0
}

pub fn detectar(fr: &Fragmento, reglas: &Reglas, salida: &mut Vec<Hallazgo>) {
    for m in tarjeta().find_iter(&fr.texto) {
        let d: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
        // La captura puede arrastrar cifras ajenas (vencimiento, CVV): el prefijo más largo con Luhn.
        let Some(largo) = (13..=d.len().min(19)).rev().find(|&n| luhn(&d[..n])) else { continue };
        let d = &d[..largo];
        salida.push(Hallazgo {
            categoria: Categoria::Tarjeta,
            confianza: Confianza::Alta,
            ubicacion: fr.ubicacion.clone(),
            muestra: enmascarar(Categoria::Tarjeta, d),
            huella: huella(d),
        });
    }
    for m in cuenta().find_iter(&fr.texto) {
        if hay_contexto(&fr.texto, m.start(), 40, &[&reglas.contexto_cuenta, &reglas.bancos]) {
            salida.push(Hallazgo {
                categoria: Categoria::CuentaBancaria,
                confianza: Confianza::Alta,
                ubicacion: fr.ubicacion.clone(),
                muestra: enmascarar(Categoria::CuentaBancaria, m.as_str()),
                huella: huella(m.as_str()),
            });
        }
    }
}
