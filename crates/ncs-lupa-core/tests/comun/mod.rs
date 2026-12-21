// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
//! Utilidades compartidas por las pruebas (datos siempre ficticios).
#![allow(dead_code)]

use ncs_lupa_core::modelo::{Fragmento, Ubicacion};

/// Dígito verificador por módulo 11.
pub fn dv(cuerpo: u32) -> char {
    let mut suma = 0;
    let mut factor = 2;
    let mut n = cuerpo;
    while n > 0 {
        suma += (n % 10) * factor;
        factor = if factor == 7 { 2 } else { factor + 1 };
        n /= 10;
    }
    match 11 - (suma % 11) {
        11 => '0',
        10 => 'K',
        d => char::from_digit(d, 10).unwrap(),
    }
}

/// RUT con DV válido y formato `12.345.678-5`.
pub fn rut_valido(cuerpo: u32) -> String {
    let s = cuerpo.to_string();
    let mut con_puntos = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            con_puntos.push('.');
        }
        con_puntos.push(c);
    }
    format!("{con_puntos}-{}", dv(cuerpo))
}

pub fn fr(texto: &str) -> Fragmento {
    Fragmento { ubicacion: Ubicacion::Parrafo(1), texto: texto.to_string() }
}

// ---------- Generadores de archivos de prueba (todo ficticio) ----------

use std::io::Write;

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn zip_de(entradas: &[(&str, String)]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let op = zip::write::SimpleFileOptions::default();
    for (nombre, contenido) in entradas {
        w.start_file(*nombre, op).unwrap();
        w.write_all(contenido.as_bytes()).unwrap();
    }
    w.finish().unwrap().into_inner()
}

/// DOCX con un párrafo por elemento de `parrafos`.
pub fn docx(parrafos: &[&str]) -> Vec<u8> {
    docx_con_tabla(parrafos, &[])
}

/// DOCX con párrafos y, a continuación, una tabla (`filas` de celdas).
pub fn docx_con_tabla(parrafos: &[&str], filas: &[&[&str]]) -> Vec<u8> {
    let mut cuerpo = String::new();
    for p in parrafos {
        cuerpo.push_str(&format!("<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", xml_esc(p)));
    }
    if !filas.is_empty() {
        cuerpo.push_str("<w:tbl>");
        for f in filas {
            cuerpo.push_str("<w:tr>");
            for c in *f {
                cuerpo.push_str(&format!("<w:tc><w:p><w:r><w:t>{}</w:t></w:r></w:p></w:tc>", xml_esc(c)));
            }
            cuerpo.push_str("</w:tr>");
        }
        cuerpo.push_str("</w:tbl>");
    }
    let doc = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{cuerpo}</w:body></w:document>"
    );
    let tipos = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>".to_string();
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>".to_string();
    zip_de(&[("[Content_Types].xml", tipos), ("_rels/.rels", rels), ("word/document.xml", doc)])
}

/// XLSX de una hoja «Hoja1».
pub fn xlsx(filas: &[&[&str]]) -> Vec<u8> {
    xlsx_hojas(&[("Hoja1", filas)])
}

pub fn xlsx_hojas(hojas: &[(&str, &[&[&str]])]) -> Vec<u8> {
    let mut libro = rust_xlsxwriter::Workbook::new();
    for (nombre, filas) in hojas {
        let h = libro.add_worksheet();
        h.set_name(nombre).unwrap();
        for (i, f) in filas.iter().enumerate() {
            for (j, c) in f.iter().enumerate() {
                if !c.is_empty() {
                    h.write_string_only(i as u32, j as u16, c).unwrap();
                }
            }
        }
    }
    libro.save_to_buffer().unwrap()
}

/// ODS con una o más hojas.
pub fn ods(hojas: &[(&str, &[&[&str]])]) -> Vec<u8> {
    let mut tablas = String::new();
    for (nombre, filas) in hojas {
        tablas.push_str(&format!("<table:table table:name=\"{}\">", xml_esc(nombre)));
        for f in *filas {
            tablas.push_str("<table:table-row>");
            for c in *f {
                if c.is_empty() {
                    tablas.push_str("<table:table-cell/>");
                } else {
                    tablas.push_str(&format!(
                        "<table:table-cell office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>",
                        xml_esc(c)
                    ));
                }
            }
            tablas.push_str("</table:table-row>");
        }
        tablas.push_str("</table:table>");
    }
    let contenido = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.2\"><office:body><office:spreadsheet>{tablas}</office:spreadsheet></office:body></office:document-content>"
    );
    let manifiesto = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.spreadsheet\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>".to_string();
    // `mimetype` va primero y sin comprimir, como exige el formato.
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let sin = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    w.start_file("mimetype", sin).unwrap();
    w.write_all(b"application/vnd.oasis.opendocument.spreadsheet").unwrap();
    let op = zip::write::SimpleFileOptions::default();
    w.start_file("content.xml", op).unwrap();
    w.write_all(contenido.as_bytes()).unwrap();
    w.start_file("META-INF/manifest.xml", op).unwrap();
    w.write_all(manifiesto.as_bytes()).unwrap();
    w.finish().unwrap().into_inner()
}

fn cadena_pdf(texto: &str) -> Vec<u8> {
    let mut out = vec![b'('];
    for c in texto.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push(b'\\');
                out.push(c as u8);
            }
            c if (c as u32) < 0x80 => out.push(c as u8),
            c if (0xA0..=0xFF).contains(&(c as u32)) => out.push(c as u32 as u8),
            _ => out.push(b'?'),
        }
    }
    out.push(b')');
    out
}

/// PDF con una página por elemento. Un elemento vacío produce una página con solo una imagen (sin texto).
pub fn pdf(paginas: &[&str]) -> Vec<u8> {
    let n = paginas.len();
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
    let mut objs: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Count {n} /Kids [{}] >>", kids.join(" ")).into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
    ];
    for (i, texto) in paginas.iter().enumerate() {
        objs.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                5 + 2 * i
            )
            .into_bytes(),
        );
        let mut flujo = Vec::new();
        if texto.is_empty() {
            flujo.extend_from_slice(b"q 100 0 0 100 72 700 cm BI /W 2 /H 2 /CS /G /BPC 8 ID \x00\x80\x80\xFF EI Q");
        } else {
            flujo.extend_from_slice(b"BT /F1 24 Tf 72 720 Td ");
            flujo.extend_from_slice(&cadena_pdf(texto));
            flujo.extend_from_slice(b" Tj ET");
        }
        let mut obj = format!("<< /Length {} >>\nstream\n", flujo.len()).into_bytes();
        obj.extend_from_slice(&flujo);
        obj.extend_from_slice(b"\nendstream");
        objs.push(obj);
    }
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, cuerpo) in objs.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(cuerpo);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        pdf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes(),
    );
    pdf
}

/// PDF cifrado con AES-256 y contraseña de apertura (opciones de escritura de `mupdf`).
pub fn pdf_con_clave(paginas: &[&str], clave: &str) -> Vec<u8> {
    use mupdf::pdf::{Encryption, PdfDocument, PdfWriteOptions};
    let doc = PdfDocument::from_bytes(&pdf(paginas)).expect("fixture");
    let mut op = PdfWriteOptions::default();
    op.set_encryption(Encryption::Aes256).set_user_password(clave).set_owner_password("propietario");
    let mut salida = Vec::new();
    doc.write_to_with_options(&mut salida, op).expect("cifrar");
    salida
}

/// Escribe `bytes` en una carpeta temporal (vive mientras viva el `TempDir` devuelto).
pub fn tmp(nombre: &str, bytes: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let r = d.path().join(nombre);
    std::fs::write(&r, bytes).unwrap();
    (d, r)
}

/// ZIP con una entrada `nombre` de `mb` MB de ceros (muy compresible, pocos KB en disco).
pub fn zip_bomba(nombre: &str, mb: usize) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    w.start_file(nombre, zip::write::SimpleFileOptions::default()).unwrap();
    let trozo = vec![0u8; 1024 * 1024];
    for _ in 0..mb {
        w.write_all(&trozo).unwrap();
    }
    w.finish().unwrap().into_inner()
}

/// XLSX con una fecha real (1985-04-03) con formato de fecha en la columna B.
pub fn xlsx_con_fecha() -> Vec<u8> {
    let mut libro = rust_xlsxwriter::Workbook::new();
    let h = libro.add_worksheet();
    h.write_string_only(0, 0, "Nombre").unwrap();
    h.write_string_only(0, 1, "Fecha de nacimiento").unwrap();
    h.write_string_only(1, 0, "Ana Soto").unwrap();
    let f = rust_xlsxwriter::Format::new().set_num_format("dd/mm/yyyy");
    // Serial de Excel (época 1900) de 1985-04-03.
    h.write_number(1, 1, 31140, &f).unwrap();
    libro.save_to_buffer().unwrap()
}
