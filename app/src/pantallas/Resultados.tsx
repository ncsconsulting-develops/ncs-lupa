// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { useMemo, useRef, useState } from "react";
import {
  archivosSinTexto, filtrarArchivos, nombreDe, ordenarArchivos, textoMotivo, totalHallazgos,
  type Archivo, type Columna, type Informe, type Nivel,
} from "../datos";
import { t } from "../i18n";
import { DetalleArchivo } from "./DetalleArchivo";
import { Exportar } from "./Exportar";

const NIVELES: Nivel[] = ["Alto", "Medio", "Bajo", "SinHallazgos"];

interface Props {
  informe: Informe;
  alVolver: () => void;
}

function Tarjeta({ valor, etiqueta }: { valor: number; etiqueta: string }) {
  return (
    <div className="tarjeta">
      <span className="tarjeta-valor">{valor}</span>
      <span className="tarjeta-etiqueta">{etiqueta}</span>
    </div>
  );
}

export function Resultados({ informe, alVolver }: Props) {
  const [nivel, setNivel] = useState<Nivel | "">("");
  const [categoria, setCategoria] = useState("");
  const [orden, setOrden] = useState<{ columna: Columna; ascendente: boolean }>({ columna: "nivel", ascendente: false });
  const [elegido, setElegido] = useState<string | null>(null);
  const panel = useRef<HTMLElement>(null);

  const categorias = useMemo(
    () => [...new Set(informe.archivos.flatMap((a) => a.categorias.map((c) => c.categoria)))].sort(),
    [informe],
  );
  const filas = useMemo(
    () => ordenarArchivos(filtrarArchivos(informe.archivos, nivel, categoria), orden.columna, orden.ascendente),
    [informe, nivel, categoria, orden],
  );
  const sinTexto = useMemo(() => archivosSinTexto(informe.archivos), [informe]);
  const vacio = informe.archivos.length === 0;
  const cuenta = (n: Nivel) => informe.archivos.filter((a) => a.nivel === n).length;
  const detalle: Archivo | null = informe.archivos.find((a) => a.ruta === elegido) ?? null;

  function elegir(ruta: string) {
    setElegido(ruta);
    // En ventanas angostas el detalle queda bajo la tabla: se lleva a la vista y se le da el foco.
    if (window.matchMedia?.("(max-width: 900px)").matches) {
      panel.current?.focus({ preventScroll: false });
      panel.current?.scrollIntoView?.({ block: "nearest" });
    }
  }
  function ordenarPor(columna: Columna) {
    setOrden((o) => (o.columna === columna ? { columna, ascendente: !o.ascendente } : { columna, ascendente: columna === "archivo" }));
  }
  const aria = (c: Columna) => (orden.columna === c ? (orden.ascendente ? "ascending" : "descending") : "none");
  const cabecera = (c: Columna, clave: string) => (
    <th scope="col" aria-sort={aria(c)}>
      <button className="enlace-orden" onClick={() => ordenarPor(c)} aria-label={t("resultados.ordenar", { columna: t(clave) })}>
        {t(clave)}
        {orden.columna === c ? (orden.ascendente ? " ▲" : " ▼") : ""}
      </button>
    </th>
  );

  return (
    <section className="resultados" aria-labelledby="resultados-titulo">
      <div className="encabezado">
        <h1 id="resultados-titulo">{t("resultados.titulo")}</h1>
        <button className={vacio ? undefined : "principal"} onClick={alVolver}>
          {t("resultados.otra")}
        </button>
      </div>

      <div className="tarjetas" role="group" aria-label={t("resultados.resumen")}>
        <Tarjeta valor={informe.archivos.length} etiqueta={t("resultados.tarjeta.analizados")} />
        <Tarjeta valor={informe.archivos.filter((a) => a.nivel !== "SinHallazgos").length} etiqueta={t("resultados.tarjeta.con_hallazgos")} />
        <Tarjeta valor={cuenta("Alto")} etiqueta={t("resultados.tarjeta.alto")} />
        <Tarjeta valor={cuenta("Medio")} etiqueta={t("resultados.tarjeta.medio")} />
        <Tarjeta valor={cuenta("Bajo")} etiqueta={t("resultados.tarjeta.bajo")} />
        <Tarjeta valor={informe.no_analizados.length} etiqueta={t("resultados.tarjeta.no_analizados")} />
      </div>
      {informe.otros_archivos > 0 && (
        <p className="tenue">
          {t("resultados.aviso_otros")} ({t("resultados.tarjeta.otros")}: {informe.otros_archivos})
        </p>
      )}

      <p className="tenue pequeno">{t("resultados.alcance")}</p>
      <p className="tenue pequeno">{t("resultados.aviso_sensibles")}</p>
      <p className="tenue pequeno">{t("resultados.aviso_nivel")}</p>

      {vacio ? (
        <div className="vacio">
          <p>{t("resultados.vacio")}</p>
          <button className="principal" onClick={alVolver}>
            {t("resultados.vacio_boton")}
          </button>
        </div>
      ) : (
        <>
      <div className="filtros">
        <label>
          {t("resultados.filtro_nivel")}
          <select value={nivel} onChange={(e) => setNivel(e.target.value as Nivel | "")}>
            <option value="">{t("resultados.todos")}</option>
            {NIVELES.map((n) => (
              <option key={n} value={n}>
                {t(`nivel.${n}`)}
              </option>
            ))}
          </select>
        </label>
        <label>
          {t("resultados.filtro_categoria")}
          <select value={categoria} onChange={(e) => setCategoria(e.target.value)}>
            <option value="">{t("resultados.todas")}</option>
            {categorias.map((c) => (
              <option key={c} value={c}>
                {t(`categoria.${c}`)}
              </option>
            ))}
          </select>
        </label>
      </div>

      <div className="doble">
        <div className="tabla-caja">
          <table aria-label={t("resultados.tabla")}>
            <thead>
              <tr>
                {cabecera("archivo", "resultados.col_archivo")}
                {cabecera("nivel", "resultados.col_nivel")}
                {cabecera("hallazgos", "resultados.col_hallazgos")}
              </tr>
            </thead>
            <tbody>
              {filas.map((a) => (
                <tr key={a.ruta} className={a.ruta === elegido ? "fila-elegida" : undefined}>
                  <td>
                    <button
                      className="enlace-fila"
                      aria-pressed={a.ruta === elegido}
                      aria-label={t("resultados.elegir", { archivo: nombreDe(a.ruta) })}
                      onClick={() => elegir(a.ruta)}
                    >
                      {nombreDe(a.ruta)}
                    </button>
                  </td>
                  <td>
                    <span className={`nivel nivel-${a.nivel}`}>{t(`nivel.${a.nivel}`)}</span>
                  </td>
                  <td className="numero">{totalHallazgos(a)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {filas.length === 0 && <p className="tenue">{t("resultados.sin_filas")}</p>}
        </div>
        <aside className="detalle" aria-label={t("resultados.detalle")} tabIndex={-1} ref={panel}>
          <DetalleArchivo key={detalle?.ruta} archivo={detalle} />
        </aside>
      </div>
        </>
      )}

      <section aria-labelledby="propuestas-titulo">
        <h2 id="propuestas-titulo">{t("resultados.propuestas")}</h2>
        {/* Los textos de propuestas, nota, sin hallazgos y contacto vienen del motor: una sola fuente para la app y el informe. */}
        {!vacio && !informe.archivos.some((a) => a.categorias.length > 0) && <p className="tenue">{informe.sin_hallazgos}</p>}
        {informe.propuestas.length > 0 && (
          <>
            <ul className="propuestas">
              {informe.propuestas.map((p) => (
                <li key={p.titulo}>
                  <strong>{p.titulo}</strong> {p.texto}
                </li>
              ))}
            </ul>
            <p className="tenue pequeno">{informe.nota_propuestas}</p>
          </>
        )}
      </section>

      <section aria-labelledby="no-analizados-titulo">
        <h2 id="no-analizados-titulo">{t("resultados.no_analizados")}</h2>
        {informe.no_analizados.length === 0 ? (
          <p className="tenue">{t("resultados.no_analizados_vacio")}</p>
        ) : (
          <ul className="no-analizados">
            {informe.no_analizados.map(([ruta, motivo]) => (
              <li key={ruta}>
                <span title={ruta}>{nombreDe(ruta)}</span> — {textoMotivo(motivo)}
              </li>
            ))}
          </ul>
        )}
      </section>

      <section aria-labelledby="sin-texto-titulo">
        <h2 id="sin-texto-titulo">{t("resultados.sin_texto")}</h2>
        {sinTexto.length === 0 ? (
          <p className="tenue">{t("resultados.sin_texto_vacio")}</p>
        ) : (
          <>
            <p className="tenue">{t("resultados.sin_texto_ayuda")}</p>
            <ul className="no-analizados">
              {sinTexto.map(({ ruta, paginas }) => (
                <li key={ruta}>
                  <span title={ruta}>{nombreDe(ruta)}</span> — {t("resultados.sin_texto_fila", { paginas: paginas.join(", ") })}
                </li>
              ))}
            </ul>
          </>
        )}
      </section>

      <Exportar />

      <p className="tenue pequeno contacto">
        <strong>{informe.contacto_titulo}</strong> {informe.contacto_texto}
      </p>
    </section>
  );
}
