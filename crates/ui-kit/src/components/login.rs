//! Presentation primitives for a person-and-PIN lock screen.
//!
//! Everything here is domain-free: a tile takes a name and a subtitle, not a
//! `User`; a keypad returns a digit, not a credential. Products own their
//! palette, their avatar tints, their roles, and their sign-in policy. That
//! split is what lets a till and a school admin share the look without sharing
//! a domain model.
//!
//! The pieces are meant to be composed by an app screen. This module does not
//! arrange a whole login page, ask a question, or verify a secret.

use egui::CursorIcon;
use egui::{Color32, CornerRadius, FontId, Response, Sense, Shadow, Stroke, StrokeKind, Ui};

use crate::theme;
use crate::tokens::{RADII, Rgb, SPACING, TYPE};

/// The two colours an initials disc needs. Chosen by the product: a till uses
/// warm tints, a school admin might use cool ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AvatarColors {
    pub fill: Rgb,
    pub ink: Rgb,
}

/// What a numeric pad reports. The caller decides what a digit means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadInput {
    Digit(char),
    Clear,
    Backspace,
}

/// Tone of a short message. Colour is never the only signal: the words still
/// say what happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    Danger,
    Warning,
}

fn ellipse(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_owned();
    }
    format!(
        "{}…",
        chars[..max.saturating_sub(1)].iter().collect::<String>()
    )
}

fn paint_avatar(ui: &Ui, rect: egui::Rect, name: &str, colors: AvatarColors) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let fill = Color32::from(colors.fill);
    let ink = Color32::from(colors.ink);
    ui.painter()
        .circle_filled(rect.center(), rect.width() * 0.5, fill);
    let galley = ui.painter().layout_no_wrap(
        crate::text::initials(name),
        FontId::new(rect.width() * 0.36, theme::semibold()),
        ink,
    );
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, ink);
}

/// An initials disc that takes its own space, for a selected-person panel.
pub fn avatar(ui: &mut Ui, name: &str, size: f32, colors: AvatarColors) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    paint_avatar(ui, rect, name, colors);
}

/// One selectable person: initials disc, name, subtitle, and an unambiguous
/// selected state. Selection is a border plus a check, never colour alone.
pub fn person_tile(
    ui: &mut Ui,
    name: &str,
    subtitle: &str,
    colors: AvatarColors,
    selected: bool,
    width: f32,
    height: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let palette = theme::current(ui.ctx());
        let fill = if selected {
            palette.accent_soft
        } else if response.hovered() {
            palette.surface_alt
        } else {
            palette.surface
        };
        let stroke = if selected {
            Stroke::new(2.0, Color32::from(palette.accent))
        } else if response.hovered() {
            Stroke::new(1.0, Color32::from(palette.border_strong))
        } else {
            Stroke::new(1.0, Color32::from(palette.border))
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(RADII.md as u8),
            Color32::from(fill),
            stroke,
            StrokeKind::Inside,
        );

        let disc = if height >= 80.0 { 48.0 } else { 40.0 };
        let disc_rect = egui::Rect::from_min_size(
            rect.min + egui::vec2(SPACING.sm, (height - disc) * 0.5),
            egui::vec2(disc, disc),
        );
        paint_avatar(ui, disc_rect, name, colors);

        let text_x = disc_rect.max.x + SPACING.sm;
        if text_x + 16.0 < rect.max.x {
            let painter = ui.painter();
            let name_galley = painter.layout_no_wrap(
                ellipse(name, if height >= 80.0 { 18 } else { 12 }),
                FontId::new(TYPE.body, theme::semibold()),
                Color32::from(palette.text),
            );
            painter.galley(
                egui::pos2(text_x, rect.min.y + (height - 32.0) * 0.5),
                name_galley,
                Color32::from(palette.text),
            );
            let sub_galley = painter.layout_no_wrap(
                subtitle.to_owned(),
                FontId::new(TYPE.small, egui::FontFamily::Proportional),
                Color32::from(palette.text_muted),
            );
            painter.galley(
                egui::pos2(text_x, rect.min.y + (height + 8.0) * 0.5),
                sub_galley,
                Color32::from(palette.text_muted),
            );
        }

        #[cfg(feature = "icons")]
        if selected {
            let mark = 16.0;
            crate::icons::Icon::CHECK
                .image(mark, Color32::from(palette.accent))
                .paint_at(
                    ui,
                    egui::Rect::from_center_size(
                        egui::pos2(rect.max.x - 14.0, rect.min.y + 14.0),
                        egui::vec2(mark, mark),
                    ),
                );
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// PIN progress: `filled` dots of `total`, in the product's colours.
pub fn pin_dots(ui: &mut Ui, filled: usize, total: usize, filled_color: Rgb, empty_color: Rgb) {
    let step = 26.0_f32;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(step * total as f32, 28.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    for index in 0..total {
        let is_filled = index < filled;
        let color = if is_filled { filled_color } else { empty_color };
        let radius = if is_filled { 6.0 } else { 4.5 };
        ui.painter().circle_filled(
            egui::pos2(
                rect.min.x + step * 0.5 + index as f32 * step,
                rect.center().y,
            ),
            radius,
            Color32::from(color),
        );
    }
}

fn pad_key(ui: &mut Ui, label: &str, enabled: bool, width: f32, height: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let palette = theme::current(ui.ctx());
    let pressed = enabled && response.clicked();
    let fill = if !enabled {
        palette.surface_alt
    } else if pressed {
        palette.accent
    } else if response.hovered() {
        palette.accent_soft
    } else {
        palette.surface
    };
    let ink = if pressed {
        palette.accent_text
    } else if enabled && response.hovered() {
        palette.accent_ink()
    } else if enabled {
        palette.text
    } else {
        palette.text_muted
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(RADII.md as u8),
        Color32::from(fill),
        Stroke::new(1.0, Color32::from(palette.border)),
        StrokeKind::Inside,
    );
    let size = if label.len() == 1 {
        TYPE.heading
    } else {
        TYPE.small
    };
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(size, theme::semibold()),
        Color32::from(ink),
    );
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        Color32::from(ink),
    );
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}

/// A 3×4 numeric pad. `num_columns` sizes the grid but does not wrap it, so
/// rows are ended explicitly.
pub fn pin_pad(ui: &mut Ui, enabled: bool, key_width: f32, key_height: f32) -> Option<PadInput> {
    let mut pressed = None;
    let mut column = 0usize;
    egui::Grid::new("ui_kit_pin_pad")
        .num_columns(3)
        .spacing(egui::vec2(SPACING.sm, SPACING.sm))
        .show(ui, |ui| {
            let mut key = |label: &str, input: PadInput| {
                if pad_key(ui, label, enabled, key_width, key_height) {
                    pressed = Some(input);
                }
                column += 1;
                if column == 3 {
                    ui.end_row();
                    column = 0;
                }
            };
            for digit in ['1', '2', '3', '4', '5', '6', '7', '8', '9'] {
                key(&digit.to_string(), PadInput::Digit(digit));
            }
            key("Clear", PadInput::Clear);
            key("0", PadInput::Digit('0'));
            key("Del", PadInput::Backspace);
        });
    pressed
}

#[cfg(feature = "icons")]
fn notice_glyph(ui: &mut Ui, color: Color32) {
    crate::icons::Icon::WARNING.paint_colored(ui, 16.0, color);
}

#[cfg(not(feature = "icons"))]
fn notice_glyph(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.0, color);
}

/// A short message under a credential. The words carry the meaning; the tint
/// and glyph only tell the eye where to look first.
pub fn notice(ui: &mut Ui, text: &str, tone: NoticeTone) {
    let palette = theme::current(ui.ctx());
    let color = match tone {
        NoticeTone::Danger => palette.danger,
        NoticeTone::Warning => palette.warning,
    };
    egui::Frame {
        inner_margin: egui::Margin {
            left: 12,
            right: 12,
            top: 8,
            bottom: 8,
        },
        fill: Color32::from(color.mix(palette.surface, 0.88)),
        stroke: Stroke::new(1.0, Color32::from(color)),
        corner_radius: CornerRadius::same(RADII.sm as u8),
        ..Default::default()
    }
    .show(ui, |ui| {
        ui.horizontal(|ui| {
            notice_glyph(ui, Color32::from(color));
            ui.label(
                egui::RichText::new(text)
                    .size(TYPE.small)
                    .color(Color32::from(color)),
            );
        });
    });
}

/// The emphasised action, spanning its column. Disabled means no click sense,
/// so a caller can simply ask for `clicked()`.
pub fn wide_primary(ui: &mut Ui, label: &str, enabled: bool, height: f32) -> Response {
    let palette = theme::current(ui.ctx());
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), sense);
    if ui.is_rect_visible(rect) {
        let fill = if !enabled {
            palette.surface_alt
        } else if response.clicked() {
            palette.accent.mix(palette.bg, 0.2)
        } else if response.hovered() {
            palette.accent.mix(palette.bg, 0.1)
        } else {
            palette.accent
        };
        let ink = if enabled {
            palette.accent_text
        } else {
            palette.text_muted
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(RADII.sm as u8),
            Color32::from(fill),
            Stroke::NONE,
            StrokeKind::Inside,
        );
        let galley = ui.painter().layout_no_wrap(
            label.to_owned(),
            FontId::new(TYPE.button, theme::semibold()),
            Color32::from(ink),
        );
        ui.painter().galley(
            rect.center() - galley.size() * 0.5,
            galley,
            Color32::from(ink),
        );
    }
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// The elevated surface a lock screen's card sits on: one border, one radius,
/// and a soft shadow. `pad` is in points, before the border.
pub fn elevated_surface<R>(ui: &mut Ui, pad: i8, add: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = theme::current(ui.ctx());
    egui::Frame {
        inner_margin: egui::Margin::same(pad),
        fill: Color32::from(palette.surface),
        stroke: Stroke::new(1.0, Color32::from(palette.border)),
        corner_radius: CornerRadius::same(RADII.lg as u8),
        shadow: Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(22),
        },
        ..Default::default()
    }
    .show(ui, add)
    .inner
}
