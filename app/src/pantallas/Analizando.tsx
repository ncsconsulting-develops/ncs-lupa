// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import type { Avance } from "../datos";
import { t } from "../i18n";

interface Props {
  avance: Avance | null;
  cancelando: boolean;
  alCancelar: () => void;
}

export function Analizando({ avance, cancelando, alCancelar }: Props) {
  const total = avance?.total ?? 0;
  const hechos = avance?.hechos ?? 0;
  return (
    <section className="analizando" aria-labelledby="analizando-titulo">
      <h1 id="analizando-titulo">{t("analizando.titulo")}</h1>
      <progress aria-label={t("analizando.barra")} max={total || 1} value={total ? hechos : undefined} />
      <p className="progreso" role="status" aria-live="polite">
        {avance ? t("analizando.progreso", { hechos, total }) : t("analizando.preparando")}
      </p>
      {avance && (
        <p className="tenue archivo-actual">
          <span className="solo-lector">{t("analizando.archivo_actual")}: </span>
          {avance.actual}
        </p>
      )}
      <div className="botones">
        <button onClick={alCancelar} disabled={cancelando}>
          {cancelando ? t("analizando.cancelando") : t("analizando.cancelar")}
        </button>
      </div>
    </section>
  );
}
