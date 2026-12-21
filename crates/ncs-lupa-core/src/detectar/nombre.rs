// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Nombres de persona: 1 a 4 palabras con mayúscula inicial tras un contexto de `contexto_nombre`.

use super::huella;
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::{normalizar, Reglas};
use regex::Regex;
use std::sync::OnceLock;

fn candidato() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"\p{Lu}[\p{L}'’]+(?:[ \t]+(?:(?:de|del|la|los|las|y)[ \t]+)?\p{Lu}[\p{L}'’]+){0,3}",
        )
        .unwrap()
    })
}

fn palabra() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\p{Lu}[\p{L}'’]+").unwrap())
}

/// Rótulos de otras columnas que no forman parte de un nombre.
const CORTES: [&str; 8] = ["rut", "run", "tel", "fono", "correo", "email", "direccion", "edad"];

const SEPARADORES: [char; 3] = ['|', '\n', '\r'];

/// ¿El texto previo (misma fila/columna) termina en un término de contexto, como palabra completa?
fn precede_contexto(texto: &str, inicio: usize, terminos: &[String]) -> bool {
    let previo: Vec<char> = texto[..inicio].chars().rev().take(40).collect();
    let previo: String = previo.into_iter().rev().collect();
    let segmento = previo.rsplit(SEPARADORES).next().unwrap_or("");
    let norm = normalizar(segmento);
    let norm = norm.trim_end_matches([' ', '\t', ':']);
    terminos.iter().any(|t| {
        !t.is_empty()
            && norm.ends_with(t.as_str())
            && norm[..norm.len() - t.len()].chars().next_back().is_none_or(|c| !c.is_alphanumeric())
    })
}

pub fn detectar(fr: &Fragmento, reglas: &Reglas, salida: &mut Vec<Hallazgo>, pos: &mut Vec<usize>) {
    for m in candidato().find_iter(&fr.texto) {
        let palabras: Vec<regex::Match> = palabra().find_iter(m.as_str()).collect();
        // Las palabras de contexto del propio candidato («Don Pedro», «Sra. …») no son el nombre.
        let mut i = 0;
        let mut con_contexto = precede_contexto(&fr.texto, m.start(), &reglas.contexto_nombre);
        while i < palabras.len() && reglas.contexto_nombre.contains(&normalizar(palabras[i].as_str())) {
            con_contexto = true;
            i += 1;
        }
        let mut fin = palabras.len();
        for (j, p) in palabras.iter().enumerate().skip(i) {
            if CORTES.contains(&normalizar(p.as_str()).as_str()) {
                fin = j;
                break;
            }
        }
        if !con_contexto || i >= fin {
            continue;
        }
        let (a, b) = (palabras[i].start(), palabras[fin - 1].end());
        let nombre = &m.as_str()[a..b];
        let norm = normalizar(nombre);
        if reglas.bancos.contains(&norm) || norm.starts_with("banco ") {
            continue;
        }
        pos.push(m.start() + a);
        salida.push(Hallazgo {
            categoria: Categoria::Nombre,
            confianza: Confianza::Media,
            ubicacion: fr.ubicacion.clone(),
            muestra: enmascarar(Categoria::Nombre, nombre),
            huella: huella(&norm),
        });
    }
}
