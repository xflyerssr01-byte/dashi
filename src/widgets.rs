//! Small custom-painted UI primitives used across Planme.

use crate::icons::{self, Icon};
use crate::theme::{self, alpha, mix, Weight};
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Direction, FontId, Galley, Id, Layout,
    Margin, Painter, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextEdit,
    TextStyle, Ui, UiBuilder, Vec2, pos2, vec2,
};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Measuring & text helpers
// ---------------------------------------------------------------------------

pub fn text_width(painter: &Painter, text: &str, font: &FontId) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    painter.layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE).size().x
}

pub fn galley_width(galley: &Galley) -> f32 {
    galley.size().x
}

/// Truncate a single line with an ellipsis so it fits inside `max_width`.
pub fn ellipsize(painter: &Painter, text: &str, font: &FontId, max_width: f32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    if text_width(painter, text, font) <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if text_width(painter, &candidate, font) <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

pub fn tracked_width(painter: &Painter, text: &str, font: &FontId, tracking: f32) -> f32 {
    let mut w = 0.0;
    let n = text.chars().count();
    for (i, ch) in text.chars().enumerate() {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        w += painter.layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE).size().x;
        if i + 1 < n {
            w += tracking;
        }
    }
    w
}

/// Draw uppercase label text with extra tracking. `x_anchor` is interpreted
/// according to `align`.
pub fn tracked_text(
    painter: &Painter,
    x_anchor: f32,
    y_top: f32,
    text: &str,
    font: FontId,
    color: Color32,
    tracking: f32,
    align: Align,
) -> Rect {
    let total = tracked_width(painter, text, &font, tracking);
    let mut x = match align {
        Align::LEFT => x_anchor,
        Align::Center => x_anchor - total * 0.5,
        Align::RIGHT => x_anchor - total,
    };
    let mut max_h: f32 = 0.0;
    let mut first = true;
    for ch in text.chars() {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        let galley = painter.layout_no_wrap(s.to_owned(), font.clone(), color);
        let w = galley.size().x;
        let h = galley.size().y;
        if first {
            x -= 0.0;
        }
        painter.galley(pos2(x, y_top), galley, color);
        x += w + tracking;
        max_h = max_h.max(h);
        first = false;
    }
    Rect::from_min_size(pos2(x_anchor, y_top), vec2(total, max_h))
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w.max(0.0), h.max(0.0)))
}

/// Run `add_contents` inside a child `Ui` pinned to `max_rect`, without
/// touching the parent's layout cursor. Use this when the parent has already
/// reserved the space (e.g. `allocate_exact_size`) and the content is painted
/// at explicit coordinates: `scope_builder` would hand the child's own
/// `min_rect` back to the parent cursor, which can move it backwards and make
/// the next widget overlap.
pub fn in_rect<R>(ui: &mut Ui, max_rect: Rect, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(max_rect)
            .layout(Layout::top_down(Align::LEFT)),
    );
    add_contents(&mut child)
}

pub fn hover_amount(ui: &Ui, id: Id, hovered: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id.with("hover_t"), hovered, 0.11)
}

pub fn click(ui: &Ui, rect: Rect, id: Id) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn hover_only(ui: &Ui, rect: Rect, id: Id) -> Response {
    ui.interact(rect, id, Sense::hover())
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Dark,
    Light,
    Soft,
    GreenSoft,
    AmberSoft,
    Ghost,
    OnDark,
    CreamOnDark,
    Danger,
    DangerSolid,
}

struct BtnPalette {
    normal: Color32,
    hover: Color32,
    text: Color32,
    hover_text: Color32,
    border: Color32,
    hover_border: Color32,
}

fn btn_palette(kind: BtnKind) -> BtnPalette {
    match kind {
        BtnKind::Primary => BtnPalette {
            normal: Color32::WHITE,
            hover: Color32::from_rgb(0xEA, 0xF1, 0xFE),
            text: theme::BLUE_INK,
            hover_text: theme::BLUE_INK,
            border: theme::BLUE,
            hover_border: theme::BLUE_INK,
        },
        BtnKind::Dark => BtnPalette {
            normal: theme::INK,
            hover: Color32::from_rgb(0x2D, 0x3C, 0x34),
            text: theme::HERO_TEXT,
            hover_text: Color32::WHITE,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::Light => BtnPalette {
            normal: theme::CARD,
            hover: theme::CARD_BRIGHT,
            text: theme::INK,
            hover_text: theme::INK,
            border: theme::BORDER_STRONG,
            hover_border: theme::AMBER,
        },
        BtnKind::Soft => BtnPalette {
            normal: Color32::from_rgb(0xEC, 0xE9, 0xD8),
            hover: Color32::from_rgb(0xF7, 0xF1, 0xDE),
            text: theme::INK_SOFT,
            hover_text: theme::INK,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::GreenSoft => BtnPalette {
            normal: theme::GREEN_SOFT,
            hover: theme::GREEN_SOFT_HOVER,
            text: theme::GREEN_DARK,
            hover_text: theme::GREEN_DARK,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::AmberSoft => BtnPalette {
            normal: theme::AMBER_SOFT,
            hover: Color32::from_rgb(0xF7, 0xE6, 0xC8),
            text: theme::AMBER_INK,
            hover_text: theme::AMBER_INK,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::Ghost => BtnPalette {
            normal: Color32::TRANSPARENT,
            hover: Color32::from_rgba_unmultiplied(0x1B, 0x26, 0x21, 16),
            text: theme::MUTED,
            hover_text: theme::INK,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::OnDark => BtnPalette {
            normal: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
            hover: Color32::from_rgba_unmultiplied(255, 255, 255, 36),
            text: theme::HERO_TEXT,
            hover_text: Color32::WHITE,
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            hover_border: Color32::from_rgba_unmultiplied(255, 255, 255, 44),
        },
        BtnKind::CreamOnDark => BtnPalette {
            normal: theme::HERO_TEXT,
            hover: Color32::WHITE,
            text: theme::INK,
            hover_text: theme::INK,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::Danger => BtnPalette {
            normal: theme::RED_SOFT,
            hover: Color32::from_rgb(0xF5, 0xD9, 0xD1),
            text: theme::RED,
            hover_text: theme::RED,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
        BtnKind::DangerSolid => BtnPalette {
            normal: theme::RED,
            hover: Color32::from_rgb(0xB1, 0x46, 0x37),
            text: Color32::WHITE,
            hover_text: Color32::WHITE,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
        },
    }
}

/// Custom-painted button. Space for `rect` must already be allocated by the
/// caller (all Planme surfaces are manually laid out).
#[allow(clippy::too_many_arguments)]
pub fn button(
    ui: &Ui,
    rect: Rect,
    id: Id,
    label: &str,
    icon: Option<Icon>,
    kind: BtnKind,
    font: FontId,
    enabled: bool,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = enabled && resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = hover_amount(ui, id, hovered);
    let pal = btn_palette(kind);
    let mut r = rect;
    if response_down(&resp, enabled) {
        r = rect.translate(vec2(0.0, 1.0));
    }
    let radius = CornerRadius::same(3);
    let fill = mix(pal.normal, pal.hover, t);
    let border = mix(pal.border, pal.hover_border, t);
    let text_color = mix(pal.text, pal.hover_text, t);

    let painter = ui.painter();
    if fill.a() > 0 {
        painter.rect_filled(r, radius, fill);
        // XP Luna buttons shade from a lighter top edge.
        if fill.a() > 200 {
            let top_rect = Rect::from_min_max(r.min, pos2(r.right(), r.center().y));
            let top_radius = CornerRadius {
                nw: radius.nw,
                ne: radius.ne,
                sw: 0,
                se: 0,
            };
            painter.rect_filled(top_rect, top_radius, theme::mix(fill, Color32::WHITE, 0.28));
        }
    }
    if border.a() > 0 {
        painter.rect_stroke(r, radius, Stroke::new(1.0, border), StrokeKind::Inside);
    }

    let icon_size = (rect.height() - 16.0).clamp(13.0, 17.0);
    let gap = 6.0;
    let label_w = text_width(painter, label, &font);
    let icon_w = if icon.is_some() { icon_size } else { 0.0 };
    let total = label_w + icon_w + if icon.is_some() { gap } else { 0.0 };
    let mut x = r.center().x - total * 0.5;
    let cy = r.center().y;
    let fg = if enabled { text_color } else { alpha(text_color, 0.45) };
    if let Some(ic) = icon {
        let irect = Rect::from_center_size(pos2(x + icon_size * 0.5, cy), vec2(icon_size, icon_size));
        icons::paint(painter, ic, irect, fg, 1.8);
        x += icon_size + gap;
    }
    painter.text(
        pos2(x, cy),
        Align2::LEFT_CENTER,
        label,
        font,
        if kind == BtnKind::Ghost && !enabled { alpha(fg, 0.7) } else { fg },
    );
    if enabled {
        resp
    } else {
        ui.interact(rect, id.with("disabled"), Sense::hover())
    }
}

fn response_down(resp: &Response, enabled: bool) -> bool {
    enabled && resp.is_pointer_button_down_on()
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IconBtnKind {
    Ghost,
    Card,
    DarkGhost,
    HeroGhost,
    Soft,
    Danger,
    Green,
    OnDark,
}

/// Square icon-only button. Pass `radius` = height/2 for a circular button.
#[allow(clippy::too_many_arguments)]
pub fn icon_button(
    ui: &Ui,
    rect: Rect,
    id: Id,
    icon: Icon,
    kind: IconBtnKind,
    icon_size: f32,
    radius: u8,
    enabled: bool,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = enabled && resp.hovered();
    let active = enabled && resp.is_pointer_button_down_on();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = hover_amount(ui, id, hovered);
    let (normal, hover, fg, hover_fg, border, hover_border) = match kind {
        IconBtnKind::Ghost => (
            Color32::TRANSPARENT,
            Color32::from_rgb(0xEC, 0xE6, 0xDB),
            theme::MUTED,
            theme::INK,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        ),
        IconBtnKind::Card => (
            theme::CARD,
            theme::CARD_BRIGHT,
            theme::INK_SOFT,
            theme::INK,
            theme::BORDER_STRONG,
            Color32::from_rgb(0xC9, 0xC0, 0xAF),
        ),
        IconBtnKind::DarkGhost => (
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            theme::SIDEBAR_MUTED,
            theme::SIDEBAR_TEXT,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        ),
        IconBtnKind::HeroGhost => (
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            Color32::from_rgba_unmultiplied(255, 255, 255, 34),
            theme::HERO_TEXT,
            Color32::WHITE,
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            Color32::from_rgba_unmultiplied(255, 255, 255, 40),
        ),
        IconBtnKind::Soft => (
            Color32::from_rgb(0xEF, 0xEA, 0xE0),
            Color32::from_rgb(0xE4, 0xDD, 0xD0),
            theme::INK_SOFT,
            theme::INK,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        ),
        IconBtnKind::Danger => (
            Color32::TRANSPARENT,
            theme::RED_SOFT,
            theme::MUTED,
            theme::RED,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        ),
        IconBtnKind::Green => (
            theme::GREEN,
            theme::GREEN_HOVER,
            Color32::from_rgb(0xFF, 0xFD, 0xF8),
            Color32::WHITE,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        ),
        IconBtnKind::OnDark => (
            Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            Color32::from_rgba_unmultiplied(255, 255, 255, 30),
            theme::SIDEBAR_MUTED,
            theme::HERO_TEXT,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        ),
    };
    let mut r = rect;
    if active {
        r = rect.translate(vec2(0.0, 1.0));
    }
    let fill = mix(normal, hover, t);
    let border_c = mix(border, hover_border, t);
    let fg_c = if enabled { mix(fg, hover_fg, t) } else { alpha(fg, 0.4) };
    let painter = ui.painter();
    if fill.a() > 0 {
        painter.rect_filled(r, CornerRadius::same(radius), fill);
    }
    if border_c.a() > 0 {
        painter.rect_stroke(r, CornerRadius::same(radius), Stroke::new(1.0, border_c), StrokeKind::Inside);
    }
    let irect = Rect::from_center_size(r.center(), vec2(icon_size, icon_size));
    let fill_icon = matches!(icon, Icon::StarFilled | Icon::Play | Icon::Bolt);
    if fill_icon {
        icons::paint(painter, icon, irect, fg_c, 1.8);
    } else {
        icons::paint(painter, icon, irect, fg_c, 1.8);
    }
    resp
}

// ---------------------------------------------------------------------------
// Text fields
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct FieldStyle {
    pub fill: Color32,
    pub hover_fill: Color32,
    pub focus_fill: Color32,
    pub border: Color32,
    pub hover_border: Color32,
    pub focus_border: Color32,
    pub text: Color32,
    pub hint: Color32,
    pub radius: u8,
}

impl FieldStyle {
    pub fn light() -> Self {
        Self {
            fill: theme::CARD_SOFT,
            hover_fill: Color32::from_rgb(0xF6, 0xF1, 0xE8),
            focus_fill: theme::CARD_BRIGHT,
            border: theme::BORDER,
            hover_border: theme::BORDER_STRONG,
            focus_border: theme::GREEN,
            text: theme::INK,
            hint: theme::FAINT,
            radius: 12,
        }
    }

    pub fn card() -> Self {
        Self {
            fill: theme::CARD,
            hover_fill: theme::CARD_BRIGHT,
            focus_fill: theme::CARD_BRIGHT,
            border: theme::BORDER_STRONG,
            hover_border: Color32::from_rgb(0xC9, 0xC0, 0xAF),
            focus_border: theme::GREEN,
            text: theme::INK,
            hint: theme::FAINT,
            radius: 12,
        }
    }

    pub fn bare() -> Self {
        Self {
            fill: Color32::TRANSPARENT,
            hover_fill: Color32::TRANSPARENT,
            focus_fill: Color32::TRANSPARENT,
            border: Color32::TRANSPARENT,
            hover_border: Color32::TRANSPARENT,
            focus_border: Color32::TRANSPARENT,
            text: theme::INK,
            hint: theme::FAINT,
            radius: 0,
        }
    }

    pub fn dark(radius: u8) -> Self {
        Self {
            fill: Color32::TRANSPARENT,
            hover_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 10),
            focus_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            border: Color32::TRANSPARENT,
            hover_border: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            focus_border: Color32::from_rgba_unmultiplied(0x7C, 0xEB, 0xAB, 160),
            text: theme::HERO_TEXT,
            hint: theme::HERO_MUTED,
            radius,
        }
    }
}

/// Styled single-line text field. Returns the inner TextEdit response (with the
/// requested id, so `request_focus` / state persistence work as expected).
#[allow(clippy::too_many_arguments)]
pub fn text_field(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    text: &mut String,
    hint: &str,
    font: FontId,
    style: FieldStyle,
    pad_left: f32,
    pad_right: f32,
) -> Response {
    let pre_focus = ui.memory(|m| m.has_focus(id));
    let hovered = ui.rect_contains_pointer(rect);
    let fill = if pre_focus {
        style.focus_fill
    } else if hovered {
        style.hover_fill
    } else {
        style.fill
    };
    let border = if pre_focus {
        style.focus_border
    } else if hovered {
        style.hover_border
    } else {
        style.border
    };
    let radius = CornerRadius::same(style.radius);
    if fill.a() > 0 || border.a() > 0 {
        let p = ui.painter();
        if fill.a() > 0 {
            p.rect_filled(rect, radius, fill);
        }
        if border.a() > 0 {
            p.rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
        }
    }
    let inner = Rect::from_min_max(
        pos2(rect.left() + pad_left, rect.top() + 2.0),
        pos2(rect.right() - pad_right, rect.bottom() - 2.0),
    );
    if inner.width() <= 1.0 || inner.height() <= 1.0 {
        return ui.interact(rect, id.with("tiny"), Sense::hover());
    }
    let hint_font = font.clone();
    // Place the TextEdit in a child Ui positioned over `inner` instead of
    // `ui.put`: `put` runs `advance_cursor_after_rect` on the parent, which
    // moves a top-down parent's cursor back up to this (already drawn) rect
    // and makes everything that follows overlap the card that contains us.
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::centered_and_justified(Direction::TopDown)),
    );
    let response = child.add(
        TextEdit::singleline(text)
            .id(id)
            .frame(false)
            .margin(Margin::symmetric(0, 0))
            .font(font)
            .text_color(style.text)
            .hint_text(RichText::new(hint).font(hint_font).color(style.hint))
            .desired_width(inner.width())
            .vertical_align(Align::Center)
            .min_size(inner.size()),
    );
    if response.has_focus() {
        let p = ui.painter();
        if style.focus_border.a() > 0 {
            p.rect_stroke(rect, radius, Stroke::new(1.4, style.focus_border), StrokeKind::Inside);
        }
        if style.focus_border.r() > 80 && style.focus_border.a() > 150 {
            // Soft ring for light fields (the dark palette uses a transparent
            // field so the ring stays subtle there too).
            let ring = rect.expand(2.0);
            p.rect_stroke(
                ring,
                CornerRadius::same(style.radius.saturating_add(2)),
                Stroke::new(2.5, alpha(style.focus_border, 0.14)),
                StrokeKind::Inside,
            );
        }
    }
    response
}

// ---------------------------------------------------------------------------
// Pills, checkboxes, avatars
// ---------------------------------------------------------------------------

pub fn pill(painter: &Painter, rect: Rect, label: &str, fill: Color32, text_color: Color32, font: FontId) {
    let radius = CornerRadius::same((rect.height() * 0.5).round().clamp(0.0, 255.0) as u8);
    painter.rect_filled(rect, radius, fill);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, font, text_color);
}

pub fn dot_pill(
    painter: &Painter,
    rect: Rect,
    label: &str,
    dot_color: Color32,
    fill: Color32,
    text_color: Color32,
    font: FontId,
) {
    let radius = CornerRadius::same((rect.height() * 0.5).round().clamp(0.0, 255.0) as u8);
    painter.rect_filled(rect, radius, fill);
    let dot_r = 2.8;
    let tw = text_width(painter, label, &font);
    let total = dot_r * 2.0 + 5.0 + tw;
    let start = rect.center().x - total * 0.5;
    painter.circle_filled(pos2(start + dot_r, rect.center().y), dot_r, dot_color);
    painter.text(
        pos2(start + dot_r * 2.0 + 5.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        text_color,
    );
}

pub fn dot_label(painter: &Painter, left_center: Pos2, label: &str, dot_color: Color32, text_color: Color32, font: FontId) {
    painter.circle_filled(pos2(left_center.x + 3.0, left_center.y), 3.0, dot_color);
    painter.text(
        pos2(left_center.x + 11.0, left_center.y),
        Align2::LEFT_CENTER,
        label,
        font,
        text_color,
    );
}

/// Circular completion checkbox used in task lists.
pub fn paint_round_check(painter: &Painter, rect: Rect, checked: bool, hover: f32, unchecked_fill: Color32) {
    let c = rect.center();
    let radius = rect.width().min(rect.height()) * 0.5 - 1.0;
    if checked {
        painter.circle_filled(c, radius, mix(theme::GREEN, theme::GREEN_HOVER, hover));
        let check_rect = Rect::from_center_size(c, vec2(radius * 1.25, radius * 1.25));
        icons::paint(painter, Icon::Check, check_rect, Color32::from_rgb(0xFF, 0xFE, 0xFA), 2.4);
    } else {
        let fill = if hover > 0.01 {
            mix(unchecked_fill, theme::GREEN_SOFT, hover * 0.8)
        } else {
            unchecked_fill
        };
        painter.circle_filled(c, radius, fill);
        let stroke_c = mix(theme::BORDER_STRONG, theme::GREEN, hover);
        painter.circle_stroke(c, radius, Stroke::new(1.7, stroke_c));
    }
}

/// Rounded-square checkbox used in markdown previews.
pub fn paint_square_check(painter: &Painter, rect: Rect, checked: bool) {
    if checked {
        painter.rect_filled(rect, CornerRadius::same(5), theme::GREEN);
        let irect = rect.shrink(rect.width() * 0.2);
        icons::paint(painter, Icon::Check, irect, Color32::WHITE, 2.4);
    } else {
        painter.rect_filled(rect, CornerRadius::same(5), Color32::TRANSPARENT);
        painter.rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.6, theme::BORDER_STRONG),
            StrokeKind::Inside,
        );
    }
}

pub fn paint_avatar(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    fill: Color32,
    text_color: Color32,
    initial: &str,
    font: FontId,
) {
    painter.circle_filled(center, radius, fill);
    painter.text(center, Align2::CENTER_CENTER, initial, font, text_color);
}

// ---------------------------------------------------------------------------
// Plain writing layouter
// ---------------------------------------------------------------------------

/// LayoutJob with generous line spacing for prose editors.
pub fn prose_layout_job(text: &str, font: FontId, color: Color32, line_height: f32, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width.max(40.0);
    job.wrap.max_rows = usize::MAX;
    job.wrap.break_anywhere = false;
    job.wrap.overflow_character = Some('…');
    let mut format = egui::TextFormat {
        font_id: font,
        color,
        ..Default::default()
    };
    format.line_height = Some(line_height);
    job.append(text, 0.0, format);
    job
}

pub fn full_width_label(ui: &mut Ui, text: &str, font: FontId, color: Color32) {
    ui.label(RichText::new(text).font(font).color(color));
}

pub fn style_text_edit_light(ui: &mut Ui) {
    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x4C, 0xD1, 0x8A, 80);
    visuals.selection.stroke = Stroke::new(1.0, theme::GREEN_DARK);
    visuals.text_cursor.stroke = Stroke::new(1.8, theme::INK);
}

pub fn style_text_edit_dark(ui: &mut Ui) {
    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x4C, 0xD1, 0x8A, 86);
    visuals.selection.stroke = Stroke::new(1.0, theme::CODE_TEXT);
    visuals.text_cursor.stroke = Stroke::new(1.8, theme::LIME);
}

/// Simple centered text line that returns its rect.
pub fn centered_label(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    ui.vertical_centered(|ui| ui.label(RichText::new(text).font(font).color(color))).inner
}

#[allow(dead_code)]
pub fn themed_default_font() -> FontId {
    TextStyle::Body.resolve(&eframe::egui::Style::default())
}

#[allow(dead_code)]
pub fn weight_font(size: f32, weight: Weight) -> FontId {
    theme::font(size, weight)
}

#[allow(dead_code)]
pub fn make_galley(painter: &Painter, text: &str, font: FontId, color: Color32, wrap_width: f32) -> Arc<Galley> {
    painter.layout(text.to_owned(), font, color, wrap_width)
}

#[allow(dead_code)]
pub fn v2(x: f32, y: f32) -> Vec2 {
    vec2(x, y)
}
