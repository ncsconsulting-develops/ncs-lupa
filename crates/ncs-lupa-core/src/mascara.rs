// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Máscaras: nunca se guarda ni se muestra un valor completo.

use crate::modelo::Categoria;

fn digitos(v: &str) -> String {
    v.chars().filter(char::is_ascii_digit).collect()
}

fn ultimos(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    c[c.len().saturating_sub(n)..].iter().collect()
}

pub fn enmascarar(c: Categoria, valor: &str) -> String {
    match c {
        Categoria::Rut => {
            // Se descartan puntos y guion; el último carácter es el DV.
            let mut n: Vec<char> = valor.chars().filter(|x| x.is_ascii_alphanumeric()).collect();
            n.pop();
            let cuerpo: String = n.into_iter().collect();
            let cabeza = &cuerpo[..cuerpo.len().saturating_sub(3)];
            let mut s = String::new();
            for (i, ch) in cabeza.chars().enumerate() {
                if i > 0 && (cabeza.len() - i).is_multiple_of(3) {
                    s.push('.');
                }
                s.push(ch);
            }
            format!("{s}.***-*")
        }
        Categoria::Correo => match valor.split_once('@') {
            Some((local, dominio)) => {
                let p: String = local.chars().take(1).collect();
                format!("{p}***@{dominio}")
            }
            None => "***".to_string(),
        },
        Categoria::Telefono => {
            let d = digitos(valor);
            let u = ultimos(&d, 4);
            let (a, b) = u.split_at(u.len().saturating_sub(2));
            let movil = d.strip_prefix("56").unwrap_or(&d).starts_with('9');
            let pre = if movil { "+56 9" } else { "+56 *" };
            format!("{pre} **** {a} {b}")
        }
        Categoria::Tarjeta => format!("**** **** **** {}", ultimos(&digitos(valor), 4)),
        Categoria::CuentaBancaria => format!("****{}", ultimos(&digitos(valor), 4)),
        _ => {
            let p: String = valor.chars().take(1).collect();
            format!("{p}***")
        }
    }
}
