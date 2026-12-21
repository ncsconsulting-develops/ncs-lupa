// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;

use comun::{fr, rut_valido};
use ncs_lupa_core::modelo::{Categoria, Confianza, Hallazgo};
use ncs_lupa_core::{detectar, Reglas};

fn hallar(t: &str) -> Vec<Hallazgo> {
    detectar(&fr(t), &Reglas::cargar())
}

fn solo(t: &str, c: Categoria) -> Vec<Hallazgo> {
    hallar(t).into_iter().filter(|h| h.categoria == c).collect()
}

#[test]
fn comunas_completas() {
    let crudo = include_str!("../reglas/comunas.txt");
    let lineas: Vec<&str> = crudo.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lineas.len(), 346);
    for c in ["Peñalolén", "Ñuñoa", "Isla de Pascua", "Antártica"] {
        assert!(lineas.contains(&c), "{c}");
    }
    let r = Reglas::cargar();
    assert_eq!(r.comunas.len(), 346);
    assert!(r.comunas.iter().any(|c| c == "Ñuñoa"));
}

#[test]
fn direccion_con_comuna() {
    let h = solo("Av. Grecia 1234, Ñuñoa", Categoria::Direccion);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].confianza, Confianza::Alta);
    assert_eq!(h[0].muestra, "A***");
    let h = solo("Pasaje Los Aromos 45", Categoria::Direccion);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].confianza, Confianza::Media);
    assert!(solo("Calle sin número", Categoria::Direccion).is_empty());
}

#[test]
fn direccion_comuna_lejana_no_sube_confianza() {
    let t = format!("Camino El Sol 77 {} Peñalolén", "x".repeat(80));
    assert_eq!(solo(&t, Categoria::Direccion)[0].confianza, Confianza::Media);
}

#[test]
fn nombre_con_contexto() {
    for t in ["Nombre: María José Fuentes Rojas", "Sra. Carolina Muñoz", "Nombre: Pedro | RUT: 1.111.111-1"] {
        let h = solo(t, Categoria::Nombre);
        assert_eq!(h.len(), 1, "{t}");
        assert_eq!(h[0].confianza, Confianza::Media, "{t}");
    }
    assert_eq!(solo("Sra. Carolina Muñoz", Categoria::Nombre)[0].muestra, "C***");
    assert!(solo("Banco Estado", Categoria::Nombre).is_empty());
    assert!(solo("Maria Perez vive lejos", Categoria::Nombre).is_empty());
    assert!(solo("Cliente: Banco Estado", Categoria::Nombre).is_empty());
}

#[test]
fn sensible_junto_a_persona() {
    let t = format!("RUT {} | Diagnóstico: diabetes", rut_valido(12_345_678));
    let h = solo(&t, Categoria::Salud);
    assert!(!h.is_empty());
    assert!(h.iter().all(|x| x.confianza == Confianza::Media));
    assert!(h.iter().any(|x| x.muestra == "salud: diabetes"));
    // Nunca el texto alrededor.
    assert!(h.iter().all(|x| !x.muestra.contains("RUT") && !x.muestra.contains('|')));
}

#[test]
fn sensible_sin_persona_no_cuenta() {
    let t = "Política de salud ocupacional de la empresa. Hay diabetes y sindicato.";
    for c in [Categoria::Salud, Categoria::Sindical, Categoria::Politica] {
        assert!(solo(t, c).is_empty(), "{c:?}");
    }
}

#[test]
fn sensible_ventana_de_300() {
    let cerca = format!("ana.soto@empresa.cl {} tiene diabetes", "x ".repeat(100));
    assert!(!solo(&cerca, Categoria::Salud).is_empty());
    let lejos = format!("ana.soto@empresa.cl {} tiene diabetes", "x ".repeat(200));
    assert!(solo(&lejos, Categoria::Salud).is_empty());
}

#[test]
fn sensible_acepta_plural_y_femenino() {
    let t = "Nombre: Luis Rojas, católicos y evangélica";
    let h = solo(t, Categoria::Religion);
    assert_eq!(h.len(), 2);
    assert!(h.iter().any(|x| x.muestra == "religion: catolico"));
    assert!(h.iter().any(|x| x.muestra == "religion: evangelico"));
    // Palabra completa: «cultos» sí, «cultura» no.
    assert!(solo("Nombre: Luis Rojas, cultura general", Categoria::Religion).is_empty());
}

#[test]
fn nna() {
    let h = solo("Alumno: Tomás Pérez, 4° básico, apoderado Juan Pérez", Categoria::Nna);
    assert!(!h.is_empty());
    assert!(h.iter().all(|x| x.confianza == Confianza::Media));
    assert!(h.iter().any(|x| x.muestra == "nna: alumno"));
    assert!(h.iter().all(|x| x.muestra.starts_with("nna: ")));
    let h = solo("Nombre: Ana Soto | Edad: 12", Categoria::Nna);
    assert!(h.iter().any(|x| x.muestra == "nna: edad"), "{h:?}");
    assert!(solo("Nombre: Ana Soto | Edad: 34", Categoria::Nna).is_empty());
    assert!(solo("Edad: 12", Categoria::Nna).is_empty());
}

fn sensibles_y_nna(t: &str) -> Vec<Hallazgo> {
    use Categoria::*;
    hallar(t)
        .into_iter()
        .filter(|h| matches!(h.categoria, Salud | Biometrico | OrigenEtnico | VidaSexual | Sindical | Politica | Religion | Socioeconomico | Nna))
        .collect()
}

#[test]
fn terminos_genericos_no_marcan_documentos_corrientes() {
    let rut = rut_valido(12_345_678);
    for frase in [
        "Política de tratamiento de datos personales",
        "por medio de la presente",
        "medio ambiente",
        "media jornada",
        "proyecto en curso",
        "cursos de capacitación",
        "bono de transporte, deuda con proveedores, ingresos del mes",
        "el candidato presentó la convención y asistió al culto de la empresa",
        "la raza canina y el tramo de la ruta",
    ] {
        let t = format!("RUT {rut} | {frase}");
        assert!(sensibles_y_nna(&t).is_empty(), "{frase}: {:?}", sensibles_y_nna(&t));
    }
}

#[test]
fn terminos_especificos_siguen_detectandose() {
    let rut = rut_valido(12_345_678);
    assert!(!solo(&format!("RUT {rut} | Diagnóstico: diabetes"), Categoria::Salud).is_empty());
    let h = solo(&format!("RUT {rut} | tratamiento médico por depresión"), Categoria::Salud);
    assert!(h.iter().any(|x| x.muestra == "salud: tratamiento medico"), "{h:?}");
    let h = solo(&format!("RUT {rut} | receta médica y licencias médicas"), Categoria::Salud);
    assert_eq!(h.len(), 2, "{h:?}");
    assert!(!solo(&format!("RUT {rut} | católicos"), Categoria::Religion).is_empty());
    let h = solo("Alumno: Tomás Pérez, 4° básico", Categoria::Nna);
    assert!(h.iter().any(|x| x.muestra == "nna: alumno"));
    assert!(h.iter().any(|x| x.muestra == "nna: nivel escolar"), "{h:?}");
    assert!(!solo("Nombre: Ana Soto, 2do medio", Categoria::Nna).is_empty());
    assert!(!solo("Nombre: Ana Soto, nivel Pre-Kínder", Categoria::Nna).is_empty());
}

#[test]
fn femenino_solo_donde_corresponde() {
    // «diagnostico» admite plural pero no femenino; «catolico» admite ambos.
    let rut = rut_valido(12_345_678);
    assert!(!solo(&format!("RUT {rut} diagnósticos"), Categoria::Salud).is_empty());
    assert!(solo(&format!("RUT {rut} diagnóstica"), Categoria::Salud).is_empty());
    assert!(!solo(&format!("RUT {rut} católica"), Categoria::Religion).is_empty());
}

#[test]
fn nivel_escolar_exige_marcador_y_contexto() {
    let rut = rut_valido(12_345_678);
    for frase in [
        "de 8 a medio día",
        "1 medio de pago",
        "2 medio litro",
        "página 3 básico",
        "5o basico",
        "Kinder Sorpresa",
        "Kinder (chocolate)",
        "Kinder Morgan",
        "9° básico",
        "5° medio",
    ] {
        let t = format!("RUT {rut} | {frase}");
        assert!(solo(&t, Categoria::Nna).is_empty(), "{frase}");
    }
    for frase in ["4° básico", "2do medio", "primero medio", "Curso: Kínder A", "nivel pre-kínder", "8vo básico", "primer año básico"] {
        let t = format!("RUT {rut} | {frase}");
        let h = solo(&t, Categoria::Nna);
        assert_eq!(h.len(), 1, "{frase}: {h:?}");
        assert_eq!(h[0].muestra, "nna: nivel escolar", "{frase}");
    }
    let h = solo(&format!("RUT {rut} | Kínder B"), Categoria::Nna);
    assert_eq!(h.len(), 1);
}
