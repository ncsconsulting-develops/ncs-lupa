// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;

use ncs_lupa_core::modelo::*;
use ncs_lupa_core::riesgo::{evaluar, resumir};

fn cat(c: Categoria, distintos: u64) -> ResumenCategoria {
    ResumenCategoria { categoria: c, confianza: Confianza::Alta, cantidad: distintos, distintos, ejemplos: vec![] }
}

fn hallazgo(c: Categoria, muestra: &str, huella: u64) -> Hallazgo {
    Hallazgo { categoria: c, confianza: Confianza::Alta, ubicacion: Ubicacion::Parrafo(1), muestra: muestra.into(), huella }
}

#[test]
fn vacio_sin_hallazgos() {
    assert_eq!(evaluar(&[]), (Nivel::SinHallazgos, String::new()));
}

#[test]
fn sensible_alto_con_nombres_en_orden() {
    assert_eq!(evaluar(&[cat(Categoria::Salud, 1)]), (Nivel::Alto, "Contiene datos sensibles (salud)".into()));
    let r = evaluar(&[cat(Categoria::Socioeconomico, 1), cat(Categoria::Biometrico, 1), cat(Categoria::Salud, 1)]);
    assert_eq!(r.1, "Contiene datos sensibles (salud, biométricos o perfil biológico, situación socioeconómica). Datos de situación socioeconómica u obligaciones económicas: la ley los trata con reglas propias.");
    let todas = [
        Categoria::Salud, Categoria::Biometrico, Categoria::OrigenEtnico, Categoria::VidaSexual,
        Categoria::Sindical, Categoria::Politica, Categoria::Religion, Categoria::Socioeconomico,
    ]
    .map(|c| cat(c, 1));
    assert_eq!(
        evaluar(&todas).1,
        "Contiene datos sensibles (salud, biométricos o perfil biológico, origen étnico o racial, vida sexual, orientación sexual o identidad de género, afiliación sindical o gremial, afiliación política o convicciones ideológicas, creencias religiosas, situación socioeconómica). Datos de situación socioeconómica u obligaciones económicas: la ley los trata con reglas propias."
    );
}

#[test]
fn nna_financiero_y_muchos_rut_son_altos() {
    assert_eq!(evaluar(&[cat(Categoria::Nna, 1)]), (Nivel::Alto, "Posibles datos de niños, niñas o adolescentes (art. 16 quáter de la Ley 19.628)".into()));
    assert_eq!(
        evaluar(&[cat(Categoria::Tarjeta, 1)]),
        (Nivel::Alto, "Contiene datos financieros (tarjeta o cuenta bancaria)".into())
    );
    assert_eq!(evaluar(&[cat(Categoria::CuentaBancaria, 1)]).0, Nivel::Alto);
    assert_eq!(evaluar(&[cat(Categoria::Rut, 50)]), (Nivel::Alto, "Contiene 50 o más RUT distintos".into()));
    assert_eq!(evaluar(&[cat(Categoria::Rut, 49)]).0, Nivel::Medio);
}

#[test]
fn medio_y_bajo() {
    let medio = "Contiene RUT, direcciones o fechas de nacimiento";
    for c in [Categoria::Rut, Categoria::Direccion, Categoria::FechaNacimiento] {
        assert_eq!(evaluar(&[cat(c, 1)]), (Nivel::Medio, medio.into()));
    }
    assert_eq!(evaluar(&[cat(Categoria::Correo, 10)]), (Nivel::Medio, "Identifica a 10 o más personas".into()));
    assert_eq!(evaluar(&[cat(Categoria::Correo, 9)]), (Nivel::Bajo, "Solo datos de contacto o nombres".into()));
    for c in [Categoria::Correo, Categoria::Telefono, Categoria::Nombre, Categoria::Patente] {
        assert_eq!(evaluar(&[cat(c, 1)]).0, Nivel::Bajo);
    }
}

#[test]
fn ruts_distintos_normalizados() {
    // El mismo RUT en tres formatos, 300 veces: la huella es la del valor normalizado.
    let formatos = ["12.345.678-5", "12345678-5", "12.345.678-5"];
    let hs: Vec<Hallazgo> = (0..300).map(|i| hallazgo(Categoria::Rut, formatos[i % 3], 42)).collect();
    let r = resumir(hs);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].cantidad, 300);
    assert_eq!(r[0].distintos, 1);
    assert!(r[0].ejemplos.len() <= 5);
}

#[test]
fn ejemplos_max_5_y_sin_repetir() {
    let hs: Vec<Hallazgo> = (0..40).map(|i| hallazgo(Categoria::Correo, &format!("u{}***@x.cl", i % 8), (i % 8) as u64)).collect();
    let r = resumir(hs);
    assert_eq!(r[0].cantidad, 40);
    assert_eq!(r[0].distintos, 8);
    assert_eq!(r[0].ejemplos.len(), 5);
    let mut m: Vec<_> = r[0].ejemplos.iter().map(|e| e.1.clone()).collect();
    m.sort();
    m.dedup();
    assert_eq!(m.len(), 5);
}

#[test]
fn agrupa_por_categoria_y_confianza() {
    let mut a = hallazgo(Categoria::Rut, "a", 1);
    a.confianza = Confianza::Media;
    let r = resumir(vec![a, hallazgo(Categoria::Rut, "b", 2), hallazgo(Categoria::Correo, "c", 3)]);
    assert_eq!(r.len(), 3);
}
