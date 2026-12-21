// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Orquesta los detectores sobre un fragmento.

pub mod contacto;
pub mod direccion;
pub mod fechas;
pub mod financiero;
pub mod nombre;
pub mod patente;
pub mod rut;
pub mod sensibles;

use crate::modelo::{Fragmento, Hallazgo};
use crate::reglas::{normalizar, Reglas};
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::OnceLock;

/// Huella en memoria: hash con un `RandomState` distinto en cada ejecución.
pub(crate) fn huella(normalizado: &str) -> u64 {
    static ESTADO: OnceLock<RandomState> = OnceLock::new();
    ESTADO.get_or_init(RandomState::new).hash_one(normalizado)
}

const SEPARADORES: [char; 3] = ['|', '\n', '\r'];

pub(crate) fn contiene_termino(norm: &str, terminos: &[&[String]]) -> bool {
    terminos.iter().flat_map(|l| l.iter()).any(|t| {
        !t.is_empty()
            && norm.match_indices(t.as_str()).any(|(i, m)| {
                let antes = norm[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
                let despues = norm[i + m.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
                let t_ini = t.chars().next().is_some_and(char::is_alphanumeric);
                let t_fin = t.chars().next_back().is_some_and(char::is_alphanumeric);
                (antes || !t_ini) && (despues || !t_fin)
            })
    })
}

/// ¿Hay algún término de las listas como palabra completa en los `ventana` caracteres previos
/// a `inicio` (sin cruzar la columna anterior de una tabla) o como encabezado inmediato
/// («Encabezado: valor») de la columna?
pub(crate) fn hay_contexto(texto: &str, inicio: usize, ventana: usize, terminos: &[&[String]]) -> bool {
    // Solo la fila/columna actual, con un tope para líneas enormes.
    let previo: Vec<char> = texto[..inicio].chars().rev().take(300).collect();
    let previo: String = previo.into_iter().rev().collect();
    let segmento = previo.rsplit(SEPARADORES).next().unwrap_or("");
    let cola: Vec<char> = segmento.chars().rev().take(ventana).collect();
    let cola: String = cola.into_iter().rev().collect();
    if contiene_termino(&normalizar(&cola), terminos) {
        return true;
    }
    match segmento.rfind(':') {
        Some(i) if segmento[i + 1..].trim().is_empty() => {
            contiene_termino(&normalizar(&segmento[..i]), terminos)
        }
        _ => false,
    }
}

pub fn detectar(fr: &Fragmento, reglas: &Reglas) -> Vec<Hallazgo> {
    let mut v = Vec::new();
    // Inicio (en bytes) de cada identificador personal; solo vive dentro de esta llamada.
    let mut ident: Vec<usize> = Vec::new();
    rut::detectar(fr, &mut v, &mut ident);
    contacto::detectar(fr, reglas, &mut v, &mut ident);
    nombre::detectar(fr, reglas, &mut v, &mut ident);
    direccion::detectar(fr, reglas, &mut v);
    financiero::detectar(fr, reglas, &mut v);
    fechas::detectar(fr, reglas, &mut v);
    patente::detectar(fr, reglas, &mut v);
    sensibles::detectar(fr, reglas, &ident, &mut v);
    v
}
