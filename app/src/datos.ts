// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { t } from "./i18n";

/** Tipos que reflejan la serialización (serde) del motor. */
export type Nivel = "SinHallazgos" | "Bajo" | "Medio" | "Alto";
export type Ubicacion = { Pagina: number } | { Parrafo: number } | { Fila: { hoja: string; fila: number } } | { Linea: number };
export type Motivo = "Protegido" | "DemasiadoGrande" | { Ilegible: string };
export interface Resumen {
  categoria: string;
  confianza: "Alta" | "Media";
  cantidad: number;
  distintos: number;
  ejemplos: [Ubicacion, string][];
}
export interface Archivo {
  ruta: string;
  nivel: Nivel;
  regla: string;
  categorias: Resumen[];
  paginas_sin_texto: number[];
}
export interface Propuesta {
  titulo: string;
  texto: string;
}
export interface Informe {
  version: string;
  fecha: string;
  archivos: Archivo[];
  no_analizados: [string, Motivo][];
  otros_archivos: number;
  /** Textos de las propuestas y del cierre: vienen del motor (única fuente). */
  propuestas: Propuesta[];
  nota_propuestas: string;
  sin_hallazgos: string;
  contacto_titulo: string;
  contacto_texto: string;
}
export interface Avance {
  hechos: number;
  total: number;
  actual: string;
}

export type Columna = "archivo" | "nivel" | "hallazgos";

const PESO: Record<Nivel, number> = { SinHallazgos: 0, Bajo: 1, Medio: 2, Alto: 3 };

export const nombreDe = (ruta: string) => ruta.split(/[\\/]/).filter(Boolean).pop() ?? ruta;
export const totalHallazgos = (a: Archivo) => a.categorias.reduce((s, c) => s + c.cantidad, 0);

export function textoUbicacion(u: Ubicacion): string {
  if ("Pagina" in u) return t("ubicacion.pagina", { n: u.Pagina });
  if ("Parrafo" in u) return t("ubicacion.parrafo", { n: u.Parrafo });
  if ("Linea" in u) return t("ubicacion.linea", { n: u.Linea });
  const { hoja, fila } = u.Fila;
  return hoja ? t("ubicacion.fila_hoja", { hoja, fila }) : t("ubicacion.fila", { fila });
}

export function textoMotivo(m: Motivo): string {
  return typeof m === "string" ? t(`motivo.${m}`) : t("motivo.Ilegible", { razon: m.Ilegible });
}

export function filtrarArchivos(lista: Archivo[], nivel: Nivel | "", categoria: string): Archivo[] {
  return lista.filter((a) => (!nivel || a.nivel === nivel) && (!categoria || a.categorias.some((c) => c.categoria === categoria)));
}

/** Ascendente: A-Z para archivo y de menor a mayor para nivel y hallazgos. */
export function ordenarArchivos(lista: Archivo[], columna: Columna, ascendente: boolean): Archivo[] {
  const cmp = (a: Archivo, b: Archivo): number => {
    if (columna === "archivo") return nombreDe(a.ruta).localeCompare(nombreDe(b.ruta), "es");
    if (columna === "nivel") return PESO[a.nivel] - PESO[b.nivel] || totalHallazgos(a) - totalHallazgos(b);
    return totalHallazgos(a) - totalHallazgos(b);
  };
  const v = [...lista].sort((a, b) => cmp(a, b) || a.ruta.localeCompare(b.ruta));
  return ascendente ? v : v.reverse();
}

/** Archivos con páginas sin texto (posibles imágenes escaneadas), para la lista general. */
export function archivosSinTexto(lista: Archivo[]): { ruta: string; paginas: number[] }[] {
  return lista.filter((a) => a.paginas_sin_texto.length > 0).map((a) => ({ ruta: a.ruta, paginas: a.paginas_sin_texto }));
}
