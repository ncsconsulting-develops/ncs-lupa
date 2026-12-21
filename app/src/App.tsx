// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { useEffect, useRef, useState } from "react";
import { analizar, cancelar, mensajeDeError } from "./api";
import type { Avance, Informe } from "./datos";
import { t } from "./i18n";
import { Analizando } from "./pantallas/Analizando";
import { Garantias } from "./pantallas/Garantias";
import { Inicio } from "./pantallas/Inicio";
import { Resultados } from "./pantallas/Resultados";

type Pantalla = "inicio" | "analizando" | "resultados" | "garantias";

export function App() {
  const [pantalla, setPantalla] = useState<Pantalla>("inicio");
  const [previa, setPrevia] = useState<Pantalla>("inicio");
  const [avance, setAvance] = useState<Avance | null>(null);
  const [informe, setInforme] = useState<Informe | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [cancelando, setCancelando] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);
  const [terminado, setTerminado] = useState(false);
  const enCurso = useRef(false);
  const actual = useRef<Pantalla>("inicio");
  const primera = useRef(true);

  function ir(p: Pantalla) {
    actual.current = p;
    setPantalla(p);
  }

  // Al cambiar de pantalla el foco pasa al título nuevo (el botón anterior desaparece).
  useEffect(() => {
    if (primera.current) {
      primera.current = false;
      return;
    }
    const h1 = document.querySelector<HTMLElement>("main h1");
    if (h1) {
      h1.tabIndex = -1;
      h1.focus();
    }
  }, [pantalla]);

  /** Si la persona está en Privacidad, no se la saca de ahí: el destino queda en `previa`. */
  function terminar(destino: Pantalla) {
    if (actual.current === "garantias") {
      setPrevia(destino);
      setTerminado(true);
    } else ir(destino);
  }

  async function iniciar(rutas: string[]) {
    if (enCurso.current || rutas.length === 0) return;
    enCurso.current = true;
    setError(null);
    setAviso(null);
    setTerminado(false);
    setAvance(null);
    setCancelando(false);
    ir("analizando");
    try {
      const inf = await analizar(rutas, setAvance);
      if (inf) setInforme(inf);
      else setAviso(t("app.cancelado"));
      terminar(inf ? "resultados" : "inicio");
    } catch (e) {
      setError(t("inicio.error", { detalle: mensajeDeError(e) }));
      terminar("inicio");
    } finally {
      enCurso.current = false;
    }
  }

  function pararAnalisis() {
    setCancelando(true);
    void cancelar();
  }

  function verGarantias() {
    setPrevia(pantalla === "garantias" ? "inicio" : pantalla);
    setTerminado(false);
    ir("garantias");
  }

  return (
    <div className="app">
      <header className="cabecera">
        <strong className="marca">{t("app.nombre")}</strong>
        <span className="tenue lema">{t("app.lema")}</span>
        {pantalla !== "garantias" && (
          <button className="enlace" onClick={verGarantias}>
            {t("app.garantias")}
          </button>
        )}
      </header>
      <main className="contenido">
        {pantalla === "inicio" && <Inicio error={error} aviso={aviso} alElegir={iniciar} alVerGarantias={verGarantias} />}
        {pantalla === "analizando" && <Analizando avance={avance} cancelando={cancelando} alCancelar={pararAnalisis} />}
        {pantalla === "resultados" && informe && <Resultados informe={informe} alVolver={() => ir("inicio")} />}
        {pantalla === "garantias" && <Garantias terminado={terminado} alVolver={() => ir(previa === "garantias" ? "inicio" : previa)} />}
      </main>
    </div>
  );
}
