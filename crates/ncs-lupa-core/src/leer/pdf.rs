// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! PDF con `mupdf`: texto por página.

use super::{Lectura, ilegible};
use crate::modelo::{Fragmento, Motivo, Ubicacion};
use mupdf::{Document, TextPageFlags};
use std::path::Path;

/// Una página con menos de 10 caracteres no blancos se considera sin texto (p. ej. escaneada).
const MIN_CARACTERES: usize = 10;

pub fn leer(ruta: &Path) -> Lectura {
    let Some(p) = ruta.to_str() else { return ilegible("ruta no válida") };
    let doc = match Document::open(p) {
        Ok(d) => d,
        Err(_) => return ilegible("PDF ilegible o dañado"),
    };
    match doc.needs_password() {
        Ok(true) => return Lectura::NoAnalizado(Motivo::Protegido),
        Ok(false) => {}
        Err(_) => return ilegible("PDF ilegible o dañado"),
    }
    let n = match doc.page_count() {
        Ok(n) => n,
        Err(_) => return ilegible("PDF ilegible o dañado"),
    };
    let mut fragmentos = Vec::new();
    let mut sin_texto = Vec::new();
    for i in 0..n {
        let numero = i as u32 + 1;
        let texto = doc
            .load_page(i)
            .and_then(|pg| pg.to_text_page(TextPageFlags::empty()))
            .and_then(|tp| tp.to_text())
            .unwrap_or_default();
        if texto.chars().filter(|c| !c.is_whitespace()).count() < MIN_CARACTERES {
            sin_texto.push(numero);
        } else {
            fragmentos.push(Fragmento { ubicacion: Ubicacion::Pagina(numero), texto });
        }
    }
    Lectura::Texto { fragmentos, paginas_sin_texto: sin_texto }
}
