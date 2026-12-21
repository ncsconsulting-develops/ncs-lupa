// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Datos sensibles y de niños, niñas y adolescentes (NNA): un término del vocabulario cuenta
//! solo si hay un identificador personal (RUT, correo, teléfono o nombre) a ±300 caracteres.

use super::huella;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::{normalizar, Reglas};
use regex::Regex;
use std::sync::OnceLock;

const VENTANA: usize = 300;

/// Terminaciones de plural o femenino que se aceptan tras el término.
const TERMINACIONES: [&str; 6] = ["as", "os", "es", "s", "a", ""];

fn edad() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\bedad\s*:?\s*(\d{1,2})\b").unwrap())
}

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric()
}

/// Posiciones (en bytes de `norm`) donde `termino` aparece como palabra completa, con o sin
/// terminación de plural o femenino.
fn buscar(norm: &str, termino: &str) -> Vec<usize> {
    let mut v = buscar_forma(norm, termino);
    // Femenino: «catolico» → «catolica(s)».
    if let Some(raiz) = termino.strip_suffix('o').filter(|r| !r.is_empty()) {
        v.extend(buscar_forma(norm, &format!("{raiz}a")));
    }
    v
}

fn buscar_forma(norm: &str, termino: &str) -> Vec<usize> {
    if termino.is_empty() {
        return Vec::new();
    }
    norm.match_indices(termino)
        .filter(|(i, m)| {
            if norm[..*i].chars().next_back().is_some_and(es_palabra) {
                return false;
            }
            let resto = &norm[i + m.len()..];
            TERMINACIONES.iter().any(|t| {
                resto.strip_prefix(t).is_some_and(|r| !r.chars().next().is_some_and(es_palabra))
            })
        })
        .map(|(i, _)| i)
        .collect()
}

fn idx_char(inicios: &[usize], byte: usize) -> usize {
    inicios.partition_point(|&s| s < byte)
}

/// Categoría en minúscula y sin tildes, como en `reglas.toml`.
fn etiqueta(c: Categoria) -> &'static str {
    match c {
        Categoria::Salud => "salud",
        Categoria::Biometrico => "biometrico",
        Categoria::OrigenEtnico => "origen etnico",
        Categoria::VidaSexual => "vida sexual",
        Categoria::Sindical => "sindical",
        Categoria::Politica => "politica",
        Categoria::Religion => "religion",
        Categoria::Socioeconomico => "socioeconomico",
        Categoria::Nna => "nna",
        _ => "otro",
    }
}

/// `ident`: inicio (en bytes del texto original) de cada identificador personal del fragmento.
pub fn detectar(fr: &Fragmento, reglas: &Reglas, ident: &[usize], salida: &mut Vec<Hallazgo>) {
    if ident.is_empty() {
        return;
    }
    let inicios: Vec<usize> = fr.texto.char_indices().map(|(i, _)| i).collect();
    let mut cerca: Vec<usize> = ident.iter().map(|&b| idx_char(&inicios, b)).collect();
    cerca.sort_unstable();
    let hay_persona = |c: usize| {
        let desde = cerca.partition_point(|&p| p + VENTANA < c);
        cerca.get(desde).is_some_and(|&p| p <= c + VENTANA)
    };

    // `normalizar` conserva el número de caracteres, así que los índices de carácter coinciden.
    let norm = normalizar(&fr.texto);
    let inicios_norm: Vec<usize> = norm.char_indices().map(|(i, _)| i).collect();
    let mut emitir = |categoria: Categoria, termino: &str, c: usize| {
        if !hay_persona(c) {
            return;
        }
        let muestra = format!("{}: {termino}", etiqueta(categoria));
        salida.push(Hallazgo {
            categoria,
            confianza: Confianza::Media,
            ubicacion: fr.ubicacion.clone(),
            huella: huella(&muestra),
            muestra,
        });
    };

    for (cat, terminos) in &reglas.vocabulario {
        for t in terminos {
            for b in buscar(&norm, t) {
                emitir(*cat, t, idx_char(&inicios_norm, b));
            }
        }
    }
    for t in &reglas.contexto_nna {
        for b in buscar(&norm, t) {
            emitir(Categoria::Nna, t, idx_char(&inicios_norm, b));
        }
    }
    for c in edad().captures_iter(&fr.texto) {
        let menor = c.get(1).and_then(|n| n.as_str().parse::<u32>().ok()).is_some_and(|n| n < 18);
        if let (true, Some(todo)) = (menor, c.get(0)) {
            emitir(Categoria::Nna, "edad", idx_char(&inicios, todo.start()));
        }
    }
}
