// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Comandos de la interfaz. Lo único que se escribe en disco es el informe, y solo donde la persona lo guarda.

use ncs_lupa_core::analizar::{Progreso, analizar as analizar_rutas};
use ncs_lupa_core::exportar;
use ncs_lupa_core::modelo::Informe;
use ncs_lupa_core::propuestas::{CONTACTO_TEXTO, CONTACTO_TITULO, NOTA_PROPUESTAS, Propuesta, SIN_HALLAZGOS, propuestas};
use serde::Serialize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

const EVENTO_PROGRESO: &str = "lupa://progreso";
const EVENTO_TERMINADO: &str = "lupa://terminado";
const EVENTO_FALLO: &str = "lupa://fallo";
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

/// Lo que recibe la interfaz al terminar: el informe más las propuestas de mejora, con sus textos tal como salen del motor.
#[derive(Serialize, Debug, Clone)]
pub struct InformeUi {
    #[serde(flatten)]
    informe: Informe,
    propuestas: Vec<Propuesta>,
    nota_propuestas: &'static str,
    sin_hallazgos: &'static str,
    contacto_titulo: &'static str,
    contacto_texto: &'static str,
}

impl InformeUi {
    pub fn nuevo(informe: Informe) -> Self {
        let propuestas = propuestas(&informe);
        InformeUi { informe, propuestas, nota_propuestas: NOTA_PROPUESTAS, sin_hallazgos: SIN_HALLAZGOS, contacto_titulo: CONTACTO_TITULO, contacto_texto: CONTACTO_TEXTO }
    }
}

fn tomar(ocupado: &AtomicBool) -> Result<(), String> {
    ocupado
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map(|_| ())
        .map_err(|_| "Ya hay un análisis en curso.".to_string())
}

const MSG_INFORME: &str = "No se pudo mostrar el informe. Pruebe con una carpeta más pequeña.";

/// Resultado del hilo de análisis: `Ok(None)` es una cancelación (silenciosa); `Err` es un fallo con mensaje para la persona.
fn desenlace(resultado: std::thread::Result<Informe>, cancelado: bool) -> Result<Option<Informe>, String> {
    let inf = resultado.map_err(|_| "El análisis se interrumpió por un error inesperado. Vuelva a intentarlo.".to_string())?;
    if cancelado {
        return Ok(None);
    }
    // Si no se puede serializar (p. ej. una ruta que no es UTF-8), la interfaz nunca lo recibiría.
    serde_json::to_string(&inf).map_err(|_| MSG_INFORME.to_string())?;
    Ok(Some(inf))
}

/// Mensaje en español para un error de disco; nunca incluye el texto del sistema.
fn mensaje_io(tipo: std::io::ErrorKind) -> &'static str {
    use std::io::ErrorKind::*;
    match tipo {
        PermissionDenied | ReadOnlyFilesystem => "No hay permiso para guardar en esa ubicación. Elija otra carpeta.",
        NotFound => "No se encontró la carpeta de destino. Elija otra ubicación.",
        StorageFull | QuotaExceeded => "No hay espacio suficiente para guardar el archivo.",
        _ => "No se pudo guardar el archivo.",
    }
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
        match desenlace(resultado, estado.cancelar.load(Ordering::Acquire)) {
            Ok(informe) => {
                *estado.informe.lock().unwrap_or_else(|e| e.into_inner()) = informe.clone();
                soltar(&estado.ocupado);
                if app.emit(EVENTO_TERMINADO, informe.map(InformeUi::nuevo)).is_err() {
                    let _ = app.emit(EVENTO_FALLO, MSG_INFORME);
                }
            }
            Err(mensaje) => {
                *estado.informe.lock().unwrap_or_else(|e| e.into_inner()) = None;
                soltar(&estado.ocupado);
                let _ = app.emit(EVENTO_FALLO, mensaje);
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn cancelar(estado: State<'_, Estado>) {
    estado.cancelar.store(true, Ordering::Release);
}

/// Escribe el último informe en `destino` (y en ningún otro lugar).
fn exportar_con(informe: &Mutex<Option<Informe>>, formato: &str, destino: &str) -> Result<(), String> {
    if destino.trim().is_empty() {
        return Err("Elija dónde guardar el informe.".to_string());
    }
    // Se copia el informe y se suelta el candado antes de generar: un PDF lento no bloquea otras órdenes.
    let copia = informe.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let inf = copia.as_ref().ok_or_else(|| "Primero analice una carpeta.".to_string())?;
    let texto = |s: String| std::fs::write(destino, s).map_err(|e| mensaje_io(e.kind()).to_string());
    match formato {
        "pdf" => exportar::pdf(inf, Path::new(destino)).map_err(|_| "No se pudo generar el PDF. Revise la ubicación elegida e intente de nuevo.".to_string()),
        "html" => texto(exportar::html(inf)),
        "csv" => texto(exportar::csv_hallazgos(inf)),
        "inventario" => texto(exportar::csv_inventario(inf)),
        _ => Err("Formato de exportación no válido.".to_string()),
    }
}

/// Asíncrono: Tauri lo ejecuta fuera del hilo principal, así la ventana no se congela al exportar.
#[tauri::command(async)]
pub fn exportar(estado: State<'_, Estado>, formato: String, destino: String) -> Result<(), String> {
    exportar_con(&estado.informe, &formato, &destino)
}

#[tauri::command]
pub fn mostrar_en_carpeta(ruta: String) -> Result<(), String> {
    tauri_plugin_opener::reveal_item_in_dir(ruta).map_err(|_| "No se pudo mostrar el archivo en la carpeta. Puede que se haya movido o borrado.".to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ncs_lupa_core::modelo::Informe;
    use ncs_lupa_core::propuestas::{CONTACTO_TITULO, NOTA_PROPUESTAS, SIN_HALLAZGOS};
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

    #[test]
    fn exportar_destino_vacio() {
        let e = Mutex::new(Some(informe_vacio()));
        assert_eq!(exportar_con(&e, "csv", "  "), Err("Elija dónde guardar el informe.".to_string()));
    }

    #[test]
    fn exportar_error_de_disco_en_espanol_sin_texto_del_sistema() {
        let e = Mutex::new(Some(informe_vacio()));
        let m = exportar_con(&e, "csv", "/no/existe/carpeta/x.csv").unwrap_err();
        assert_eq!(m, "No se encontró la carpeta de destino. Elija otra ubicación.");
        assert!(!m.contains("os error") && !m.contains("No such file"));
        use std::io::ErrorKind::*;
        assert!(mensaje_io(PermissionDenied).contains("permiso"));
        assert!(mensaje_io(StorageFull).contains("espacio"));
        assert_eq!(mensaje_io(Other), "No se pudo guardar el archivo.");
    }

    #[test]
    fn informe_ui_lleva_propuestas_y_contacto() {
        let v = serde_json::to_value(InformeUi::nuevo(informe_vacio())).unwrap();
        assert!(v["archivos"].is_array() && v["propuestas"].is_array());
        assert_eq!(v["contacto_titulo"], CONTACTO_TITULO);
        assert_eq!(v["nota_propuestas"], NOTA_PROPUESTAS);
        assert_eq!(v["sin_hallazgos"], SIN_HALLAZGOS);
    }

    #[test]
    fn desenlace_cancelado_es_silencioso() {
        assert!(matches!(desenlace(Ok(informe_vacio()), true), Ok(None)));
    }

    #[test]
    fn desenlace_con_informe_normal() {
        assert!(matches!(desenlace(Ok(informe_vacio()), false), Ok(Some(_))));
    }

    #[test]
    fn desenlace_panico_es_fallo_con_mensaje() {
        let r = std::panic::catch_unwind(|| -> Informe { panic!("x") });
        let m = desenlace(r, false).unwrap_err();
        assert!(m.starts_with("El análisis se interrumpió"));
    }

    #[test]
    fn desenlace_informe_no_serializable_es_fallo() {
        use ncs_lupa_core::modelo::{Nivel, ResultadoArchivo};
        use std::os::unix::ffi::OsStrExt;
        let mut inf = informe_vacio();
        let ruta = PathBuf::from(std::ffi::OsStr::from_bytes(b"/x/\xff.pdf"));
        inf.archivos.push(ResultadoArchivo { ruta, nivel: Nivel::Bajo, regla: String::new(), categorias: vec![], paginas_sin_texto: vec![] });
        assert!(desenlace(Ok(inf), false).unwrap_err().contains("mostrar el informe"));
    }
}
