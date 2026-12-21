// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Orquesta los detectores sobre un fragmento.

pub mod rut;

use crate::modelo::{Fragmento, Hallazgo};
use crate::reglas::Reglas;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::OnceLock;

/// Huella en memoria: hash con un `RandomState` distinto en cada ejecución.
pub(crate) fn huella(normalizado: &str) -> u64 {
    static ESTADO: OnceLock<RandomState> = OnceLock::new();
    ESTADO.get_or_init(RandomState::new).hash_one(normalizado)
}

pub fn detectar(fr: &Fragmento, _reglas: &Reglas) -> Vec<Hallazgo> {
    let mut v = Vec::new();
    rut::detectar(fr, &mut v);
    v
}
