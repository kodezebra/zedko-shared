//! Page geometry and PDF writing, with no renderer, no product domain and no
//! dependencies.
//!
//! The crate answers one question: how does a list of positioned marks become a
//! PDF file? It deliberately does not answer *what* those marks say. A receipt
//! belongs to the till, a report belongs to the school app; both can build
//! [`Op`]s from their own data and hand a [`Document`] here.
//!
//! Coordinates are millimetres from the **top-left** of the page, which is how
//! a person reads a page. The writer flips the y axis into PDF's bottom-left
//! space at the last step. Text `x` is the anchor named by [`Align`]: the left
//! edge, the centre, or the right edge of the shown string.
//!
//! Fonts are the built-in Type 1 Helvetica pair. That keeps the writer small and
//! the output self-contained, but it also means text is limited to WinAnsi:
//! characters outside that range become `?`. An app needing a wider script must
//! embed a font, which is a separate, deliberate change to this crate.

mod pdf;

/// Points per millimetre. PDF measures in points (1/72 inch).
pub const MM_TO_PT: f64 = 72.0 / 25.4;

/// An sRGB colour, expressed in the same plain numbers as `ui-kit`'s `Rgb`.
/// Converting between them is a one-line copy at the product edge; this crate
/// deliberately has no dependency on a UI toolkit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const WHITE: Self = Self::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn hex(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as u8,
            g: ((value >> 8) & 0xff) as u8,
            b: (value & 0xff) as u8,
        }
    }
}

/// The neutral hairline used by the plain `rule()` and `rect()` helpers.
pub const RULE: Color = Color::hex(0x8a_8f_98);

/// ISO A4, portrait.
pub const A4: PaperSize = PaperSize {
    width_mm: 210.0,
    height_mm: 297.0,
};

/// A page size in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperSize {
    pub width_mm: f64,
    pub height_mm: f64,
}

impl PaperSize {
    pub fn width_pt(self) -> f64 {
        self.width_mm * MM_TO_PT
    }

    pub fn height_pt(self) -> f64 {
        self.height_mm * MM_TO_PT
    }
}

/// What a text `x` means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// `x` is the left edge of the text.
    Left,
    /// `x` is the middle of the text.
    Center,
    /// `x` is the right edge of the text.
    Right,
}

/// One shown string.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub x_mm: f64,
    /// Baseline, measured down from the top of the page.
    pub y_mm: f64,
    pub size_pt: f64,
    pub bold: bool,
    pub align: Align,
    pub text: String,
    pub color: Color,
}

/// A hairline between two points.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub x1_mm: f64,
    pub y1_mm: f64,
    pub x2_mm: f64,
    pub y2_mm: f64,
    pub width_pt: f64,
    pub color: Color,
}

/// A rectangle, with an optional fill and an optional outline. A tinted panel
/// behind a total or a credit block is a filled rectangle.
#[derive(Clone, Debug, PartialEq)]
pub struct Rect {
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub width_pt: f64,
    pub fill: Option<Color>,
    pub stroke: Option<Color>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Text(Text),
    Rule(Rule),
    Rect(Rect),
}

impl From<Text> for Op {
    fn from(value: Text) -> Self {
        Self::Text(value)
    }
}

impl From<Rule> for Op {
    fn from(value: Rule) -> Self {
        Self::Rule(value)
    }
}

impl From<Rect> for Op {
    fn from(value: Rect) -> Self {
        Self::Rect(value)
    }
}

/// One page: a paper size and the marks in the order they are drawn.
#[derive(Clone, Debug)]
pub struct Page {
    pub size: PaperSize,
    pub ops: Vec<Op>,
}

impl Page {
    pub fn new(size: PaperSize) -> Self {
        Self {
            size,
            ops: Vec::new(),
        }
    }

    pub fn a4() -> Self {
        Self::new(A4)
    }

    /// Add any mark. The struct forms carry the full styling — colour, weight,
    /// fill — without growing the short helpers into eight-argument calls.
    pub fn push(&mut self, op: impl Into<Op>) -> &mut Self {
        self.ops.push(op.into());
        self
    }

    pub fn text(
        &mut self,
        x_mm: f64,
        y_mm: f64,
        size_pt: f64,
        bold: bool,
        align: Align,
        text: &str,
    ) -> &mut Self {
        self.push(Text {
            x_mm,
            y_mm,
            size_pt,
            bold,
            align,
            text: text.to_owned(),
            color: Color::BLACK,
        })
    }

    pub fn rule(&mut self, x1_mm: f64, y1_mm: f64, x2_mm: f64, y2_mm: f64) -> &mut Self {
        self.rule_colored(x1_mm, y1_mm, x2_mm, y2_mm, RULE)
    }

    pub fn rule_colored(
        &mut self,
        x1_mm: f64,
        y1_mm: f64,
        x2_mm: f64,
        y2_mm: f64,
        color: Color,
    ) -> &mut Self {
        self.ops.push(Op::Rule(Rule {
            x1_mm,
            y1_mm,
            x2_mm,
            y2_mm,
            width_pt: 0.5,
            color,
        }));
        self
    }

    pub fn rect(&mut self, x_mm: f64, y_mm: f64, width_mm: f64, height_mm: f64) -> &mut Self {
        self.push(Rect {
            x_mm,
            y_mm,
            width_mm,
            height_mm,
            width_pt: 0.6,
            fill: None,
            stroke: Some(RULE),
        })
    }

    pub fn rect_filled(
        &mut self,
        x_mm: f64,
        y_mm: f64,
        width_mm: f64,
        height_mm: f64,
        fill: Color,
    ) -> &mut Self {
        self.push(Rect {
            x_mm,
            y_mm,
            width_mm,
            height_mm,
            width_pt: 0.6,
            fill: Some(fill),
            stroke: None,
        })
    }
}

/// One or more pages. There is always at least one: an empty PDF is not a
/// document, so [`Document::new`] takes the first page.
#[derive(Clone, Debug)]
pub struct Document {
    pages: Vec<Page>,
}

impl Document {
    pub fn new(first: Page) -> Self {
        Self { pages: vec![first] }
    }

    pub fn push(&mut self, page: Page) {
        self.pages.push(page);
    }

    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    pub fn to_pdf(&self) -> Vec<u8> {
        pdf::write(self)
    }
}

/// Width of `text` in points at `size_pt`, using the built-in font metrics.
///
/// A product needs this to wrap a long shop name or to decide whether a money
/// column will fit. It is the same measurement the writer uses for alignment.
pub fn text_width(text: &str, size_pt: f64, bold: bool) -> f64 {
    pdf::text_width(text, size_pt, bold)
}

/// Serialize a document into PDF bytes.
pub fn to_pdf(document: &Document) -> Vec<u8> {
    document.to_pdf()
}
