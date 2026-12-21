// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Genera el corpus de la prueba de humo (datos siempre ficticios) en `tests/corpus-humo/` de la raíz del repositorio.
//! Uso: cargo test -p ncs-lupa-core --test corpus_humo -- --ignored
//! Otra carpeta de salida: NCS_CORPUS_SALIDA=/ruta

mod comun;

use comun::*;
use ncs_lupa_core::analizar::{analizar, Progreso};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

fn salida() -> PathBuf {
    match std::env::var_os("NCS_CORPUS_SALIDA") {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus-humo"),
    }
}

#[test]
#[ignore = "genera archivos: cargo test -p ncs-lupa-core --test corpus_humo -- --ignored"]
fn genera_corpus_humo() {
    let dir = salida();
    std::fs::create_dir_all(&dir).unwrap();
    let (r1, r2, r3) = (rut_valido(12_345_678), rut_valido(9_876_543), rut_valido(15_111_222));

    let ficha = format!("Ficha de cliente ficticio\nNombre: Maria Ejemplo Prueba\nRUT: {r1}\nCorreo: maria.ejemplo@example.invalid\nTeléfono: +56 9 1234 5678\n");
    std::fs::write(dir.join("ficha.txt"), ficha).unwrap();

    let csv = format!("nombre,rut,correo\nJuan Prueba Ficticio,{r2},juan@example.invalid\nAna Falsa Inventada,{r3},ana@example.invalid\n");
    std::fs::write(dir.join("clientes.csv"), csv).unwrap();

    let p1 = format!("Contrato ficticio. El trabajador Pedro Muestra, RUT {r1}, domiciliado en Calle Inventada 123, Santiago.");
    let p2 = "Anexo: el trabajador padece una enfermedad crónica y presentó licencia médica.";
    std::fs::write(dir.join("contrato.docx"), docx(&[&p1, p2])).unwrap();

    let datos = ["Persona Uno", r2.as_str()];
    std::fs::write(dir.join("planilla.xlsx"), xlsx(&[&["Nombre", "RUT"], &datos])).unwrap();

    let pg = format!("Informe ficticio. Titular: {r3}. Sin otro dato.");
    std::fs::write(dir.join("informe.pdf"), pdf(&[&pg])).unwrap();

    std::fs::write(dir.join("sin-datos.txt"), "Este documento no contiene datos personales.\n").unwrap();
    std::fs::write(dir.join("LEEME.txt"), "Corpus de la prueba de humo de NCS Lupa. Todos los datos son ficticios.\n").unwrap();

    // El corpus generado debe producir hallazgos con el motor, y el archivo sin datos ninguno.
    let sin_progreso = |_: Progreso| {};
    let con_datos = ["ficha.txt", "clientes.csv", "contrato.docx", "planilla.xlsx", "informe.pdf"];
    let mut rutas: Vec<PathBuf> = con_datos.iter().map(|n| dir.join(n)).collect();
    rutas.push(dir.join("sin-datos.txt"));
    let inf = analizar(&rutas, &sin_progreso, &AtomicBool::new(false));
    assert_eq!(inf.archivos.len(), 6);
    for a in &inf.archivos {
        let nombre = a.ruta.file_name().unwrap().to_str().unwrap();
        if nombre == "sin-datos.txt" {
            assert!(a.categorias.is_empty(), "{nombre}: {:?}", a.categorias);
        } else {
            assert!(!a.categorias.is_empty(), "{nombre} sin categorías");
        }
    }
}
