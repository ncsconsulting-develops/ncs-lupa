// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { t } from "../i18n";
import { LogoNcs } from "../LogoNcs";

const EXTENSIONES = ["pdf", "docx", "xlsx", "xlsm", "xls", "ods", "csv", "txt"];

interface Props {
  error: string | null;
  aviso: string | null;
  alElegir: (rutas: string[]) => void;
  alVerGarantias: () => void;
}

export function Inicio({ error, aviso, alElegir, alVerGarantias }: Props) {
  const [encima, setEncima] = useState(false);
  const elegir = useRef(alElegir);
  elegir.current = alElegir;

  useEffect(() => {
    let cerrado = false;
    let soltar: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const p = e.payload;
        if (p.type === "enter" || p.type === "over") setEncima(true);
        else if (p.type === "leave") setEncima(false);
        else if (p.type === "drop") {
          setEncima(false);
          elegir.current(p.paths);
        }
      })
      .then((f) => (cerrado ? f() : (soltar = f)))
      .catch(() => undefined);
    return () => {
      cerrado = true;
      soltar?.();
    };
  }, []);

  async function elegirCarpeta() {
    const r = await open({ directory: true, multiple: false });
    if (typeof r === "string") alElegir([r]);
  }

  async function elegirArchivos() {
    const r = await open({ multiple: true, filters: [{ name: t("inicio.tipos_archivos"), extensions: EXTENSIONES }] });
    if (Array.isArray(r) && r.length > 0) alElegir(r);
  }

  return (
    <section className="inicio" aria-labelledby="inicio-titulo">
      <h1 id="inicio-titulo">{t("inicio.titulo")}</h1>
      <p className="tenue">{t("inicio.descripcion")}</p>
      {aviso && (
        <p className="tenue" role="status">
          {aviso}
        </p>
      )}
      {error && (
        <p className="aviso-error" role="alert">
          {error}
        </p>
      )}
      <div className={encima ? "zona zona-activa" : "zona"}>
        <p className="zona-texto">{encima ? t("inicio.arrastre_suelte") : t("inicio.arrastre")}</p>
        <div className="botones">
          <button className="principal" onClick={() => void elegirCarpeta()}>
            {t("inicio.carpeta")}
          </button>
          <button onClick={() => void elegirArchivos()}>{t("inicio.archivos")}</button>
        </div>
        <p className="tenue pequeno">{t("inicio.formatos")}</p>
      </div>
      <p className="local">{t("inicio.local")}</p>
      <button className="enlace" onClick={alVerGarantias}>
        {t("inicio.como_se")}
      </button>
      <p className="firma-ncs">
        <span className="tenue pequeno">{t("app.de_ncs")}</span>
        <LogoNcs alto={24} />
      </p>
    </section>
  );
}
