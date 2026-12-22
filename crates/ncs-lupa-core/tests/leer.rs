// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;
use comun::*;
use ncs_lupa_core::leer::{Lectura, leer};
use ncs_lupa_core::modelo::{Categoria, Fragmento, Motivo, Ubicacion};
use ncs_lupa_core::{Reglas, detectar};

fn frags(l: Lectura) -> (Vec<Fragmento>, Vec<u32>) {
    match l {
        Lectura::Texto { fragmentos, paginas_sin_texto } => (fragmentos, paginas_sin_texto),
        otro => panic!("se esperaba texto: {otro:?}"),
    }
}

fn todo(fs: &[Fragmento]) -> String {
    fs.iter().map(|f| f.texto.as_str()).collect::<Vec<_>>().join("\n")
}

#[test]
fn txt_utf8_con_bom() {
    let mut b = vec![0xEF, 0xBB, 0xBF];
    b.extend_from_slice("Línea uno\nSegunda línea Ñuñoa".as_bytes());
    let (_d, r) = tmp("a.txt", &b);
    let (f, _) = frags(leer(&r));
    let t = todo(&f);
    assert!(!t.starts_with('\u{feff}'));
    assert!(t.contains("Ñuñoa") && t.contains("Línea uno"));
    assert!(f.iter().any(|x| x.ubicacion == Ubicacion::Linea(1)));
}

#[test]
fn csv_windows_1252() {
    let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode("Nombre;Domicilio\nAna Soto;Av. Grecia 1234, Peñalolén\n");
    let (_d, r) = tmp("a.csv", &bytes);
    let (f, _) = frags(leer(&r));
    assert!(todo(&f).contains("Peñalolén"), "{f:?}");
    let reglas = Reglas::cargar();
    let hs: Vec<_> = f.iter().flat_map(|x| detectar(x, &reglas)).collect();
    assert!(hs.iter().any(|h| h.categoria == Categoria::Direccion), "{hs:?}");
}

#[test]
fn csv_filas_con_encabezado() {
    let rut = rut_valido(12345678);
    for sep in [';', ',', '\t'] {
        let c = format!("Nombre{sep}RUT\nAna Soto{sep}{rut}\n");
        let (_d, r) = tmp("a.csv", c.as_bytes());
        let (f, _) = frags(leer(&r));
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].texto, format!("Nombre: Ana Soto | RUT: {rut}"));
        assert_eq!(f[0].ubicacion, Ubicacion::Fila { hoja: String::new(), fila: 2 });
    }
}

#[test]
fn csv_comillas_y_filas_vacias() {
    let c = "A,B\n\n\"x, y\",\"linea1\nlinea2\"\n\"dice \"\"hola\"\"\",z\n";
    let (_d, r) = tmp("a.csv", c.as_bytes());
    let (f, _) = frags(leer(&r));
    assert_eq!(f.len(), 2, "{f:?}");
    assert_eq!(f[0].texto, "A: x, y | B: linea1\nlinea2");
    assert_eq!(f[0].ubicacion, Ubicacion::Fila { hoja: String::new(), fila: 3 });
    assert_eq!(f[1].texto, "A: dice \"hola\" | B: z");
    assert_eq!(f[1].ubicacion, Ubicacion::Fila { hoja: String::new(), fila: 4 });
}

#[test]
fn docx_parrafos_y_tablas() {
    let b = docx_con_tabla(&["Primer párrafo", "Segundo"], &[&["Nombre", "Ana Soto"], &["Correo", "ana@ejemplo.cl"]]);
    let (_d, r) = tmp("a.docx", &b);
    let (f, _) = frags(leer(&r));
    let t = todo(&f);
    for s in ["Primer párrafo", "Segundo", "Ana Soto", "ana@ejemplo.cl"] {
        assert!(t.contains(s), "{s}");
    }
    assert_eq!(f[0].ubicacion, Ubicacion::Parrafo(1));
}

#[test]
fn docx_fragmentos_de_hasta_2000_caracteres() {
    let largo = "palabra ".repeat(40); // 320 caracteres
    let ps: Vec<&str> = (0..20).map(|_| largo.as_str()).collect();
    let (_d, r) = tmp("a.docx", &docx(&ps));
    let (f, _) = frags(leer(&r));
    assert!(f.len() >= 3, "{}", f.len());
    assert!(f.iter().all(|x| x.texto.chars().count() <= 2000));
    assert_eq!(f[0].ubicacion, Ubicacion::Parrafo(1));
    assert!(matches!(f[1].ubicacion, Ubicacion::Parrafo(n) if n > 1));
}

#[test]
fn xlsx_varias_hojas() {
    let a: &[&[&str]] = &[&["Nombre", "Correo"], &["Ana", "ana@ejemplo.cl"]];
    let b: &[&[&str]] = &[&[], &["Ciudad", "Pais"], &["Ñuñoa", "Chile"], &[], &["Rancagua", "Chile"]];
    let (_d, r) = tmp("a.xlsx", &xlsx_hojas(&[("Clientes", a), ("Otra", b)]));
    let (f, _) = frags(leer(&r));
    assert_eq!(f.len(), 3, "{f:?}");
    assert_eq!(f[0].texto, "Nombre: Ana | Correo: ana@ejemplo.cl");
    assert_eq!(f[0].ubicacion, Ubicacion::Fila { hoja: "Clientes".into(), fila: 2 });
    assert_eq!(f[1].texto, "Ciudad: Ñuñoa | Pais: Chile");
    assert_eq!(f[1].ubicacion, Ubicacion::Fila { hoja: "Otra".into(), fila: 3 });
    assert_eq!(f[2].ubicacion, Ubicacion::Fila { hoja: "Otra".into(), fila: 5 });
}

#[test]
fn ods_basico() {
    let h: &[&[&str]] = &[&["Nombre", "Telefono"], &["Ana", "+56 9 1234 5678"]];
    let (_d, r) = tmp("a.ods", &ods(&[("Datos", h)]));
    let (f, _) = frags(leer(&r));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].texto, "Nombre: Ana | Telefono: +56 9 1234 5678");
    assert_eq!(f[0].ubicacion, Ubicacion::Fila { hoja: "Datos".into(), fila: 2 });
}

#[test]
fn pdf_paginas() {
    let (_d, r) = tmp("a.pdf", &pdf(&["Hola mundo uno", "Pagina dos texto"]));
    let (f, sin) = frags(leer(&r));
    assert!(sin.is_empty());
    assert_eq!(f.len(), 2);
    assert_eq!(f[0].ubicacion, Ubicacion::Pagina(1));
    assert!(f[0].texto.contains("Hola mundo uno"));
    assert_eq!(f[1].ubicacion, Ubicacion::Pagina(2));
}

#[test]
fn pdf_pagina_sin_texto() {
    let (_d, r) = tmp("a.pdf", &pdf(&["Con texto suficiente", ""]));
    let (f, sin) = frags(leer(&r));
    assert_eq!(sin, vec![2]);
    assert!(f.iter().all(|x| x.ubicacion != Ubicacion::Pagina(2)));
}

#[test]
fn pdf_con_clave_es_protegido() {
    let (_d, r) = tmp("a.pdf", &pdf_con_clave(&["secreto"], "clave"));
    assert!(matches!(leer(&r), Lectura::NoAnalizado(Motivo::Protegido)));
}

#[test]
fn office_cifrado() {
    let mut b = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    b.extend_from_slice(&[0u8; 64]);
    for n in ["a.docx", "a.xlsx"] {
        let (_d, r) = tmp(n, &b);
        assert!(matches!(leer(&r), Lectura::NoAnalizado(Motivo::Protegido)), "{n}");
    }
}

#[test]
fn archivo_corrupto() {
    for n in ["a.pdf", "a.docx", "a.xlsx", "a.ods", "a.xls"] {
        let (_d, r) = tmp(n, b"esto no es un documento SECRETO 12.345.678-5");
        match leer(&r) {
            Lectura::NoAnalizado(Motivo::Ilegible(m)) => assert!(!m.contains("SECRETO") && !m.contains("12.345"), "{m}"),
            otro => panic!("{n}: {otro:?}"),
        }
    }
}

#[test]
fn extension_desconocida() {
    let (_d, r) = tmp("a.exe", b"x");
    assert!(matches!(leer(&r), Lectura::NoSoportado));
    let (_d, r) = tmp("sin_extension", b"x");
    assert!(matches!(leer(&r), Lectura::NoSoportado));
}

#[test]
fn extension_en_mayusculas() {
    let (_d, r) = tmp("A.TXT", b"hola");
    assert!(matches!(leer(&r), Lectura::Texto { .. }));
}

#[test]
fn archivo_inexistente_no_entra_en_panico() {
    let r = std::path::Path::new("/no/existe/a.txt");
    assert!(matches!(leer(r), Lectura::NoAnalizado(Motivo::Ilegible(_))));
}

#[test]
fn demasiado_grande_sin_abrirlo() {
    let (_d, r) = tmp("a.txt", b"x");
    std::fs::OpenOptions::new().write(true).open(&r).unwrap().set_len(200 * 1024 * 1024 + 1).unwrap();
    assert!(matches!(leer(&r), Lectura::NoAnalizado(Motivo::DemasiadoGrande)));
}

#[test]
fn xlsx_fecha_como_dd_mm_aaaa() {
    let (_d, r) = tmp("a.xlsx", &xlsx_con_fecha());
    let (f, _) = frags(leer(&r));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].texto.contains("03/04/1985"), "{}", f[0].texto);
    let hs = detectar(&f[0], &Reglas::cargar());
    assert!(hs.iter().any(|h| h.categoria == Categoria::FechaNacimiento), "{hs:?}");
}

#[test]
fn zip_expandido_de_mas() {
    for (n, entrada) in [("a.docx", "word/document.xml"), ("a.xlsx", "xl/worksheets/sheet1.xml"), ("a.ods", "content.xml")] {
        let (_d, r) = tmp(n, &zip_bomba(entrada, 5));
        match leer(&r) {
            Lectura::NoAnalizado(Motivo::Ilegible(m)) => assert_eq!(m, "archivo demasiado expandido", "{n}"),
            otro => panic!("{n}: {otro:?}"),
        }
    }
}

const TOPE_FRAGMENTO: usize = 2000;

fn todos_acotados(f: &[Fragmento]) {
    for x in f {
        assert!(x.texto.chars().count() <= TOPE_FRAGMENTO, "fragmento de {} caracteres", x.texto.chars().count());
    }
}

#[test]
fn csv_con_comilla_sin_cerrar_queda_acotado() {
    // Una comilla suelta no debe convertir varios MB en un solo fragmento.
    let mut t = String::from("Nombre;Correo\n\"Ana;ana.soto@empresa.cl\n");
    for i in 0..60_000 {
        t.push_str(&format!("Persona {i};persona{i}@empresa.cl\n"));
    }
    assert!(t.len() > 2_000_000);
    let (_d, r) = tmp("a.csv", t.as_bytes());
    let (f, _) = frags(leer(&r));
    assert!(f.len() > 1000, "{}", f.len());
    todos_acotados(&f);
    // Lo posterior a la comilla se recupera: los últimos registros siguen presentes.
    assert!(todo(&f).contains("persona59999@empresa.cl"));
}

#[test]
fn csv_de_una_sola_linea_gigante_queda_acotado() {
    let t = format!("Nombre;Correo\n{}\n", "x".repeat(3_000_000));
    let (_d, r) = tmp("a.csv", t.as_bytes());
    let (f, _) = frags(leer(&r));
    todos_acotados(&f);
    assert!(f.len() >= 1500);
}

#[test]
fn csv_y_planilla_conservan_la_fila_al_trocear() {
    let larga = "y".repeat(5000);
    let t = format!("Nombre;Nota\nAna;{larga}\nLuis;corta\n");
    let (_d, r) = tmp("a.csv", t.as_bytes());
    let (f, _) = frags(leer(&r));
    todos_acotados(&f);
    let fila2: Vec<_> = f.iter().filter(|x| x.ubicacion == Ubicacion::Fila { hoja: String::new(), fila: 2 }).collect();
    assert!(fila2.len() >= 3, "{}", fila2.len());
    assert!(f.iter().any(|x| x.ubicacion == Ubicacion::Fila { hoja: String::new(), fila: 3 } && x.texto.contains("corta")));

    let (_d, r) = tmp("a.xlsx", &xlsx(&[&["Nombre", "Nota"], &["Ana", &larga]]));
    let (f, _) = frags(leer(&r));
    todos_acotados(&f);
    assert!(f.len() >= 3);
    assert!(f.iter().all(|x| matches!(&x.ubicacion, Ubicacion::Fila { fila: 2, .. })));
}

// ---------- Cortes de fragmento y campos CSV largos ----------

fn ruts_hallados(fs: &[Fragmento]) -> usize {
    let reglas = Reglas::cargar();
    fs.iter().flat_map(|x| detectar(x, &reglas)).filter(|h| h.categoria == Categoria::Rut).count()
}

#[test]
fn txt_linea_larga_no_parte_el_rut_en_el_corte() {
    let rut = rut_valido(12345678);
    // Se barre el relleno para que el RUT caiga a caballo del carácter 2000 en algún caso.
    for relleno in 1985..2000 {
        let mut t = "abcd ".repeat(relleno / 5);
        t.push_str(&"x".repeat(relleno % 5));
        if relleno % 5 > 0 {
            t.pop();
            t.push(' ');
        }
        t.push_str(&rut);
        t.push(' ');
        for _ in 0..600 {
            t.push_str("lorem ");
        }
        let (_d, r) = tmp("a.txt", t.as_bytes());
        let (f, _) = frags(leer(&r));
        assert!(f.len() >= 2, "debía partirse");
        assert_eq!(ruts_hallados(&f), 1, "relleno {relleno}");
    }
}

#[test]
fn csv_fila_con_muchas_celdas_no_parte_el_rut_en_el_corte() {
    let rut = rut_valido(12345678);
    for pad in 0..30 {
        let n = 200;
        let enc: Vec<String> = (0..n).map(|i| format!("C{i:03}")).collect();
        let mut celdas: Vec<String> = (0..n).map(|_| "dato".to_string()).collect();
        celdas[0] = "x".repeat(pad + 1);
        // La celda con el RUT cae cerca del carácter 2000 de la fila.
        celdas[152] = rut.clone();
        let c = format!("{}\n{}\n", enc.join(","), celdas.join(","));
        let (_d, r) = tmp("a.csv", c.as_bytes());
        let (f, _) = frags(leer(&r));
        assert!(f.len() >= 2, "debía partirse (pad {pad})");
        assert_eq!(ruts_hallados(&f), 1, "pad {pad}");
    }
}

#[test]
fn csv_campo_largo_no_corre_las_columnas() {
    let largo = "palabra ".repeat(3125); // 25.000 bytes
    let c = format!("Notas,Telefono\n\"{largo}\",+56 9 1234 5678\n");
    let (_d, r) = tmp("a.csv", c.as_bytes());
    let (f, _) = frags(leer(&r));
    let t = todo(&f);
    assert!(t.contains("Telefono: +56 9 1234 5678"), "teléfono mal rotulado");
    assert!(!t.contains("Notas: +56"));
    let reglas = Reglas::cargar();
    let hs: Vec<_> = f.iter().flat_map(|x| detectar(x, &reglas)).filter(|h| h.categoria == Categoria::Telefono).collect();
    assert_eq!(hs.len(), 1, "{hs:?}");
}

#[test]
fn csv_campo_entrecomillado_largo_con_coma_y_escape_tardios() {
    // Coma pasados ~22.000 bytes y `""` pasados los 20.000: nada de eso debe correr columnas.
    let mut campo = "palabra ".repeat(2500); // 20.000 bytes
    campo.push_str("tramo \"\"citado\"\" ");
    campo.push_str(&"palabra ".repeat(250));
    campo.push_str("antes, despues ");
    campo.push_str(&"palabra ".repeat(300));
    assert!(campo.len() > 24_000 && campo.len() < 30_000);
    let c = format!("Notas,Telefono\n\"{campo}\",+56 9 1234 5678\n");
    let (_d, r) = tmp("a.csv", c.as_bytes());
    let (f, _) = frags(leer(&r));
    let t = todo(&f);
    assert!(t.contains("Telefono: +56 9 1234 5678"), "teléfono mal rotulado");
    assert!(t.contains("tramo \"citado\" ") && !t.contains("\"\""));
    assert!(t.contains("antes, despues"));
    assert_eq!(ruts_hallados(&f), 0);
}
