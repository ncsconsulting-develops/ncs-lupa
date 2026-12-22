// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;

use comun::*;
use ncs_lupa_core::analizar::analizar;
use ncs_lupa_core::exportar::{csv_hallazgos, csv_inventario, html, pdf};
use ncs_lupa_core::modelo::*;
use std::sync::atomic::AtomicBool;

const PIE1: &str = "Informe generado por NCS Lupa (ncsconsulting.cl). No constituye una evaluación de cumplimiento.";
const PIE2: &str = "¿Quiere saber qué hacer con estos hallazgos? NCS Consulting realiza diagnósticos de protección de datos: www.ncsconsulting.cl";

fn corpus() -> (tempfile::TempDir, Informe) {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::create_dir(p.join("sub")).unwrap();
    std::fs::write(
        p.join("a.docx"),
        docx(&[
            "Cliente RUT 12.345.678-5 correo ana.soto@empresa.cl tarjeta 4111111111111111",
            "Teléfono +56 9 8765 4321, cuenta corriente 12345601234, fecha de nacimiento 15/03/1980",
        ]),
    )
    .unwrap();
    std::fs::write(
        p.join("sub").join("b&<c>.xlsx"),
        xlsx_hojas(&[("Nómina", &[&["Nombre", "RUT"], &["Ana Soto", "12.345.678-5"], &["Luis Pérez", "9.876.543-3"]])]),
    )
    .unwrap();
    std::fs::write(p.join("e.pdf"), pdf_con_clave(&["secreto"], "clave")).unwrap();
    std::fs::write(p.join("f.pdf"), comun::pdf(&["RUT 12.345.678-5"])).unwrap();
    let inf = analizar(&[p.to_path_buf()], &|_| {}, &AtomicBool::new(false));
    assert!(inf.archivos.len() >= 3, "{inf:?}");
    (d, inf)
}

/// Escribe el PDF en una carpeta temporal (solo pruebas) y devuelve sus bytes.
fn pdf_bytes(inf: &Informe) -> Vec<u8> {
    let d = tempfile::tempdir().unwrap();
    let destino = d.path().join("informe.pdf");
    pdf(inf, &destino).unwrap();
    std::fs::read(&destino).unwrap()
}

fn texto_pdf(bytes: &[u8]) -> String {
    let doc = mupdf::Document::from_bytes(bytes, "application/pdf").unwrap();
    let mut t = String::new();
    for i in 0..doc.page_count().unwrap() {
        let pg = doc.load_page(i).unwrap();
        t.push_str(&pg.to_text_page(mupdf::TextPageFlags::empty()).unwrap().to_text().unwrap());
        t.push('\n');
    }
    t
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn csv_hallazgos_formato() {
    let (_d, inf) = corpus();
    let c = csv_hallazgos(&inf);
    assert!(c.starts_with('\u{feff}'));
    assert!(c.contains("\r\n") && !c.replace("\r\n", "").contains('\n'));
    let primera = c.trim_start_matches('\u{feff}').lines().next().unwrap();
    assert_eq!(primera, "archivo;nivel;regla;categoria;confianza;cantidad;distintos;ejemplo_1;ejemplo_2;ejemplo_3;ejemplo_4;ejemplo_5");
    let filas: usize = inf.archivos.iter().map(|a| a.categorias.len()).sum();
    assert_eq!(c.matches("\r\n").count(), filas + 1);
    // las rutas salen relativas a la raíz común y los caracteres & < > no se escapan en CSV
    assert!(c.contains("a.docx;"), "{c}");
    assert!(!c.contains("/var/") && !c.contains("/tmp/"), "{c}");
    assert!(c.contains("hoja Nómina, fila 2 — "), "{c}");
    assert!(c.contains("Medio") || c.contains("Alto"));
}

#[test]
fn csv_campos_con_separador_se_citan() {
    let inf = Informe {
        version: "0".into(),
        fecha: "2026-01-01 00:00".into(),
        archivos: vec![ResultadoArchivo {
            ruta: "/x/a;\"b\".txt".into(),
            nivel: Nivel::Bajo,
            regla: "r".into(),
            categorias: vec![ResumenCategoria {
                categoria: Categoria::Correo,
                confianza: Confianza::Media,
                cantidad: 1,
                distintos: 1,
                ejemplos: vec![(Ubicacion::Fila { hoja: String::new(), fila: 5 }, "j***@d.cl".into()), (Ubicacion::Linea(7), "x".into())],
            }],
            paginas_sin_texto: vec![],
        }],
        no_analizados: vec![],
        otros_archivos: 0,
    };
    let c = csv_hallazgos(&inf);
    assert!(c.contains("\"a;\"\"b\"\".txt\""), "{c}");
    assert!(c.contains("fila 5 — j***@d.cl;línea 7 — x"), "{c}");
    assert!(c.contains(";Bajo;r;correo electrónico;media;1;1;"), "{c}");
}

#[test]
fn csv_inventario_formato() {
    let (_d, inf) = corpus();
    let c = csv_inventario(&inf);
    assert!(c.starts_with('\u{feff}'));
    let mut it = c.trim_start_matches('\u{feff}').split("\r\n");
    assert_eq!(it.next().unwrap(), "archivo;carpeta;tipo;categorias;datos_sensibles;nna;nivel;personas_estimadas");
    assert_eq!(c.matches("\r\n").count(), inf.archivos.iter().filter(|a| !a.categorias.is_empty()).count() + 1);
    let fila = c.split("\r\n").find(|l| l.contains("a.docx")).unwrap();
    assert!(fila.contains(";DOCX;"), "{fila}");
    assert!(fila.contains("RUT") && fila.contains("correo electrónico"), "{fila}");
    assert!(fila.contains(" / "), "las categorías se separan con « / »: {fila}");
    assert!(fila.contains(";no;no;"), "{fila}");
    let sub = c.split("\r\n").find(|l| l.contains("b&<c>.xlsx")).unwrap();
    assert!(sub.contains(";sub;XLSX;"), "{sub}");
    assert!(sub.ends_with(";2"), "{sub}");
}

#[test]
fn nunca_valores_completos() {
    let (_d, inf) = corpus();
    let h = html(&inf);
    let salidas = [csv_hallazgos(&inf), csv_inventario(&inf), h, texto_pdf(&pdf_bytes(&inf))];
    for s in &salidas {
        for v in ["12.345.678-5", "12345678-5", "123456785", "9.876.543-3", "9876543-3", "98765433", "ana.soto@empresa.cl", "4111111111111111", "4111 1111 1111 1111", "+56 9 8765 4321", "+56987654321", "987654321", "9 8765 4321", "98765 4321", "12345601234", "15/03/1980", "15031980"] {
            assert!(!s.contains(v), "{v} en salida");
        }
    }
}

#[test]
fn nunca_valores_completos_pero_si_hay_hallazgos_de_telefono_cuenta_y_nacimiento() {
    let (_d, inf) = corpus();
    let a = inf.archivos.iter().find(|a| a.ruta.ends_with("a.docx")).unwrap();
    for c in [Categoria::Telefono, Categoria::CuentaBancaria, Categoria::FechaNacimiento] {
        assert!(a.categorias.iter().any(|r| r.categoria == c), "falta {c:?}: {a:?}");
    }
}

#[test]
fn aviso_de_nombres_en_html_y_pdf() {
    let (_d, inf) = corpus();
    let aviso = "Los nombres de archivos, carpetas y hojas aparecen sin enmascarar en el informe. Revíselos antes de compartirlo.";
    assert!(html(&inf).contains(aviso));
    assert!(norm(&texto_pdf(&pdf_bytes(&inf))).contains(aviso));
}

#[test]
fn pie_literal() {
    let (_d, inf) = corpus();
    let h = html(&inf);
    assert!(h.contains(PIE1) && h.contains(PIE2));
    let t = norm(&texto_pdf(&pdf_bytes(&inf)));
    assert!(t.contains(PIE1), "{t}");
    assert!(t.contains(PIE2), "{t}");
}

const AVISO_ALCANCE: &str = "Este informe es una ayuda de revisión: detecta patrones conocidos y puede omitir datos o marcar de más. No es una evaluación de cumplimiento de la ley.";
const AVISO_SENSIBLES: &str = "Los datos sensibles se detectan por palabras clave. Una coincidencia es un indicio que usted debe revisar, no una conclusión sobre una persona.";
const AVISO_NIVEL: &str = "El nivel de riesgo es un criterio de NCS Lupa para ordenar la revisión. No es una clasificación legal.";

#[test]
fn avisos_de_alcance_en_html_y_pdf() {
    let (_d, inf) = corpus();
    let h = html(&inf);
    let t = norm(&texto_pdf(&pdf_bytes(&inf)));
    for aviso in [AVISO_ALCANCE, AVISO_SENSIBLES, AVISO_NIVEL] {
        assert!(h.contains(aviso), "html sin: {aviso}");
        assert!(t.contains(aviso), "pdf sin: {aviso}");
    }
    // los avisos van junto al pie, antes de él, y el pie sigue literal
    assert!(h.find(AVISO_NIVEL).unwrap() < h.find(PIE1).unwrap());
}

#[test]
fn sin_hallazgos_no_afirma_ausencia() {
    let inf = Informe {
        version: "0".into(),
        fecha: "f".into(),
        archivos: vec![ResultadoArchivo {
            ruta: "/r/a.txt".into(), nivel: Nivel::SinHallazgos, regla: String::new(), categorias: vec![], paginas_sin_texto: vec![],
        }],
        no_analizados: vec![],
        otros_archivos: 0,
    };
    let h = html(&inf);
    assert!(h.contains("NCS Lupa no detectó datos personales con sus reglas. Esto no asegura que los archivos no los contengan."));
    // La sección de propuestas usa el texto fijado por el equipo; la advertencia de alcance sigue en «Por categoría».
    assert!(h.contains("<h2>Propuestas de mejora</h2>"));
    assert!(h.contains("No se encontraron datos personales en los archivos analizados. Si agrega documentos nuevos, vuelva a analizarlos."));
}

#[test]
fn propuestas_logo_y_contacto_en_el_informe() {
    let (_d, inf) = corpus();
    let h = html(&inf);
    let sin = h.replace("www.ncsconsulting.cl", "");
    // la única imagen es el logo incrustado
    assert_eq!(h.matches("<img ").count(), 1);
    assert!(h.contains("<img src=\"data:image/png;base64,iVBORw0KGgo"));
    assert!(!sin.contains("src=\"http"));
    let prop = h.find("<h2>Propuestas de mejora</h2>").unwrap();
    assert!(h.find("Por categoría").unwrap() < prop);
    assert!(prop < h.find("<h2>Los 10 archivos de mayor riesgo</h2>").unwrap());
    assert!(h.contains("<b>Arme su inventario de datos.</b>"));
    assert!(h.contains("Estas propuestas son orientativas"));
    // contacto al final, antes del pie
    let c = h.find("<b>¿Necesita ir más allá?</b>").unwrap();
    assert!(h.find("contacto@ncsconsulting.cl").unwrap() > c);
    assert!(c < h.find(PIE1).unwrap());
    assert!(h.rfind("Detalle por archivo").unwrap() < c);
}

#[test]
fn nombres_de_categoria_segun_la_ley() {
    assert_eq!(Categoria::Biometrico.nombre(), "biométricos o perfil biológico");
    assert_eq!(Categoria::OrigenEtnico.nombre(), "origen étnico o racial");
    assert_eq!(Categoria::VidaSexual.nombre(), "vida sexual, orientación sexual o identidad de género");
    assert_eq!(Categoria::Sindical.nombre(), "afiliación sindical o gremial");
    assert_eq!(Categoria::Politica.nombre(), "afiliación política o convicciones ideológicas");
}

#[test]
fn html_autocontenido() {
    let (_d, inf) = corpus();
    let h = html(&inf);
    let sin = h.replace("www.ncsconsulting.cl", "");
    for malo in ["http://", "https://", "<script", "<link", "<img src=\"http", "src=\"http"] {
        assert!(!sin.contains(malo), "{malo}");
    }
    assert!(h.contains("lang=\"es\"") && h.contains("<title>Informe NCS Lupa</title>"));
    // se escapan los nombres de archivo
    assert!(h.contains("b&amp;&lt;c&gt;.xlsx") && !h.contains("b&<c>"));
    assert!(h.contains("protegido con clave"));
    assert!(h.contains("e.pdf"));
}

#[test]
fn motivos_y_paginas_sin_texto() {
    let inf = Informe {
        version: "0".into(),
        fecha: "f".into(),
        archivos: vec![ResultadoArchivo {
            ruta: "/r/a.pdf".into(), nivel: Nivel::SinHallazgos, regla: String::new(), categorias: vec![], paginas_sin_texto: vec![2, 4],
        }],
        no_analizados: vec![
            ("/r/g.docx".into(), Motivo::DemasiadoGrande),
            ("/r/h.xlsx".into(), Motivo::Ilegible("dañado".into())),
        ],
        otros_archivos: 0,
    };
    let h = html(&inf);
    assert!(h.contains("demasiado grande (más de 200 MB)"));
    assert!(h.contains("no se pudo leer: dañado"));
    assert!(h.contains("2, 4"));
    assert!(h.contains("Sin hallazgos"));
}

#[test]
fn pdf_valido() {
    let (_d, inf) = corpus();
    let b = pdf_bytes(&inf);
    assert!(b.starts_with(b"%PDF"));
    let doc = mupdf::Document::from_bytes(&b, "application/pdf").unwrap();
    assert!(doc.page_count().unwrap() >= 1);
    let pg = doc.load_page(0).unwrap().bounds().unwrap();
    assert!((pg.x1 - pg.x0 - 612.0).abs() < 1.0 && (pg.y1 - pg.y0 - 792.0).abs() < 1.0);
}

#[test]
fn pdf_varias_paginas_estable() {
    let mut inf = corpus().1;
    let base = inf.archivos[0].clone();
    for i in 0..120 {
        let mut a = base.clone();
        a.ruta = format!("/datos/carpeta/archivo_{i}.docx").into();
        inf.archivos.push(a);
    }
    for _ in 0..10 {
        let b = pdf_bytes(&inf);
        let doc = mupdf::Document::from_bytes(&b, "application/pdf").unwrap();
        assert!(doc.page_count().unwrap() >= 5);
        assert!(norm(&texto_pdf(&b)).contains(PIE2));
    }
}

/// Genera la muestra para revisión visual cuando `LUPA_MUESTRA` apunta a una carpeta.
#[test]
fn generar_muestra() {
    let Ok(dir) = std::env::var("LUPA_MUESTRA") else { return };
    let (_d, inf) = corpus();
    std::fs::write(format!("{dir}/informe-muestra.html"), html(&inf)).unwrap();
    pdf(&inf, std::path::Path::new(&format!("{dir}/informe-muestra.pdf"))).unwrap();
}

fn informe_con_rutas(rutas: &[&str]) -> Informe {
    Informe {
        version: "0".into(),
        fecha: "2026-01-01 00:00".into(),
        archivos: rutas
            .iter()
            .map(|r| ResultadoArchivo {
                ruta: (*r).into(),
                nivel: Nivel::Bajo,
                regla: "r".into(),
                categorias: vec![ResumenCategoria {
                    categoria: Categoria::Correo,
                    confianza: Confianza::Media,
                    cantidad: 1,
                    distintos: 1,
                    ejemplos: vec![(Ubicacion::Linea(1), "j***@d.cl".into())],
                }],
                paginas_sin_texto: vec![],
            })
            .collect(),
        no_analizados: vec![],
        otros_archivos: 0,
    }
}

#[test]
fn csv_sin_inyeccion_de_formulas() {
    let inf = informe_con_rutas(&["/x/=1+1.docx", "/x/-x/y.xlsx", "/x/@SUM(A1).txt", "/x/+z.txt"]);
    for c in [csv_hallazgos(&inf), csv_inventario(&inf)] {
        assert!(c.contains("\r\n'=1+1.docx;"), "{c}");
        for peligroso in ["\n=", "\n-x", "\n@", "\n+", ";=", ";-x", ";@", ";+"] {
            assert!(!c.contains(peligroso), "{peligroso} en {c}");
        }
    }
    // la columna carpeta también se neutraliza
    let inv = csv_inventario(&inf);
    assert!(inv.contains(";'-x;"), "{inv}");
    assert!(inv.contains("'@SUM(A1).txt;"), "{inv}");
}

#[test]
fn pdf_error_no_deja_archivo() {
    let (_d, inf) = corpus();
    let t = tempfile::tempdir().unwrap();
    let destino = t.path().join("no_existe").join("informe.pdf");
    assert!(pdf(&inf, &destino).is_err());
    assert!(!destino.exists());
}

#[test]
fn pdf_solo_escribe_en_el_destino() {
    let (_d, inf) = corpus();
    let t = tempfile::tempdir().unwrap();
    let destino = t.path().join("informe.pdf");
    pdf(&inf, &destino).unwrap();
    let nombres: Vec<_> = std::fs::read_dir(t.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(nombres, vec![std::ffi::OsString::from("informe.pdf")]);
}

/// Genera informes de muestra del corpus ficticio para revisarlos a ojo.
/// Uso: NCS_VISTAS=/ruta cargo test -p ncs-lupa-core --test exportar -- --ignored muestra_informes
#[test]
#[ignore = "genera archivos para revisión visual"]
fn muestra_informes() {
    let Some(dir) = std::env::var_os("NCS_VISTAS") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let corpus_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus-humo");
    let inf = analizar(&[corpus_dir], &|_| {}, &AtomicBool::new(false));
    std::fs::write(dir.join("informe-ejemplo.html"), html(&inf)).unwrap();
    pdf(&inf, &dir.join("informe-ejemplo.pdf")).unwrap();
}
