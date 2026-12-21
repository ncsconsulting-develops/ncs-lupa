// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { useRef, useState } from "react";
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
  const enCurso = useRef(false);

  async function iniciar(rutas: string[]) {
    if (enCurso.current || rutas.length === 0) return;
    enCurso.current = true;
    setError(null);
    setAvance(null);
    setCancelando(false);
    setPantalla("analizando");
    try {
      const inf = await analizar(rutas, setAvance);
      setInforme(inf);
      setPantalla(inf ? "resultados" : "inicio");
    } catch (e) {
      setError(t("inicio.error", { detalle: mensajeDeError(e) }));
      setPantalla("inicio");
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
    setPantalla("garantias");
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
        {pantalla === "inicio" && <Inicio error={error} alElegir={iniciar} alVerGarantias={verGarantias} />}
        {pantalla === "analizando" && <Analizando avance={avance} cancelando={cancelando} alCancelar={pararAnalisis} />}
        {pantalla === "resultados" && informe && <Resultados informe={informe} alVolver={() => setPantalla("inicio")} />}
        {pantalla === "garantias" && <Garantias alVolver={() => setPantalla(previa === "garantias" ? "inicio" : previa)} />}
      </main>
    </div>
  );
}
