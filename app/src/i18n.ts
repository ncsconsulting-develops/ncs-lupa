// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import es from "./locales/es.json";

type Arbol = { [k: string]: string | boolean | Arbol };
export type Diccionario = Record<string, string>;

/** Aplana el árbol de textos a claves con punto (`inicio.titulo`). Los valores no textuales no son textos. */
export function aplanar(arbol: Arbol, prefijo = ""): Diccionario {
  const out: Diccionario = {};
  for (const [k, v] of Object.entries(arbol)) {
    const clave = prefijo ? `${prefijo}.${k}` : k;
    if (typeof v === "string") out[clave] = v;
    else if (typeof v === "object") Object.assign(out, aplanar(v, clave));
  }
  return out;
}

/** Texto de `clave` con sus variables `{nombre}`. Una variable ausente queda a la vista. */
export function traducir(dic: Diccionario, clave: string, vars?: Record<string, string | number>): string {
  const plantilla = dic[clave] ?? clave;
  return plantilla.replace(/\{(\w+)\}/g, (m, nombre: string) => (vars && nombre in vars ? String(vars[nombre]) : m));
}

const diccionario = aplanar(es as Arbol);

export const t = (clave: string, vars?: Record<string, string | number>) => traducir(diccionario, clave, vars);
