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

const FLEXION_COMPLETA: [&str; 6] = ["as", "os", "es", "s", "a", ""];
const FLEXION_PLURAL: [&str; 3] = ["es", "s", ""];
const EXACTO: [&str; 1] = [""];

fn edad() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\bedad\s*:?\s*(\d{1,2})\b").unwrap())
}

/// Nivel escolar sobre texto normalizado: número con marcador ordinal explícito (1–8 básico,
/// 1–4 medio) u ordinal escrito, y «kinder» solo con contexto escolar.
fn nivel_escolar() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        let num = r"(?:[1-8](?:[°º]\s*|(?:ro|do|er|to|vo|mo|no|ero)\s+))";
        let esc = r"(?:primero|primer|segundo|tercero|cuarto|quinto|sexto|septimo|octavo)\s+";
        let esc_medio = r"(?:primero|primer|segundo|tercero|cuarto)\s+";
        let num_medio = r"(?:[1-4](?:[°º]\s*|(?:ro|do|er|to|vo|mo|no|ero)\s+))";
        let patron = format!(
            r"\b(?:(?:{num}|{esc})(?:ano\s+)?basico|(?:{num_medio}|{esc_medio})medio)\b|\b(?:nivel|curso|alumno|alumna|parvulo|apoderado)(?:[:\s]+[a-z]+){{0,2}}[:\s]+(?:pre[- ]?)?kinder\b"
        );
        Regex::new(&patron).unwrap()
    })
}

/// «Kinder A», «Pre-Kínder B»: la letra de sección en mayúscula la distingue de una marca o apellido.
fn kinder_con_seccion() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i:(?:pre[- ]?)?k[ií]nder)\s[A-D]\b").unwrap())
}

fn es_palabra(c: char) -> bool {
    c.is_alphanumeric()
}

/// Separa la marca de flexión del término (`*` plural y femenino, `+` solo plural).
fn separar(termino: &str) -> (&str, &'static [&'static str]) {
    match termino.chars().last() {
        Some('*') => (&termino[..termino.len() - 1], &FLEXION_COMPLETA),
        Some('+') => (&termino[..termino.len() - 1], &FLEXION_PLURAL),
        _ => (termino, &EXACTO),
    }
}

/// Posiciones (en bytes de `norm`) donde `base` aparece como palabra completa con alguna de las
/// terminaciones dadas; con `*` se acepta también el femenino («catolico» → «catolica»).
fn buscar(norm: &str, termino: &str) -> Vec<usize> {
    let (base, fin) = separar(termino);
    let mut v = buscar_forma(norm, base, fin);
    let raiz = base.strip_suffix('o').filter(|r| !r.is_empty());
    if let (true, Some(raiz)) = (fin.len() == FLEXION_COMPLETA.len(), raiz) {
        v.extend(buscar_forma(norm, &format!("{raiz}a"), fin));
    }
    v
}

fn buscar_forma(norm: &str, base: &str, terminaciones: &[&str]) -> Vec<usize> {
    if base.is_empty() {
        return Vec::new();
    }
    norm.match_indices(base)
        .filter(|(i, m)| {
            if norm[..*i].chars().next_back().is_some_and(es_palabra) {
                return false;
            }
            let resto = &norm[i + m.len()..];
            terminaciones.iter().any(|t| {
                resto.strip_prefix(t).is_some_and(|r| !r.chars().next().is_some_and(es_palabra))
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// Convierte posiciones en bytes a posiciones en caracteres sin reservar un vector por carácter:
/// recuerda la última posición consultada y cuenta solo el tramo que falta.
struct Cursor<'a> {
    texto: &'a str,
    byte: usize,
    car: usize,
}

impl<'a> Cursor<'a> {
    fn nuevo(texto: &'a str) -> Self {
        Cursor { texto, byte: 0, car: 0 }
    }

    /// `byte` debe caer en un límite de carácter (así son las posiciones que entregan `regex` y `match_indices`).
    fn car(&mut self, byte: usize) -> usize {
        let byte = byte.min(self.texto.len());
        if byte >= self.byte {
            self.car += self.texto[self.byte..byte].chars().count();
        } else {
            self.car -= self.texto[byte..self.byte].chars().count();
        }
        self.byte = byte;
        self.car
    }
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
    let mut cur = Cursor::nuevo(&fr.texto);
    let mut ident_ord = ident.to_vec();
    ident_ord.sort_unstable();
    let cerca: Vec<usize> = ident_ord.iter().map(|&b| cur.car(b)).collect();
    let hay_persona = |c: usize| {
        let desde = cerca.partition_point(|&p| p + VENTANA < c);
        cerca.get(desde).is_some_and(|&p| p <= c + VENTANA)
    };

    // `normalizar` conserva el número de caracteres, así que los índices de carácter coinciden.
    let norm = normalizar(&fr.texto);
    let mut cur_norm = Cursor::nuevo(&norm);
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
                emitir(*cat, separar(t).0, cur_norm.car(b));
            }
        }
    }
    for t in &reglas.contexto_nna {
        for b in buscar(&norm, t) {
            emitir(Categoria::Nna, separar(t).0, cur_norm.car(b));
        }
    }
    let mut cubiertos: Vec<(usize, usize)> = Vec::new();
    for m in nivel_escolar().find_iter(&norm) {
        let (a, b) = (cur_norm.car(m.start()), cur_norm.car(m.end()));
        cubiertos.push((a, b));
        emitir(Categoria::Nna, "nivel escolar", a);
    }
    for m in kinder_con_seccion().find_iter(&fr.texto) {
        let a = cur.car(m.start());
        if !cubiertos.iter().any(|&(x, y)| x <= a && a < y) {
            emitir(Categoria::Nna, "nivel escolar", a);
        }
    }
    for c in edad().captures_iter(&fr.texto) {
        let menor = c.get(1).and_then(|n| n.as_str().parse::<u32>().ok()).is_some_and(|n| n < 18);
        if let (true, Some(todo)) = (menor, c.get(0)) {
            emitir(Categoria::Nna, "edad", cur.car(todo.start()));
        }
    }
}
