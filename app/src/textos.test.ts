// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { describe, expect, it } from "vitest";
import es from "./locales/es.json";
import { capasGarantias } from "./garantias";
import { t } from "./i18n";
import { archivosSinTexto, filtrarArchivos, ordenarArchivos, textoUbicacion, type Archivo } from "./datos";

describe("garantías", () => {
  it("garantias_segun_verificacion: la capa del sistema solo aparece si está verificada", () => {
    expect(capasGarantias(false)).not.toContain("sistema");
    expect(capasGarantias(true)).toContain("sistema");
  });
  it("es.json no declara verificada la capa del sistema (no la respalda docs/privacidad-verificada.md)", () => {
    expect(es.garantias.capa_sistema_verificada).toBe(false);
  });
  it("las capas respaldadas están todas, y solo ellas", () => {
    expect(capasGarantias(false)).toEqual(["sin_codigo", "csp", "sandbox", "abierto", "avion", "cortafuegos"]);
  });
  it("ningún texto promete bloqueo de red por el sistema ni certificación", () => {
    const todo = JSON.stringify(es).toLowerCase();
    for (const prohibido of ["certifica", "cumple", "abogad", "precio"]) expect(todo).not.toContain(prohibido);
    const visibles = Object.entries(es.garantias.capas).filter(([k]) => k !== "sistema");
    expect(JSON.stringify(visibles).toLowerCase()).not.toContain("bloquea");
  });
});

describe("textos", () => {
  it("formato_progreso", () => {
    expect(t("analizando.progreso", { hechos: 12, total: 340 })).toBe("12 de 340 archivos");
  });
  it("ubicaciones en español", () => {
    expect(textoUbicacion({ Pagina: 3 })).toBe("pág. 3");
    expect(textoUbicacion({ Fila: { hoja: "Clientes", fila: 9 } })).toBe("hoja Clientes, fila 9");
    expect(textoUbicacion({ Fila: { hoja: "", fila: 9 } })).toBe("fila 9");
  });
  it("una clave inexistente no se muestra cruda con llaves", () => {
    expect(t("analizando.progreso", { hechos: 1 })).toContain("{total}");
  });
});

const a = (ruta: string, nivel: Archivo["nivel"], cats: [string, number][]): Archivo => ({
  ruta,
  nivel,
  regla: "r",
  categorias: cats.map(([categoria, cantidad]) => ({ categoria, confianza: "Alta", cantidad, distintos: cantidad, ejemplos: [] })),
  paginas_sin_texto: [],
});
const lista = [a("/x/b.pdf", "Medio", [["Rut", 5]]), a("/x/a.csv", "Alto", [["Salud", 2], ["Rut", 1]]), a("/x/c.txt", "SinHallazgos", [])];

describe("tabla", () => {
  it("filtra por nivel y categoría", () => {
    expect(filtrarArchivos(lista, "Alto", "").map((x) => x.ruta)).toEqual(["/x/a.csv"]);
    expect(filtrarArchivos(lista, "", "Rut").map((x) => x.ruta)).toEqual(["/x/b.pdf", "/x/a.csv"]);
    expect(filtrarArchivos(lista, "", "")).toHaveLength(3);
  });
  it("ordena por nivel, hallazgos y nombre, en ambos sentidos", () => {
    expect(ordenarArchivos(lista, "nivel", false).map((x) => x.ruta)).toEqual(["/x/a.csv", "/x/b.pdf", "/x/c.txt"]);
    expect(ordenarArchivos(lista, "hallazgos", false).map((x) => x.ruta)).toEqual(["/x/b.pdf", "/x/a.csv", "/x/c.txt"]);
    expect(ordenarArchivos(lista, "archivo", true).map((x) => x.ruta)).toEqual(["/x/a.csv", "/x/b.pdf", "/x/c.txt"]);
    expect(ordenarArchivos(lista, "archivo", false)[0].ruta).toBe("/x/c.txt");
  });
});

describe("páginas sin texto", () => {
  it("lista general: solo archivos con páginas sin texto", () => {
    const x = { ...a("/x/scan.pdf", "Bajo", []), paginas_sin_texto: [2, 5] };
    expect(archivosSinTexto([...lista, x])).toEqual([{ ruta: "/x/scan.pdf", paginas: [2, 5] }]);
    expect(archivosSinTexto(lista)).toEqual([]);
  });
});
