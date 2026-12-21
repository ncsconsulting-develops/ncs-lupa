// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { save } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { exportar, mensajeDeError, type Formato } from "../api";
import { t } from "../i18n";

const FORMATOS: { formato: Formato; archivo: string; extension: string }[] = [
  { formato: "pdf", archivo: "informe-lupa.pdf", extension: "pdf" },
  { formato: "html", archivo: "informe-lupa.html", extension: "html" },
  { formato: "csv", archivo: "hallazgos-lupa.csv", extension: "csv" },
  { formato: "inventario", archivo: "inventario-lupa.csv", extension: "csv" },
];

export function Exportar() {
  const [mensaje, setMensaje] = useState<{ texto: string; error: boolean } | null>(null);
  const [ocupado, setOcupado] = useState(false);

  async function guardar(f: (typeof FORMATOS)[number]) {
    setMensaje(null);
    const destino = await save({
      defaultPath: f.archivo,
      filters: [{ name: t(`exportar.filtro_${f.extension}`), extensions: [f.extension] }],
    });
    if (!destino) return;
    setOcupado(true);
    try {
      await exportar(f.formato, destino);
      setMensaje({ texto: t("exportar.guardado"), error: false });
    } catch (e) {
      setMensaje({ texto: t("exportar.error", { detalle: mensajeDeError(e) }), error: true });
    } finally {
      setOcupado(false);
    }
  }

  return (
    <section className="exportar" aria-labelledby="exportar-titulo">
      <h2 id="exportar-titulo">{t("exportar.titulo")}</h2>
      <p className="tenue" id="exportar-aviso">
        {t("exportar.aviso")}
      </p>
      <div className="botones izquierda">
        {FORMATOS.map((f) => (
          <button key={f.formato} disabled={ocupado} aria-describedby="exportar-aviso" onClick={() => void guardar(f)}>
            {t(`exportar.${f.formato}`)}
          </button>
        ))}
      </div>
      {mensaje && (
        <p className={mensaje.error ? "aviso-error" : "ok"} role={mensaje.error ? "alert" : "status"}>
          {mensaje.texto}
        </p>
      )}
    </section>
  );
}
