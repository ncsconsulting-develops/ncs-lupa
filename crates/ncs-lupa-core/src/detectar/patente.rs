// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Patente de vehículo (PPU), solo con contexto.

use super::{hay_contexto, huella};
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::Reglas;
use regex::Regex;
use std::sync::OnceLock;

/// Formato nuevo: 4 consonantes + 2 dígitos. Formato antiguo: 2 letras + 4 dígitos.
fn patente() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)\b(?:[b-df-hj-np-tv-z]{4}\d{2}|[a-z]{2}\d{4})\b").unwrap()
    })
}

pub fn detectar(fr: &Fragmento, reglas: &Reglas, salida: &mut Vec<Hallazgo>) {
    for m in patente().find_iter(&fr.texto) {
        if hay_contexto(&fr.texto, m.start(), 30, &[&reglas.contexto_patente]) {
            let norm = m.as_str().to_uppercase();
            salida.push(Hallazgo {
                categoria: Categoria::Patente,
                confianza: Confianza::Media,
                ubicacion: fr.ubicacion.clone(),
                muestra: enmascarar(Categoria::Patente, &norm),
                huella: huella(&norm),
            });
        }
    }
}
