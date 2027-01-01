//! The daily planner: a week strip, a task composer, the day's task list, a
//! day-at-a-glance donut, upcoming tasks and a gentle daily reminder.

use crate::app::{paint_card, paint_progress, paint_wrapped, PlanmeApp};
use crate::icons::{self, Icon};
use crate::model::{self, Category, Priority, Task};
use crate::theme;
use crate::widgets::{self, BtnKind, FieldStyle, IconBtnKind};
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Key as EguiKey, Pos2, Rect,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

const WEEK_QUOTES: [&str; 7] = [
    "Small days, stacked up, become a life.",
    "Calm is the absence of friction between you and the work.",
    "Finish the thought before you start the next one.",
    "What gets a green square gets done.",
    "Start again tomorrow; the grid has room.",
    "One honest hour beats a crowded afternoon.",
    "A kept promise to yourself is still a promise.",
];

fn quote_for(date: NaiveDate) -> &'static str {
    let idx = date.num_days_from_ce().rem_euclid(WEEK_QUOTES.len() as i32) as usize;
    WEEK_QUOTES[idx]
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

fn chip_width(painter: &egui::Painter, label: &str, font: &FontId) -> f32 {
    widgets::text_width(painter, label, font) + 30.0
}

#[allow(clippy::too_many_arguments)]
fn select_chip(
    ui: &Ui,
    rect: Rect,
    id: Id,
    label: &str,
    dot: Color32,
    selected: bool,
    selected_fill: Color32,
    selected_ink: Color32,
    font: FontId,
) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = widgets::hover_amount(ui, id, resp.hovered());
    let base_fill = if selected { selected_fill } else { theme::CARD_SOFT };
    let hover_fill = if selected {
        theme::mix(selected_fill, Color32::WHITE, 0.25)
    } else {
        theme::CARD_BRIGHT
    };
    let border = if selected {
        theme::alpha(dot, 0.5)
    } else {
        theme::mix(theme::BORDER, theme::BORDER_STRONG, t)
    };
    let text_color = if selected {
        selected_ink
    } else {
        theme::mix(theme::INK_SOFT, theme::INK, t)
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(11), theme::mix(base_fill, hover_fill, t));
    p.rect_stroke(rect, CornerRadius::same(11), Stroke::new(1.0, border), StrokeKind::Inside);
    let cy = rect.center().y;
    p.circle_filled(pos2(rect.left() + 13.0, cy), 3.0, dot);
    p.text(
        pos2(rect.left() + 21.0, cy),
        Align2::LEFT_CENTER,
        label,
        font,
        text_color,
    );
    resp
}

fn paint_planner_task_row(ui: &mut Ui, row: Rect, task: &Task) -> (bool, bool) {
    let hovered = ui.rect_contains_pointer(row);
    let row_id = Id::new(("planner_task_row", &task.id));
    let rt = widgets::hover_amount(ui, row_id, hovered);
    if rt > 0.001 {
        ui.painter().rect_filled(
            row,
            CornerRadius::same(14),
            theme::mix(theme::CARD, theme::CARD_SOFT, rt),
        );
    }

    // Checkbox
    let cb_rect = Rect::from_center_size(pos2(row.left() + 28.0, row.center().y), vec2(22.0, 22.0));
    let cb_resp = ui.interact(cb_rect.expand(5.0), Id::new(("planner_check", &task.id)), Sense::click());
    if cb_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let ct = widgets::hover_amount(ui, Id::new(("planner_check", &task.id)), cb_resp.hovered());
    widgets::paint_round_check(ui.painter(), cb_rect, task.done, ct, theme::CARD_BRIGHT);

    // Title + meta
    let title_x = row.left() + 52.0;
    let trash_rect = Rect::from_center_size(pos2(row.right() - 26.0, row.center().y), vec2(30.0, 30.0));
    let max_w = (trash_rect.left() - 10.0 - title_x).max(60.0);
    let title_font = theme::font(13.2, if task.done { theme::Weight::Medium } else { theme::Weight::SemiBold });
    let title = widgets::ellipsize(ui.painter(), &task.title, &title_font, max_w);
    let title_y = row.center().y - 8.5;
    let title_color = if task.done { theme::alpha(theme::MUTED, 0.85) } else { theme::INK };
    let title_rect = ui.painter().text(
        pos2(title_x, title_y),
        Align2::LEFT_CENTER,
        &title,
        title_font,
        title_color,
    );
    if task.done {
        ui.painter().line_segment(
            [pos2(title_rect.left() - 1.0, title_y + 0.5), pos2(title_rect.right() + 1.0, title_y + 0.5)],
            Stroke::new(1.1, theme::alpha(theme::MUTED, 0.75)),
        );
    }

    let meta_y = row.center().y + 10.5;
    let meta_font = theme::font(10.5, theme::Weight::Medium);
    let p = ui.painter();
    p.circle_filled(pos2(title_x + 3.0, meta_y), 2.7, task.category.color());
    let cat_rect = p.text(
        pos2(title_x + 10.0, meta_y),
        Align2::LEFT_CENTER,
        task.category.label(),
        meta_font.clone(),
        theme::MUTED,
    );
    let pri_x = cat_rect.right() + 13.0;
    p.circle_filled(pos2(pri_x + 3.0, meta_y), 2.7, task.priority.color());
    let pri_rect = p.text(
        pos2(pri_x + 10.0, meta_y),
        Align2::LEFT_CENTER,
        format!("{} priority", task.priority.label()),
        meta_font,
        priority_ink(task.priority),
    );
    let _ = pri_rect;

    // Trash
    let trash_resp = widgets::icon_button(
        ui,
        trash_rect,
        Id::new(("planner_trash", &task.id)),
        Icon::Trash,
        IconBtnKind::Danger,
        15.0,
        9,
        true,
    );
    (cb_resp.clicked(), trash_resp.clicked())
}

impl PlanmeApp {
    pub fn planner_ui(&mut self, ui: &mut Ui, content: Rect, now: f64) {
        let width = content.width();
        ScrollArea::vertical()
            .id_salt("planner_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(width);

                self.planner_header(ui, width, now);
                ui.add_space(8.0);
                self.planner_week_strip(ui, width);
                ui.add_space(16.0);

                let gap = 16.0;
                let left_w = ((width - gap) * 0.6).floor();
                let right_w = width - gap - left_w;

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    ui.allocate_ui_with_layout(
                        vec2(left_w, 0.0),
                        egui::Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.set_width(left_w);
                            self.planner_composer(ui, left_w, now);
                            ui.add_space(14.0);
                            self.planner_tasks(ui, left_w, now);
                        },
                    );
                    ui.add_space(gap);
                    ui.allocate_ui_with_layout(
                        vec2(right_w, 0.0),
                        egui::Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.set_width(right_w);
                            self.planner_glance(ui, right_w);
                            ui.add_space(14.0);
                            self.planner_upcoming(ui, right_w);
                            ui.add_space(14.0);
                            self.planner_ritual(ui, right_w);
                        },
                    );
                });
                ui.add_space(12.0);
            });
    }

    // -----------------------------------------------------------------------

    fn planner_header(&mut self, ui: &mut Ui, width: f32, now: f64) {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 76.0), Sense::hover());
        let date = self.planner_date;
        let p = ui.painter();
        widgets::tracked_text(
            p,
            rect.left(),
            rect.top() + 1.0,
            if date == self.today {
                "TODAY'S PLAN"
            } else if date > self.today {
                "PLANNING AHEAD"
            } else {
                "LOOKING BACK"
            },
            theme::font(8.9, theme::Weight::Bold),
            theme::GREEN_DARK,
            1.5,
            Align::LEFT,
        );
        let title = model::friendly_long_date(date);
        let title_font = theme::display(36.0);
        let title_rect = p.text(
            pos2(rect.left(), rect.top() + 12.0),
            Align2::LEFT_TOP,
            &title,
            title_font,
            theme::INK,
        );
        let year_font = theme::font(11.4, theme::Weight::Medium);
        let year_text = if date == self.today {
            format!("{} · a fresh page for today", date.year())
        } else if date > self.today {
            format!("{} · {} days from now", date.year(), (date - self.today).num_days())
        } else if date == self.today - Duration::days(1) {
            format!("{} · yesterday", date.year())
        } else {
            format!("{} · {} days ago", date.year(), (self.today - date).num_days())
        };
        let year_x = title_rect.right() + 16.0;
        if year_x + 80.0 < rect.right() - 300.0 {
            let year_text = widgets::ellipsize(p, &year_text, &year_font, rect.right() - 300.0 - year_x);
            p.text(
                pos2(year_x, title_rect.center().y + 4.0),
                Align2::LEFT_CENTER,
                year_text,
                year_font,
                theme::MUTED,
            );
        }

        // Navigation: prev, Today, next
        let nav_y = rect.top() + 14.0;
        let next_rect = Rect::from_min_size(pos2(rect.right() - 40.0, nav_y), vec2(40.0, 40.0));
        let today_w = 96.0;
        let today_rect = Rect::from_min_size(pos2(next_rect.left() - 8.0 - today_w, nav_y), vec2(today_w, 40.0));
        let prev_rect = Rect::from_min_size(pos2(today_rect.left() - 8.0 - 40.0, nav_y), vec2(40.0, 40.0));

        if widgets::icon_button(
            ui,
            next_rect,
            Id::new("planner_next"),
            Icon::ChevronRight,
            IconBtnKind::Card,
            17.0,
            12,
            true,
        )
        .on_hover_text("Next day")
        .clicked()
        {
            self.planner_date = self.planner_date.succ_opt().unwrap_or(self.planner_date);
        }
        if widgets::button(
            ui,
            today_rect,
            Id::new("planner_today"),
            "Today",
            Some(Icon::Calendar),
            BtnKind::Light,
            theme::font(12.0, theme::Weight::SemiBold),
            date != self.today,
        )
        .clicked()
        {
            self.planner_date = self.today;
        }
        if widgets::icon_button(
            ui,
            prev_rect,
            Id::new("planner_prev"),
            Icon::ChevronLeft,
            IconBtnKind::Card,
            17.0,
            12,
            true,
        )
        .on_hover_text("Previous day")
        .clicked()
        {
            self.planner_date = self.planner_date.pred_opt().unwrap_or(self.planner_date);
        }

        // Tiny hint under the nav
        let hint = "Click a heatmap square to land on any day";
        let hint_font = theme::font(10.2, theme::Weight::Medium);
        let _ = (now, hint, hint_font);
    }

    fn planner_week_strip(&mut self, ui: &mut Ui, width: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 86.0), Sense::hover());
        let gap = 8.0;
        let cell_w = (width - gap * 6.0) / 7.0;
        let monday = self.planner_date
            - Duration::days(self.planner_date.weekday().num_days_from_monday() as i64);
        let mut chosen: Option<NaiveDate> = None;
        for i in 0..7i64 {
            let date = monday + Duration::days(i);
            let cell = Rect::from_min_size(
                pos2(rect.left() + i as f32 * (cell_w + gap), rect.top()),
                vec2(cell_w, 86.0),
            );
            let id = Id::new(("week_day", date.num_days_from_ce()));
            let resp = ui.interact(cell, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let t = widgets::hover_amount(ui, id, resp.hovered());
            let selected = date == self.planner_date;
            let is_today = date == self.today;
            let stat = if date > self.today {
                model::DayStat::default()
            } else {
                self.ws.day_stat(date)
            };
            let p = ui.painter();

            let fill = if selected {
                theme::mix(theme::SIDEBAR, Color32::from_rgb(0x1B, 0x33, 0x29), t)
            } else if is_today {
                theme::mix(theme::GREEN_SOFT, theme::GREEN_SOFT_HOVER, t)
            } else {
                theme::mix(theme::CARD, theme::CARD_BRIGHT, t)
            };
            p.rect_filled(cell, CornerRadius::same(16), fill);
            let border = if selected {
                theme::alpha(theme::GREEN_BRIGHT, 0.28)
            } else if is_today {
                theme::alpha(theme::GREEN, 0.42)
            } else {
                theme::mix(theme::BORDER, theme::BORDER_STRONG, t * 0.9)
            };
            p.rect_stroke(cell, CornerRadius::same(16), Stroke::new(1.0, border), StrokeKind::Inside);

            let wd_font = theme::font(9.2, theme::Weight::Bold);
            let wd = model::weekday_short(date).to_uppercase();
            widgets::tracked_text(
                p,
                cell.center().x,
                cell.top() + 12.0,
                &wd,
                wd_font,
                if selected {
                    theme::GREEN_GLOW
                } else if is_today {
                    theme::GREEN_DARK
                } else {
                    theme::MUTED
                },
                1.25,
                Align::Center,
            );
            let num_font = theme::display(27.0);
            p.text(
                pos2(cell.center().x, cell.top() + 44.0),
                Align2::CENTER_CENTER,
                format!("{}", date.day()),
                num_font,
                if selected {
                    theme::HERO_TEXT
                } else if date > self.today {
                    theme::FAINT
                } else {
                    theme::INK
                },
            );

            // Status indicator under the number
            let ind_y = cell.bottom() - 14.0;
            if date <= self.today {
                if stat.complete() {
                    let pill = Rect::from_center_size(pos2(cell.center().x, ind_y), vec2(22.0, 4.0));
                    p.rect_filled(
                        pill,
                        CornerRadius::same(2),
                        if selected { theme::GREEN_GLOW } else { theme::GREEN },
                    );
                } else if stat.planned > 0 {
                    let dot = pos2(cell.center().x, ind_y);
                    p.circle_filled(dot, 3.0, if selected { theme::AMBER_BRIGHT } else { theme::AMBER });
                } else {
                    let dot = pos2(cell.center().x, ind_y);
                    p.circle_filled(
                        dot,
                        2.2,
                        if selected { theme::alpha(theme::HERO_TEXT, 0.35) } else { theme::alpha(theme::FAINT, 0.7) },
                    );
                }
            } else {
                let dot = pos2(cell.center().x, ind_y);
                p.circle_stroke(
                    dot,
                    2.2,
                    Stroke::new(1.1, if selected { theme::HERO_MUTED } else { theme::alpha(theme::FAINT, 0.7) }),
                );
            }

            if resp.clicked() {
                chosen = Some(date);
            }
        }
        if let Some(date) = chosen {
            self.planner_date = date;
            self.focus_task_input = false;
        }
    }

    // -----------------------------------------------------------------------

    fn planner_composer(&mut self, ui: &mut Ui, width: f32, now: f64) {
        let h = 164.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        paint_card(ui.painter(), rect, 22, theme::CARD, theme::BORDER);

        let left = rect.left() + 20.0;
        let right = rect.right() - 20.0;
        let date = self.planner_date;
        let eyebrow = if date == self.today {
            "ADD A TASK FOR TODAY".to_string()
        } else {
            format!("ADD A TASK · {}", model::friendly_short_date(date).to_uppercase())
        };
        widgets::tracked_text(
            ui.painter(),
            left,
            rect.top() + 17.0,
            &eyebrow,
            theme::font(8.5, theme::Weight::Bold),
            theme::GREEN_DARK,
            1.35,
            Align::LEFT,
        );

        // Row 1: title field + Add button
        let field_rect = Rect::from_min_size(pos2(left, rect.top() + 38.0), vec2(right - left - 98.0, 42.0));
        let add_rect = Rect::from_min_size(pos2(field_rect.right() + 8.0, rect.top() + 38.0), vec2(90.0, 42.0));
        let input_id = Id::new("planner_task_input");
        let want_focus = self.focus_task_input;
        self.focus_task_input = false;
        let has_text = !self.task_title.trim().is_empty();
        // Add first so the field renders above the card background.
        let resp = widgets::text_field(
            ui,
            field_rect,
            input_id,
            &mut self.task_title,
            "What needs doing?",
            theme::font(12.8, theme::Weight::Medium),
            FieldStyle::light(),
            14.0,
            12.0,
        );
        if want_focus {
            // Ask through the response: a focus request made before the field
            // exists is dropped, so "New task" would land on an unfocused field.
            resp.request_focus();
        }
        // Single-line TextEdits surrender focus when Enter is pressed, so the
        // reliable signal for "submit" is `lost_focus` + Enter in the same frame.
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(EguiKey::Enter));
        let clicked_add = widgets::button(
            ui,
            add_rect,
            Id::new("planner_add_task"),
            "Add",
            Some(Icon::Plus),
            BtnKind::Primary,
            theme::font(12.4, theme::Weight::Bold),
            has_text,
        )
        .clicked();
        if (clicked_add || enter) && has_text {
            self.add_planner_task(now);
            resp.request_focus();
        }

        // Row 2: category chips + priority chips
        let chip_y = rect.top() + 94.0;
        let chip_h = 34.0;
        let font = theme::font(11.2, theme::Weight::SemiBold);
        let mut x = left;

        for (i, cat) in Category::ALL.into_iter().enumerate() {
            let label = cat.label();
            let w = chip_width(ui.painter(), label, &font);
            let rect = Rect::from_min_size(pos2(x, chip_y), vec2(w, chip_h));
            let resp = select_chip(
                ui,
                rect,
                Id::new(("planner_cat", i)),
                label,
                cat.color(),
                self.task_category == cat,
                cat.soft(),
                cat.ink(),
                font.clone(),
            );
            if resp.clicked() {
                self.task_category = cat;
            }
            x += w + 6.0;
        }

        // Separator dot cluster
        x += 6.0;
        let sep = Rect::from_min_size(pos2(x, chip_y + 9.0), vec2(1.0, chip_h - 18.0));
        ui.painter().rect_filled(sep, CornerRadius::same(1), theme::BORDER);
        x += 12.0;

        for (i, pri) in Priority::ALL.into_iter().enumerate() {
            let label = pri.label();
            let w = chip_width(ui.painter(), label, &font);
            let rect = Rect::from_min_size(pos2(x, chip_y), vec2(w, chip_h));
            let resp = select_chip(
                ui,
                rect,
                Id::new(("planner_pri", i)),
                label,
                pri.color(),
                self.task_priority == pri,
                priority_soft(pri),
                priority_ink(pri),
                font.clone(),
            );
            if resp.clicked() {
                self.task_priority = pri;
            }
            x += w + 6.0;
        }

        // Footer hint (only when there is room)
        let hint = "Category and priority are optional — sensible defaults are picked for you.";
        let hint_font = theme::font(10.2, theme::Weight::Medium);
        if rect.bottom() - 22.0 > chip_y + chip_h + 14.0 {
            let hint = widgets::ellipsize(ui.painter(), hint, &hint_font, right - left);
            ui.painter().text(
                pos2(left, rect.bottom() - 15.0),
                Align2::LEFT_CENTER,
                hint,
                hint_font,
                theme::FAINT,
            );
        }
        ui.painter().text(
            pos2(right, rect.top() + 22.0),
            Align2::RIGHT_CENTER,
            format!("{}", model::weekday_name(date)),
            theme::font(10.4, theme::Weight::Medium),
            theme::FAINT,
        );
    }

    fn planner_tasks(&mut self, ui: &mut Ui, width: f32, now: f64) {
        let date = self.planner_date;
        let tasks: Vec<Task> = self.ws.tasks_for(date).into_iter().cloned().collect();
        let stat = self.ws.day_stat(date);
        let row_h = 54.0;
        let rows_h = tasks.len().max(3) as f32 * row_h;
        let h = 74.0 + rows_h + 18.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        paint_card(ui.painter(), rect, 22, theme::CARD, theme::BORDER);

        let p = ui.painter();
        let title = if date == self.today {
            "Today's tasks".to_string()
        } else {
            format!("{}'s tasks", model::weekday_name(date))
        };
        p.text(
            pos2(rect.left() + 22.0, rect.top() + 18.0),
            Align2::LEFT_TOP,
            &title,
            theme::display(24.5),
            theme::INK,
        );
        let sub = if stat.planned == 0 {
            "Nothing scheduled".to_string()
        } else if stat.complete() {
            format!("All {} done · green day", stat.planned)
        } else {
            format!("{} of {} done · {} left", stat.done, stat.planned, stat.remaining())
        };
        let sub_color = if stat.complete() { theme::GREEN_DARK } else { theme::MUTED };
        p.text(
            pos2(rect.left() + 22.0, rect.top() + 55.0),
            Align2::LEFT_CENTER,
            sub,
            theme::font(11.2, theme::Weight::Medium),
            sub_color,
        );

        // Progress pill on the right of the header
        let pill_w = 96.0;
        let pill = Rect::from_min_size(pos2(rect.right() - 22.0 - pill_w, rect.top() + 26.0), vec2(pill_w, 26.0));
        p.rect_filled(pill, CornerRadius::same(13), theme::CARD_SOFT);
        paint_progress(
            p,
            Rect::from_min_size(pos2(pill.left() + 10.0, pill.center().y - 3.0), vec2(pill.width() - 20.0, 6.0)),
            stat.ratio(),
            theme::BG_DEEP,
            if stat.complete() { theme::GREEN } else { theme::GREEN_BRIGHT },
        );
        let _ = pill;

        let list_top = rect.top() + 74.0;
        if tasks.is_empty() {
            let mid_y = list_top + rows_h * 0.5 - 6.0;
            let cx = rect.center().x;
            let p = ui.painter();
            p.circle_filled(pos2(cx, mid_y - 20.0), 22.0, theme::GREEN_SOFT);
            icons::paint(
                p,
                Icon::Leaf,
                Rect::from_center_size(pos2(cx, mid_y - 20.0), vec2(19.0, 19.0)),
                theme::GREEN,
                1.8,
            );
            p.text(
                pos2(cx, mid_y + 18.0),
                Align2::CENTER_CENTER,
                "A quiet day, nothing planned.",
                theme::display(20.0),
                theme::INK,
            );
            let _ = (now, list_top);
            return;
        }

        let mut pending_toggle: Option<String> = None;
        let mut pending_delete: Option<String> = None;
        for (i, task) in tasks.iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(rect.left() + 12.0, list_top + i as f32 * row_h),
                vec2(width - 24.0, row_h - 2.0),
            );
            let (checked, deleted) = paint_planner_task_row(ui, row, task);
            if checked {
                pending_toggle = Some(task.id.clone());
            }
            if deleted {
                pending_delete = Some(task.id.clone());
            }
        }
        if let Some(id) = pending_toggle {
            self.toggle_task(&id, now);
        }
        if let Some(id) = pending_delete {
            self.request_delete_task(&id);
        }
    }

    // -----------------------------------------------------------------------

    fn planner_glance(&mut self, ui: &mut Ui, width: f32) {
        let h = 268.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        let date = self.planner_date;
        let stat = if date > self.today {
            model::DayStat::default()
        } else {
            self.ws.day_stat(date)
        };
        let complete = stat.complete() && date <= self.today;
        paint_card(
            ui.painter(),
            rect,
            22,
            theme::SIDEBAR,
            if complete { theme::alpha(theme::GREEN_BRIGHT, 0.35) } else { theme::alpha(Color32::WHITE, 0.05) },
        );

        let p = ui.painter();
        widgets::tracked_text(
            p,
            rect.left() + 22.0,
            rect.top() + 18.0,
            "DAY AT A GLANCE",
            theme::font(8.5, theme::Weight::Bold),
            theme::GREEN_GLOW,
            1.4,
            Align::LEFT,
        );

        // Donut
        let center = pos2(rect.center().x, rect.top() + 118.0);
        let radius = 50.0;
        let width_arc = 11.0;
        p.circle_stroke(center, radius, Stroke::new(width_arc, theme::HERO_PANEL_LINE));
        let frac = stat.ratio();
        if frac > 0.001 && date <= self.today {
            let start = -std::f32::consts::FRAC_PI_2;
            let end = start + std::f32::consts::TAU * frac;
            let color = if complete { theme::GREEN_GLOW } else { theme::GREEN_BRIGHT };
            p.circle_stroke(center, radius, Stroke::new(width_arc, color));
            // Rounded cap at the leading edge.
            let tip = center + vec2(end.cos() * radius, end.sin() * radius);
            p.circle_filled(tip, width_arc * 0.5, color);
        }
        let big_font = theme::display(40.0);
        let done = if date > self.today { 0 } else { stat.done };
        let count_text = format!("{done}");
        let count_rect = p.text(
            center + vec2(0.0, -4.0),
            Align2::CENTER_CENTER,
            &count_text,
            big_font,
            theme::HERO_TEXT,
        );
        let _ = count_rect;
        p.text(
            center + vec2(0.0, 24.0),
            Align2::CENTER_CENTER,
            format!("of {} done", stat.planned),
            theme::font(10.6, theme::Weight::Medium),
            theme::HERO_MUTED,
        );

        // Status title + copy
        let (headline, body) = if date > self.today {
            ("Still ahead".to_string(), "Add a few gentle tasks and let future-you thank you.".to_string())
        } else if stat.planned == 0 {
            ("A blank page".to_string(), "Plans turn into green squares. Add one small task above.".to_string())
        } else if complete {
            ("This day is green.".to_string(), "Every planned task is done. Nothing more is owed.".to_string())
        } else if stat.remaining() == 1 {
            ("One step to green.".to_string(), "Finish the last task and this square turns green.".to_string())
        } else {
            (
                format!("{} to green.", stat.remaining()),
                format!("{} of {} tasks complete. Keep the next step small.", stat.done, stat.planned),
            )
        };
        p.text(
            pos2(rect.left() + 22.0, rect.top() + 190.0),
            Align2::LEFT_CENTER,
            headline,
            theme::display(22.0),
            if complete { theme::GREEN_GLOW } else { theme::HERO_TEXT },
        );
        let copy_font = theme::font(10.6, theme::Weight::Medium);
        let copy = widgets::ellipsize(p, &body, &copy_font, (width - 44.0).max(40.0));
        p.text(
            pos2(rect.left() + 22.0, rect.top() + 216.0),
            Align2::LEFT_CENTER,
            copy,
            copy_font,
            theme::HERO_MUTED,
        );

        // Footer strip: planned / done / left
        let fy = rect.bottom() - 22.0;
        let cols = [("PLANNED", stat.planned), ("DONE", done), ("LEFT", stat.remaining())];
        let col_w = (width - 44.0) / 3.0;
        for (i, (label, value)) in cols.into_iter().enumerate() {
            let x = rect.left() + 22.0 + i as f32 * col_w;
            widgets::tracked_text(
                p,
                x,
                fy - 7.0,
                label,
                theme::font(7.6, theme::Weight::Bold),
                theme::SIDEBAR_FAINT,
                1.2,
                Align::LEFT,
            );
            p.text(
                pos2(x + 58.0, fy),
                Align2::LEFT_CENTER,
                format!("{value}"),
                theme::font(11.0, theme::Weight::Bold),
                theme::HERO_TEXT,
            );
        }
    }

    fn planner_upcoming(&mut self, ui: &mut Ui, width: f32) {
        let today = self.today;
        let mut upcoming: Vec<Task> = self
            .ws
            .tasks
            .iter()
            .filter(|t| !t.done && t.due > today)
            .cloned()
            .collect();
        upcoming.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| b.priority.rank().cmp(&a.priority.rank())));
        upcoming.truncate(4);

        let row_h = 46.0;
        let h = 68.0 + upcoming.len().max(2) as f32 * row_h + 14.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        paint_card(ui.painter(), rect, 22, theme::CARD, theme::BORDER);

        ui.painter().text(
            pos2(rect.left() + 22.0, rect.top() + 16.0),
            Align2::LEFT_TOP,
            "Coming up",
            theme::display(23.0),
            theme::INK,
        );
        let open_ahead = self.ws.tasks.iter().filter(|t| !t.done && t.due > today).count();
        ui.painter().text(
            pos2(rect.right() - 22.0, rect.top() + 34.0),
            Align2::RIGHT_CENTER,
            if open_ahead == 0 { "clear runway".to_string() } else { format!("{open_ahead} open ahead") },
            theme::font(10.4, theme::Weight::Medium),
            theme::MUTED,
        );

        let list_top = rect.top() + 62.0;
        if upcoming.is_empty() {
            let p = ui.painter();
            p.text(
                pos2(rect.left() + 22.0, list_top + 14.0),
                Align2::LEFT_CENTER,
                "Nothing scheduled ahead.",
                theme::font(12.0, theme::Weight::SemiBold),
                theme::INK_SOFT,
            );
            p.text(
                pos2(rect.left() + 22.0, list_top + 36.0),
                Align2::LEFT_CENTER,
                "Keep the runway clear, or jump ahead and plan a day.",
                theme::font(10.6, theme::Weight::Medium),
                theme::MUTED,
            );
            return;
        }

        let mut chosen: Option<NaiveDate> = None;
        for (i, task) in upcoming.iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(rect.left() + 10.0, list_top + i as f32 * row_h),
                vec2(width - 20.0, row_h - 2.0),
            );
            let id = Id::new(("upcoming_row", &task.id));
            let resp = ui.interact(row, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let t = widgets::hover_amount(ui, id, resp.hovered());
            let p = ui.painter();
            if t > 0.001 {
                p.rect_filled(row, CornerRadius::same(12), theme::mix(theme::CARD, theme::CARD_SOFT, t));
            }
            // Date badge
            let badge = Rect::from_min_size(pos2(row.left() + 10.0, row.center().y - 12.0), vec2(56.0, 24.0));
            let days = (task.due - today).num_days();
            let (label, fill, ink) = if days == 1 {
                ("TMRW".to_string(), theme::GREEN_SOFT, theme::GREEN_DARK)
            } else if days <= 7 {
                (
                    format!("{} {}", model::weekday_short(task.due).to_uppercase(), task.due.day()),
                    theme::AMBER_SOFT,
                    theme::AMBER_INK,
                )
            } else {
                (
                    format!("{} {}", model::month_short(task.due.month()).to_uppercase(), task.due.day()),
                    theme::CARD_SOFT,
                    theme::MUTED,
                )
            };
            let badge_font = theme::font(8.9, theme::Weight::Bold);
            let label = widgets::ellipsize(p, &label, &badge_font, 46.0);
            p.rect_filled(badge, CornerRadius::same(8), fill);
            p.text(badge.center(), Align2::CENTER_CENTER, label, badge_font, ink);

            let arrow_rect = Rect::from_center_size(pos2(row.right() - 16.0, row.center().y), vec2(13.0, 13.0));
            icons::paint(
                p,
                Icon::ArrowRight,
                arrow_rect,
                theme::mix(theme::FAINT, theme::GREEN_DARK, t),
                1.9,
            );
            let text_x = badge.right() + 12.0;
            let max_w = arrow_rect.left() - 8.0 - text_x;
            let title_font = theme::font(12.3, theme::Weight::SemiBold);
            let title = widgets::ellipsize(p, &task.title, &title_font, max_w.max(50.0));
            p.text(
                pos2(text_x, row.center().y - 8.0),
                Align2::LEFT_CENTER,
                title,
                title_font,
                theme::INK,
            );
            let meta_font = theme::font(10.1, theme::Weight::Medium);
            let meta = format!("{} · {}", task.category.label(), task.priority.label());
            let meta = widgets::ellipsize(p, &meta, &meta_font, max_w.max(50.0));
            p.circle_filled(pos2(text_x + 3.0, row.center().y + 10.0), 2.6, task.priority.color());
            p.text(
                pos2(text_x + 11.0, row.center().y + 10.0),
                Align2::LEFT_CENTER,
                meta,
                meta_font,
                priority_ink(task.priority),
            );
            if resp.clicked() {
                chosen = Some(task.due);
            }
        }
        if let Some(date) = chosen {
            self.planner_date = date;
        }
    }

    fn planner_ritual(&mut self, ui: &mut Ui, width: f32) {
        let h = 186.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(22), theme::SIDEBAR_2);
        p.rect_stroke(
            rect,
            CornerRadius::same(22),
            Stroke::new(1.0, theme::alpha(theme::GREEN_BRIGHT, 0.18)),
            StrokeKind::Inside,
        );
        // Decorative leaves tucked into the bottom-right corner.
        icons::paint_leaf(
            p,
            pos2(rect.right() - 46.0, rect.bottom() - 30.0),
            62.0,
            26.0,
            -0.9,
            theme::alpha(theme::GREEN_BRIGHT, 0.10),
        );
        icons::paint_leaf(
            p,
            pos2(rect.right() - 26.0, rect.bottom() - 44.0),
            44.0,
            18.0,
            -0.35,
            theme::alpha(theme::GREEN_BRIGHT, 0.08),
        );

        let left = rect.left() + 22.0;
        widgets::tracked_text(
            p,
            left,
            rect.top() + 18.0,
            "TODAY'S RITUAL",
            theme::font(8.4, theme::Weight::Bold),
            theme::GREEN_GLOW,
            1.4,
            Align::LEFT,
        );
        let date = self.planner_date;
        let quote = quote_for(date);
        paint_wrapped(
            p,
            pos2(left, rect.top() + 42.0),
            &format!("“{quote}”"),
            theme::display(25.0),
            theme::HERO_TEXT,
            width - 96.0,
            Some(30.0),
        );
        p.text(
            pos2(left, rect.bottom() - 24.0),
            Align2::LEFT_CENTER,
            "A green square is a kept promise.",
            theme::font(10.4, theme::Weight::Medium),
            theme::SIDEBAR_MUTED,
        );
        let _ = paint_wrapped as fn(_, Pos2, &str, FontId, Color32, f32, Option<f32>) -> Rect;
    }
}
