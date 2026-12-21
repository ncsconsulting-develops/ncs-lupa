// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Estrés de mupdf: lectura concurrente de PDF (incluidos dañados a propósito) mientras se genera
//! el PDF del informe. Contenido siempre ficticio. Se ejecuta aparte:
//! `cargo test -p ncs-lupa-core --release --test estres_mupdf -- --ignored --nocapture`
mod comun;

use comun::*;
use ncs_lupa_core::analizar::analizar;
use ncs_lupa_core::exportar;
use ncs_lupa_core::leer::{Lectura, leer};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const HILOS: usize = 8;
const VUELTAS: usize = 300;
/// Piso de exportaciones de PDF concurrentes con las lecturas.
const EXPORTACIONES_MIN: usize = 300;

fn corpus_pdf(dir: &std::path::Path) -> Vec<PathBuf> {
    let bueno = pdf(&["RUT 12.345.678-5 correo ana.soto@empresa.cl", "Página dos con más texto de relleno ficticio"]);
    let mut v: Vec<(&str, Vec<u8>)> = vec![("bueno.pdf", bueno.clone())];
    v.push(("truncado.pdf", bueno[..bueno.len() / 2].to_vec()));
    v.push(("truncado_corto.pdf", bueno[..40.min(bueno.len())].to_vec()));
    v.push(("basura.pdf", (0..4096u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect()));
    v.push(("vacio.pdf", Vec::new()));
    let xref_roto = String::from_utf8_lossy(&bueno).replace("xref", "xxxx").into_bytes();
    v.push(("xref_roto.pdf", xref_roto));
    let mut offset_roto = bueno.clone();
    if let Some(i) = offset_roto.windows(9).rposition(|w| w == b"startxref") {
        for b in offset_roto[i + 9..].iter_mut().take(12) {
            if b.is_ascii_digit() {
                *b = b'9';
            }
        }
    }
    v.push(("startxref_roto.pdf", offset_roto));
    let mut medio = bueno.clone();
    let n = medio.len();
    for b in medio[n / 3..n / 3 + 64].iter_mut() {
        *b = 0xFF;
    }
    v.push(("medio_roto.pdf", medio));
    v.push(("cabecera_sola.pdf", b"%PDF-1.7\n".to_vec()));
    v.into_iter()
        .map(|(n, b)| {
            let r = dir.join(n);
            std::fs::write(&r, b).unwrap();
            r
        })
        .collect()
}

#[test]
#[ignore = "estrés: cargo test -p ncs-lupa-core --release --test estres_mupdf -- --ignored"]
fn mupdf_lectura_concurrente_con_pdf_danados_y_exportacion() {
    let d = tempfile::tempdir().unwrap();
    let rutas = corpus_pdf(d.path());
    let informe = analizar(&[d.path().to_path_buf()], &|_| {}, &AtomicBool::new(false));
    let hechas = AtomicUsize::new(0);
    let fin = AtomicBool::new(false);
    let inicio = std::time::Instant::now();
    let exportaciones = std::thread::scope(|s| {
        for h in 0..HILOS {
            let (rutas, hechas) = (&rutas, &hechas);
            s.spawn(move || {
                for i in 0..VUELTAS {
                    let r = &rutas[(h + i) % rutas.len()];
                    match leer(r) {
                        Lectura::Texto { .. } | Lectura::NoAnalizado(_) | Lectura::NoSoportado => {}
                    }
                    hechas.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
        let exp = s.spawn(|| {
            let mut n = 0;
            while !fin.load(Ordering::Relaxed) || n < EXPORTACIONES_MIN {
                let destino = d.path().join(format!("informe{}.pdf", n % 4));
                exportar::pdf(&informe, &destino).expect("exportar::pdf falló bajo carga");
                n += 1;
            }
            n
        });
        // Espera a los lectores y avisa a la exportación.
        while hechas.load(Ordering::Relaxed) < HILOS * VUELTAS {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        fin.store(true, Ordering::Relaxed);
        exp.join().unwrap()
    });
    eprintln!(
        "estrés mupdf: {} lecturas en {HILOS} hilos, {exportaciones} exportaciones de PDF, {:?}",
        hechas.load(Ordering::Relaxed),
        inicio.elapsed()
    );
    assert_eq!(hechas.load(Ordering::Relaxed), HILOS * VUELTAS);
}
