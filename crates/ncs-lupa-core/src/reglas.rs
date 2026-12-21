// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Reglas del motor: listas de contexto y vocabulario, leídas de `reglas/reglas.toml`.

use crate::modelo::Categoria;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Minúsculas y sin tildes (á→a, ü→u); la ñ se reduce a n. Cada carácter produce exactamente
/// uno, de modo que las posiciones en caracteres se conservan.
pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| {
            let m = c.to_lowercase().next().unwrap_or(c);
            match m {
                'á' | 'à' | 'ä' | 'â' => 'a',
                'é' | 'è' | 'ë' | 'ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' => 'o',
                'ú' | 'ù' | 'ü' | 'û' => 'u',
                'ñ' => 'n',
                otro => otro,
            }
        })
        .collect()
}

#[derive(Deserialize)]
struct Crudo {
    contexto_telefono: Vec<String>,
    contexto_cuenta: Vec<String>,
    bancos: Vec<String>,
    contexto_nacimiento: Vec<String>,
    contexto_patente: Vec<String>,
    contexto_nombre: Vec<String>,
    contexto_nna: Vec<String>,
    vocabulario: BTreeMap<String, Vec<String>>,
}

/// Todas las listas quedan ya normalizadas.
#[derive(Debug, Clone, Default)]
pub struct Reglas {
    pub contexto_telefono: Vec<String>,
    pub contexto_cuenta: Vec<String>,
    pub bancos: Vec<String>,
    pub contexto_nacimiento: Vec<String>,
    pub contexto_patente: Vec<String>,
    pub contexto_nombre: Vec<String>,
    pub vocabulario: BTreeMap<Categoria, Vec<String>>,
    pub contexto_nna: Vec<String>,
    /// Las 346 comunas con su ortografía oficial (`reglas/comunas.txt`).
    pub comunas: Vec<String>,
    /// Las mismas comunas, ya normalizadas, para comparar.
    pub comunas_norm: Vec<String>,
}

fn norm_lista(v: Vec<String>) -> Vec<String> {
    v.iter().map(|t| normalizar(t)).collect()
}

fn categoria_de(clave: &str) -> Option<Categoria> {
    Some(match clave {
        "salud" => Categoria::Salud,
        "biometrico" => Categoria::Biometrico,
        "origen_etnico" => Categoria::OrigenEtnico,
        "vida_sexual" => Categoria::VidaSexual,
        "sindical" => Categoria::Sindical,
        "politica" => Categoria::Politica,
        "religion" => Categoria::Religion,
        "socioeconomico" => Categoria::Socioeconomico,
        _ => return None,
    })
}

impl Reglas {
    /// Lee `reglas.toml` (incluido en el binario). Un archivo mal formado es un error de
    /// programación: entra en pánico para que las pruebas lo detecten.
    pub fn cargar() -> Reglas {
        let c: Crudo = toml::from_str(include_str!("../reglas/reglas.toml"))
            .expect("reglas/reglas.toml no es válido");
        let vocabulario = c
            .vocabulario
            .into_iter()
            .map(|(k, v)| {
                let cat = categoria_de(&k).unwrap_or_else(|| panic!("categoría desconocida en reglas.toml: {k}"));
                (cat, norm_lista(v))
            })
            .collect();
        let comunas: Vec<String> = include_str!("../reglas/comunas.txt")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect();
        Reglas {
            comunas_norm: norm_lista(comunas.clone()),
            comunas,
            contexto_telefono: norm_lista(c.contexto_telefono),
            contexto_cuenta: norm_lista(c.contexto_cuenta),
            bancos: norm_lista(c.bancos),
            contexto_nacimiento: norm_lista(c.contexto_nacimiento),
            contexto_patente: norm_lista(c.contexto_patente),
            contexto_nombre: norm_lista(c.contexto_nombre),
            vocabulario,
            contexto_nna: norm_lista(c.contexto_nna),
        }
    }
}
