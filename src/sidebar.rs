//! The floating forest-green sidebar: brand, navigation, daily ritual card,
//! shortcut hints and the local profile row.

use crate::app::{sidebar_width, PlanmeApp, View};
use crate::icons::{self, Icon};
use crate::model::ItemKind;
use crate::theme;
use crate::widgets::{self, IconBtnKind};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Id, Rect, Sense, Stroke, StrokeKind,
    Ui, pos2, vec2,
};

impl PlanmeApp {
    pub fn paint_sidebar(&mut self, ui: &mut Ui, screen: Rect, now: f64) {
        let sb_w = sidebar_width(screen);
        let sb = Rect::from_min_max(
            pos2(screen.left() + 14.0, screen.top() + 14.0),
            pos2(screen.left() + 14.0 + sb_w, screen.bottom() - 14.0),
        );
        let radius = 28u8;

        // Shadow under the floating panel
        for (dy, grow, alpha) in [(6.0, 2.0, 28u8), (14.0, 8.0, 20), (26.0, 18.0, 12)] {
            let shadow = Rect::from_min_max(
                pos2(sb.left() - grow, sb.top() - grow + dy),
                pos2(sb.right() + grow, sb.bottom() + grow + dy),
            );
            ui.painter().rect_filled(
                shadow,
                CornerRadius::same((radius as f32 + grow) as u8),
                Color32::from_rgba_unmultiplied(0x0C, 0x16, 0x11, alpha),
            );
        }
        ui.painter().rect_filled(sb, CornerRadius::same(radius), theme::SIDEBAR);
        ui.painter().rect_stroke(
            sb,
            CornerRadius::same(radius),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 12)),
            StrokeKind::Inside,
        );
        // A soft wash of lighter green from the top of the panel.
        let wash = Rect::from_min_max(
            pos2(sb.left() + 1.0, sb.top() + 1.0),
            pos2(sb.right() - 1.0, sb.top() + 170.0),
        );
        ui.painter().rect_filled(
            wash,
            CornerRadius {
                nw: 27,
                ne: 27,
                sw: 0,
                se: 0,
            },
            Color32::from_rgba_unmultiplied(0x3F, 0xC9, 0x8B, 9),
        );

        // ---------------- Brand ----------------
        let logo_rect = Rect::from_min_size(pos2(sb.left() + 18.0, sb.top() + 18.0), vec2(36.0, 36.0));
        icons::paint_logo(
            ui.painter(),
            logo_rect,
            Color32::from_rgb(0x8E, 0xE3, 0xAE),
            theme::SIDEBAR,
        );
        ui.painter().text(
            pos2(logo_rect.right() + 10.0, sb.top() + 31.0),
            Align2::LEFT_CENTER,
            "Planme",
            theme::display(28.0),
            theme::HERO_TEXT,
        );
        widgets::tracked_text(
            ui.painter(),
            logo_rect.right() + 11.0,
            sb.top() + 47.0,
            "A QUIETER WORKSPACE",
            theme::font(7.6, theme::Weight::SemiBold),
            theme::SIDEBAR_FAINT,
            1.25,
            Align::LEFT,
        );

        // ---------------- Navigation ----------------
        widgets::tracked_text(
            ui.painter(),
            sb.left() + 22.0,
            sb.top() + 84.0,
            "WORKSPACE",
            theme::font(8.8, theme::Weight::Bold),
            theme::SIDEBAR_FAINT,
            1.5,
            Align::LEFT,
        );

        let editor_kind = self.editor.as_ref().map(|e| e.kind);
        let nav_items: [(&str, Icon, View, usize); 5] = [
            ("Home", Icon::Home, View::Dashboard, 0),
            (
                "Today",
                Icon::Sun,
                View::Planner,
                self.ws.open_task_count(self.today),
            ),
            (
                "Documents",
                Icon::Doc,
                View::Library(Some(ItemKind::Doc)),
                self.ws.count_kind(ItemKind::Doc),
            ),
            (
                "Notes",
                Icon::Note,
                View::Library(Some(ItemKind::Note)),
                self.ws.count_kind(ItemKind::Note),
            ),
            (
                "Scripts",
                Icon::Code,
                View::Library(Some(ItemKind::Script)),
                self.ws.count_kind(ItemKind::Script),
            ),
        ];

        let nav_top = sb.top() + 102.0;
        let mut clicked_nav: Option<View> = None;
        for (i, (label, icon, view, count)) in nav_items.into_iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(sb.left() + 12.0, nav_top + i as f32 * 46.0),
                vec2(sb_w - 24.0, 42.0),
            );
            let active = self.view == view
                || (self.view.is_editor()
                    && editor_kind.is_some()
                    && view == View::Library(editor_kind));
            let id = Id::new(("sidebar_nav", label));
            let resp = ui.interact(row, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let t = widgets::hover_amount(ui, id, resp.hovered());
            let p = ui.painter();
            if active {
                p.rect_filled(row, CornerRadius::same(13), Color32::from_rgb(0x22, 0x40, 0x33));
                p.rect_stroke(
                    row,
                    CornerRadius::same(13),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x7C, 0xEB, 0xAB, 26)),
                    StrokeKind::Inside,
                );
                let bar = Rect::from_center_size(pos2(row.left() + 1.0, row.center().y), vec2(3.0, 18.0));
                p.rect_filled(bar, CornerRadius::same(2), theme::GREEN_GLOW);
            } else if t > 0.001 {
                p.rect_filled(
                    row,
                    CornerRadius::same(13),
                    Color32::from_rgba_unmultiplied(255, 255, 255, (t * 12.0) as u8),
                );
            }
            let icon_color = if active {
                theme::LIME
            } else {
                theme::mix(theme::SIDEBAR_MUTED, theme::HERO_TEXT, t)
            };
            let icon_rect = Rect::from_center_size(pos2(row.left() + 26.0, row.center().y), vec2(17.0, 17.0));
            icons::paint(p, icon, icon_rect, icon_color, 1.8);
            p.text(
                pos2(row.left() + 44.0, row.center().y),
                Align2::LEFT_CENTER,
                label,
                theme::font(13.0, if active { theme::Weight::Bold } else { theme::Weight::Medium }),
                if active {
                    theme::HERO_TEXT
                } else {
                    theme::mix(theme::SIDEBAR_MUTED, theme::HERO_TEXT, t)
                },
            );
            if count > 0 {
                let badge = if view == View::Planner {
                    format!("{count} left")
                } else {
                    format!("{count}")
                };
                p.text(
                    pos2(row.right() - 14.0, row.center().y),
                    Align2::RIGHT_CENTER,
                    badge,
                    theme::font(10.4, theme::Weight::SemiBold),
                    if active {
                        theme::SIDEBAR_MUTED
                    } else {
                        theme::SIDEBAR_FAINT
                    },
                );
            }
            if resp.clicked() {
                clicked_nav = Some(view);
            }
        }

        // ---------------- Daily ritual card ----------------
        let data_rect = Rect::from_min_size(
            pos2(sb.left() + 12.0, sb.bottom() - 62.0),
            vec2(sb_w - 24.0, 50.0),
        );
        let hint_y = data_rect.top() - 22.0;
        let ritual_h = 142.0;
        let ritual_bottom = hint_y - 16.0;
        let ritual_rect = Rect::from_min_size(
            pos2(sb.left() + 12.0, ritual_bottom - ritual_h),
            vec2(sb_w - 24.0, ritual_h),
        );

        let stat = self.ws.day_stat(self.today);
        let complete = stat.complete();
        let remaining = stat.remaining();
        let ritual_id = Id::new("sidebar_ritual");
        let ritual_resp = ui.interact(ritual_rect, ritual_id, Sense::click());
        if ritual_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let rt = widgets::hover_amount(ui, ritual_id, ritual_resp.hovered());
        let p = ui.painter();
        let r_fill = if complete {
            theme::mix(Color32::from_rgb(0x1F, 0x44, 0x34), Color32::from_rgb(0x26, 0x54, 0x40), rt)
        } else {
            theme::mix(theme::SIDEBAR_2, Color32::from_rgb(0x22, 0x42, 0x34), rt)
        };
        let r_border = if complete {
            theme::mix(Color32::from_rgb(0x2F, 0x6A, 0x4E), theme::GREEN_BRIGHT, rt * 0.7)
        } else {
            theme::mix(theme::SIDEBAR_LINE, theme::GREEN, rt * 0.65)
        };
        p.rect_filled(ritual_rect, CornerRadius::same(18), r_fill);
        p.rect_stroke(
            ritual_rect,
            CornerRadius::same(18),
            Stroke::new(1.0, r_border),
            StrokeKind::Inside,
        );
        widgets::tracked_text(
            p,
            ritual_rect.left() + 15.0,
            ritual_rect.top() + 14.0,
            "TODAY'S RITUAL",
            theme::font(8.2, theme::Weight::Bold),
            theme::GREEN_GLOW,
            1.35,
            Align::LEFT,
        );
        if complete {
            icons::paint_spark(
                p,
                pos2(ritual_rect.right() - 22.0, ritual_rect.top() + 20.0),
                6.0,
                theme::LIME,
            );
        } else {
            let icon_rect = Rect::from_center_size(
                pos2(ritual_rect.right() - 23.0, ritual_rect.top() + 19.5),
                vec2(14.0, 14.0),
            );
            icons::paint(p, Icon::Leaf, icon_rect, theme::GREEN_GLOW, 1.6);
        }
        p.text(
            pos2(ritual_rect.left() + 15.0, ritual_rect.top() + 34.0),
            Align2::LEFT_TOP,
            if complete { "Today is green." } else { "Make today green." },
            theme::display(22.5),
            theme::HERO_TEXT,
        );
        let body = if complete {
            "Every task done. Let the evening be easy.".to_string()
        } else if stat.planned == 0 {
            "No tasks yet. Pick one small thing.".to_string()
        } else if remaining == 1 {
            format!("{} of {} done — one last step to green.", stat.done, stat.planned)
        } else {
            format!("{} of {} done — {} to go.", stat.done, stat.planned, remaining)
        };
        crate::app::paint_wrapped(
            p,
            pos2(ritual_rect.left() + 15.0, ritual_rect.top() + 66.0),
            &body,
            theme::font(11.0, theme::Weight::Medium),
            theme::SIDEBAR_MUTED,
            ritual_rect.width() - 30.0,
            Some(16.0),
        );
        let bar = Rect::from_min_size(
            pos2(ritual_rect.left() + 15.0, ritual_rect.bottom() - 32.0),
            vec2(ritual_rect.width() - 30.0, 5.0),
        );
        crate::app::paint_progress(
            p,
            bar,
            stat.ratio(),
            Color32::from_rgb(0x2B, 0x47, 0x3A),
            if complete { theme::GREEN_GLOW } else { theme::GREEN_BRIGHT },
        );
        p.text(
            pos2(ritual_rect.left() + 15.0, ritual_rect.bottom() - 14.0),
            Align2::LEFT_CENTER,
            if complete { "Lovely work today" } else { "Open today" },
            theme::font(10.8, theme::Weight::SemiBold),
            if complete { theme::GREEN_GLOW } else { theme::LIME },
        );
        let arrow_rect = Rect::from_center_size(
            pos2(ritual_rect.right() - 22.0, ritual_rect.bottom() - 14.0),
            vec2(13.0, 13.0),
        );
        icons::paint(p, Icon::ArrowRight, arrow_rect, theme::LIME, 1.9);
        if ritual_resp.clicked() {
            self.planner_date = self.today;
            self.go(View::Planner);
        }

        // ---------------- Shortcut hints ----------------
        paint_shortcut_hints(
            ui.painter(),
            sb.left() + 18.0,
            hint_y,
            &[("Ctrl K", "Search"), ("Ctrl S", "Save")],
        );

        // ---------------- Profile / data row ----------------
        let p = ui.painter();
        p.line_segment(
            [
                pos2(data_rect.left() + 4.0, data_rect.top() - 2.0),
                pos2(data_rect.right() - 4.0, data_rect.top() - 2.0),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 14)),
        );
        let initial = self.ws.first_name().chars().next().unwrap_or('M').to_string();
        widgets::paint_avatar(
            p,
            pos2(data_rect.left() + 20.0, data_rect.center().y),
            16.0,
            Color32::from_rgb(0x25, 0x45, 0x38),
            theme::LIME,
            &initial,
            theme::font(12.5, theme::Weight::Bold),
        );
        let folder_rect = Rect::from_center_size(
            pos2(data_rect.right() - 16.0, data_rect.center().y),
            vec2(32.0, 32.0),
        );
        let name_max = folder_rect.left() - 8.0 - (data_rect.left() + 44.0);
        let name_font = theme::font(13.0, theme::Weight::Bold);
        let name = widgets::ellipsize(p, &self.ws.first_name(), &name_font, name_max);
        p.text(
            pos2(data_rect.left() + 44.0, data_rect.center().y - 8.0),
            Align2::LEFT_CENTER,
            name,
            name_font,
            theme::HERO_TEXT,
        );
        p.text(
            pos2(data_rect.left() + 44.0, data_rect.center().y + 9.0),
            Align2::LEFT_CENTER,
            "Local workspace",
            theme::font(10.3, theme::Weight::Medium),
            theme::SIDEBAR_FAINT,
        );
        let folder_resp = widgets::icon_button(
            ui,
            folder_rect,
            Id::new("open_data_folder"),
            Icon::Folder,
            IconBtnKind::DarkGhost,
            16.0,
            9,
            true,
        );
        let folder_resp = folder_resp.on_hover_text("Open data folder");
        if folder_resp.clicked() {
            self.open_data_folder(now);
        }

        if let Some(view) = clicked_nav {
            self.new_menu_open = false;
            self.go(view);
        }
    }
}

fn paint_shortcut_hints(painter: &egui::Painter, x: f32, center_y: f32, hints: &[(&str, &str)]) {
    let mut cx = x;
    let label_font = theme::font(10.3, theme::Weight::Medium);
    for (i, (key, label)) in hints.iter().enumerate() {
        if i > 0 {
            cx += 14.0;
        }
        let cap = crate::app::paint_keycap(painter, pos2(cx, center_y), key, true);
        cx = cap.right() + 5.0;
        painter.text(
            pos2(cx, center_y),
            Align2::LEFT_CENTER,
            *label,
            label_font.clone(),
            theme::SIDEBAR_FAINT,
        );
        cx += widgets::text_width(painter, label, &label_font);
    }
}
