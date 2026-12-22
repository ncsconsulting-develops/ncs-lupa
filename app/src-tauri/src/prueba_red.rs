// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Sonda de red para probar que el sandbox de macOS corta la red. Solo se compila con la feature `prueba-red`.
//!
//! Se activa con `LUPA_PRUEBA_RED=1`. Mide (a) un TCP a 1.1.1.1:443, (b) `fetch` e `<img>` desde la vista web y,
//! si `LUPA_PRUEBA_CARPETAS=1`, (c) archivos leídos de una carpeta elegida con el diálogo y de una arrastrada.
//! Escribe `resultado-red.json` en el directorio temporal (en el sandbox: el del contenedor) y sale sola.
//! `LUPA_PRUEBA_SALIDA` reemplaza el directorio de salida (solo útil para el control sin sandbox).

use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, DragDropEvent, WindowEvent, Wry};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct Estado {
    tcp: Option<&'static str>,
    webview: Option<&'static str>,
    dialogo: Option<usize>,
    arrastre: Option<usize>,
    escrito: bool,
}

static ESTADO: OnceLock<Mutex<Estado>> = OnceLock::new();
static MANEJADOR: OnceLock<AppHandle<Wry>> = OnceLock::new();

fn estado() -> &'static Mutex<Estado> {
    ESTADO.get_or_init(|| Mutex::new(Estado::default()))
}

fn activa() -> bool {
    std::env::var("LUPA_PRUEBA_RED").as_deref() == Ok("1")
}

fn con_carpetas() -> bool {
    std::env::var("LUPA_PRUEBA_CARPETAS").as_deref() == Ok("1")
}

/// Cuenta archivos regulares sin seguir enlaces simbólicos.
fn contar_archivos(dir: &Path) -> usize {
    let Ok(entradas) = std::fs::read_dir(dir) else { return 0 };
    entradas
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_file() => 1,
            Ok(t) if t.is_dir() => contar_archivos(&e.path()),
            _ => 0,
        })
        .sum()
}

fn directorio_salida() -> PathBuf {
    std::env::var_os("LUPA_PRUEBA_SALIDA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// Escribe el JSON cuando están todas las mediciones pedidas, y cierra la app.
fn intentar_terminar() {
    let mut e = estado().lock().unwrap();
    let carpetas = con_carpetas();
    if e.escrito || e.tcp.is_none() || e.webview.is_none() {
        return;
    }
    if carpetas && (e.dialogo.is_none() || e.arrastre.is_none()) {
        return;
    }
    e.escrito = true;
    let numero = |v: Option<usize>| v.map_or(serde_json::Value::Null, |n| serde_json::json!(n));
    let json = serde_json::json!({
        "tcp": e.tcp,
        "webview": e.webview,
        "carpeta_dialogo": numero(e.dialogo),
        "carpeta_arrastre": numero(e.arrastre),
    });
    let ruta = directorio_salida().join("resultado-red.json");
    let texto = serde_json::to_string(&json).unwrap();
    // Escritura atómica: el script espera el archivo final, nunca uno a medias.
    let tmp = ruta.with_extension("json.tmp");
    let _ = std::fs::write(&tmp, texto).and_then(|_| std::fs::rename(&tmp, &ruta));
    if let Some(app) = MANEJADOR.get() {
        app.exit(0);
    }
}

fn medir_tcp() {
    let destino: SocketAddr = "1.1.1.1:443".parse().unwrap();
    let r = TcpStream::connect_timeout(&destino, Duration::from_secs(3));
    let veredicto = match &r {
        Ok(_) => "abierto",
        Err(_) => "bloqueado",
    };
    eprintln!("[prueba-red] tcp: {r:?}");
    estado().lock().unwrap().tcp = Some(veredicto);
    intentar_terminar();
}

#[tauri::command]
fn prueba_red_webview(resultado: String) {
    eprintln!("[prueba-red] webview: {resultado}");
    estado().lock().unwrap().webview = Some(if resultado == "abierto" { "abierto" } else { "bloqueado" });
    intentar_terminar();
}

const JS_SONDA: &str = r#"
(async () => {
  let abierto = false;
  try {
    await fetch("https://example.com", { mode: "no-cors", signal: AbortSignal.timeout(5000) });
    abierto = true;
  } catch (e) {}
  await new Promise((fin) => {
    const img = new Image();
    img.onload = () => { abierto = true; fin(); };
    img.onerror = () => fin();
    setTimeout(fin, 5000);
    img.src = "https://www.google.com/favicon.ico?" + Date.now();
  });
  window.__TAURI_INTERNALS__.invoke("prueba_red_webview", { resultado: abierto ? "abierto" : "bloqueado" });
})();
"#;

pub fn instalar(b: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    if !activa() {
        return b;
    }
    b.invoke_handler(tauri::generate_handler![prueba_red_webview])
        .setup(|app| {
            // Este setup reemplaza al de main.rs: se repite el ajuste de la ventana.
            crate::ajustar_a_pantalla(app.handle());
            let _ = MANEJADOR.set(app.handle().clone());
            std::thread::spawn(medir_tcp);
            if con_carpetas() {
                let h = app.handle().clone();
                std::thread::spawn(move || {
                    let n = h
                        .dialog()
                        .file()
                        .set_title("Prueba: elija una carpeta con archivos")
                        .blocking_pick_folder()
                        .and_then(|p| p.into_path().ok())
                        .map_or(0, |p| contar_archivos(&p));
                    eprintln!("[prueba-red] carpeta_dialogo: {n}");
                    estado().lock().unwrap().dialogo = Some(n);
                    intentar_terminar();
                });
            }
            Ok(())
        })
        .on_page_load(|webview, carga| {
            eprintln!("[prueba-red] pagina: {:?} {}", carga.event(), carga.url());
            if matches!(carga.event(), tauri::webview::PageLoadEvent::Finished) {
                let _ = webview.eval(JS_SONDA);
            }
        })
        .on_window_event(|_, evento| {
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = evento {
                let n: usize = paths
                    .iter()
                    .map(|p| if p.is_dir() { contar_archivos(p) } else { 1 })
                    .sum();
                eprintln!("[prueba-red] carpeta_arrastre: {n}");
                estado().lock().unwrap().arrastre = Some(n);
                intentar_terminar();
            }
        })
}
