// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Avance, Informe } from "./datos";

export type Formato = "pdf" | "html" | "csv" | "inventario";

/**
 * Analiza las rutas en un hilo aparte y avisa el avance. Resuelve con el informe, o con `null` si se canceló.
 * Los oyentes se registran antes de lanzar el comando para no perder ningún evento.
 */
export async function analizar(rutas: string[], alAvanzar: (a: Avance) => void): Promise<Informe | null> {
  const sueltos: UnlistenFn[] = [];
  try {
    let terminar!: (i: Informe | null) => void;
    let fallar!: (m: string) => void;
    const fin = new Promise<Informe | null>((r, x) => {
      terminar = r;
      fallar = x;
    });
    sueltos.push(await listen<Avance>("lupa://progreso", (e) => alAvanzar(e.payload)));
    sueltos.push(await listen<Informe | null>("lupa://terminado", (e) => terminar(e.payload)));
    sueltos.push(await listen<string>("lupa://fallo", (e) => fallar(e.payload)));
    await invoke("analizar", { rutas });
    return await fin;
  } finally {
    sueltos.forEach((f) => f());
  }
}

export const cancelar = () => invoke<void>("cancelar");
export const exportar = (formato: Formato, destino: string) => invoke<void>("exportar", { formato, destino });
export const mostrarEnCarpeta = (ruta: string) => invoke<void>("mostrar_en_carpeta", { ruta });

/** Los errores de los comandos llegan como texto en español. */
export const mensajeDeError = (e: unknown): string => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
