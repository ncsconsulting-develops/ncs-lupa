// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Análisis de carpetas: recorrido, lectura, detección y agregación en paralelo.

use crate::detectar::detectar;
use crate::leer::{Lectura, leer};
use crate::modelo::{Informe, Motivo, Nivel, ResultadoArchivo};
use crate::reglas::Reglas;
use crate::riesgo::{Agregador, evaluar};
use rayon::prelude::*;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone)]
pub struct Progreso {
    pub hechos: u64,
    pub total: u64,
    pub actual: PathBuf,
}

const EXTENSIONES: [&str; 8] = ["pdf", "docx", "xlsx", "xlsm", "xls", "ods", "csv", "txt"];
/// Cada cuántos fragmentos se revisa `cancelar`.
const CADA: usize = 1000;

fn es_analizable(ruta: &Path) -> bool {
    ruta.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONES.contains(&e.to_ascii_lowercase().as_str()))
}

#[derive(Default)]
struct Recorrido {
    archivos: Vec<PathBuf>,
    otros: u64,
    no_analizados: Vec<(PathBuf, Motivo)>,
}

fn omitir(nombre: &std::ffi::OsStr) -> bool {
    let n = nombre.to_string_lossy();
    n.starts_with('.') || n.starts_with("~$")
}

fn clasificar_archivo(ruta: PathBuf, r: &mut Recorrido) {
    if es_analizable(&ruta) {
        r.archivos.push(ruta);
    } else {
        r.otros += 1;
    }
}

/// Recorrido recursivo sin seguir enlaces simbólicos (que no se cuentan).
fn recorrer(dir: &Path, r: &mut Recorrido) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        r.no_analizados.push((dir.to_path_buf(), Motivo::Ilegible("carpeta no legible".into())));
        return;
    };
    for e in entradas {
        let Ok(e) = e else { continue };
        if omitir(&e.file_name()) {
            continue;
        }
        let Ok(tipo) = e.file_type() else { continue };
        if tipo.is_symlink() {
            continue;
        } else if tipo.is_dir() {
            recorrer(&e.path(), r);
        } else if tipo.is_file() {
            clasificar_archivo(e.path(), r);
        }
    }
}

fn reunir(rutas: &[PathBuf]) -> Recorrido {
    let mut r = Recorrido::default();
    for ruta in rutas {
        let Ok(m) = std::fs::symlink_metadata(ruta) else {
            r.no_analizados.push((ruta.clone(), Motivo::Ilegible("no se pudo acceder a la ruta".into())));
            continue;
        };
        if m.file_type().is_symlink() {
            continue;
        } else if m.is_dir() {
            recorrer(ruta, &mut r);
        } else if m.is_file() {
            clasificar_archivo(ruta.clone(), &mut r);
        }
    }
    r.archivos.sort();
    r.archivos.dedup();
    r
}

enum Salida {
    Resultado(ResultadoArchivo),
    No(Motivo),
}

/// Todo el trabajo de un archivo va aislado: un pánico en cualquier etapa lo deja como «no analizado»
/// con una razón fija y no afecta a los demás. `None` si se canceló en medio del archivo.
fn analizar_archivo(ruta: &Path, reglas: &Reglas, cancelar: &AtomicBool) -> Option<Salida> {
    catch_unwind(AssertUnwindSafe(|| trabajar(ruta, reglas, cancelar)))
        .unwrap_or_else(|_| Some(Salida::No(Motivo::Ilegible("fallo interno".into()))))
}

fn trabajar(ruta: &Path, reglas: &Reglas, cancelar: &AtomicBool) -> Option<Salida> {
    // Solo en pruebas: provoca un pánico en un archivo para comprobar el aislamiento. No existe en la versión que se distribuye.
    #[cfg(test)]
    if ruta.file_name().is_some_and(|n| n.to_string_lossy().contains("__panico__")) {
        panic!("pánico provocado por la prueba");
    }
    match leer(ruta) {
        Lectura::NoAnalizado(m) => Some(Salida::No(m)),
        Lectura::NoSoportado => Some(Salida::No(Motivo::Ilegible("formato no soportado".into()))),
        Lectura::Texto { fragmentos, paginas_sin_texto } => {
            let mut ag = Agregador::default();
            for (i, fr) in fragmentos.iter().enumerate() {
                if i % CADA == 0 && cancelar.load(Ordering::Relaxed) {
                    return None;
                }
                for h in detectar(fr, reglas) {
                    ag.sumar(h);
                }
            }
            let categorias = ag.resumen();
            let (nivel, regla) = evaluar(&categorias);
            Some(Salida::Resultado(ResultadoArchivo { ruta: ruta.to_path_buf(), nivel, regla, categorias, paginas_sin_texto }))
        }
    }
}

pub fn analizar(rutas: &[PathBuf], progreso: &(dyn Fn(Progreso) + Sync), cancelar: &AtomicBool) -> Informe {
    let reglas = Reglas::cargar();
    let rec = reunir(rutas);
    let total = rec.archivos.len() as u64;
    let hechos = Mutex::new(0u64);

    let salidas: Vec<(PathBuf, Salida)> = rec
        .archivos
        .par_iter()
        .filter_map(|ruta| {
            if cancelar.load(Ordering::Relaxed) {
                return None;
            }
            let s = analizar_archivo(ruta, &reglas, cancelar)?;
            // Incremento y callback bajo el mismo candado: el progreso llega siempre en orden.
            {
                let mut n = hechos.lock().unwrap_or_else(|e| e.into_inner());
                *n += 1;
                progreso(Progreso { hechos: *n, total, actual: ruta.clone() });
            }
            Some((ruta.clone(), s))
        })
        .collect();

    let mut archivos = Vec::new();
    let mut no_analizados = rec.no_analizados;
    for (ruta, s) in salidas {
        match s {
            Salida::Resultado(r) => archivos.push(r),
            Salida::No(m) => no_analizados.push((ruta, m)),
        }
    }
    archivos.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    no_analizados.sort_by(|a, b| a.0.cmp(&b.0));
    Informe {
        version: env!("CARGO_PKG_VERSION").to_string(),
        fecha: fecha_local(),
        archivos,
        no_analizados,
        otros_archivos: rec.otros,
    }
}

/// Los más riesgosos: por nivel (mayor primero) y luego por cantidad total de hallazgos.
/// Los archivos `SinHallazgos` quedan excluidos.
pub fn top_riesgo(inf: &Informe, n: usize) -> Vec<&ResultadoArchivo> {
    let total = |a: &ResultadoArchivo| a.categorias.iter().map(|c| c.cantidad).sum::<u64>();
    let mut v: Vec<&ResultadoArchivo> = inf.archivos.iter().filter(|a| a.nivel != Nivel::SinHallazgos).collect();
    v.sort_by(|a, b| b.nivel.cmp(&a.nivel).then_with(|| total(b).cmp(&total(a))).then_with(|| a.ruta.cmp(&b.ruta)));
    v.truncate(n);
    v
}

/// `AAAA-MM-DD HH:MM` en hora local, con la variante segura entre hilos de cada sistema:
/// `localtime_r` en macOS y Linux, `localtime_s` en Windows.
fn fecha_local() -> String {
    // SAFETY: `time` y `localtime_r`/`localtime_s` escriben solo en variables locales válidas.
    let tm = unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        #[cfg(not(windows))]
        let fallo = libc::localtime_r(&t, &mut tm).is_null();
        #[cfg(windows)]
        let fallo = libc::localtime_s(&mut tm, &t) != 0;
        if fallo {
            return String::new();
        }
        tm
    };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_panico_en_un_archivo_no_pierde_los_demas() {
        let d = tempfile::tempdir().unwrap();
        for n in ["a.txt", "b.txt", "__panico__.txt", "c.txt"] {
            std::fs::write(d.path().join(n), "Cliente correo ana.soto@empresa.cl\n").unwrap();
        }
        let inf = analizar(&[d.path().to_path_buf()], &|_| {}, &AtomicBool::new(false));
        assert_eq!(inf.archivos.len(), 3, "{inf:?}");
        assert_eq!(inf.no_analizados.len(), 1);
        assert_eq!(inf.no_analizados[0].1, Motivo::Ilegible("fallo interno".into()));
        assert!(inf.archivos.iter().all(|a| a.nivel != Nivel::SinHallazgos));
    }
}
