// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Propuestas de mejora del informe: cada una aparece solo si se cumple su condición.
//! Los textos viven aquí (única fuente) y los usan el informe HTML/PDF y la pantalla de resultados.

use crate::modelo::{Categoria, Informe, Nivel};
use serde::Serialize;

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Propuesta {
    pub titulo: &'static str,
    pub texto: &'static str,
}

/// Nota al final de la sección, siempre que haya al menos una propuesta.
pub const NOTA_PROPUESTAS: &str = "Estas propuestas son orientativas: se basan solo en lo que NCS Lupa detectó de forma automática y no reemplazan una revisión de sus procesos ni constituyen una evaluación de cumplimiento normativo. Las referencias son a la Ley 19.628 modificada por la Ley 21.719, cuyas modificaciones rigen desde el 15 de octubre de 2027.";

/// Cierre de contacto: título en negrita y cuerpo.
pub const CONTACTO_TITULO: &str = "¿Necesita ir más allá?";
pub const CONTACTO_TEXTO: &str = "NCS Consulting realiza diagnósticos y auditorías técnicas de protección de datos personales en sus sistemas y procesos. Escríbanos a contacto@ncsconsulting.cl o visite www.ncsconsulting.cl.";

/// Texto de la sección cuando ningún archivo tiene hallazgos.
pub const SIN_HALLAZGOS: &str = "NCS Lupa no detectó datos personales en los archivos analizados. Puede haber datos que no reconoce (por ejemplo, en imágenes escaneadas o con formatos poco comunes). Si agrega documentos nuevos, vuelva a analizarlos.";

/// Categorías del art. 16 para la propuesta 4. Distinta de `riesgo::SENSIBLES` a propósito: esa incluye
/// «situación socioeconómica» (sube el nivel de riesgo), que tiene régimen propio y no debe disparar el texto de datos sensibles.
const SENSIBLES_ART16: [Categoria; 7] = [
    Categoria::Salud,
    Categoria::Biometrico,
    Categoria::OrigenEtnico,
    Categoria::VidaSexual,
    Categoria::Sindical,
    Categoria::Politica,
    Categoria::Religion,
];

/// Desde cuántos RUT distintos en un archivo se propone seudonimizar.
const UMBRAL_RUT: u64 = 50;

const P1: Propuesta = Propuesta { titulo: "Arme su inventario de datos.", texto: "Use este informe como punto de partida para registrar qué datos personales tiene, dónde están, para qué los usa y quién accede a ellos." };
const P2: Propuesta = Propuesta { titulo: "Revise primero los archivos de nivel alto.", texto: "Confirme si todavía los necesita. La Ley 19.628 (art. 3 c) permite conservar datos personales solo mientras sean necesarios para sus fines; lo que ya no tenga una finalidad vigente, y que ninguna norma le exija conservar, conviene eliminarlo de forma segura, incluidas copias y respaldos." };
const P3: Propuesta = Propuesta { titulo: "Limite el acceso.", texto: "Deje los archivos de nivel alto y medio en carpetas a las que solo entren las personas que los necesitan para su trabajo." };
const P4: Propuesta = Propuesta { titulo: "Proteja de forma reforzada los posibles datos sensibles.", texto: "Se detectaron por palabras clave: una coincidencia es un indicio que usted debe revisar, no una conclusión sobre una persona. Si realmente son datos sensibles, la Ley 19.628 (art. 16) los trata de forma especial: por regla general exige el consentimiento expreso del titular, con excepciones que la propia ley enumera. Revise con qué fundamento los trata, restrinja su acceso y considere cifrarlos." };
const P5: Propuesta = Propuesta { titulo: "Cuide los posibles datos de niños, niñas y adolescentes.", texto: "La Ley 19.628 (art. 16 quáter) exige tratarlos atendiendo al interés superior del niño, niña o adolescente y a su autonomía progresiva; en general, los de menores de 14 años requieren el consentimiento de sus padres o representantes. Revise que sea necesario tenerlos y quién puede verlos." };
const P6: Propuesta = Propuesta { titulo: "No guarde datos financieros completos en documentos sueltos.", texto: "Enmascare los números de tarjetas y cuentas, o muévalos a un sistema con control de acceso." };
const P7: Propuesta = Propuesta { titulo: "Reduzca la identificación en las planillas grandes.", texto: "Cuando un análisis no necesite saber quién es cada persona, reemplace el RUT por un código interno y guarde por separado, con acceso restringido, la tabla que lo relaciona con la persona (seudonimización, art. 2 l de la Ley 19.628). Los datos seudonimizados siguen siendo datos personales." };
const P8: Propuesta = Propuesta { titulo: "Verifique el origen y el uso de sus listas de contacto.", texto: "Según la Ley 19.628 (art. 3), los datos se recolectan con fines específicos e informados, solo se usan para esos fines (o para fines compatibles) y deben limitarse a lo necesario. Si no puede indicar para qué los recogió ni informó a las personas, conviene depurar la lista." };
const P9: Propuesta = Propuesta { titulo: "Revise a mano lo que NCS Lupa no pudo leer.", texto: "Los archivos protegidos o ilegibles y las páginas escaneadas pueden contener datos personales que este informe no muestra." };

/// El texto «sin hallazgos» solo se muestra si se analizó algo; con cero archivos analizados podría leerse como un resultado limpio.
pub fn muestra_sin_hallazgos(inf: &Informe) -> bool {
    !inf.archivos.is_empty() && inf.archivos.iter().all(|a| a.categorias.is_empty())
}

/// Propuestas que corresponden al informe, en orden fijo.
pub fn propuestas(inf: &Informe) -> Vec<Propuesta> {
    let hay_cat = |f: &dyn Fn(Categoria) -> bool| inf.archivos.iter().any(|a| a.categorias.iter().any(|c| f(c.categoria)));
    let alto = inf.archivos.iter().any(|a| a.nivel == Nivel::Alto);
    let medio = inf.archivos.iter().any(|a| a.nivel == Nivel::Medio);
    // El resumen agrupa por (categoría, confianza): se suman los RUT distintos del archivo, igual que en `riesgo`.
    let grande = inf.archivos.iter().any(|a| {
        a.categorias.iter().filter(|c| c.categoria == Categoria::Rut).map(|c| c.distintos).sum::<u64>() >= UMBRAL_RUT
    });
    let sin_leer = !inf.no_analizados.is_empty() || inf.archivos.iter().any(|a| !a.paginas_sin_texto.is_empty());

    let condiciones = [
        (inf.archivos.iter().any(|a| !a.categorias.is_empty()), P1),
        (alto, P2),
        (alto || medio, P3),
        (hay_cat(&|c| SENSIBLES_ART16.contains(&c)), P4),
        (hay_cat(&|c| c == Categoria::Nna), P5),
        (hay_cat(&|c| matches!(c, Categoria::Tarjeta | Categoria::CuentaBancaria)), P6),
        (grande, P7),
        (hay_cat(&|c| matches!(c, Categoria::Correo | Categoria::Telefono)), P8),
        (sin_leer, P9),
    ];
    condiciones.into_iter().filter(|(ok, _)| *ok).map(|(_, p)| p).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::modelo::{Confianza, ResultadoArchivo, ResumenCategoria};

    fn cat(c: Categoria, distintos: u64) -> ResumenCategoria {
        ResumenCategoria { categoria: c, confianza: Confianza::Alta, cantidad: distintos.max(1), distintos, ejemplos: vec![] }
    }
    fn arch(nivel: Nivel, cats: Vec<ResumenCategoria>, sin_texto: Vec<u32>) -> ResultadoArchivo {
        ResultadoArchivo { ruta: "/r/a.txt".into(), nivel, regla: String::new(), categorias: cats, paginas_sin_texto: sin_texto }
    }
    fn inf(archivos: Vec<ResultadoArchivo>) -> Informe {
        Informe { version: "0".into(), fecha: "f".into(), archivos, no_analizados: vec![], otros_archivos: 0 }
    }
    fn titulos(i: &Informe) -> Vec<&'static str> {
        propuestas(i).iter().map(|p| p.titulo).collect()
    }

    #[test]
    fn sin_hallazgos_no_hay_propuestas() {
        assert!(propuestas(&inf(vec![])).is_empty());
        assert!(propuestas(&inf(vec![arch(Nivel::SinHallazgos, vec![], vec![])])).is_empty());
    }

    #[test]
    fn inventario_con_cualquier_hallazgo() {
        let i = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Nombre, 1)], vec![])]);
        assert_eq!(propuestas(&i), vec![P1]);
    }

    #[test]
    fn niveles_alto_y_medio() {
        let alto = inf(vec![arch(Nivel::Alto, vec![cat(Categoria::Nombre, 1)], vec![])]);
        assert_eq!(propuestas(&alto), vec![P1, P2, P3]);
        let medio = inf(vec![arch(Nivel::Medio, vec![cat(Categoria::Nombre, 1)], vec![])]);
        assert_eq!(propuestas(&medio), vec![P1, P3]);
    }

    #[test]
    fn sensibles_si_y_socioeconomico_no() {
        for c in SENSIBLES_ART16 {
            let i = inf(vec![arch(Nivel::Bajo, vec![cat(c, 1)], vec![])]);
            assert!(propuestas(&i).contains(&P4), "{c:?}");
        }
        let i = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Socioeconomico, 1)], vec![])]);
        assert!(!propuestas(&i).contains(&P4));
    }

    #[test]
    fn nna() {
        let i = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Nna, 1)], vec![])]);
        assert_eq!(propuestas(&i), vec![P1, P5]);
        let n = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Nombre, 1)], vec![])]);
        assert!(!propuestas(&n).contains(&P5));
    }

    #[test]
    fn financieros() {
        for c in [Categoria::Tarjeta, Categoria::CuentaBancaria] {
            let i = inf(vec![arch(Nivel::Bajo, vec![cat(c, 1)], vec![])]);
            assert!(propuestas(&i).contains(&P6));
        }
        let n = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Rut, 1)], vec![])]);
        assert!(!propuestas(&n).contains(&P6));
    }

    #[test]
    fn rut_masivos_umbral_50_en_un_archivo() {
        let justo = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Rut, 50)], vec![])]);
        assert!(propuestas(&justo).contains(&P7));
        let menos = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Rut, 49)], vec![])]);
        assert!(!propuestas(&menos).contains(&P7));
        // 30 + 30 en dos archivos no suman: la condición es por archivo.
        let dos = inf(vec![
            arch(Nivel::Bajo, vec![cat(Categoria::Rut, 30)], vec![]),
            arch(Nivel::Bajo, vec![cat(Categoria::Rut, 30)], vec![]),
        ]);
        assert!(!propuestas(&dos).contains(&P7));
        // 50 distintos de otra categoría no cuentan.
        let otra = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Telefono, 80)], vec![])]);
        assert!(!propuestas(&otra).contains(&P7));
    }

    #[test]
    fn rut_masivos_suma_las_confianzas_del_archivo() {
        let mut media = cat(Categoria::Rut, 25);
        media.confianza = Confianza::Media;
        let i = inf(vec![arch(Nivel::Alto, vec![cat(Categoria::Rut, 30), media], vec![])]);
        assert!(propuestas(&i).contains(&P7));
    }

    #[test]
    fn contacto() {
        for c in [Categoria::Correo, Categoria::Telefono] {
            let i = inf(vec![arch(Nivel::Bajo, vec![cat(c, 1)], vec![])]);
            assert!(propuestas(&i).contains(&P8));
        }
        let n = inf(vec![arch(Nivel::Bajo, vec![cat(Categoria::Direccion, 1)], vec![])]);
        assert!(!propuestas(&n).contains(&P8));
    }

    #[test]
    fn no_leido_solo_o_con_hallazgos() {
        let mut i = inf(vec![]);
        i.no_analizados.push(("/r/x.pdf".into(), crate::modelo::Motivo::Protegido));
        assert_eq!(propuestas(&i), vec![P9]);
        let p = inf(vec![arch(Nivel::SinHallazgos, vec![], vec![2])]);
        assert_eq!(propuestas(&p), vec![P9]);
        let n = inf(vec![arch(Nivel::SinHallazgos, vec![], vec![])]);
        assert!(!propuestas(&n).contains(&P9));
    }

    #[test]
    fn nada_analizado_solo_propuesta_9_si_corresponde() {
        assert!(propuestas(&inf(vec![])).is_empty());
        assert!(!muestra_sin_hallazgos(&inf(vec![])));
        let mut i = inf(vec![]);
        i.no_analizados.push(("/r/x.pdf".into(), crate::modelo::Motivo::Protegido));
        assert_eq!(propuestas(&i), vec![P9]);
        assert!(!muestra_sin_hallazgos(&i));
        assert!(muestra_sin_hallazgos(&inf(vec![arch(Nivel::SinHallazgos, vec![], vec![])])));
    }

    #[test]
    fn orden_fijo_con_todo() {
        let i = {
            let mut i = inf(vec![arch(
                Nivel::Alto,
                vec![
                    cat(Categoria::Rut, 60),
                    cat(Categoria::Salud, 1),
                    cat(Categoria::Nna, 1),
                    cat(Categoria::Tarjeta, 1),
                    cat(Categoria::Correo, 1),
                ],
                vec![1],
            )]);
            i.no_analizados.push(("/r/x.pdf".into(), crate::modelo::Motivo::Protegido));
            i
        };
        let esperado: Vec<_> = [P1, P2, P3, P4, P5, P6, P7, P8, P9].iter().map(|p| p.titulo).collect();
        assert_eq!(titulos(&i), esperado);
    }
}
