// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod comandos;
#[cfg(feature = "prueba-red")]
mod prueba_red;

use tauri::Manager;

/// Si la ventana inicial (1200×800) no cabe en el área útil de la pantalla, la achica al 95 % de esa
/// área y la centra. Sin esto, en pantallas chicas (p. ej. 1366×768) el final del informe, con los
/// botones de «Guardar informe», queda fuera de la pantalla.
pub(crate) fn ajustar_a_pantalla(app: &tauri::AppHandle) {
    let Some(ventana) = app.get_webview_window("main") else { return };
    let (Ok(Some(monitor)), Ok(tam)) = (ventana.current_monitor(), ventana.outer_size()) else { return };
    let area = monitor.work_area().size;
    if tam.width <= area.width && tam.height <= area.height {
        return;
    }
    let ancho = tam.width.min(area.width * 95 / 100);
    let alto = tam.height.min(area.height * 95 / 100);
    let _ = ventana.set_min_size(None::<tauri::Size>);
    let _ = ventana.set_size(tauri::PhysicalSize::new(ancho, alto));
    let _ = ventana.center();
}

fn main() {
    // El mensaje de un pánico puede arrastrar texto de un documento: no se imprime nada de él.
    std::panic::set_hook(Box::new(|_| {}));
    let constructor = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(comandos::Estado::default())
        .setup(|app| {
            ajustar_a_pantalla(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::analizar,
            comandos::cancelar,
            comandos::exportar,
            comandos::mostrar_en_carpeta
        ]);

    #[cfg(feature = "prueba-red")]
    let constructor = prueba_red::instalar(constructor);

    constructor
        .run(tauri::generate_context!())
        .expect("error al iniciar NCS Lupa");
}
