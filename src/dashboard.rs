//! The Home view: the Momentum hero with its GitHub-style completion grid,
//! today's focus tasks, recent items, and quick capture.

use crate::app::{
    kind_noun, paint_card, paint_progress, PlanmeApp, View,
};
use crate::icons::{self, Icon};
use crate::model::{self, Category, Item, ItemKind, Priority, Task};
use crate::theme;
use crate::widgets::{self, FieldStyle, IconBtnKind};
use chrono::{Datelike, Duration, Local, NaiveDate};
use eframe::egui::{
    Align, Align2, Color32, Context, CornerRadius, CursorIcon, Id, Key, LayerId, Order, Rect,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

const HERO_H: f32 = 352.0;
const BOTTOM_H: f32 = 384.0;
const HEAT_STEP: f32 = 18.0;
const HEAT_CELL: f32 = 14.0;

fn green_shade(planned: u32) -> Color32 {
    match planned {
        0 | 1 => Color32::from_rgb(0x1F, 0x79, 0x53),
        2 => Color32::from_rgb(0x26, 0x92, 0x61),
        3 => Color32::from_rgb(0x31, 0xAD, 0x73),
        4 => Color32::from_rgb(0x48, 0xCA, 0x89),
        _ => Color32::from_rgb(0x77, 0xE3, 0xA6),
    }
}

fn next_category(c: Category) -> Category {
    let all = Category::ALL;
    let idx = all.iter().position(|x| *x == c).unwrap_or(0);
    all[(idx + 1) % all.len()]
}

fn next_priority(p: Priority) -> Priority {
    let all = Priority::ALL;
    let idx = all.iter().position(|x| *x == p).unwrap_or(1);
    all[(idx + 1) % all.len()]
}

fn priority_ink(p: Priority) -> Color32 {
    match p {
        Priority::Low => theme::GREEN_DARK,
        Priority::Medium => theme::AMBER_INK,
        Priority::High => theme::CLAY_INK,
    }
}

fn priority_soft(p: Priority) -> Color32 {
    match p {
        Priority::Low => theme::GREEN_SOFT,
        Priority::Medium => theme::AMBER_SOFT,
        Priority::High => theme::CLAY_SOFT,
    }
}

struct TaskRowIds {
    check: Id,
    trash: Id,
}

fn paint_task_row(
    ui: &mut Ui,
    row: Rect,
    task: &Task,
    id_salt: &'static str,
    show_category_label: bool,
) -> (bool, bool) {
    let row_id = Id::new((id_salt, "row", &task.id));
    let hovered = ui.rect_contains_pointer(row);
    let rt = widgets::hover_amount(ui, row_id, hovered);
    let p = ui.painter();
    if rt > 0.001 {
        p.rect_filled(row, CornerRadius::same(12), theme::mix(theme::CARD, theme::CARD_SOFT, rt));
    }

    let ids = TaskRowIds {
        check: Id::new((id_salt, "check", &task.id)),
        trash: Id::new((id_salt, "trash", &task.id)),
    };
    let cb_center = pos2(row.left() + 22.0, row.center().y);
    let cb_rect = Rect::from_center_size(cb_center, vec2(21.0, 21.0));
    let cb_resp = ui.interact(cb_rect.expand(5.0), ids.check, Sense::click());
    if cb_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let ct = widgets::hover_amount(ui, ids.check, cb_resp.hovered());
    widgets::paint_round_check(ui.painter(), cb_rect, task.done, ct, theme::CARD_BRIGHT);

    let title_x = row.left() + 44.0;
    let title_font = theme::font(13.0, if task.done { theme::Weight::Medium } else { theme::Weight::SemiBold });
    let meta_font = theme::font(10.4, theme::Weight::Medium);
    let title_center_y = row.top() + 15.0;
    let meta_center_y = row.top() + 32.0;

    let trash_rect = Rect::from_center_size(pos2(row.right() - 22.0, row.center().y), vec2(28.0, 28.0));
    let max_title_w = (trash_rect.left() - 8.0 - title_x).max(40.0);
    let title = widgets::ellipsize(ui.painter(), &task.title, &title_font, max_title_w);
    let title_color = if task.done { theme::alpha(theme::MUTED, 0.82) } else { theme::INK };
    let title_rect = ui.painter().text(
        pos2(title_x, title_center_y),
        Align2::LEFT_CENTER,
        &title,
        title_font,
        title_color,
    );
    if task.done {
        ui.painter().line_segment(
            [
                pos2(title_rect.left() - 1.0, title_center_y + 0.5),
                pos2(title_rect.right() + 1.0, title_center_y + 0.5),
            ],
            Stroke::new(1.1, theme::alpha(theme::MUTED, 0.75)),
        );
    }

    // Meta line: category dot + label, priority dot + label
    let p = ui.painter();
    let cat_color = task.category.color();
    let cat_w = {
        p.circle_filled(pos2(title_x + 3.0, meta_center_y), 2.7, cat_color);
        let cat_label = if show_category_label { task.category.label() } else { task.category.label() };
        let r = p.text(
            pos2(title_x + 10.0, meta_center_y),
            Align2::LEFT_CENTER,
            cat_label,
            meta_font.clone(),
            theme::MUTED,
        );
        r.width()
    };
    let pri_x = title_x + 10.0 + cat_w + 13.0;
    p.circle_filled(pos2(pri_x + 3.0, meta_center_y), 2.7, task.priority.color());
    p.text(
        pos2(pri_x + 10.0, meta_center_y),
        Align2::LEFT_CENTER,
        task.priority.label(),
        meta_font,
        priority_ink(task.priority),
    );

    let trash_resp = widgets::icon_button(
        ui,
        trash_rect,
        ids.trash,
        Icon::Trash,
        IconBtnKind::Danger,
        14.5,
        9,
        true,
    );
    (cb_resp.clicked(), trash_resp.clicked())
}

impl PlanmeApp {
    pub fn dashboard_ui(&mut self, ui: &mut Ui, content: Rect, now: f64) {
        let width = content.width();
        ScrollArea::vertical()
            .id_salt("dashboard_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(width);
                let (hero_rect, _) = ui.allocate_exact_size(vec2(width, HERO_H), Sense::hover());
                self.dashboard_hero(ui, hero_rect, now);
                ui.add_space(18.0);
                let (bottom_rect, _) = ui.allocate_exact_size(vec2(width, BOTTOM_H), Sense::hover());
                self.dashboard_bottom(ui, bottom_rect, now);
                ui.add_space(8.0);
            });
    }

    // -----------------------------------------------------------------------
    // Momentum hero
    // -----------------------------------------------------------------------

    fn dashboard_hero(&mut self, ui: &mut Ui, hero: Rect, now: f64) {
        let hero_radius = 26u8;
        paint_card(
            ui.painter(),
            hero,
            hero_radius,
            theme::HERO_BG,
            Color32::from_rgba_unmultiplied(0x7C, 0xEB, 0xAB, 18),
        );

        let today = self.today;
        let stat_today = self.ws.day_stat(today);
        let complete = stat_today.complete();

        let panel_w = 274.0_f32.min(hero.width() * 0.32);
        let panel = Rect::from_min_max(
            pos2(hero.right() - 20.0 - panel_w, hero.top() + 20.0),
            pos2(hero.right() - 20.0, hero.bottom() - 20.0),
        );

        // ---------------- Left: title + heatmap ----------------
        let left_x = hero.left() + 28.0;
        let region_right = panel.left() - 20.0;
        let top = hero.top() + 24.0;
        let p = ui.painter();
        widgets::tracked_text(
            p,
            left_x,
            top,
            "CONSISTENCY, QUIETLY KEPT",
            theme::font(8.8, theme::Weight::Bold),
            theme::GREEN_GLOW,
            1.55,
            Align::LEFT,
        );
        p.text(
            pos2(left_x, top + 14.0),
            Align2::LEFT_TOP,
            "Momentum",
            theme::display(37.0),
            theme::HERO_TEXT,
        );
        p.text(
            pos2(left_x, top + 68.0),
            Align2::LEFT_CENTER,
            "A square turns green only when every task for that day is done.",
            theme::font(11.8, theme::Weight::Medium),
            theme::HERO_MUTED,
        );

        let grid_x = left_x + 34.0;
        let available = (region_right - grid_x).max(HEAT_STEP * 16.0);
        let weeks = ((available / HEAT_STEP).floor() as i64).clamp(16, 30);
        let today_monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
        let start = today_monday - Duration::days((weeks - 1) * 7);
        let grid_top = top + 110.0;

        // Month labels
        let mut prev_month: Option<u32> = None;
        for col in 0..weeks {
            let monday = start + Duration::days(col * 7);
            let m = monday.month();
            if prev_month != Some(m) {
                ui.painter().text(
                    pos2(grid_x + col as f32 * HEAT_STEP, grid_top - 20.0),
                    Align2::LEFT_CENTER,
                    model::month_short(m),
                    theme::font(9.6, theme::Weight::Medium),
                    theme::HERO_MUTED,
                );
            }
            prev_month = Some(m);
        }
        // Weekday labels
        for (row, label) in [(0usize, "Mon"), (2, "Wed"), (4, "Fri")] {
            ui.painter().text(
                pos2(grid_x - 9.0, grid_top + row as f32 * HEAT_STEP + HEAT_CELL * 0.5),
                Align2::RIGHT_CENTER,
                label,
                theme::font(9.5, theme::Weight::Medium),
                theme::HERO_MUTED,
            );
        }

        let celebrate_elapsed = self
            .celebrate_started
            .map(|s| (now - s) as f32)
            .filter(|t| *t >= 0.0 && *t < 1.8);

        let mut hovered: Option<(NaiveDate, Rect)> = None;
        let mut clicked_date: Option<NaiveDate> = None;

        for col in 0..weeks {
            for row in 0..7usize {
                let date = start + Duration::days(col * 7 + row as i64);
                let future = date > today;
                let cell_rect = Rect::from_min_size(
                    pos2(
                        grid_x + col as f32 * HEAT_STEP,
                        grid_top + row as f32 * HEAT_STEP,
                    ),
                    vec2(HEAT_CELL, HEAT_CELL),
                );
                let id = Id::new(("heat_cell", date.num_days_from_ce()));
                let resp = if future {
                    ui.interact(cell_rect.expand(2.0), id, Sense::hover())
                } else {
                    ui.interact(cell_rect.expand(1.5), id, Sense::click())
                };
                let is_hovered = resp.hovered();
                if is_hovered {
                    if !future {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    hovered = Some((date, cell_rect));
                }

                let stat = if future {
                    model::DayStat::default()
                } else {
                    self.ws.day_stat(date)
                };
                let base = if future {
                    theme::HERO_FUTURE
                } else if stat.planned == 0 {
                    theme::HERO_EMPTY
                } else if stat.complete() {
                    green_shade(stat.planned)
                } else if date == today {
                    Color32::from_rgb(0x98, 0x6C, 0x30)
                } else {
                    theme::HERO_MISSED
                };
                let fill = if is_hovered {
                    if future {
                        theme::mix(base, Color32::WHITE, 0.06)
                    } else {
                        theme::mix(base, Color32::WHITE, 0.16)
                    }
                } else {
                    base
                };
                let painter = ui.painter();
                painter.rect_filled(cell_rect, CornerRadius::same(4), fill);

                // Today's gold ring while incomplete.
                if date == today && !stat.complete() {
                    let ring = cell_rect.expand(1.6);
                    painter.rect_stroke(
                        ring,
                        CornerRadius::same(5),
                        Stroke::new(1.7, theme::AMBER_BRIGHT),
                        StrokeKind::Middle,
                    );
                }
                // Hover inner highlight.
                if is_hovered && !future {
                    painter.rect_stroke(
                        cell_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 80)),
                        StrokeKind::Inside,
                    );
                }
                // Pulse when today turns green.
                if date == today && stat.complete() {
                    if let Some(elapsed) = celebrate_elapsed {
                        let fade = (1.0 - elapsed / 1.8).clamp(0.0, 1.0);
                        let beat = ((elapsed * 9.0).sin() * 0.5 + 0.5).powf(1.4);
                        let grow = 1.0 + beat * 3.6 + elapsed * 1.3;
                        painter.rect_stroke(
                            cell_rect.expand(grow),
                            CornerRadius::same((5.0 + grow) as u8),
                            Stroke::new(1.8, theme::alpha(theme::GREEN_GLOW, fade * 0.92)),
                            StrokeKind::Middle,
                        );
                        painter.rect_filled(
                            cell_rect.expand(1.0 + beat * 2.0),
                            CornerRadius::same(6),
                            theme::alpha(theme::GREEN_GLOW, fade * 0.13),
                        );
                    }
                }
                if resp.clicked() && !future {
                    clicked_date = Some(date);
                }
            }
        }

        // Legend
        let legend_center_y = grid_top + 6.0 * HEAT_STEP + HEAT_CELL + 23.0;
        let p = ui.painter();
        let less_font = theme::font(10.2, theme::Weight::Medium);
        let less = "Less";
        p.text(
            pos2(grid_x, legend_center_y),
            Align2::LEFT_CENTER,
            less,
            less_font.clone(),
            theme::HERO_MUTED,
        );
        let mut sx = grid_x + widgets::text_width(p, less, &less_font) + 9.0;
        for n in 1..=5u32 {
            let sw = Rect::from_center_size(pos2(sx + 5.0, legend_center_y), vec2(10.0, 10.0));
            p.rect_filled(sw, CornerRadius::same(3), green_shade(n));
            sx += 14.0;
        }
        p.text(
            pos2(sx + 4.0, legend_center_y),
            Align2::LEFT_CENTER,
            "More",
            less_font.clone(),
            theme::HERO_MUTED,
        );
        let hint_font = theme::font(10.0, theme::Weight::Medium);
        let hint = "Click any day to open its plan";
        let hint_w = widgets::text_width(p, hint, &hint_font);
        if grid_x + 190.0 < region_right - hint_w {
            p.text(
                pos2(region_right, legend_center_y),
                Align2::RIGHT_CENTER,
                hint,
                hint_font,
                theme::HERO_MUTED,
            );
        }

        // ---------------- Right: today's progress panel ----------------
        let panel_id = Id::new("hero_today_panel");
        let panel_resp = ui.interact(panel, panel_id, Sense::click());
        if panel_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let pt = widgets::hover_amount(ui, panel_id, panel_resp.hovered());
        let p = ui.painter();
        p.rect_filled(
            panel,
            CornerRadius::same(20),
            theme::mix(theme::HERO_PANEL, Color32::from_rgb(0x22, 0x43, 0x35), pt),
        );
        p.rect_stroke(
            panel,
            CornerRadius::same(20),
            Stroke::new(
                1.0,
                theme::mix(theme::HERO_PANEL_LINE, theme::GREEN_BRIGHT, pt * 0.55),
            ),
            StrokeKind::Inside,
        );
        let left = panel.left() + 18.0;
        let right = panel.right() - 18.0;
        let rel = |y: f32| panel.top() + y;

        widgets::tracked_text(
            p,
            left,
            rel(16.0),
            "TODAY'S PROGRESS",
            theme::font(8.5, theme::Weight::Bold),
            theme::HERO_MUTED,
            1.25,
            Align::LEFT,
        );
        let date_tag = format!("{} {}", model::weekday_short(today).to_uppercase(), today.day());
        widgets::tracked_text(
            p,
            right,
            rel(16.0),
            &date_tag,
            theme::font(8.5, theme::Weight::Bold),
            theme::GREEN_GLOW,
            1.25,
            Align::RIGHT,
        );

        // Big count
        let big_font = theme::display(44.0);
        let done_str = format!("{}", stat_today.done);
        let done_w = widgets::text_width(p, &done_str, &big_font);
        let big_rect = p.text(
            pos2(left, rel(62.0)),
            Align2::LEFT_CENTER,
            &done_str,
            big_font,
            theme::HERO_TEXT,
        );
        let _ = big_rect;
        p.text(
            pos2(left + done_w + 3.0, rel(66.0)),
            Align2::LEFT_CENTER,
            format!("/ {}", stat_today.planned),
            theme::display(28.0),
            theme::HERO_MUTED,
        );
        p.text(
            pos2(left, rel(94.0)),
            Align2::LEFT_CENTER,
            if stat_today.planned == 1 { "task complete" } else { "tasks complete" },
            theme::font(12.0, theme::Weight::Medium),
            theme::HERO_MUTED,
        );

        // Progress bar
        let bar = Rect::from_min_size(pos2(left, rel(114.0)), vec2(right - left, 7.0));
        paint_progress(
            p,
            bar,
            stat_today.ratio(),
            theme::HERO_PANEL_LINE,
            if complete { theme::GREEN_GLOW } else { theme::GREEN_BRIGHT },
        );

        // Status line
        let (dot_color, status, status_color) = if complete {
            (
                theme::GREEN_GLOW,
                "Today is green — every task done.".to_string(),
                theme::LIME,
            )
        } else if stat_today.planned == 0 {
            (theme::HERO_MUTED, "No tasks planned for today yet.".to_string(), theme::HERO_MUTED)
        } else if stat_today.remaining() == 1 {
            (theme::AMBER_BRIGHT, "1 task left to turn today green.".to_string(), theme::HERO_TEXT)
        } else {
            (
                theme::AMBER_BRIGHT,
                format!("{} tasks left to turn today green.", stat_today.remaining()),
                theme::HERO_TEXT,
            )
        };
        p.circle_filled(pos2(left + 4.0, rel(139.0)), 3.4, dot_color);
        p.text(
            pos2(left + 14.0, rel(139.0)),
            Align2::LEFT_CENTER,
            status,
            theme::font(11.3, theme::Weight::Medium),
            status_color,
        );

        p.line_segment(
            [pos2(left, rel(158.0)), pos2(right, rel(158.0))],
            Stroke::new(1.0, theme::HERO_PANEL_LINE),
        );

        // Stats grid
        let cur = self.ws.current_streak(today);
        let best = self.ws.best_streak(today);
        let rate = self.ws.completion_rate(today, 30);
        let all_green = self
            .ws
            .earliest_date()
            .map(|e| self.ws.complete_days_since(e, today))
            .unwrap_or(0);
        let day_label = |n: u32| if n == 1 { format!("{n} day") } else { format!("{n} days") };
        let col2 = left + (right - left - 12.0) * 0.5 + 12.0;
        let stats: [(&str, String, f32, f32); 4] = [
            ("CURRENT STREAK", day_label(cur), left, 178.0),
            ("BEST STREAK", day_label(best), col2, 178.0),
            ("30-DAY RATE", format!("{:.0}%", rate * 100.0), left, 236.0),
            ("GREEN DAYS", format!("{all_green}"), col2, 236.0),
        ];
        for (label, value, x, label_top) in stats {
            widgets::tracked_text(
                p,
                x,
                rel(label_top),
                label,
                theme::font(8.1, theme::Weight::Bold),
                theme::HERO_MUTED,
                1.05,
                Align::LEFT,
            );
            p.text(
                pos2(x, rel(label_top + 25.0)),
                Align2::LEFT_CENTER,
                value,
                theme::display(25.0),
                theme::HERO_TEXT,
            );
        }
        if panel_resp.clicked() {
            self.planner_date = today;
            self.go(View::Planner);
        }

        // Hover tooltip for the heatmap cell (screen coordinates, top layer).
        if let Some((date, cell_rect)) = hovered {
            let stat = self.ws.day_stat(date);
            paint_heat_tooltip(ui.ctx(), date, cell_rect, today, stat);
        }
        if let Some(date) = clicked_date {
            self.planner_date = date;
            self.go(View::Planner);
        }
    }

    // -----------------------------------------------------------------------
    // Bottom row
    // -----------------------------------------------------------------------

    fn dashboard_bottom(&mut self, ui: &mut Ui, area: Rect, now: f64) {
        let gap = 16.0;
        let left_w = ((area.width() - gap) * 0.585).round();
        let left_rect = Rect::from_min_size(area.min, vec2(left_w, area.height()));
        let right_x = area.left() + left_w + gap;
        let right_w = area.right() - right_x;
        let recent_rect = Rect::from_min_size(pos2(right_x, area.top()), vec2(right_w, 232.0));
        let quick_rect = Rect::from_min_size(
            pos2(right_x, recent_rect.bottom() + 14.0),
            vec2(right_w, area.bottom() - recent_rect.bottom() - 14.0),
        );

        widgets::in_rect(ui, left_rect, |ui| {
            self.dashboard_focus(ui, left_rect, now);
        });
        widgets::in_rect(ui, recent_rect, |ui| {
            self.dashboard_recent(ui, recent_rect, now);
        });
        widgets::in_rect(ui, quick_rect, |ui| {
            self.dashboard_quick(ui, quick_rect, now);
        });
    }

    fn dashboard_focus(&mut self, ui: &mut Ui, r: Rect, now: f64) {
        paint_card(ui.painter(), r, 22, theme::CARD, theme::BORDER);
        let pad = 22.0;
        let today = self.today;
        let stat = self.ws.day_stat(today);
        let tasks: Vec<Task> = self.ws.tasks_for(today).into_iter().cloned().collect();

        // Header
        ui.painter().text(
            pos2(r.left() + pad, r.top() + 18.0),
            Align2::LEFT_TOP,
            "Today's focus",
            theme::display(25.5),
            theme::INK,
        );
        let (sub, sub_color) = if stat.planned == 0 {
            ("A blank page for today.".to_string(), theme::MUTED)
        } else if stat.complete() {
            (
                format!(
                    "All {} {} complete — today is green.",
                    stat.planned,
                    if stat.planned == 1 { "task" } else { "tasks" }
                ),
                theme::GREEN_DARK,
            )
        } else {
            (
                format!(
                    "{} of {} complete · {} left",
                    stat.done,
                    stat.planned,
                    stat.remaining()
                ),
                theme::MUTED,
            )
        };
        ui.painter().text(
            pos2(r.left() + pad, r.top() + 58.0),
            Align2::LEFT_CENTER,
            &sub,
            theme::font(11.4, theme::Weight::Medium),
            sub_color,
        );

        // "Open planner" link
        let link_rect = Rect::from_min_size(pos2(r.right() - 16.0 - 108.0, r.top() + 20.0), vec2(108.0, 28.0));
        let link_resp = ui.interact(link_rect, Id::new("focus_open_planner"), Sense::click());
        if link_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let lt = widgets::hover_amount(ui, Id::new("focus_open_planner"), link_resp.hovered());
        if lt > 0.001 {
            ui.painter().rect_filled(link_rect, CornerRadius::same(9), theme::alpha(theme::CARD_SOFT, lt));
        }
        let link_label = "Open planner";
        let lf = theme::font(11.2, theme::Weight::SemiBold);
        let lw = widgets::text_width(ui.painter(), link_label, &lf);
        let ax = link_rect.right() - 10.0 - 13.0;
        ui.painter().text(
            pos2(ax - 5.0, link_rect.center().y),
            Align2::RIGHT_CENTER,
            link_label,
            lf,
            theme::mix(theme::GREEN_DARK, theme::INK, lt * 0.4),
        );
        icons::paint(
            ui.painter(),
            Icon::ArrowRight,
            Rect::from_center_size(pos2(link_rect.right() - 16.0, link_rect.center().y), vec2(12.0, 12.0)),
            theme::GREEN_DARK,
            1.9,
        );
        let _ = lw;
        if link_resp.clicked() {
            self.planner_date = today;
            self.go(View::Planner);
        }

        // Task list
        let list_top = r.top() + 82.0;
        let add_y = r.bottom() - 20.0 - 38.0;
        let row_h = 44.0;
        let step = 46.0;
        let mut pending_delete: Option<String> = None;

        if tasks.is_empty() {
            let cx = r.center().x;
            let mid = (list_top + add_y) * 0.5 - 8.0;
            ui.painter().circle_filled(pos2(cx, mid - 24.0), 24.0, theme::GREEN_SOFT);
            icons::paint(
                ui.painter(),
                Icon::Leaf,
                Rect::from_center_size(pos2(cx, mid - 24.0), vec2(20.0, 20.0)),
                theme::GREEN,
                1.8,
            );
            ui.painter().text(
                pos2(cx, mid + 18.0),
                Align2::CENTER_CENTER,
                "Nothing planned for today.",
                theme::display(21.0),
                theme::INK,
            );
            ui.painter().text(
                pos2(cx, mid + 40.0),
                Align2::CENTER_CENTER,
                "Add a small first step below.",
                theme::font(11.3, theme::Weight::Medium),
                theme::MUTED,
            );
        } else {
            for (i, task) in tasks.iter().take(5).enumerate() {
                let row = Rect::from_min_size(
                    pos2(r.left() + 14.0, list_top + i as f32 * step),
                    vec2(r.width() - 28.0, row_h),
                );
                let (check_clicked, trash_clicked) =
                    paint_task_row(ui, row, task, "dash_task", true);
                if check_clicked {
                    self.toggle_task(&task.id, now);
                }
                if trash_clicked {
                    pending_delete = Some(task.id.clone());
                }
            }
            if tasks.len() > 5 {
                ui.painter().text(
                    pos2(r.right() - 22.0, r.bottom() - 64.0),
                    Align2::RIGHT_BOTTOM,
                    format!("+ {} more in the planner", tasks.len() - 5),
                    theme::font(10.2, theme::Weight::SemiBold),
                    theme::MUTED,
                );
            }
        }
        if let Some(id) = pending_delete {
            self.request_delete_task(&id);
        }

        // Quick add row: [ field ] [ category chip ] [ priority chip ]
        let row_x = r.left() + pad;
        let row_w = r.width() - pad * 2.0;
        let cat_w = 78.0;
        let pri_w = 86.0;
        let gap = 6.0;
        let field_w = (row_w - cat_w - pri_w - gap * 2.0).max(120.0);
        let field_rect = Rect::from_min_size(pos2(row_x, add_y), vec2(field_w, 38.0));
        let cat_rect = Rect::from_min_size(pos2(field_rect.right() + gap, add_y), vec2(cat_w, 38.0));
        let pri_rect = Rect::from_min_size(pos2(cat_rect.right() + gap, add_y), vec2(pri_w, 38.0));

        let quick_id = Id::new("quick_task_input");
        let style = FieldStyle::light();
        let resp = widgets::text_field(
            ui,
            field_rect,
            quick_id,
            &mut self.quick_title,
            "Add a task for today…",
            theme::font(12.5, theme::Weight::Medium),
            style,
            34.0,
            10.0,
        );
        icons::paint(
            ui.painter(),
            Icon::Plus,
            Rect::from_center_size(pos2(field_rect.left() + 18.0, field_rect.center().y), vec2(14.0, 14.0)),
            theme::MUTED,
            1.9,
        );
        let enter = (resp.lost_focus() || resp.has_focus())
            && ui.input(|i| i.key_pressed(Key::Enter));
        if enter {
            let had_text = !self.quick_title.trim().is_empty();
            if had_text {
                self.add_quick_task(now);
            }
            resp.request_focus();
        }

        let cat_resp = crate::app::cycle_chip(
            ui,
            cat_rect,
            Id::new("quick_category_chip"),
            self.quick_category.label(),
            self.quick_category.color(),
            self.quick_category.soft(),
            self.quick_category.ink(),
            theme::font(11.4, theme::Weight::SemiBold),
            true,
        )
        .on_hover_text("Click to change category");
        if cat_resp.clicked() {
            self.quick_category = next_category(self.quick_category);
        }
        let pri_resp = crate::app::cycle_chip(
            ui,
            pri_rect,
            Id::new("quick_priority_chip"),
            self.quick_priority.label(),
            self.quick_priority.color(),
            priority_soft(self.quick_priority),
            priority_ink(self.quick_priority),
            theme::font(11.4, theme::Weight::SemiBold),
            true,
        )
        .on_hover_text("Click to change priority");
        if pri_resp.clicked() {
            self.quick_priority = next_priority(self.quick_priority);
        }
    }

    fn dashboard_recent(&mut self, ui: &mut Ui, r: Rect, now: f64) {
        paint_card(ui.painter(), r, 22, theme::CARD, theme::BORDER);
        let now_dt = Local::now();
        let items: Vec<Item> = self.ws.recent_items(3).into_iter().cloned().collect();

        ui.painter().text(
            pos2(r.left() + 20.0, r.top() + 16.0),
            Align2::LEFT_TOP,
            "Recent items",
            theme::display(23.0),
            theme::INK,
        );

        // View all link
        let link_rect = Rect::from_min_size(pos2(r.right() - 16.0 - 84.0, r.top() + 15.0), vec2(84.0, 28.0));
        let link_resp = ui.interact(link_rect, Id::new("recent_view_all"), Sense::click());
        if link_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let lt = widgets::hover_amount(ui, Id::new("recent_view_all"), link_resp.hovered());
        if lt > 0.001 {
            ui.painter().rect_filled(link_rect, CornerRadius::same(9), theme::alpha(theme::CARD_SOFT, lt));
        }
        ui.painter().text(
            pos2(link_rect.right() - 25.0, link_rect.center().y),
            Align2::RIGHT_CENTER,
            "View all",
            theme::font(11.2, theme::Weight::SemiBold),
            theme::mix(theme::GREEN_DARK, theme::INK, lt * 0.4),
        );
        icons::paint(
            ui.painter(),
            Icon::ArrowRight,
            Rect::from_center_size(pos2(link_rect.right() - 15.0, link_rect.center().y), vec2(12.0, 12.0)),
            theme::GREEN_DARK,
            1.9,
        );
        let mut go_library = link_resp.clicked();

        let list_top = r.top() + 56.0;
        let mut open_id: Option<String> = None;
        if items.is_empty() {
            ui.painter().text(
                pos2(r.center().x, list_top + 68.0),
                Align2::CENTER_CENTER,
                "Nothing here yet. Capture your first thought below.",
                theme::font(11.5, theme::Weight::Medium),
                theme::MUTED,
            );
        }
        for (i, item) in items.iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(r.left() + 10.0, list_top + i as f32 * 51.0),
                vec2(r.width() - 20.0, 50.0),
            );
            let id = Id::new(("recent_row", &item.id));
            let resp = ui.interact(row, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let rt = widgets::hover_amount(ui, id, resp.hovered());
            let p = ui.painter();
            if rt > 0.001 {
                p.rect_filled(row, CornerRadius::same(12), theme::mix(theme::CARD, theme::CARD_SOFT, rt));
            }
            let tile = Rect::from_center_size(pos2(row.left() + 28.0, row.center().y), vec2(34.0, 34.0));
            p.rect_filled(tile, CornerRadius::same(10), item.kind.soft());
            icons::paint(
                p,
                item.kind.icon(),
                Rect::from_center_size(tile.center(), vec2(16.0, 16.0)),
                item.kind.ink(),
                1.85,
            );
            let chevron = Rect::from_center_size(pos2(row.right() - 17.0, row.center().y), vec2(14.0, 14.0));
            icons::paint(
                p,
                Icon::ChevronRight,
                chevron,
                theme::mix(theme::alpha(theme::MUTED, 0.6), theme::INK, rt),
                1.9,
            );
            let title_x = row.left() + 56.0;
            let max_w = chevron.left() - 8.0 - title_x;
            let title_font = theme::font(12.8, theme::Weight::SemiBold);
            let title = widgets::ellipsize(p, &item.title, &title_font, max_w.max(50.0));
            p.text(
                pos2(title_x, row.center().y - 8.0),
                Align2::LEFT_CENTER,
                title,
                title_font,
                theme::INK,
            );
            let meta_font = theme::font(10.4, theme::Weight::Medium);
            let meta_raw = format!(
                "{} · edited {}",
                kind_noun(item.kind),
                model::relative_time(item.updated_at, now_dt)
            );
            let meta = widgets::ellipsize(p, &meta_raw, &meta_font, max_w.max(50.0));
            p.text(
                pos2(title_x, row.center().y + 9.0),
                Align2::LEFT_CENTER,
                meta,
                meta_font,
                theme::MUTED,
            );
            if resp.clicked() {
                open_id = Some(item.id.clone());
            }
        }
        if let Some(id) = open_id {
            self.open_editor(&id, View::Dashboard, now);
            return;
        }
        if go_library {
            self.lib_query.clear();
            self.lib_tag = None;
            self.lib_fav_only = false;
            self.go(View::Library(None));
        }
        let _ = &mut go_library;
    }

    fn dashboard_quick(&mut self, ui: &mut Ui, r: Rect, now: f64) {
        paint_card(ui.painter(), r, 22, theme::CARD, theme::BORDER);
        ui.painter().text(
            pos2(r.left() + 18.0, r.top() + 13.0),
            Align2::LEFT_TOP,
            "Quick capture",
            theme::display(21.5),
            theme::INK,
        );
        ui.painter().text(
            pos2(r.right() - 18.0, r.top() + 28.0),
            Align2::RIGHT_CENTER,
            "One click to start",
            theme::font(10.5, theme::Weight::Medium),
            theme::MUTED,
        );
        let gap = 8.0;
        let tile_w = (r.width() - 32.0 - gap * 2.0) / 3.0;
        let tile_y = r.top() + 60.0;
        let tile_h = (r.bottom() - 18.0 - tile_y).max(46.0);
        let items = [
            (ItemKind::Doc, "Doc", Icon::Doc),
            (ItemKind::Note, "Note", Icon::Note),
            (ItemKind::Script, "Script", Icon::Code),
        ];
        let mut chosen: Option<ItemKind> = None;
        for (i, (kind, label, icon)) in items.into_iter().enumerate() {
            let tile = Rect::from_min_size(
                pos2(r.left() + 16.0 + i as f32 * (tile_w + gap), tile_y),
                vec2(tile_w, tile_h),
            );
            let id = Id::new(("quick_capture", label));
            let resp = ui.interact(tile, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let t = widgets::hover_amount(ui, id, resp.hovered());
            let p = ui.painter();
            p.rect_filled(
                tile,
                CornerRadius::same(14),
                theme::mix(theme::CARD_SOFT, theme::CARD_BRIGHT, t),
            );
            p.rect_stroke(
                tile,
                CornerRadius::same(14),
                Stroke::new(1.0, theme::mix(theme::BORDER, kind.accent(), t * 0.72)),
                StrokeKind::Inside,
            );
            let label_font = theme::font(12.2, theme::Weight::SemiBold);
            let lw = widgets::text_width(p, label, &label_font);
            let total = 16.0 + 6.0 + lw;
            let start = tile.center().x - total * 0.5;
            icons::paint(
                p,
                icon,
                Rect::from_center_size(pos2(start + 8.0, tile.center().y), vec2(16.0, 16.0)),
                kind.ink(),
                1.9,
            );
            p.text(
                pos2(start + 22.0, tile.center().y),
                Align2::LEFT_CENTER,
                label,
                label_font,
                theme::mix(theme::INK_SOFT, theme::INK, t),
            );
            if resp.clicked() {
                chosen = Some(kind);
            }
        }
        if let Some(kind) = chosen {
            self.open_new_item(kind, now);
        }
    }
}

fn paint_heat_tooltip(ctx: &Context, date: NaiveDate, cell: Rect, today: NaiveDate, stat: model::DayStat) {
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("heat_tooltip")));
    let future = date > today;
    let (dot, detail) = if future {
        (theme::HERO_EMPTY, "Upcoming day".to_string())
    } else if stat.planned == 0 {
        (
            Color32::from_rgb(0x6A, 0x7F, 0x74),
            "No tasks planned".to_string(),
        )
    } else if stat.complete() {
        (
            green_shade(stat.planned),
            format!(
                "All {} {} complete — green day",
                stat.planned,
                if stat.planned == 1 { "task" } else { "tasks" }
            ),
        )
    } else {
        (
            if date == today { theme::AMBER_BRIGHT } else { Color32::from_rgb(0xB4, 0x77, 0x5B) },
            format!(
                "{} of {} {} done · {} left",
                stat.done,
                stat.planned,
                if stat.planned == 1 { "task" } else { "tasks" },
                stat.remaining()
            ),
        )
    };
    let title = if date == today {
        format!("{}, {} {} · Today", model::weekday_short(date), date.day(), model::month_short(date.month()))
    } else {
        format!("{}, {} {}", model::weekday_short(date), date.day(), model::month_short(date.month()))
    };
    let title_font = theme::font(11.8, theme::Weight::Bold);
    let detail_font = theme::font(10.8, theme::Weight::Medium);
    let tw = widgets::text_width(&painter, &title, &title_font);
    let dw = widgets::text_width(&painter, &detail, &detail_font);
    let w = tw.max(dw) + 54.0;
    let h = 54.0;
    let mut x = cell.right() + 12.0;
    if x + w > screen.right() - 8.0 {
        x = cell.left() - 12.0 - w;
    }
    x = x.clamp(screen.left() + 8.0, (screen.right() - w - 8.0).max(8.0));
    let mut y = cell.center().y - h * 0.5;
    if y < screen.top() + 8.0 {
        y = screen.top() + 8.0;
    }
    if y + h > screen.bottom() - 8.0 {
        y = screen.bottom() - h - 8.0;
    }
    let rect = Rect::from_min_size(pos2(x, y), vec2(w, h));
    for (dy, grow, a) in [(4.0, 1.0, 28u8), (10.0, 6.0, 18), (18.0, 12.0, 10)] {
        let sh = Rect::from_min_max(
            pos2(rect.left() - grow, rect.top() - grow + dy),
            pos2(rect.right() + grow, rect.bottom() + grow + dy),
        );
        painter.rect_filled(sh, CornerRadius::same((12.0 + grow) as u8), Color32::from_rgba_unmultiplied(0x10, 0x18, 0x13, a));
    }
    painter.rect_filled(rect, CornerRadius::same(12), theme::CARD_BRIGHT);
    painter.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, theme::BORDER_STRONG), StrokeKind::Inside);
    let dot_c = pos2(rect.left() + 18.0, rect.center().y);
    painter.circle_filled(dot_c, 5.0, dot);
    painter.circle_stroke(dot_c, 5.0, Stroke::new(1.0, theme::alpha(Color32::BLACK, 0.08)));
    painter.text(
        pos2(rect.left() + 31.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        &title,
        title_font,
        theme::INK,
    );
    painter.text(
        pos2(rect.left() + 31.0, rect.top() + 36.0),
        Align2::LEFT_CENTER,
        &detail,
        detail_font,
        theme::INK_SOFT,
    );
}
