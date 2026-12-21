// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Direcciones: tipo de vía + hasta 6 palabras + número; `Alta` si hay una comuna a continuación.

use super::{contiene_termino, huella};
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::{normalizar, Reglas};
use regex::Regex;
use std::sync::OnceLock;

fn via() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:calle|avenida|avda\.?|av\.?|pasaje|psje\.?|camino|poblaci[oó]n|villa|block)\s+(?:[\p{L}.'’°-]+\s+){0,6}?(?:#\s*)?\d{1,5}\b",
        )
        .unwrap()
    })
}

/// Cuántos caracteres siguientes se revisan en busca de la comuna.
const VENTANA_COMUNA: usize = 60;

pub fn detectar(fr: &Fragmento, reglas: &Reglas, salida: &mut Vec<Hallazgo>) {
    for m in via().find_iter(&fr.texto) {
        let cola: String = fr.texto[m.end()..].chars().take(VENTANA_COMUNA).collect();
        let con_comuna = contiene_termino(&normalizar(&cola), &[&reglas.comunas_norm]);
        salida.push(Hallazgo {
            categoria: Categoria::Direccion,
            confianza: if con_comuna { Confianza::Alta } else { Confianza::Media },
            ubicacion: fr.ubicacion.clone(),
            muestra: enmascarar(Categoria::Direccion, m.as_str()),
            huella: huella(&normalizar(m.as_str())),
        });
    }
}
