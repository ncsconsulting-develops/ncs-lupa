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
    // Incluye la capa «sistema», aunque hoy no se muestre: la frase prohibida no debe vivir en el catálogo.
    expect(JSON.stringify(es.garantias.capas).toLowerCase()).not.toContain("bloquea");
    expect(es.garantias.capas.sistema).not.toContain("El sistema bloquea la red");
  });
  it("la promesa de privacidad se limita a lo probado: sin código de red; el resto, como comprobación o por confirmar", () => {
    expect(es.inicio.local).toBe("Todo se analiza en este equipo. NCS Lupa no tiene código para conectarse a internet.");
    expect(es.garantias.capas.sin_codigo).toContain("no incluye código ni bibliotecas propias para conectarse a internet");
    for (const k of ["sandbox", "avion", "cortafuegos"] as const) expect(es.garantias.capas[k]).toMatch(/confirmar|comprobar/);
    // Modo avión comprobado por Nico el 2026-12-22 (0.1.0 notarizada): el paso ya no va «por confirmar».
    expect(es.garantias.paso_avion).toContain("Obtendrá el mismo resultado");
    expect(es.garantias.capas.cortafuegos).toContain("por confirmar");
  });
  it("la capa del sistema sigue sin mostrarse mientras no esté verificada", () => {
    expect(capasGarantias()).not.toContain("sistema");
  });
});

describe("alcance y matices legales", () => {
  it("el resultado sin hallazgos no afirma ausencia de datos (B-1)", () => {
    expect(es.resultados.sin_hallazgos_archivo).toBe(
      "NCS Lupa no detectó datos personales en este archivo con sus reglas. Esto no asegura que no los contenga.",
    );
    expect(es.resultados.alcance).toBe(
      "Este informe es una ayuda de revisión: detecta patrones conocidos y puede omitir datos o marcar de más. No es una evaluación de cumplimiento de la ley.",
    );
  });
  it("avisos de indicio y de nivel de riesgo", () => {
    expect(es.resultados.aviso_sensibles).toContain("indicio que usted debe revisar, no una conclusión sobre una persona");
    expect(es.resultados.aviso_nivel).toBe("El nivel de riesgo es un criterio de NCS Lupa para ordenar la revisión. No es una clasificación legal.");
  });
  it("categorías alineadas con el art. 2 g) de la Ley 19.628", () => {
    expect(es.categoria.Biometrico).toBe("biométricos o perfil biológico");
    expect(es.categoria.OrigenEtnico).toBe("origen étnico o racial");
    expect(es.categoria.VidaSexual).toBe("vida sexual, orientación sexual o identidad de género");
    expect(es.categoria.Sindical).toBe("afiliación sindical o gremial");
    expect(es.categoria.Politica).toBe("afiliación política o convicciones ideológicas");
  });
  it("ningún texto menciona el registro de actividades de tratamiento", () => {
    expect(JSON.stringify(es).toLowerCase()).not.toContain("registro de actividades");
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
