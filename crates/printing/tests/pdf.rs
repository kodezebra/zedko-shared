use printing::{A4, Align, Color, Document, Page, Text, text_width, to_pdf};

fn simple() -> Vec<u8> {
    let mut page = Page::a4();
    page.text(18.0, 24.0, 11.0, false, Align::Left, "Nakawa Grocers");
    to_pdf(&Document::new(page))
}

fn text_of(pdf: &[u8]) -> String {
    String::from_utf8_lossy(pdf).into_owned()
}

fn content_streams(pdf: &[u8]) -> Vec<String> {
    text_of(pdf)
        .split("\nstream\n")
        .skip(1)
        .map(|chunk| chunk.split("endstream").next().unwrap().to_owned())
        .collect()
}

fn xref_offsets(pdf: &[u8]) -> Vec<usize> {
    let text = text_of(pdf);
    let start = text.find("xref\n").expect("xref table");
    let mut lines = text[start..].lines();
    lines.next(); // xref
    lines.next(); // 0 <count>
    lines.next(); // the free entry
    lines
        .take_while(|line| !line.starts_with("trailer"))
        .map(|line| line.split_whitespace().next().unwrap().parse().unwrap())
        .collect()
}

#[test]
fn a4_page_has_the_right_media_box() {
    let pdf = simple();
    let text = text_of(&pdf);
    assert!(text.contains("/MediaBox [0 0 595.276 841.890]"), "{text}");
    assert_eq!(A4.width_mm, 210.0);
    assert_eq!(A4.height_mm, 297.0);
}

#[test]
fn pdf_has_catalog_pages_fonts_xref_and_trailer() {
    let text = text_of(&simple());
    assert!(text.starts_with("%PDF-1.4\n"));
    assert!(text.contains("/Type /Catalog /Pages 2 0 R"));
    assert!(text.contains("/Count 1"));
    assert!(text.contains("/BaseFont /Helvetica /Encoding /WinAnsiEncoding"));
    assert!(text.contains("/BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding"));
    assert!(text.contains("trailer\n<< /Size 7 /Root 1 0 R >>"));
    assert!(text.trim_end().ends_with("%%EOF"));
}

#[test]
fn every_xref_offset_points_at_its_object() {
    let pdf = simple();
    for (index, offset) in xref_offsets(&pdf).into_iter().enumerate() {
        let head = String::from_utf8_lossy(&pdf[offset..]);
        assert!(
            head.starts_with(&format!("{} 0 obj\n", index + 1)),
            "object {} at {offset}: {}",
            index + 1,
            head.lines().next().unwrap()
        );
    }
}

#[test]
fn stream_length_matches_the_content() {
    let pdf = simple();
    let text = text_of(&pdf);
    let mut rest = text.as_str();
    let mut checked = 0;
    while let Some(len_at) = rest.find("/Length ") {
        let digits: String = rest[len_at + 8..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let len: usize = digits.parse().unwrap();
        let stream_at = rest.find("\nstream\n").expect("stream after /Length");
        let body_at = stream_at + "\nstream\n".len();
        assert_eq!(&rest[body_at + len..body_at + len + 9], "endstream");
        checked += 1;
        rest = &rest[body_at + len..];
    }
    assert_eq!(checked, 1);
}

#[test]
fn text_is_escaped_for_a_pdf_literal_string() {
    let mut page = Page::a4();
    page.text(20.0, 20.0, 10.0, false, Align::Left, "A (B) \\ C");
    let content = &content_streams(&to_pdf(&Document::new(page)))[0];
    assert!(content.contains("(A \\(B\\) \\\\ C)"), "{content}");
}

#[test]
fn right_alignment_uses_the_same_width_the_caller_can_measure() {
    let mut page = Page::a4();
    page.text(190.0, 20.0, 10.0, false, Align::Right, "12345");
    page.text(190.0, 30.0, 10.0, false, Align::Right, "1");
    let content = &content_streams(&to_pdf(&Document::new(page)))[0];

    let xs: Vec<f64> = content
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .map(|tokens| {
            let at = tokens.iter().position(|t| *t == "Tm").unwrap();
            tokens[at - 2].parse().unwrap()
        })
        .collect();
    assert!(xs[0] < xs[1], "wide text must start further left: {xs:?}");
    // `Tm` carries points, not millimetres.
    assert!(
        xs[0] > 170.0 * printing::MM_TO_PT && xs[1] < 190.0 * printing::MM_TO_PT,
        "{xs:?}"
    );

    let expected = 190.0 * printing::MM_TO_PT - text_width("12345", 10.0, false);
    assert!(
        (xs[0] - expected).abs() < 0.002,
        "{} vs {}",
        xs[0],
        expected
    );
}

#[test]
fn colors_and_fills_reach_the_content_stream() {
    let mut page = Page::a4();
    page.push(Text {
        x_mm: 20.0,
        y_mm: 20.0,
        size_pt: 10.0,
        bold: false,
        align: Align::Left,
        text: "Accent".to_owned(),
        color: Color::hex(0x11_22_33),
    });
    page.rule_colored(15.0, 30.0, 195.0, 30.0, Color::hex(0xaa_bb_cc));
    page.rect_filled(15.0, 40.0, 180.0, 20.0, Color::hex(0xee_ee_ee));
    let content = &content_streams(&to_pdf(&Document::new(page)))[0];

    assert!(content.contains("0.067 0.133 0.200 rg"), "{content}");
    assert!(content.contains("0.667 0.733 0.800 RG"), "{content}");
    assert!(content.contains("0.933 0.933 0.933 rg"), "{content}");
    assert!(content.contains("re f"), "{content}");
}

#[test]
fn unsupported_characters_degrade_to_a_question_mark() {
    let mut page = Page::a4();
    page.text(20.0, 20.0, 10.0, false, Align::Left, "caf\u{e9} \u{1f600}");
    let content = &content_streams(&to_pdf(&Document::new(page)))[0];
    assert!(content.contains("(caf\\351 ?)"), "{content}");
}

#[test]
fn a_second_page_gets_its_own_content_stream() {
    let mut document = Document::new(Page::a4());
    document.push(Page::a4());
    let pdf = document.to_pdf();
    let text = text_of(&pdf);
    assert!(text.contains("/Count 2"));
    assert_eq!(content_streams(&pdf).len(), 2);
    assert_eq!(xref_offsets(&pdf).len(), 8);
}

#[test]
fn bold_is_wider_than_regular_and_digits_are_uniform() {
    assert!(text_width("www", 12.0, true) > text_width("www", 12.0, false));
    assert_eq!(
        text_width("111", 10.0, false),
        text_width("888", 10.0, false)
    );
    assert!(text_width("iii", 10.0, false) < text_width("mmm", 10.0, false));
}
