// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import es from "./locales/es.json";

/**
 * Capas de garantía que se pueden mostrar. «sistema» (el sistema operativo bloquea la red) solo entra si
 * `es.json` → `garantias.capa_sistema_verificada` es true, valor que se fija a mano según docs/privacidad-verificada.md.
 */
export function capasGarantias(sistemaVerificado: boolean = es.garantias.capa_sistema_verificada): string[] {
  const capas = ["sin_codigo", "csp", "sandbox", "abierto", "avion", "cortafuegos"];
  return sistemaVerificado ? [...capas, "sistema"] : capas;
}
