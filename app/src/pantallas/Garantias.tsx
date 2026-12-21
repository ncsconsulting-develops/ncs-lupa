// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { useState } from "react";
import { capasGarantias } from "../garantias";
import { t } from "../i18n";

function Copiable({ texto, etiqueta }: { texto: string; etiqueta: string }) {
  const [copiado, setCopiado] = useState(false);
  async function copiar() {
    try {
      await navigator.clipboard.writeText(texto);
      setCopiado(true);
      setTimeout(() => setCopiado(false), 2000);
    } catch {
      setCopiado(false);
    }
  }
  return (
    <div className="copiable">
      <code tabIndex={0}>{texto}</code>
      <button aria-label={etiqueta} onClick={() => void copiar()}>
        {copiado ? t("garantias.copiado") : t("garantias.copiar")}
      </button>
    </div>
  );
}

export function Garantias({ alVolver }: { alVolver: () => void }) {
  return (
    <section className="garantias" aria-labelledby="garantias-titulo">
      <button className="enlace" onClick={alVolver}>
        {t("app.volver")}
      </button>
      <h1 id="garantias-titulo">{t("garantias.titulo")}</h1>
      <p className="tenue">{t("garantias.intro")}</p>
      <ul className="capas">
        {capasGarantias().map((c) => (
          <li key={c}>{t(`garantias.capas.${c}`)}</li>
        ))}
      </ul>
      <h2>{t("garantias.verificar")}</h2>
      <p>{t("garantias.paso_firma")}</p>
      <Copiable texto={t("garantias.comando_firma")} etiqueta={t("garantias.copiar_firma")} />
      <p>{t("garantias.paso_codigo")}</p>
      <Copiable texto={t("garantias.url_codigo")} etiqueta={t("garantias.copiar_codigo")} />
      <p>{t("garantias.paso_avion")}</p>
    </section>
  );
}
