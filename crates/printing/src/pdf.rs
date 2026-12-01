//! The small PDF writer behind [`crate::Document`].
//!
//! PDF 1.4, one content stream per page, two shared Type 1 fonts. No external
//! crate and no unsafe: an A4 receipt is a few hundred bytes of text operators,
//! and a dependency would buy less than the certainty that the offline build
//! still works.
//!
//! Object layout: 1 catalog, 2 pages tree, 3 regular font, 4 bold font, then
//! `5 + 2n` for each page and `6 + 2n` for its content stream.

use crate::{Align, Color, Document, MM_TO_PT, Op, Page};

/// Helvetica advance widths, in 1/1000 em, indexed by `byte - 32`. The same
/// table drives both text measurement and right alignment, so a column lines up
/// on paper the way the product calculated it.
const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, // !"#$%&'()
    389, 584, 278, 333, 278, 278, 556, 556, 556, 556, // *+,-./0123
    556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, // 456789:;<=>
    556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, // ?@ABCDEFGH
    278, 500, 667, 556, 833, 722, 778, 667, 778, 722, // IJKLMNOPQR
    667, 611, 722, 667, 944, 667, 667, 611, 278, 278, // STUVWXYZ[\
    278, 469, 556, 333, 556, 556, 500, 556, 556, 278, // ]^_`abcdefg
    556, 556, 222, 222, 500, 222, 833, 556, 556, 556, // hijklmnopq
    556, 333, 500, 278, 556, 500, 722, 500, 500, 500, // rstuvwxyz{
    334, 260, 334, 584, // |}~
];

const HELVETICA_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, // !"#$%&'()
    389, 584, 278, 333, 278, 278, 556, 556, 556, 556, // *+,-./0123
    556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, // 456789:;<=>
    611, 975, 722, 722, 722, 722, 667, 611, 778, 722, // ?@ABCDEFGH
    278, 556, 722, 611, 833, 722, 778, 667, 778, 722, // IJKLMNOPQR
    667, 611, 722, 667, 944, 667, 667, 611, 333, 278, // STUVWXYZ[\
    333, 584, 556, 333, 556, 611, 556, 611, 556, 333, // ]^_`abcdefg
    611, 611, 278, 278, 556, 278, 889, 611, 611, 611, // hijklmnopq
    611, 389, 556, 333, 611, 556, 778, 556, 556, 500, // rstuvwxyz{
    389, 280, 389, 584, // |}~
];

fn advance(byte: u8, bold: bool) -> u16 {
    let table = if bold { &HELVETICA_BOLD } else { &HELVETICA };
    if (0x20..=0x7e).contains(&byte) {
        table[(byte - 0x20) as usize]
    } else if (0xa0..=0xff).contains(&byte) {
        // WinAnsi agrees with Latin-1 here. The exact accented width is not in
        // the ASCII table; a conservative default keeps columns from colliding.
        table[(b'?' - 0x20) as usize]
    } else {
        table[(b'?' - 0x20) as usize]
    }
}

pub fn text_width(text: &str, size_pt: f64, bold: bool) -> f64 {
    let units: u32 = text
        .chars()
        .map(|ch| match ch as u32 {
            0x20..=0xff => advance(ch as u8, bold) as u32,
            _ => advance(b'?', bold) as u32,
        })
        .sum();
    units as f64 * size_pt / 1000.0
}

/// Escape a string for a PDF literal string. Bytes WinAnsi cannot represent
/// become `?`; bytes it can are written as octal so the output stays ASCII.
fn literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            ch if (ch as u32) <= 0x1f || (0x7f..=0xff).contains(&(ch as u32)) => {
                out.push_str(&format!("\\{:03o}", ch as u32));
            }
            ch if (ch as u32) <= 0x7e => out.push(ch),
            _ => out.push('?'),
        }
    }
    out
}

fn num(mm: f64) -> String {
    format!("{:.3}", mm * MM_TO_PT)
}

fn pt(points: f64) -> String {
    format!("{:.3}", points)
}

fn rgb(color: Color) -> String {
    format!(
        "{:.3} {:.3} {:.3}",
        color.r as f64 / 255.0,
        color.g as f64 / 255.0,
        color.b as f64 / 255.0
    )
}

fn content(page: &Page) -> Vec<u8> {
    let mut out = String::new();
    for op in &page.ops {
        match op {
            Op::Text(text) => {
                let width_mm = text_width(&text.text, text.size_pt, text.bold) / MM_TO_PT;
                let x_mm = match text.align {
                    Align::Left => text.x_mm,
                    Align::Center => text.x_mm - width_mm / 2.0,
                    Align::Right => text.x_mm - width_mm,
                };
                let y_from_bottom = page.size.height_mm - text.y_mm;
                let font = if text.bold { "F2" } else { "F1" };
                out.push_str(&format!(
                    "q {} rg BT /{font} {} Tf 1 0 0 1 {} {} Tm ({}) Tj ET Q\n",
                    rgb(text.color),
                    pt(text.size_pt),
                    num(x_mm),
                    num(y_from_bottom),
                    literal(&text.text),
                ));
            }
            Op::Rule(rule) => {
                out.push_str(&format!(
                    "q {} w {} RG {} {} m {} {} l S Q\n",
                    pt(rule.width_pt),
                    rgb(rule.color),
                    num(rule.x1_mm),
                    num(page.size.height_mm - rule.y1_mm),
                    num(rule.x2_mm),
                    num(page.size.height_mm - rule.y2_mm),
                ));
            }
            Op::Rect(rect) => {
                let mut command = format!("q {} w ", pt(rect.width_pt));
                if let Some(fill) = rect.fill {
                    command.push_str(&format!("{} rg ", rgb(fill)));
                }
                if let Some(stroke) = rect.stroke {
                    command.push_str(&format!("{} RG ", rgb(stroke)));
                }
                command.push_str(&format!(
                    "{} {} {} {} re",
                    num(rect.x_mm),
                    num(page.size.height_mm - rect.y_mm - rect.height_mm),
                    num(rect.width_mm),
                    num(rect.height_mm),
                ));
                if rect.fill.is_some() {
                    command.push_str(" f");
                }
                if rect.stroke.is_some() {
                    command.push_str(" S");
                }
                out.push_str(&command);
                out.push_str(" Q\n");
            }
        }
    }
    out.into_bytes()
}

/// Build the objects first, then the xref: offsets are known only once the
/// earlier objects have been laid out.
pub fn write(document: &Document) -> Vec<u8> {
    let pages = document.pages();
    let mut objects: Vec<Vec<u8>> = Vec::with_capacity(4 + pages.len() * 2);

    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());

    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .into_bytes(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );

    for (i, page) in pages.iter().enumerate() {
        let content_id = 6 + i * 2;
        let stream = content(page);
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] \
                 /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>",
                page.size.width_pt(),
                page.size.height_pt()
            )
            .into_bytes(),
        );
        let mut body = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
        body.extend_from_slice(&stream);
        body.extend_from_slice(b"endstream");
        objects.push(body);
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }

    let xref_at = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}
