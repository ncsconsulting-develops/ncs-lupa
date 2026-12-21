// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
mod comun;

use comun::fr;
use ncs_lupa_core::modelo::{Categoria, Confianza, Hallazgo};
use ncs_lupa_core::reglas::normalizar;
use ncs_lupa_core::{detectar, enmascarar, Reglas};

fn hallar(t: &str) -> Vec<Hallazgo> {
    detectar(&fr(t), &Reglas::cargar())
}

fn solo(t: &str, c: Categoria) -> Vec<Hallazgo> {
    hallar(t).into_iter().filter(|h| h.categoria == c).collect()
}

#[test]
fn correo() {
    let h = hallar("escribir a ana.soto@empresa.cl hoy");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].categoria, Categoria::Correo);
    assert_eq!(h[0].confianza, Confianza::Alta);
    assert_eq!(h[0].muestra, "a***@empresa.cl");
    assert!(hallar("arroba @ suelta y user@ nada").is_empty());
}

#[test]
fn telefono_con_prefijo() {
    for t in ["+56 9 8765 4321", "+56987654321", "56 2 2345 6789"] {
        let h = hallar(t);
        assert_eq!(h.len(), 1, "{t}");
        assert_eq!(h[0].categoria, Categoria::Telefono, "{t}");
        assert_eq!(h[0].confianza, Confianza::Alta, "{t}");
    }
    assert_eq!(hallar("+56 9 8765 4321")[0].muestra, "+56 9 **** 43 21");
}

#[test]
fn telefono_fijo_enmascara_con_area() {
    assert_eq!(hallar("56 2 2345 6789")[0].muestra, "+56 2 **** 67 89");
    assert_eq!(hallar("+56 41 234 5678")[0].muestra, "+56 41 **** 56 78");
    assert_eq!(enmascarar(Categoria::Telefono, "+56223456789"), "+56 2 **** 67 89");
    assert_eq!(enmascarar(Categoria::Telefono, "+56412345678"), "+56 41 **** 56 78");
    assert_eq!(enmascarar(Categoria::Telefono, "+56912341234"), "+56 9 **** 12 34");
}

#[test]
fn telefono_sin_prefijo_con_contexto() {
    let h = hallar("cel: 987654321");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].categoria, Categoria::Telefono);
    assert_eq!(h[0].confianza, Confianza::Media);
    assert!(hallar("987654321").is_empty());
}

#[test]
fn telefono_encabezado_de_tabla() {
    let h = hallar("Nombre: Ana | Teléfono: 987654321 | Folio: 912345678");
    let t = solo("Nombre: Ana | Teléfono: 987654321 | Folio: 912345678", Categoria::Telefono);
    assert_eq!(h.len(), 1);
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].confianza, Confianza::Media);
}

#[test]
fn folio_no_es_telefono() {
    assert!(hallar("Folio N° 912345678").is_empty());
}

#[test]
fn tarjeta_luhn() {
    let h = hallar("4111 1111 1111 1111");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].categoria, Categoria::Tarjeta);
    assert_eq!(h[0].muestra, "**** **** **** 1111");
    assert!(hallar("4111 1111 1111 1112").is_empty());
    assert_eq!(hallar("pago 4111-1111-1111-1111 ok").len(), 1);
}

#[test]
fn cuenta_bancaria() {
    let h = hallar("Cuenta corriente Banco Estado 000123456789");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].categoria, Categoria::CuentaBancaria);
    assert_eq!(h[0].confianza, Confianza::Alta);
    assert_eq!(h[0].muestra, "****6789");
    assert!(hallar("000123456789").is_empty());
    assert_eq!(hallar("Banco: x | Cuenta: 000123456789").len(), 1);
}

#[test]
fn fecha_nacimiento() {
    for t in ["Fecha de nacimiento: 03/04/1985", "F. Nac. 1985-04-03", "nació el 3 de abril de 1985"] {
        let h = hallar(t);
        assert_eq!(h.len(), 1, "{t}");
        assert_eq!(h[0].categoria, Categoria::FechaNacimiento, "{t}");
    }
    assert!(hallar("Fecha de emisión: 03/04/1985").is_empty());
    assert!(hallar("Fecha de nacimiento: 31/02/1985").is_empty());
}

#[test]
fn huella_fecha_igual_en_formatos() {
    let a = hallar("Fecha de nacimiento: 03/04/1985");
    let b = hallar("nació el 3 de abril de 1985");
    assert_eq!(a[0].huella, b[0].huella);
}

#[test]
fn patente() {
    for t in ["Patente: BBCL12", "PPU AB1234"] {
        let h = hallar(t);
        assert_eq!(h.len(), 1, "{t}");
        assert_eq!(h[0].categoria, Categoria::Patente, "{t}");
        assert_eq!(h[0].confianza, Confianza::Media, "{t}");
    }
    assert!(hallar("BBCL12").is_empty());
    // Con vocales no es formato nuevo.
    assert!(hallar("Patente: BACL12").is_empty());
}

#[test]
fn reglas_cargan() {
    let r = Reglas::cargar();
    for c in [
        Categoria::Salud, Categoria::Biometrico, Categoria::OrigenEtnico, Categoria::VidaSexual,
        Categoria::Sindical, Categoria::Politica, Categoria::Religion, Categoria::Socioeconomico,
    ] {
        assert!(r.vocabulario.get(&c).map_or(0, Vec::len) >= 5, "{c:?}");
    }
    assert!(r.contexto_nna.len() >= 5);
    assert!(!r.bancos.is_empty() && !r.contexto_cuenta.is_empty() && !r.contexto_telefono.is_empty());
    assert!(!r.contexto_nacimiento.is_empty() && !r.contexto_patente.is_empty() && !r.contexto_nombre.is_empty());
}

#[test]
fn normalizar_quita_tildes_y_mayusculas() {
    assert_eq!(normalizar("Teléfono ÑUÑOA Pingüino"), "telefono nunoa pinguino");
}

fn anio_actual() -> i64 {
    let dias = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() / 86_400;
    let z = dias as i64 + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(mes <= 2)
}

#[test]
fn fecha_nacimiento_usa_anio_actual_como_tope() {
    let y = anio_actual();
    assert!(y >= 2026);
    assert_eq!(hallar(&format!("Fecha de nacimiento: 03/04/{y}")).len(), 1);
    assert!(hallar(&format!("Fecha de nacimiento: 03/04/{}", y + 1)).is_empty());
    if y >= 2027 {
        assert_eq!(hallar("Fecha de nacimiento: 03/04/2027").len(), 1);
    }
}

#[test]
fn tarjeta_seguida_de_otro_numero() {
    for t in ["4111 1111 1111 1111 12/27", "4111 1111 1111 1111 123"] {
        let h = hallar(t);
        assert_eq!(h.len(), 1, "{t}");
        assert_eq!(h[0].categoria, Categoria::Tarjeta, "{t}");
        assert_eq!(h[0].muestra, "**** **** **** 1111", "{t}");
    }
}
