//! Foreground layers: command palette, new menu, confirmation dialog, toasts
//! and the little burst of confetti when today turns green.

use crate::app::{paint_popup, paint_wrapped, PaletteTarget, PlanmeApp, View};
use crate::icons::{self, Icon};
use crate::model::ItemKind;
use crate::theme;
use crate::widgets::{self, BtnKind, FieldStyle};
use eframe::egui::{
    self, Align, Align2, Area, Color32, Context, CornerRadius, CursorIcon, FontId, Id, LayerId,
    Order, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
    pub born: f64,
}

#[derive(Clone, Debug)]
pub enum ConfirmKind {
    DeleteItem(String),
    DeleteTask(String),
}

#[derive(Clone, Debug)]
pub struct Confirm {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub kind: ConfirmKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NewMenuAction {
    Item(ItemKind),
    Task,
}

fn paint_scrim(ctx: &Context, id: &str, dim: u8) -> bool {
    let screen = ctx.screen_rect();
    let resp = Area::new(Id::new(id))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0x0D, 0x19, 0x14, dim),
            );
            response
        })
        .inner;
    resp.clicked()
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn rnd(mut x: u64) -> f32 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^= x >> 33;
    (x >> 11) as f32 / ((1u64 << 53) as f32)
}

impl PlanmeApp {
    pub fn overlays(&mut self, ctx: &Context, now: f64) {
        if self.confirm.is_some() {
            self.confirm_ui(ctx, now);
        } else if self.palette_open {
            self.palette_ui(ctx, now);
        } else if self.new_menu_open {
            self.new_menu_ui(ctx, now);
        }
        self.paint_toasts(ctx, now);
        self.paint_confetti(ctx, now);
    }

    // -----------------------------------------------------------------------
    // Command palette
    // -----------------------------------------------------------------------

    fn palette_ui(&mut self, ctx: &Context, now: f64) {
        let screen = ctx.screen_rect();
        let scrim_clicked = paint_scrim(ctx, "palette_scrim", 96);

        let pal_id = Id::new("palette_input");
        let want_focus = self.palette_focus;
        self.palette_focus = false;

        let hits = self.palette_hits(&self.palette_query);
        if hits.is_empty() {
            self.palette_sel = 0;
        } else if self.palette_sel >= hits.len() {
            self.palette_sel = hits.len() - 1;
        }

        // Keyboard navigation (text field keeps focus).
        let (down, up, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            )
        });
        if down && !hits.is_empty() {
            self.palette_sel = (self.palette_sel + 1) % hits.len();
        }
        if up && !hits.is_empty() {
            self.palette_sel = (self.palette_sel + hits.len() - 1) % hits.len();
        }
        if enter && !hits.is_empty() {
            let target = hits[self.palette_sel].target.clone();
            self.activate_palette(target, now);
            return;
        }

        let width = 636.0_f32.min(screen.width() - 40.0);
        let n = hits.len();
        let list_h = if n == 0 { 108.0 } else { n as f32 * 46.0 - 4.0 };
        let height = 62.0 + 1.0 + 8.0 + list_h + 8.0 + 36.0;
        let pos = pos2(screen.center().x - width * 0.5, (screen.top() + 76.0).max(18.0));

        let mut activate: Option<PaletteTarget> = None;
        Area::new(Id::new("palette"))
            .order(Order::Tooltip)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let p = ui.painter();
                paint_popup(p, rect, 19, theme::CARD_BRIGHT, theme::BORDER_STRONG);

                // Search row
                let field_rect = Rect::from_min_size(
                    pos2(rect.left() + 16.0, rect.top() + 10.0),
                    vec2(width - 32.0, 42.0),
                );
                let resp = widgets::text_field(
                    ui,
                    field_rect,
                    pal_id,
                    &mut self.palette_query,
                    "Search docs, notes, scripts, tasks…",
                    theme::font(16.0, theme::Weight::Medium),
                    FieldStyle::bare(),
                    34.0,
                    64.0,
                );
                if want_focus {
                    // Request focus through the field's own response: asking
                    // memory for the id *before* the widget is built gets lost.
                    resp.request_focus();
                }
                if resp.changed() {
                    self.palette_sel = 0;
                }
                let icon_rect = Rect::from_center_size(
                    pos2(field_rect.left() + 16.0, field_rect.center().y),
                    vec2(18.0, 18.0),
                );
                icons::paint(ui.painter(), Icon::Search, icon_rect, theme::GREEN_DARK, 1.9);
                let esc_font = theme::mono(9.4);
                let esc_w = (widgets::text_width(ui.painter(), "Esc", &esc_font) + 14.0).max(26.0);
                let esc_rect = Rect::from_min_size(
                    pos2(field_rect.right() - esc_w - 2.0, field_rect.center().y - 11.0),
                    vec2(esc_w, 22.0),
                );
                ui.painter().rect_filled(esc_rect, CornerRadius::same(6), theme::CARD_SOFT);
                ui.painter().rect_stroke(
                    esc_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, theme::BORDER),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    esc_rect.center(),
                    Align2::CENTER_CENTER,
                    "Esc",
                    esc_font,
                    theme::MUTED,
                );

                let p = ui.painter();
                p.line_segment(
                    [
                        pos2(rect.left(), rect.top() + 62.5),
                        pos2(rect.right(), rect.top() + 62.5),
                    ],
                    Stroke::new(1.0, theme::DIVIDER),
                );

                let list_top = rect.top() + 71.0;
                if hits.is_empty() {
                    let cx = rect.center().x;
                    let c = pos2(cx, list_top + 30.0);
                    p.circle_filled(c, 20.0, theme::CARD_SOFT);
                    icons::paint(
                        p,
                        Icon::Search,
                        Rect::from_center_size(c, vec2(17.0, 17.0)),
                        theme::FAINT,
                        1.8,
                    );
                    let q = model_ellipsize(&self.palette_query, 28);
                    p.text(
                        pos2(cx, list_top + 64.0),
                        Align2::CENTER_CENTER,
                        format!("No matches for “{q}”"),
                        theme::font(13.4, theme::Weight::SemiBold),
                        theme::INK_SOFT,
                    );
                    p.text(
                        pos2(cx, list_top + 83.0),
                        Align2::CENTER_CENTER,
                        "Try a title, a tag, or a task.",
                        theme::font(11.6, theme::Weight::Medium),
                        theme::MUTED,
                    );
                } else {
                    for (i, hit) in hits.iter().enumerate() {
                        let row = Rect::from_min_size(
                            pos2(rect.left() + 10.0, list_top + i as f32 * 46.0),
                            vec2(width - 20.0, 42.0),
                        );
                        let resp = ui.interact(row, Id::new(("palette_row", i, &hit.title)), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let selected = i == self.palette_sel || resp.hovered();
                        let p = ui.painter();
                        if selected {
                            p.rect_filled(
                                row,
                                CornerRadius::same(11),
                                theme::mix(theme::CARD_BRIGHT, theme::GREEN_SOFT, 0.72),
                            );
                            p.rect_stroke(
                                row,
                                CornerRadius::same(11),
                                Stroke::new(1.0, theme::alpha(theme::GREEN, 0.26)),
                                StrokeKind::Inside,
                            );
                        }
                        let tile = Rect::from_center_size(
                            pos2(row.left() + 24.0, row.center().y),
                            vec2(28.0, 28.0),
                        );
                        p.rect_filled(tile, CornerRadius::same(9), hit.soft);
                        icons::paint(
                            p,
                            hit.icon,
                            Rect::from_center_size(tile.center(), vec2(14.0, 14.0)),
                            hit.ink,
                            1.85,
                        );
                        let meta_font = theme::font(10.6, theme::Weight::Medium);
                        let meta = widgets::ellipsize(p, &hit.detail, &meta_font, 206.0);
                        let meta_w = widgets::text_width(p, &meta, &meta_font);
                        p.text(
                            pos2(row.right() - 12.0, row.center().y),
                            Align2::RIGHT_CENTER,
                            &meta,
                            meta_font,
                            if selected { theme::INK_SOFT } else { theme::MUTED },
                        );
                        let title_font = theme::font(13.2, theme::Weight::SemiBold);
                        let max_w = row.width() - 48.0 - 12.0 - meta_w - 18.0;
                        let title = widgets::ellipsize(p, &hit.title, &title_font, max_w.max(60.0));
                        p.text(
                            pos2(row.left() + 46.0, row.center().y),
                            Align2::LEFT_CENTER,
                            title,
                            title_font,
                            theme::INK,
                        );
                        if resp.clicked() {
                            activate = Some(hit.target.clone());
                        }
                    }
                }

                // Footer hints
                let fy = rect.bottom() - 18.0;
                p.text(
                    pos2(rect.left() + 20.0, fy),
                    Align2::LEFT_CENTER,
                    "↑↓  Navigate     ↵  Open     esc  Close",
                    theme::font(10.3, theme::Weight::Medium),
                    theme::MUTED,
                );
                widgets::tracked_text(
                    p,
                    rect.right() - 20.0,
                    fy - 5.5,
                    "LOCAL ONLY",
                    theme::font(8.4, theme::Weight::SemiBold),
                    theme::FAINT,
                    1.2,
                    Align::RIGHT,
                );
            });

        if let Some(target) = activate {
            self.activate_palette(target, now);
        } else if scrim_clicked {
            self.palette_open = false;
        }
    }

    // -----------------------------------------------------------------------
    // New menu
    // -----------------------------------------------------------------------

    fn new_menu_ui(&mut self, ctx: &Context, now: f64) {
        let width = 286.0;
        let row_h = 48.0;
        let height = 12.0 + row_h * 4.0 + 8.0 + 30.0;
        let x = (self.new_btn_rect.right() - width).max(16.0);
        let y = self.new_btn_rect.bottom() + 8.0;
        let mut action: Option<NewMenuAction> = None;

        let area = Area::new(Id::new("new_menu"))
            .order(Order::Foreground)
            .fixed_pos(pos2(x, y))
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let p = ui.painter();
                paint_popup(p, rect, 17, theme::CARD_BRIGHT, theme::BORDER_STRONG);
                widgets::tracked_text(
                    p,
                    rect.left() + 18.0,
                    rect.top() + 14.0,
                    "START SOMETHING",
                    theme::font(8.4, theme::Weight::SemiBold),
                    theme::FAINT,
                    1.25,
                    Align::LEFT,
                );

                let items: [(NewMenuAction, &str, &str, Icon, Color32, Color32); 4] = [
                    (
                        NewMenuAction::Item(ItemKind::Doc),
                        "New document",
                        "Long-form doc with markdown",
                        Icon::Doc,
                        theme::BLUE_SOFT,
                        theme::BLUE_INK,
                    ),
                    (
                        NewMenuAction::Item(ItemKind::Note),
                        "New note",
                        "A quick thought, captured",
                        Icon::Note,
                        theme::CLAY_SOFT,
                        theme::CLAY_INK,
                    ),
                    (
                        NewMenuAction::Item(ItemKind::Script),
                        "New script",
                        "Write and run JS, Python, or PowerShell",
                        Icon::Code,
                        theme::VIOLET_SOFT,
                        theme::VIOLET_INK,
                    ),
                    (
                        NewMenuAction::Task,
                        "New task",
                        "Plan something for today",
                        Icon::Check,
                        theme::GREEN_SOFT,
                        theme::GREEN_DARK,
                    ),
                ];
                for (i, (act, title, detail, icon, soft, ink)) in items.into_iter().enumerate() {
                    let row = Rect::from_min_size(
                        pos2(rect.left() + 8.0, rect.top() + 28.0 + i as f32 * row_h),
                        vec2(width - 16.0, row_h - 2.0),
                    );
                    let resp = ui.interact(row, Id::new(("new_menu_row", i)), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let t = widgets::hover_amount(ui, Id::new(("new_menu_row", i)), resp.hovered());
                    let p = ui.painter();
                    if t > 0.001 {
                        p.rect_filled(row, CornerRadius::same(11), theme::mix(theme::CARD_BRIGHT, theme::CARD_SOFT, t));
                    }
                    let tile = Rect::from_center_size(pos2(row.left() + 26.0, row.center().y), vec2(32.0, 32.0));
                    p.rect_filled(tile, CornerRadius::same(10), soft);
                    icons::paint(p, icon, Rect::from_center_size(tile.center(), vec2(16.0, 16.0)), ink, 1.85);
                    p.text(
                        pos2(row.left() + 52.0, row.center().y - 8.0),
                        Align2::LEFT_CENTER,
                        title,
                        theme::font(13.0, theme::Weight::SemiBold),
                        theme::INK,
                    );
                    let detail_ell = widgets::ellipsize(
                        p,
                        detail,
                        &theme::font(10.5, theme::Weight::Medium),
                        row.width() - 62.0,
                    );
                    p.text(
                        pos2(row.left() + 52.0, row.center().y + 9.0),
                        Align2::LEFT_CENTER,
                        detail_ell,
                        theme::font(10.5, theme::Weight::Medium),
                        theme::MUTED,
                    );
                    if resp.clicked() {
                        action = Some(act);
                    }
                }
                let fy = rect.bottom() - 22.0;
                ui.painter().line_segment(
                    [
                        pos2(rect.left() + 14.0, fy),
                        pos2(rect.right() - 14.0, fy),
                    ],
                    Stroke::new(1.0, theme::DIVIDER),
                );
                ui.painter().text(
                    pos2(rect.center().x, fy + 15.0),
                    Align2::CENTER_CENTER,
                    "Everything stays on this device",
                    theme::font(10.2, theme::Weight::Medium),
                    theme::MUTED,
                );
            });
        let menu_rect = area.response.rect;

        if let Some(act) = action {
            self.new_menu_open = false;
            match act {
                NewMenuAction::Item(kind) => self.open_new_item(kind, now),
                NewMenuAction::Task => self.start_new_task(),
            }
            return;
        }

        if ctx.input(|i| i.pointer.any_click()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                if !menu_rect.contains(pos) && !self.new_btn_rect.contains(pos) {
                    self.new_menu_open = false;
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Confirmation dialog
    // -----------------------------------------------------------------------

    fn confirm_ui(&mut self, ctx: &Context, now: f64) {
        let Some(confirm) = self.confirm.clone() else {
            return;
        };
        let screen = ctx.screen_rect();
        let _ = paint_scrim(ctx, "confirm_scrim", 112);
        let width = 444.0;
        let height = 240.0;
        let pos = pos2(
            screen.center().x - width * 0.5,
            (screen.center().y - height * 0.5 - 18.0).max(24.0),
        );
        let mut choice: Option<bool> = None;

        Area::new(Id::new("confirm_dialog"))
            .order(Order::Tooltip)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let p = ui.painter();
                paint_popup(p, rect, 20, theme::CARD_BRIGHT, theme::BORDER_STRONG);

                let tile = Rect::from_min_size(pos2(rect.left() + 24.0, rect.top() + 24.0), vec2(42.0, 42.0));
                p.rect_filled(tile, CornerRadius::same(13), theme::RED_SOFT);
                icons::paint(
                    p,
                    Icon::Trash,
                    Rect::from_center_size(tile.center(), vec2(20.0, 20.0)),
                    theme::RED,
                    1.9,
                );
                p.text(
                    pos2(tile.right() + 14.0, tile.center().y),
                    Align2::LEFT_CENTER,
                    &confirm.title,
                    theme::display(27.5),
                    theme::INK,
                );
                paint_wrapped(
                    p,
                    pos2(rect.left() + 26.0, rect.top() + 88.0),
                    &confirm.message,
                    theme::font(12.6, theme::Weight::Medium),
                    theme::INK_SOFT,
                    width - 52.0,
                    Some(19.5),
                );

                let by = rect.bottom() - 24.0 - 38.0;
                let cancel_rect = Rect::from_min_size(pos2(rect.right() - 26.0 - 124.0 - 10.0 - 86.0, by), vec2(86.0, 38.0));
                let del_rect = Rect::from_min_size(pos2(rect.right() - 26.0 - 124.0, by), vec2(124.0, 38.0));
                if widgets::button(
                    ui,
                    cancel_rect,
                    Id::new("confirm_cancel"),
                    "Cancel",
                    None,
                    BtnKind::Light,
                    theme::font(12.4, theme::Weight::SemiBold),
                    true,
                )
                .clicked()
                {
                    choice = Some(false);
                }
                if widgets::button(
                    ui,
                    del_rect,
                    Id::new("confirm_delete"),
                    &confirm.confirm_label,
                    Some(Icon::Trash),
                    BtnKind::DangerSolid,
                    theme::font(12.3, theme::Weight::Bold),
                    true,
                )
                .clicked()
                {
                    choice = Some(true);
                }
            });

        match choice {
            Some(true) => self.apply_confirm(now),
            Some(false) => self.confirm = None,
            None => {}
        }
    }

    // -----------------------------------------------------------------------
    // Toasts
    // -----------------------------------------------------------------------

    fn paint_toasts(&mut self, ctx: &Context, now: f64) {
        const LIFETIME: f64 = 3.9;
        self.toasts.retain(|t| now - t.born < LIFETIME);
        if self.toasts.is_empty() {
            return;
        }
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("planme_toasts")));
        let h = 44.0;
        let gap = 8.0;
        let count = self.toasts.len();
        for (i, toast) in self.toasts.iter().enumerate() {
            let age = (now - toast.born).max(0.0);
            let enter = ease_out((age / 0.2) as f32);
            let leave = ((LIFETIME - age) / 0.4).clamp(0.0, 1.0) as f32;
            let vis = enter * leave;
            if vis <= 0.01 {
                continue;
            }
            let font = theme::font(12.4, theme::Weight::SemiBold);
            let msg = widgets::ellipsize(&painter, &toast.message, &font, 386.0);
            let tw = widgets::text_width(&painter, &msg, &font);
            let w = (tw + 40.0 + 16.0 + 28.0).clamp(250.0, 456.0);
            let x = screen.right() - 28.0 - w;
            let base_y = screen.bottom() - 26.0 - h - (count - 1 - i) as f32 * (h + gap);
            let y = base_y + (1.0 - enter) * 16.0 + (1.0 - leave) * 8.0;
            let rect = Rect::from_min_size(pos2(x, y), vec2(w, h));

            for (dy, grow, a) in [(4.0, 1.0, 30u8), (10.0, 6.0, 20), (18.0, 13.0, 10)] {
                let shadow = Rect::from_min_max(
                    pos2(rect.left() - grow, rect.top() - grow + dy),
                    pos2(rect.right() + grow, rect.bottom() + grow + dy),
                );
                painter.rect_filled(
                    shadow,
                    CornerRadius::same((14.0 + grow) as u8),
                    Color32::from_rgba_unmultiplied(0x10, 0x18, 0x13, (a as f32 * vis) as u8),
                );
            }
            painter.rect_filled(
                rect,
                CornerRadius::same(14),
                theme::alpha(theme::INK, vis * 0.98),
            );
            painter.rect_stroke(
                rect,
                CornerRadius::same(14),
                Stroke::new(1.0, theme::alpha(Color32::WHITE, 0.10 * vis)),
                StrokeKind::Inside,
            );
            let (icon, tint) = match toast.kind {
                ToastKind::Success => (Icon::Check, theme::alpha(theme::GREEN_GLOW, vis)),
                ToastKind::Error => (Icon::Info, theme::alpha(Color32::from_rgb(0xFF, 0xA8, 0x96), vis)),
                ToastKind::Info => (Icon::Sparkle, theme::alpha(theme::LIME, vis)),
            };
            icons::paint(
                &painter,
                icon,
                Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), vec2(17.0, 17.0)),
                tint,
                1.9,
            );
            painter.text(
                pos2(rect.left() + 44.0, rect.center().y),
                Align2::LEFT_CENTER,
                msg,
                font,
                theme::alpha(theme::HERO_TEXT, vis),
            );
        }
    }

    // -----------------------------------------------------------------------
    // Confetti
    // -----------------------------------------------------------------------

    fn paint_confetti(&mut self, ctx: &Context, now: f64) {
        let Some(start) = self.celebrate_started else {
            return;
        };
        let t = (now - start) as f32;
        if t < 0.0 || t > 3.1 {
            self.celebrate_started = None;
            return;
        }
        ctx.request_repaint();
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("planme_confetti")));
        let colors = [
            theme::GREEN_BRIGHT,
            theme::LIME,
            theme::AMBER_BRIGHT,
            theme::CLAY,
            Color32::from_rgb(0x6F, 0xB6, 0xF0),
            Color32::from_rgb(0xFF, 0xF7, 0xE6),
            Color32::from_rgb(0xB9, 0xA2, 0xF2),
        ];
        let fade = if t < 2.05 {
            1.0
        } else {
            (1.0 - (t - 2.05) / 1.05).clamp(0.0, 1.0)
        };
        let origin_x = screen.center().x;
        let origin_y = screen.top() + 86.0;
        for i in 0..92u64 {
            let r1 = rnd(i * 7 + 1);
            let r2 = rnd(i * 7 + 2);
            let r3 = rnd(i * 7 + 3);
            let r4 = rnd(i * 7 + 4);
            let r5 = rnd(i * 7 + 5);
            let r6 = rnd(i * 7 + 6);
            let sx = origin_x + (r1 - 0.5) * 140.0;
            let angle = -PI * 0.5 + (r2 - 0.5) * 1.95;
            let speed = 300.0 + r3 * 470.0;
            let vx = angle.cos() * speed;
            let vy = angle.sin() * speed;
            let x = sx + vx * t + (t * 2.7 + r4 * 6.28).sin() * (14.0 + r5 * 24.0) * (t * 0.8 + 0.2);
            let y = origin_y + vy * t + 0.5 * 430.0 * t * t;
            if y > screen.bottom() + 30.0 || x < screen.left() - 30.0 || x > screen.right() + 30.0 {
                continue;
            }
            let w = 5.0 + r4 * 5.5;
            let h = w * (0.4 + r5 * 0.36);
            let rot = r6 * TAU + t * (3.0 + r3 * 5.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let color = theme::alpha(colors[(i as usize) % colors.len()], fade);
            if i % 11 == 0 {
                painter.circle_filled(pos2(x, y), w * 0.34, color);
            } else {
                let (s, c) = (rot.sin(), rot.cos());
                let corners = [(-w * 0.5, -h * 0.5), (w * 0.5, -h * 0.5), (w * 0.5, h * 0.5), (-w * 0.5, h * 0.5)]
                    .iter()
                    .map(|(dx, dy)| pos2(x + dx * c - dy * s, y + dx * s + dy * c))
                    .collect::<Vec<Pos2>>();
                painter.add(egui::Shape::convex_polygon(corners, color, Stroke::NONE));
            }
        }
    }
}

fn model_ellipsize(s: &str, max_chars: usize) -> String {
    crate::model::ellipsize_chars(s.trim(), max_chars)
}

#[allow(dead_code)]
fn _unused(_: UiBuilder, _: Vec2, _: &Ui, _: FontId) {}

#[allow(dead_code)]
fn _keep_view(_: View, _: PaletteTarget) {}
