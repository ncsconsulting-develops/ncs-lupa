// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Informe HTML autocontenido: CSS en línea, sin scripts ni recursos externos.

use super::*;
use crate::analizar::top_riesgo;
use crate::modelo::Categoria;
use crate::propuestas::{muestra_sin_hallazgos, propuestas, CONTACTO_TEXTO, CONTACTO_TITULO, NOTA_PROPUESTAS, SIN_HALLAZGOS};
use std::collections::BTreeMap;
use std::fmt::Write;

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

const CSS: &str = "@page{margin:40pt}\
body{font-family:sans-serif;font-size:10pt;color:#1a1a1a;margin:0}\
h1{font-size:20pt;margin:0 0 4pt 0}h2{font-size:13pt;margin:18pt 0 6pt 0;border-bottom:1px solid #999}\
p{margin:3pt 0}table{border-collapse:collapse;width:100%}\
th{text-align:left;background:#e8e8e8;padding:3pt;border:1px solid #bbb;font-size:9pt}\
td{padding:3pt;border:1px solid #ccc;vertical-align:top;font-size:9pt}\
.ej{font-size:8pt;color:#333}.aviso{margin-top:20pt;font-size:9pt;color:#333}.pie{margin-top:20pt;border-top:1px solid #999;padding-top:6pt;font-size:9pt}\
.logo{margin:0 0 8pt 0}.nota{font-size:8pt;color:#333}.contacto{margin-top:18pt;border:1px solid #bbb;padding:6pt}.nivel-Alto{font-weight:bold;color:#a00000}.nivel-Medio{font-weight:bold;color:#8a5a00}.nivel-Bajo{color:#1a5a1a}";

/// Logo de NCS sin bajada, incrustado para que el informe siga siendo un solo archivo.
/// Es el PNG (880 px de ancho) de `recursos/ncs-logo.svg`: el motor HTML de mupdf no dibuja SVG dentro de `<img>`.
const LOGO_PNG: &[u8] = include_bytes!("../../recursos/ncs-logo.png");

/// Base64 estándar (RFC 4648) con relleno; evita sumar una dependencia por un uso mínimo.
fn base64(datos: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(datos.len().div_ceil(3) * 4);
    for bloque in datos.chunks(3) {
        let n = (bloque[0] as u32) << 16 | (*bloque.get(1).unwrap_or(&0) as u32) << 8 | *bloque.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= bloque.len() {
                o.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                o.push('=');
            }
        }
    }
    o
}

fn clase(n: Nivel) -> String {
    format!("nivel-{}", nivel_texto(n).replace(' ', "-"))
}

pub fn html(inf: &Informe) -> String {
    let mostrar = rutas_mostradas(inf);
    let mut h = String::new();
    let con: Vec<_> = inf.archivos.iter().filter(|a| !a.categorias.is_empty()).collect();
    let _ = write!(
        h,
        "<!DOCTYPE html>\n<html lang=\"es\"><head><meta charset=\"utf-8\"><title>Informe NCS Lupa</title>\
<style>{CSS}</style></head><body>\n\
<p class=\"logo\"><img src=\"data:image/png;base64,{}\" height=\"28\" alt=\"NCS Consulting\"></p>\n\
<h1>Informe NCS Lupa</h1>\n\
<p>Fecha: {} · Versión: {}</p>\n<p class=\"aviso\">{}</p>\n",
        base64(LOGO_PNG),
        esc(&inf.fecha),
        esc(&inf.version),
        esc(AVISO_NOMBRES)
    );

    // Resumen
    let _ = write!(
        h,
        "<h2>Resumen</h2>\n<table><tr><th>Archivos analizados</th><th>Con hallazgos</th><th>No analizados</th><th>Otros archivos omitidos</th></tr>\
<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr></table>\n",
        inf.archivos.len(),
        con.len(),
        inf.no_analizados.len(),
        inf.otros_archivos
    );
    h.push_str("<h3>Por nivel</h3>\n<table><tr><th>Nivel</th><th>Archivos</th></tr>\n");
    for n in [Nivel::Alto, Nivel::Medio, Nivel::Bajo, Nivel::SinHallazgos] {
        let k = inf.archivos.iter().filter(|a| a.nivel == n).count();
        let _ = writeln!(h, "<tr><td class=\"{}\">{}</td><td>{k}</td></tr>", clase(n), nivel_texto(n));
    }
    h.push_str("</table>\n<h3>Por categoría</h3>\n");
    let mut por_cat: BTreeMap<Categoria, (u64, usize)> = BTreeMap::new();
    for a in &con {
        let mut vistas: Vec<Categoria> = Vec::new();
        for c in &a.categorias {
            let e = por_cat.entry(c.categoria).or_default();
            e.0 += c.cantidad;
            if !vistas.contains(&c.categoria) {
                vistas.push(c.categoria);
                e.1 += 1;
            }
        }
    }
    if por_cat.is_empty() {
        h.push_str("<p>NCS Lupa no detectó datos personales con sus reglas. Esto no asegura que los archivos no los contengan.</p>\n");
    } else {
        h.push_str("<table><tr><th>Categoría</th><th>Hallazgos</th><th>Archivos</th></tr>\n");
        for (c, (cant, arch)) in &por_cat {
            let _ = writeln!(h, "<tr><td>{}</td><td>{cant}</td><td>{arch}</td></tr>", esc(c.nombre()));
        }
        h.push_str("</table>\n");
    }

    // Propuestas de mejora
    h.push_str("<h2>Propuestas de mejora</h2>\n");
    let props = propuestas(inf);
    if muestra_sin_hallazgos(inf) {
        let _ = writeln!(h, "<p>{}</p>", esc(SIN_HALLAZGOS));
    }
    for p in &props {
        let _ = writeln!(h, "<p><b>{}</b> {}</p>", esc(p.titulo), esc(p.texto));
    }
    if !props.is_empty() {
        let _ = writeln!(h, "<p class=\"nota\">{}</p>", esc(NOTA_PROPUESTAS));
    }

    // Top 10
    let top = top_riesgo(inf, 10);
    if !top.is_empty() {
        h.push_str("<h2>Los 10 archivos de mayor riesgo</h2>\n<table><tr><th>Archivo</th><th>Nivel</th><th>Motivo</th></tr>\n");
        for a in top {
            let _ = writeln!(
                h,
                "<tr><td>{}</td><td class=\"{}\">{}</td><td>{}</td></tr>",
                esc(&mostrar(&a.ruta)),
                clase(a.nivel),
                nivel_texto(a.nivel),
                esc(&a.regla)
            );
        }
        h.push_str("</table>\n");
    }

    // Por archivo
    if !con.is_empty() {
        h.push_str("<h2>Detalle por archivo</h2>\n");
        for a in &con {
            let _ = write!(
                h,
                "<h3>{}</h3>\n<p><span class=\"{}\">Nivel {}</span>: {}</p>\n\
<table><tr><th>Categoría</th><th>Confianza</th><th>Hallazgos</th><th>Distintos</th><th>Ejemplos (enmascarados)</th></tr>\n",
                esc(&mostrar(&a.ruta)),
                clase(a.nivel),
                nivel_texto(a.nivel),
                esc(&a.regla)
            );
            for c in &a.categorias {
                let ej: Vec<String> = c.ejemplos.iter().map(|(u, m)| esc(&ejemplo_texto(u, m))).collect();
                let _ = writeln!(
                    h,
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td class=\"ej\">{}</td></tr>",
                    esc(c.categoria.nombre()),
                    confianza_texto(c.confianza),
                    c.cantidad,
                    c.distintos,
                    ej.join("<br>")
                );
            }
            h.push_str("</table>\n");
        }
    }

    // No analizados
    if !inf.no_analizados.is_empty() {
        h.push_str("<h2>Archivos no analizados</h2>\n<table><tr><th>Archivo</th><th>Motivo</th></tr>\n");
        for (r, m) in &inf.no_analizados {
            let _ = writeln!(h, "<tr><td>{}</td><td>{}</td></tr>", esc(&mostrar(r)), esc(&motivo_texto(m)));
        }
        h.push_str("</table>\n");
    }

    // Páginas sin texto
    let sin_texto: Vec<_> = inf.archivos.iter().filter(|a| !a.paginas_sin_texto.is_empty()).collect();
    if !sin_texto.is_empty() {
        h.push_str(
            "<h2>Páginas sin texto</h2>\n<p>Estas páginas no tienen texto que NCS Lupa pueda leer (por ejemplo, imágenes escaneadas); no se revisaron.</p>\n\
<table><tr><th>Archivo</th><th>Páginas</th></tr>\n",
        );
        for a in sin_texto {
            let pgs: Vec<String> = a.paginas_sin_texto.iter().map(|p| p.to_string()).collect();
            let _ = writeln!(h, "<tr><td>{}</td><td>{}</td></tr>", esc(&mostrar(&a.ruta)), pgs.join(", "));
        }
        h.push_str("</table>\n");
    }

    let _ = writeln!(h, "<div class=\"contacto\"><p><b>{}</b> {}</p></div>", esc(CONTACTO_TITULO), esc(CONTACTO_TEXTO));

    let _ = write!(
        h,
        "<div class=\"aviso\"><p>{}</p><p>{}</p><p>{}</p></div>\n<div class=\"pie\"><p>{}</p><p>{}</p></div>\n</body></html>\n",
        esc(AVISO_ALCANCE),
        esc(AVISO_SENSIBLES),
        esc(AVISO_NIVEL),
        esc(PIE_1),
        esc(PIE_2)
    );
    h
}

#[cfg(test)]
mod pruebas {
    use super::base64;

    #[test]
    fn base64_vectores_rfc4648() {
        for (e, s) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(e.as_bytes()), s);
        }
        assert_eq!(base64(&[255, 255, 255, 0]), "////AA==");
    }
}
