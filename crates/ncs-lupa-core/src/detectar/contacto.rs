// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Correo electrónico y teléfono.

use super::{hay_contexto, huella};
use crate::mascara::enmascarar;
use crate::modelo::{Categoria, Confianza, Fragmento, Hallazgo};
use crate::reglas::Reglas;
use regex::Regex;
use std::sync::OnceLock;

fn correo() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)\b[a-z0-9][a-z0-9._%+-]*@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}\b").unwrap()
    })
}

/// `+56` o `56` seguido de 9 dígitos (móvil: 9…; fijo: área + 7–8 dígitos).
fn con_prefijo() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?:\+\s?56|\b56)[ -]?(\d(?:[ -]?\d){8})\b").unwrap())
}

fn sin_prefijo() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b[2-9](?:[ -]?\d){8}\b").unwrap())
}

fn solo_digitos(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

fn emitir(fr: &Fragmento, nac: &str, conf: Confianza, inicio: usize, salida: &mut Vec<Hallazgo>, pos: &mut Vec<usize>) {
    pos.push(inicio);
    let completo = format!("+56{nac}");
    salida.push(Hallazgo {
        categoria: Categoria::Telefono,
        confianza: conf,
        ubicacion: fr.ubicacion.clone(),
        muestra: enmascarar(Categoria::Telefono, &completo),
        huella: huella(&completo),
    });
}

/// `pos` recibe el inicio (en bytes) de cada hallazgo emitido, en el mismo orden.
pub fn detectar(fr: &Fragmento, reglas: &Reglas, salida: &mut Vec<Hallazgo>, pos: &mut Vec<usize>) {
    for m in correo().find_iter(&fr.texto) {
        let norm = m.as_str().to_lowercase();
        pos.push(m.start());
        salida.push(Hallazgo {
            categoria: Categoria::Correo,
            confianza: Confianza::Alta,
            ubicacion: fr.ubicacion.clone(),
            muestra: enmascarar(Categoria::Correo, &norm),
            huella: huella(&norm),
        });
    }

    let mut ocupado: Vec<(usize, usize)> = Vec::new();
    for c in con_prefijo().captures_iter(&fr.texto) {
        if let (Some(todo), Some(nac)) = (c.get(0), c.get(1)) {
            ocupado.push((todo.start(), todo.end()));
            emitir(fr, &solo_digitos(nac.as_str()), Confianza::Alta, todo.start(), salida, pos);
        }
    }
    for m in sin_prefijo().find_iter(&fr.texto) {
        if ocupado.iter().any(|&(a, b)| m.start() < b && a < m.end()) {
            continue;
        }
        // Parte de una cifra más larga («12-987654321», «1 2345 …»): no es un teléfono.
        let previo = fr.texto[..m.start()].chars().next_back();
        if previo.is_some_and(|c| c == '-' || c.is_ascii_digit()) {
            continue;
        }
        if hay_contexto(&fr.texto, m.start(), 30, &[&reglas.contexto_telefono]) {
            emitir(fr, &solo_digitos(m.as_str()), Confianza::Media, m.start(), salida, pos);
        }
    }
}
