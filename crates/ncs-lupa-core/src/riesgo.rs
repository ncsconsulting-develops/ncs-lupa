// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Nivel de riesgo por archivo y resumen de hallazgos por categoría.

use crate::modelo::{Categoria, Confianza, Hallazgo, Nivel, ResumenCategoria, Ubicacion};
use std::collections::{HashMap, HashSet};

const MAX_EJEMPLOS: usize = 5;

/// Matiz legal: la ley trata las obligaciones económicas con reglas propias (art. 13 a) de la Ley 19.628).
const MATIZ_SOCIOECONOMICO: &str = "Datos de situación socioeconómica u obligaciones económicas: la ley los trata con reglas propias.";

/// Categorías sensibles, en el orden de presentación.
pub(crate) const SENSIBLES: [Categoria; 8] = [
    Categoria::Salud,
    Categoria::Biometrico,
    Categoria::OrigenEtnico,
    Categoria::VidaSexual,
    Categoria::Sindical,
    Categoria::Politica,
    Categoria::Religion,
    Categoria::Socioeconomico,
];

/// Aplica la primera regla que se cumpla; ver el plan (tarea 6).
pub fn evaluar(cats: &[ResumenCategoria]) -> (Nivel, String) {
    if cats.is_empty() {
        return (Nivel::SinHallazgos, String::new());
    }
    let hay = |c: Categoria| cats.iter().any(|r| r.categoria == c);
    let distintos = |c: Categoria| cats.iter().filter(|r| r.categoria == c).map(|r| r.distintos).sum::<u64>();

    let sensibles: Vec<&str> = SENSIBLES.iter().filter(|c| hay(**c)).map(|c| c.nombre()).collect();
    if !sensibles.is_empty() {
        let mut motivo = format!("Contiene datos sensibles ({})", sensibles.join(", "));
        if hay(Categoria::Socioeconomico) {
            motivo.push_str(". ");
            motivo.push_str(MATIZ_SOCIOECONOMICO);
        }
        return (Nivel::Alto, motivo);
    }
    if hay(Categoria::Nna) {
        return (Nivel::Alto, "Posibles datos de niños, niñas o adolescentes (art. 16 quáter de la Ley 19.628)".into());
    }
    if hay(Categoria::Tarjeta) || hay(Categoria::CuentaBancaria) {
        return (Nivel::Alto, "Contiene datos financieros (tarjeta o cuenta bancaria)".into());
    }
    let ruts = distintos(Categoria::Rut);
    if ruts >= 50 {
        return (Nivel::Alto, "Contiene 50 o más RUT distintos".into());
    }
    if hay(Categoria::Rut) || hay(Categoria::Direccion) || hay(Categoria::FechaNacimiento) {
        return (Nivel::Medio, "Contiene RUT, direcciones o fechas de nacimiento".into());
    }
    if ruts.max(distintos(Categoria::Correo)) >= 10 {
        return (Nivel::Medio, "Identifica a 10 o más personas".into());
    }
    (Nivel::Bajo, "Solo datos de contacto o nombres".into())
}

#[derive(Default)]
struct Acum {
    cantidad: u64,
    huellas: HashSet<u64>,
    ejemplos: Vec<(Ubicacion, String)>,
}

/// Agregador incremental: guarda por grupo solo contadores, huellas y hasta 5 ejemplos.
#[derive(Default)]
pub(crate) struct Agregador {
    grupos: HashMap<(Categoria, Confianza), Acum>,
}

impl Agregador {
    pub(crate) fn sumar(&mut self, h: Hallazgo) {
        let a = self.grupos.entry((h.categoria, h.confianza)).or_default();
        a.cantidad += 1;
        a.huellas.insert(h.huella);
        if a.ejemplos.len() < MAX_EJEMPLOS && !a.ejemplos.iter().any(|(_, m)| *m == h.muestra) {
            a.ejemplos.push((h.ubicacion, h.muestra));
        }
    }

    pub(crate) fn resumen(self) -> Vec<ResumenCategoria> {
        let mut v: Vec<ResumenCategoria> = self
            .grupos
            .into_iter()
            .map(|((categoria, confianza), a)| ResumenCategoria {
                categoria,
                confianza,
                cantidad: a.cantidad,
                distintos: a.huellas.len() as u64,
                ejemplos: a.ejemplos,
            })
            .collect();
        v.sort_by_key(|r| (r.categoria, r.confianza == Confianza::Media));
        v
    }
}

/// Agrupa por (categoría, confianza). `distintos` cuenta huellas distintas.
pub fn resumir(h: Vec<Hallazgo>) -> Vec<ResumenCategoria> {
    let mut ag = Agregador::default();
    for x in h {
        ag.sumar(x);
    }
    ag.resumen()
}
