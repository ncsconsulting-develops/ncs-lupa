// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;

use comun::*;
use ncs_lupa_core::analizar::{analizar, top_riesgo, Progreso};
use ncs_lupa_core::modelo::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

fn sin_progreso(_: Progreso) {}

#[test]
fn analisis_carpeta() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let rut = rut_valido(12_345_678);
    std::fs::write(p.join("a.docx"), docx(&[&format!("Cliente RUT {rut}")])).unwrap();
    std::fs::write(p.join("b.xlsx"), xlsx(&[&["Nombre", "RUT"], &["Ana Soto", &rut]])).unwrap();
    std::fs::write(p.join("c.pdf"), pdf(&[&format!("RUT {rut}")])).unwrap();
    std::fs::write(p.join("d.png"), b"\x89PNG").unwrap();
    std::fs::write(p.join("e.pdf"), pdf_con_clave(&["secreto"], "clave")).unwrap();
    let llamadas = Mutex::new(Vec::<(u64, u64, PathBuf)>::new());
    let cb = |pr: Progreso| llamadas.lock().unwrap().push((pr.hechos, pr.total, pr.actual));
    let inf = analizar(&[p.to_path_buf()], &cb, &AtomicBool::new(false));
    assert_eq!(inf.archivos.len(), 3, "{inf:?}");
    assert_eq!(inf.no_analizados.len(), 1);
    assert_eq!(inf.no_analizados[0].1, Motivo::Protegido);
    assert_eq!(inf.otros_archivos, 1);
    assert_eq!(inf.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(inf.fecha.len(), 16, "{}", inf.fecha);
    assert!(inf.archivos.iter().all(|a| a.nivel == Nivel::Medio));
    let ll = llamadas.lock().unwrap();
    assert_eq!(ll.len(), 4);
    assert!(ll.iter().all(|l| l.1 == 4));
    let hechos: Vec<u64> = ll.iter().map(|l| l.0).collect();
    assert_eq!(hechos, vec![1, 2, 3, 4]);
}

#[test]
fn progreso_estrictamente_creciente() {
    let d = tempfile::tempdir().unwrap();
    for i in 0..40 {
        std::fs::write(d.path().join(format!("f{i}.txt")), format!("RUT {}\n", rut_valido(12_000_000 + i))).unwrap();
    }
    let vistos = Mutex::new(Vec::<u64>::new());
    let cb = |pr: Progreso| vistos.lock().unwrap().push(pr.hechos);
    analizar(&[d.path().to_path_buf()], &cb, &AtomicBool::new(false));
    assert_eq!(*vistos.lock().unwrap(), (1..=40).collect::<Vec<u64>>());
}

#[test]
fn top_riesgo_excluye_sin_hallazgos() {
    let inf = Informe {
        version: String::new(),
        fecha: String::new(),
        archivos: vec![ResultadoArchivo {
            ruta: "x".into(), nivel: Nivel::SinHallazgos, regla: String::new(), categorias: vec![], paginas_sin_texto: vec![],
        }],
        no_analizados: vec![],
        otros_archivos: 0,
    };
    assert!(top_riesgo(&inf, 5).is_empty());
}

#[test]
fn archivo_directo_y_sin_hallazgos() {
    let (_d, r) = tmp("x.txt", b"nada de interes aqui");
    let inf = analizar(std::slice::from_ref(&r), &sin_progreso, &AtomicBool::new(false));
    assert_eq!(inf.archivos.len(), 1);
    assert_eq!(inf.archivos[0].nivel, Nivel::SinHallazgos);
    assert_eq!(inf.archivos[0].regla, "");
}

#[test]
fn paginas_sin_texto_se_arrastran() {
    let (_d, r) = tmp("s.pdf", &pdf(&["Con texto suficiente", ""]));
    let inf = analizar(&[r], &sin_progreso, &AtomicBool::new(false));
    assert_eq!(inf.archivos[0].paginas_sin_texto, vec![2]);
}

#[test]
fn carpeta_hostil() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("raiz");
    std::fs::create_dir(&p).unwrap();
    let rut = rut_valido(12_345_678);
    std::fs::write(p.join("ok.txt"), format!("RUT {rut}")).unwrap();
    symlink(d.path(), p.join("bucle")).unwrap();
    symlink(p.join("ok.txt"), p.join("enlace.txt")).unwrap();
    std::fs::write(p.join("~$borrador.docx"), b"x").unwrap();
    std::fs::create_dir(p.join(".oculto")).unwrap();
    std::fs::write(p.join(".oculto/x.txt"), format!("RUT {rut}")).unwrap();
    std::fs::create_dir(p.join("cerrada")).unwrap();
    std::fs::set_permissions(p.join("cerrada"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let inf = analizar(std::slice::from_ref(&p), &sin_progreso, &AtomicBool::new(false));
    std::fs::set_permissions(p.join("cerrada"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(inf.archivos.len(), 1, "{inf:?}");
    assert_eq!(inf.otros_archivos, 0);
    assert_eq!(inf.no_analizados.len(), 1);
    assert_eq!(inf.no_analizados[0].0, p.join("cerrada"));
    assert_eq!(inf.no_analizados[0].1, Motivo::Ilegible("carpeta no legible".into()));
}

#[test]
fn cancelar() {
    let d = tempfile::tempdir().unwrap();
    let rut = rut_valido(12_345_678);
    let texto = format!("RUT {rut}\n").repeat(3000);
    for i in 0..300 {
        std::fs::write(d.path().join(format!("f{i}.txt")), &texto).unwrap();
    }
    let cancel = AtomicBool::new(false);
    let n = AtomicU64::new(0);
    let cb = |_: Progreso| {
        n.fetch_add(1, Ordering::SeqCst);
        cancel.store(true, Ordering::SeqCst);
    };
    let inf = analizar(&[d.path().to_path_buf()], &cb, &cancel);
    assert!(inf.archivos.len() < 300, "{}", inf.archivos.len());
    assert!(!inf.archivos.is_empty());
}

#[test]
fn top_riesgo_ordena() {
    let mk = |n: &str, nivel, cant| ResultadoArchivo {
        ruta: n.into(),
        nivel,
        regla: String::new(),
        categorias: vec![ResumenCategoria {
            categoria: Categoria::Rut, confianza: Confianza::Alta, cantidad: cant, distintos: 1, ejemplos: vec![],
        }],
        paginas_sin_texto: vec![],
    };
    let inf = Informe {
        version: String::new(),
        fecha: String::new(),
        archivos: vec![mk("b", Nivel::Medio, 100), mk("a", Nivel::Alto, 1), mk("c", Nivel::Medio, 200), mk("d", Nivel::Bajo, 999)],
        no_analizados: vec![],
        otros_archivos: 0,
    };
    let t: Vec<_> = top_riesgo(&inf, 3).iter().map(|a| a.ruta.to_str().unwrap().to_string()).collect();
    assert_eq!(t, vec!["a", "c", "b"]);
    assert_eq!(top_riesgo(&inf, 10).len(), 4);
}

#[test]
fn mismo_rut_en_tres_formatos_y_muchas_repeticiones_es_un_solo_distinto() {
    let d = tempfile::tempdir().unwrap();
    let mut t = String::from("RUT 12.345.678-5 y RUT 12345678-5\n");
    for _ in 0..300 {
        t.push_str("Cliente RUT 12.345.678-5\n");
    }
    std::fs::write(d.path().join("a.txt"), t).unwrap();
    let inf = analizar(&[d.path().to_path_buf()], &sin_progreso, &AtomicBool::new(false));
    let rut = inf.archivos[0].categorias.iter().find(|c| c.categoria == Categoria::Rut).unwrap();
    assert_eq!(rut.distintos, 1, "{rut:?}");
    assert!(rut.cantidad >= 301, "{rut:?}");
}

#[test]
#[ignore = "pesada: cargo test -p ncs-lupa-core --release -- --ignored"]
fn analisis_planilla_grande() {
    let mut libro = rust_xlsxwriter::Workbook::new();
    let h = libro.add_worksheet();
    h.write_string_only(0, 0, "Nombre").unwrap();
    h.write_string_only(0, 1, "RUT").unwrap();
    for i in 0..100_000u32 {
        h.write_string_only(i + 1, 0, &format!("Persona {i}")).unwrap();
        h.write_string_only(i + 1, 1, &rut_valido(10_000_000 + i)).unwrap();
    }
    let (_d, r) = tmp("grande.xlsx", &libro.save_to_buffer().unwrap());
    let t = std::time::Instant::now();
    let inf = analizar(&[r], &sin_progreso, &AtomicBool::new(false));
    let dt = t.elapsed();
    eprintln!("100k filas: {dt:?}");
    assert!(dt.as_secs() < 60, "{dt:?}");
    let a = &inf.archivos[0];
    assert_eq!(a.nivel, Nivel::Alto);
    assert!(a.categorias.iter().all(|c| c.ejemplos.len() <= 5));
    let rut = a.categorias.iter().find(|c| c.categoria == Categoria::Rut).unwrap();
    assert_eq!(rut.distintos, 100_000);
}
