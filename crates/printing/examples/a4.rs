//! Write a one-page A4 sample. Handy for checking output with `pdfinfo`,
//! `pdftotext` or `pdftoppm` without sending anything to a printer.
//!
//!     cargo run --offline -p printing --example a4 -- /tmp/opencode/a4.pdf

use std::io;

use printing::{Align, Color, Document, Page, Text, to_pdf};

fn main() -> io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/opencode/a4-sample.pdf".to_owned());

    let mut page = Page::a4();
    page.rect_filled(15.0, 14.0, 180.0, 1.2, Color::hex(0x0f_76_6e));
    page.push(Text {
        x_mm: 105.0,
        y_mm: 24.0,
        size_pt: 18.0,
        bold: true,
        align: Align::Center,
        text: "Nakawa Grocers".to_owned(),
        color: Color::hex(0x11_18_27),
    });
    page.text(
        105.0,
        32.0,
        10.0,
        false,
        Align::Center,
        "12 Main Rd, Kampala",
    );
    page.text(105.0, 39.0, 10.0, false, Align::Center, "Tel: 0700 123 456");
    page.rule(15.0, 48.0, 195.0, 48.0);
    page.text(
        15.0,
        58.0,
        10.0,
        false,
        Align::Left,
        "Receipt #18CA-20261102-042",
    );
    page.text(195.0, 58.0, 10.0, false, Align::Right, "2 Nov 2026");
    page.text(15.0, 72.0, 10.0, false, Align::Left, "2 x Sugar 500 g");
    page.text(195.0, 72.0, 10.0, false, Align::Right, "6,700");
    page.rule(15.0, 80.0, 195.0, 80.0);
    page.text(195.0, 90.0, 12.0, true, Align::Right, "Total (UGX)  14,750");
    page.rect(15.0, 110.0, 180.0, 24.0);
    page.text(105.0, 120.0, 11.0, true, Align::Center, "CREDIT SALE");
    page.text(
        105.0,
        128.0,
        10.0,
        false,
        Align::Center,
        "Balance due  12,000",
    );
    page.text(105.0, 280.0, 9.0, false, Align::Center, "Thank you.");

    std::fs::write(path, to_pdf(&Document::new(page)))
}
