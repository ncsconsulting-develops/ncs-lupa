// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { useState } from "react";
import { mensajeDeError, mostrarEnCarpeta } from "../api";
import { nombreDe, textoUbicacion, totalHallazgos, type Archivo } from "../datos";
import { t } from "../i18n";

export function DetalleArchivo({ archivo }: { archivo: Archivo | null }) {
  const [error, setError] = useState<string | null>(null);
  if (!archivo) return <p className="tenue">{t("resultados.sin_seleccion")}</p>;
  return (
    <article aria-label={nombreDe(archivo.ruta)}>
      <h3 aria-live="polite">{nombreDe(archivo.ruta)}</h3>
      <p className="tenue ruta">
        {t("resultados.ruta")}: {archivo.ruta}
      </p>
      <p>
        <strong>{t(`nivel.${archivo.nivel}`)}</strong> · {archivo.regla}
      </p>
      {totalHallazgos(archivo) === 0 && <p className="tenue">{t("resultados.sin_hallazgos_archivo")}</p>}
      <ul className="categorias">
        {archivo.categorias.map((c) => (
          <li key={`${c.categoria}-${c.confianza}`}>
            <strong>{t(`categoria.${c.categoria}`)}</strong>
            <span className="tenue">
              {" "}
              · {t("resultados.confianza", { valor: t(`confianza.${c.confianza}`) })} · {t("resultados.cantidad", { cantidad: c.cantidad, distintos: c.distintos })}
            </span>
            <ul className="ejemplos" aria-label={t("resultados.ejemplos")}>
              {c.ejemplos.map(([u, muestra], i) => (
                <li key={i}>
                  {textoUbicacion(u)} — <code>{muestra}</code>
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
      {archivo.paginas_sin_texto.length > 0 && (
        <p className="tenue">{t("resultados.paginas_sin_texto", { paginas: archivo.paginas_sin_texto.join(", ") })}</p>
      )}
      <button
        onClick={() => {
          setError(null);
          mostrarEnCarpeta(archivo.ruta).catch((e) => setError(mensajeDeError(e) || t("resultados.error_mostrar")));
        }}
      >
        {t("resultados.mostrar")}
      </button>
      {error && (
        <p className="aviso-error" role="alert">
          {error}
        </p>
      )}
    </article>
  );
}
