// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Tipos compartidos del motor.

use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Categoria {
    Rut, Correo, Telefono, Tarjeta, CuentaBancaria, Direccion, FechaNacimiento, Nombre, Patente,
    Salud, Biometrico, OrigenEtnico, VidaSexual, Sindical, Politica, Religion, Socioeconomico, Nna,
}

impl Categoria {
    /// Nombre para mostrar, en español.
    pub fn nombre(&self) -> &'static str {
        match self {
            Categoria::Rut => "RUT",
            Categoria::Correo => "correo electrónico",
            Categoria::Telefono => "teléfono",
            Categoria::Tarjeta => "tarjeta de pago",
            Categoria::CuentaBancaria => "cuenta bancaria",
            Categoria::Direccion => "dirección",
            Categoria::FechaNacimiento => "fecha de nacimiento",
            Categoria::Nombre => "nombre",
            Categoria::Patente => "patente",
            Categoria::Salud => "salud",
            Categoria::Biometrico => "biométricos o perfil biológico",
            Categoria::OrigenEtnico => "origen étnico o racial",
            Categoria::VidaSexual => "vida sexual, orientación sexual o identidad de género",
            Categoria::Sindical => "afiliación sindical o gremial",
            Categoria::Politica => "afiliación política o convicciones ideológicas",
            Categoria::Religion => "creencias religiosas",
            Categoria::Socioeconomico => "situación socioeconómica",
            Categoria::Nna => "niños, niñas o adolescentes",
        }
    }
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Confianza { Alta, Media }

#[derive(Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ubicacion { Pagina(u32), Parrafo(u32), Fila { hoja: String, fila: u32 }, Linea(u32) }

#[derive(Serialize, Debug, Clone)]
pub struct Fragmento { pub ubicacion: Ubicacion, pub texto: String }

#[derive(Serialize, Debug, Clone)]
pub struct Hallazgo {
    pub categoria: Categoria,
    pub confianza: Confianza,
    pub ubicacion: Ubicacion,
    pub muestra: String,
    #[serde(skip)]
    pub huella: u64,
}

#[derive(Serialize, Debug, Clone)]
pub struct ResumenCategoria {
    pub categoria: Categoria,
    pub confianza: Confianza,
    pub cantidad: u64,
    pub distintos: u64,
    /// Máximo 5.
    pub ejemplos: Vec<(Ubicacion, String)>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Nivel { SinHallazgos, Bajo, Medio, Alto }

#[derive(Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Motivo { Protegido, DemasiadoGrande, Ilegible(String) }

#[derive(Serialize, Debug, Clone)]
pub struct ResultadoArchivo {
    pub ruta: PathBuf,
    pub nivel: Nivel,
    pub regla: String,
    pub categorias: Vec<ResumenCategoria>,
    pub paginas_sin_texto: Vec<u32>,
}

#[derive(Serialize, Debug, Clone)]
pub struct Informe {
    pub version: String,
    pub fecha: String,
    pub archivos: Vec<ResultadoArchivo>,
    pub no_analizados: Vec<(PathBuf, Motivo)>,
    pub otros_archivos: u64,
}
