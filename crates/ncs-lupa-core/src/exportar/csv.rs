// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! CSV con `;`, UTF-8 con BOM y CRLF (abre bien en Excel).

use super::*;
use crate::modelo::{Categoria, ResultadoArchivo};
use crate::riesgo::SENSIBLES;

/// Cita el campo y neutraliza fórmulas: si empieza con `= + - @ \t \r`, Excel lo ejecutaría; se antepone `'`.
fn campo(s: &str) -> String {
    let neutro;
    let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        neutro = format!("'{s}");
        neutro.as_str()
    } else {
        s
    };
    if s.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn linea(campos: &[String]) -> String {
    let v: Vec<String> = campos.iter().map(|c| campo(c)).collect();
    v.join(";") + "\r\n"
}

pub fn csv_hallazgos(inf: &Informe) -> String {
    let mostrar = rutas_mostradas(inf);
    let mut s = String::from("\u{feff}");
    let mut cab: Vec<String> =
        ["archivo", "nivel", "regla", "categoria", "confianza", "cantidad", "distintos"].map(String::from).to_vec();
    cab.extend((1..=5).map(|i| format!("ejemplo_{i}")));
    s += &linea(&cab);
    for a in &inf.archivos {
        for c in &a.categorias {
            let mut f = vec![
                mostrar(&a.ruta),
                nivel_texto(a.nivel).into(),
                a.regla.clone(),
                c.categoria.nombre().into(),
                confianza_texto(c.confianza).into(),
                c.cantidad.to_string(),
                c.distintos.to_string(),
            ];
            for i in 0..5 {
                f.push(c.ejemplos.get(i).map(|(u, m)| ejemplo_texto(u, m)).unwrap_or_default());
            }
            s += &linea(&f);
        }
    }
    s
}

fn distintos(a: &ResultadoArchivo, cat: Categoria) -> u64 {
    a.categorias.iter().filter(|c| c.categoria == cat).map(|c| c.distintos).sum()
}

fn si_no(b: bool) -> String {
    if b { "sí" } else { "no" }.into()
}

pub fn csv_inventario(inf: &Informe) -> String {
    let mostrar = rutas_mostradas(inf);
    let mut s = String::from("\u{feff}");
    s += &linea(
        &["archivo", "carpeta", "tipo", "categorias", "datos_sensibles", "nna", "nivel", "personas_estimadas"]
            .map(String::from),
    );
    for a in inf.archivos.iter().filter(|a| !a.categorias.is_empty()) {
        let mut nombres: Vec<&str> = Vec::new();
        for c in &a.categorias {
            let n = c.categoria.nombre();
            if !nombres.contains(&n) {
                nombres.push(n);
            }
        }
        let sensibles = a.categorias.iter().any(|c| SENSIBLES.contains(&c.categoria));
        let nna = a.categorias.iter().any(|c| c.categoria == Categoria::Nna);
        let personas = distintos(a, Categoria::Rut).max(distintos(a, Categoria::Correo));
        s += &linea(&[
            mostrar(&a.ruta),
            carpeta(&a.ruta, &mostrar),
            tipo_archivo(&a.ruta),
            nombres.join(" / "),
            si_no(sensibles),
            si_no(nna),
            nivel_texto(a.nivel).into(),
            personas.to_string(),
        ]);
    }
    s
}
