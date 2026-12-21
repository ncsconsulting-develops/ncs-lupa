// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Exportaciones del informe: CSV, HTML y PDF. Solo se escriben muestras enmascaradas.

mod csv;
mod html;
mod pdf;

use crate::modelo::{Confianza, Informe, Motivo, Nivel, Ubicacion};
use std::path::{Component, Path, PathBuf};

pub use csv::{csv_hallazgos, csv_inventario};
pub use html::html;
pub use pdf::pdf;

pub(crate) const PIE_1: &str = "Informe generado por NCS Lupa (ncsconsulting.cl). No constituye una evaluación de cumplimiento.";
pub(crate) const PIE_2: &str = "¿Quiere saber qué hacer con estos hallazgos? NCS Consulting realiza diagnósticos de protección de datos: www.ncsconsulting.cl";

/// Avisos de alcance de los informes; el mismo texto está en `es.json` (resultados.alcance, aviso_sensibles, aviso_nivel).
pub(crate) const AVISO_ALCANCE: &str = "Este informe es una ayuda de revisión: detecta patrones conocidos y puede omitir datos o marcar de más. No es una evaluación de cumplimiento de la ley.";
pub(crate) const AVISO_SENSIBLES: &str = "Los datos sensibles se detectan por palabras clave. Una coincidencia es un indicio que usted debe revisar, no una conclusión sobre una persona.";
pub(crate) const AVISO_NIVEL: &str = "El nivel de riesgo es un criterio de NCS Lupa para ordenar la revisión. No es una clasificación legal.";

/// Aviso de nombres sin enmascarar; el mismo texto está en `es.json` (exportar.aviso).
pub(crate) const AVISO_NOMBRES: &str = "Los nombres de archivos, carpetas y hojas aparecen sin enmascarar en el informe. Revíselos antes de compartirlo.";

pub(crate) fn nivel_texto(n: Nivel) -> &'static str {
    match n {
        Nivel::Alto => "Alto",
        Nivel::Medio => "Medio",
        Nivel::Bajo => "Bajo",
        Nivel::SinHallazgos => "Sin hallazgos",
    }
}

pub(crate) fn confianza_texto(c: Confianza) -> &'static str {
    match c {
        Confianza::Alta => "alta",
        Confianza::Media => "media",
    }
}

pub(crate) fn ubicacion_texto(u: &Ubicacion) -> String {
    match u {
        Ubicacion::Pagina(n) => format!("pág. {n}"),
        Ubicacion::Parrafo(n) => format!("párr. {n}"),
        Ubicacion::Fila { hoja, fila } if hoja.is_empty() => format!("fila {fila}"),
        Ubicacion::Fila { hoja, fila } => format!("hoja {hoja}, fila {fila}"),
        Ubicacion::Linea(n) => format!("línea {n}"),
    }
}

pub(crate) fn ejemplo_texto(u: &Ubicacion, muestra: &str) -> String {
    format!("{} — {}", ubicacion_texto(u), muestra)
}

pub(crate) fn motivo_texto(m: &Motivo) -> String {
    match m {
        Motivo::Protegido => "protegido con clave".into(),
        Motivo::DemasiadoGrande => "demasiado grande (más de 200 MB)".into(),
        Motivo::Ilegible(r) => format!("no se pudo leer: {r}"),
    }
}

/// Ancestro común de las carpetas que contienen todos los archivos del informe.
fn raiz_comun(inf: &Informe) -> Option<PathBuf> {
    let rutas: Vec<&Path> = inf
        .archivos
        .iter()
        .map(|a| a.ruta.as_path())
        .chain(inf.no_analizados.iter().map(|(r, _)| r.as_path()))
        .collect();
    let mut comun: Option<Vec<Component>> = None;
    for r in rutas {
        let padre = r.parent()?;
        let comps: Vec<Component> = padre.components().collect();
        comun = Some(match comun {
            None => comps,
            Some(c) => c.iter().zip(comps.iter()).take_while(|(a, b)| a == b).map(|(a, _)| *a).collect(),
        });
    }
    let c = comun?;
    // Una raíz que es solo «/» o un prefijo no es una carpeta analizada: se muestra la ruta completa.
    let p: PathBuf = c.iter().collect();
    (p.components().count() > 1).then_some(p)
}

/// Función única de rutas: relativas a la raíz común si la hay; si no, absolutas.
pub(crate) fn rutas_mostradas(inf: &Informe) -> impl Fn(&Path) -> String {
    let raiz = raiz_comun(inf);
    move |r: &Path| match raiz.as_ref().and_then(|b| r.strip_prefix(b).ok()) {
        Some(rel) => rel.to_string_lossy().into_owned(),
        None => r.to_string_lossy().into_owned(),
    }
}

pub(crate) fn tipo_archivo(r: &Path) -> String {
    r.extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default()
}

pub(crate) fn carpeta(r: &Path, mostrar: &dyn Fn(&Path) -> String) -> String {
    r.parent().map(mostrar).unwrap_or_default()
}
