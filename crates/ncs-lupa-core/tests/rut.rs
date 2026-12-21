// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;

use comun::{dv, fr, rut_valido};
use ncs_lupa_core::modelo::{Categoria, Confianza};
use ncs_lupa_core::{detectar, enmascarar, Reglas};

fn hallar(t: &str) -> Vec<ncs_lupa_core::modelo::Hallazgo> {
    detectar(&fr(t), &Reglas::cargar())
}

#[test]
fn rut_con_puntos_y_guion() {
    let h = hallar("Cliente 12.345.678-5");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].categoria, Categoria::Rut);
    assert_eq!(h[0].confianza, Confianza::Alta);
    assert_eq!(h[0].muestra, "12.345.***-*");
}

#[test]
fn rut_sin_puntos() {
    assert_eq!(hallar("12345678-5").len(), 1);
}

#[test]
fn rut_dv_k() {
    let cuerpo = (10_000_000..11_000_000).find(|c| dv(*c) == 'K').unwrap();
    let r = rut_valido(cuerpo);
    assert!(r.ends_with('K'));
    assert_eq!(hallar(&r).len(), 1);
    assert_eq!(hallar(&r.to_lowercase()).len(), 1);
}

#[test]
fn rut_dv_invalido() {
    assert!(hallar("12.345.678-9").is_empty());
}

#[test]
fn rut_empresa_no_es_persona() {
    let r = rut_valido(76_123_456);
    assert_eq!(r, "76.123.456-0");
    assert!(hallar(&r).is_empty());
}

#[test]
fn rut_sin_guion_requiere_contexto() {
    assert!(hallar("123456785").is_empty());
    assert_eq!(hallar("RUT 123456785").len(), 1);
    assert_eq!(hallar("RUN: 123456785").len(), 1);
    assert_eq!(hallar("el rut es 123456785").len(), 1);
    // «run» dentro de otra palabra no es contexto; contexto lejano tampoco.
    assert!(hallar("prune 123456785").is_empty());
    assert!(hallar("rut ......................... 123456785").is_empty());
}

#[test]
fn rut_7_digitos() {
    let r = rut_valido(1_234_567);
    assert_eq!(r, "1.234.567-4");
    let h = hallar(&r);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].muestra, "1.234.***-*");
}

#[test]
fn huella_igual_para_formatos_distintos() {
    let a = hallar("12.345.678-5");
    let b = hallar("12345678-5");
    assert_eq!(a[0].huella, b[0].huella);
    assert_ne!(a[0].huella, hallar(&rut_valido(12_345_679))[0].huella);
}

#[test]
fn mascaras() {
    assert_eq!(enmascarar(Categoria::Correo, "juan.perez@dominio.cl"), "j***@dominio.cl");
    assert_eq!(enmascarar(Categoria::Telefono, "+56912341234"), "+56 9 **** 12 34");
    assert_eq!(enmascarar(Categoria::Tarjeta, "4111111111111111"), "**** **** **** 1111");
    assert_eq!(enmascarar(Categoria::CuentaBancaria, "000123456789"), "****6789");
    assert_eq!(enmascarar(Categoria::Nombre, "Ana Soto"), "A***");
}

#[test]
fn rut_con_guion_y_contexto_no_se_duplica() {
    // 12000006-3 es válido; «12000006» (cuerpo+DV) también lo sería sin guion.
    assert_eq!(dv(12_000_006), '3');
    assert_eq!(hallar("RUT 12000006-3").len(), 1);
    // DV inválido: el prefijo sin guion no debe evaluarse como RUT.
    assert!(hallar("RUT 12000006-0").is_empty());
}
