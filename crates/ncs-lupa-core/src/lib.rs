// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Motor de análisis de NCS Lupa.

pub mod analizar;
pub mod detectar;
pub mod exportar;
pub mod leer;
pub mod mascara;
pub mod propuestas;
pub mod modelo;
pub mod reglas;
pub mod riesgo;

pub use detectar::detectar;
pub use mascara::enmascarar;
pub use reglas::Reglas;
