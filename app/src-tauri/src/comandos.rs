// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Comandos de la interfaz. Lo único que se escribe en disco es el informe, y solo donde la persona lo guarda.

use ncs_lupa_core::analizar::{Progreso, analizar as analizar_rutas};
use ncs_lupa_core::exportar;
use ncs_lupa_core::modelo::Informe;
use serde::Serialize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

const EVENTO_PROGRESO: &str = "lupa://progreso";
const EVENTO_TERMINADO: &str = "lupa://terminado";
/// Separación mínima entre avisos de progreso, para no saturar la interfaz con miles de archivos.
const INTERVALO: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct Estado {
    informe: Mutex<Option<Informe>>,
    cancelar: AtomicBool,
    ocupado: AtomicBool,
}

/// Progreso que ve la interfaz: solo el nombre del archivo, nunca la ruta.
#[derive(Serialize, Debug, Clone)]
pub struct Avance {
    pub hechos: u64,
    pub total: u64,
    pub actual: String,
}

impl Avance {
    pub fn desde(hechos: u64, total: u64, ruta: &Path) -> Self {
        let actual = ruta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Avance { hechos, total, actual }
    }
}

fn tomar(ocupado: &AtomicBool) -> Result<(), String> {
    ocupado
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map(|_| ())
        .map_err(|_| "Ya hay un análisis en curso.".to_string())
}

fn soltar(ocupado: &AtomicBool) {
    ocupado.store(false, Ordering::Release);
}

#[tauri::command]
pub fn analizar(app: AppHandle, estado: State<'_, Estado>, rutas: Vec<String>) -> Result<(), String> {
    if rutas.is_empty() {
        return Err("Elija una carpeta o archivos para analizar.".into());
    }
    tomar(&estado.ocupado)?;
    estado.cancelar.store(false, Ordering::Release);
    let rutas: Vec<PathBuf> = rutas.into_iter().map(PathBuf::from).collect();
    std::thread::spawn(move || {
        let estado = app.state::<Estado>();
        let ultimo = Mutex::new(Instant::now() - INTERVALO);
        let avisar = |p: Progreso| {
            let mut u = ultimo.lock().unwrap_or_else(|e| e.into_inner());
            if p.hechos < p.total && u.elapsed() < INTERVALO {
                return;
            }
            *u = Instant::now();
            let _ = app.emit(EVENTO_PROGRESO, Avance::desde(p.hechos, p.total, &p.actual));
        };
        let resultado = catch_unwind(AssertUnwindSafe(|| analizar_rutas(&rutas, &avisar, &estado.cancelar)));
        let informe = match resultado {
            Ok(inf) if !estado.cancelar.load(Ordering::Acquire) => Some(inf),
            _ => None,
        };
        *estado.informe.lock().unwrap_or_else(|e| e.into_inner()) = informe.clone();
        soltar(&estado.ocupado);
        let _ = app.emit(EVENTO_TERMINADO, informe);
    });
    Ok(())
}

#[tauri::command]
pub fn cancelar(estado: State<'_, Estado>) {
    estado.cancelar.store(true, Ordering::Release);
}

/// Escribe el último informe en `destino` (y en ningún otro lugar).
fn exportar_con(informe: &Mutex<Option<Informe>>, formato: &str, destino: &str) -> Result<(), String> {
    let guardia = informe.lock().unwrap_or_else(|e| e.into_inner());
    let inf = guardia.as_ref().ok_or_else(|| "Primero analice una carpeta.".to_string())?;
    let texto = |s: String| std::fs::write(destino, s).map_err(|e| format!("No se pudo guardar el archivo: {e}"));
    match formato {
        "pdf" => exportar::pdf(inf, Path::new(destino)),
        "html" => texto(exportar::html(inf)),
        "csv" => texto(exportar::csv_hallazgos(inf)),
        "inventario" => texto(exportar::csv_inventario(inf)),
        _ => Err("Formato de exportación no válido.".to_string()),
    }
}

#[tauri::command]
pub fn exportar(estado: State<'_, Estado>, formato: String, destino: String) -> Result<(), String> {
    exportar_con(&estado.informe, &formato, &destino)
}

#[tauri::command]
pub fn mostrar_en_carpeta(ruta: String) -> Result<(), String> {
    tauri_plugin_opener::reveal_item_in_dir(ruta).map_err(|e| format!("No se pudo mostrar en la carpeta: {e}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ncs_lupa_core::modelo::Informe;
    use std::sync::Mutex;

    fn informe_vacio() -> Informe {
        Informe { version: "0.1.0".into(), fecha: "2026-12-21 10:00".into(), archivos: vec![], no_analizados: vec![], otros_archivos: 0 }
    }

    #[test]
    fn exportar_sin_informe() {
        let e: Mutex<Option<Informe>> = Mutex::new(None);
        assert_eq!(exportar_con(&e, "csv", "/tmp/x.csv"), Err("Primero analice una carpeta.".to_string()));
    }

    #[test]
    fn exportar_formato_invalido() {
        let e = Mutex::new(Some(informe_vacio()));
        assert!(exportar_con(&e, "docx", "/tmp/x.docx").is_err());
    }

    #[test]
    fn exportar_texto_escribe_solo_el_destino() {
        let dir = tempfile::tempdir().unwrap();
        let e = Mutex::new(Some(informe_vacio()));
        for (f, nombre) in [("csv", "a.csv"), ("inventario", "b.csv"), ("html", "c.html")] {
            let d = dir.path().join(nombre);
            exportar_con(&e, f, d.to_str().unwrap()).unwrap();
            assert!(std::fs::metadata(&d).unwrap().len() > 0);
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
    }

    #[test]
    fn progreso_solo_lleva_el_nombre() {
        let p = Avance::desde(12, 340, std::path::Path::new("/Users/x/Secreto/ficha.pdf"));
        assert_eq!(p.actual, "ficha.pdf");
        assert_eq!((p.hechos, p.total), (12, 340));
    }

    #[test]
    fn solo_un_analisis_a_la_vez() {
        let o = std::sync::atomic::AtomicBool::new(false);
        tomar(&o).unwrap();
        assert!(tomar(&o).is_err());
        soltar(&o);
        assert!(tomar(&o).is_ok());
    }
}
