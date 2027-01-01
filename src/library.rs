//! Library view for documents, notes, scripts, or everything at once.

use crate::app::{item_meta, kind_noun, paint_card, LibSort, PlanmeApp, View};
use crate::icons::{self, Icon};
use crate::model::{self, Item, ItemKind};
use crate::theme;
use crate::widgets::{self, BtnKind, IconBtnKind};
use chrono::Local;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Id, Rect, ScrollArea, Sense, Stroke,
    StrokeKind, TextFormat, Ui, pos2, vec2,
};

const CARD_H: f32 = 172.0;
const CARD_GAP: f32 = 16.0;

fn library_title(kind: Option<ItemKind>) -> &'static str {
    match kind {
        None => "All items",
        Some(ItemKind::Doc) => "Documents",
        Some(ItemKind::Note) => "Notes",
        Some(ItemKind::Script) => "Scripts",
    }
}

fn library_subtitle(kind: Option<ItemKind>) -> &'static str {
    match kind {
        None => "Everything you've written, noted, or scripted — in one quiet shelf.",
        Some(ItemKind::Doc) => "Long-form docs, launch briefs, playbooks, and guides.",
        Some(ItemKind::Note) => "Quick thoughts, recaps, lists, and ideas worth keeping.",
        Some(ItemKind::Script) => "Runnable JavaScript, Python, and PowerShell — right beside your notes.",
    }
}

fn paint_clipped_paragraph(
    painter: &egui::Painter,
    top_left: egui::Pos2,
    text: &str,
    font: eframe::egui::FontId,
    color: Color32,
    wrap_width: f32,
    line_height: f32,
) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width.max(40.0);
    job.wrap.max_rows = 2;
    job.wrap.overflow_character = Some('…');
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: font,
            color,
            line_height: Some(line_height),
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    painter.galley(top_left, galley, color);
}

impl PlanmeApp {
    pub fn library_ui(&mut self, ui: &mut Ui, content: Rect, kind: Option<ItemKind>, now: f64) {
        let width = content.width();
        let edit_kind = kind.unwrap_or(ItemKind::Doc);
        let all_tags = self.ws.all_tags();

        ScrollArea::vertical()
            .id_salt(("library_scroll", kind))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(width);
                let top = content.top();

                // ---------------- Header ----------------
                let (head_rect, _) = ui.allocate_exact_size(vec2(width, 62.0), Sense::hover());
                let p = ui.painter();
                widgets::tracked_text(
                    p,
                    head_rect.left(),
                    head_rect.top() + 1.0,
                    "LIBRARY",
                    theme::font(8.9, theme::Weight::Bold),
                    theme::GREEN_DARK,
                    1.5,
                    Align::LEFT,
                );
                let title = library_title(kind);
                let title_font = theme::display(36.0);
                let t_rect = p.text(
                    pos2(head_rect.left(), head_rect.top() + 13.0),
                    Align2::LEFT_TOP,
                    title,
                    title_font,
                    theme::INK,
                );
                let sub_x = t_rect.right() + 16.0;
                let sub_font = theme::font(11.5, theme::Weight::Medium);
                let sub_max = (head_rect.right() - 132.0 - sub_x).max(0.0);
                if sub_max > 80.0 {
                    let sub = widgets::ellipsize(p, library_subtitle(kind), &sub_font, sub_max);
                    p.text(
                        pos2(sub_x, t_rect.center().y + 5.0),
                        Align2::LEFT_CENTER,
                        sub,
                        sub_font,
                        theme::MUTED,
                    );
                }
                let new_rect = Rect::from_min_size(
                    pos2(head_rect.right() - 128.0, head_rect.top() + 18.0),
                    vec2(128.0, 38.0),
                );
                let label = format!("New {}", edit_kind.singular());
                if widgets::button(
                    ui,
                    new_rect,
                    Id::new("library_new"),
                    &label,
                    Some(Icon::Plus),
                    BtnKind::Primary,
                    theme::font(12.4, theme::Weight::Bold),
                    true,
                )
                .clicked()
                {
                    self.open_new_item(edit_kind, now);
                }

                ui.add_space(6.0);

                // ---------------- Filter row ----------------
                let (filter_rect, _) = ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
                let search_w = 292.0_f32.min((width * 0.36).max(200.0));
                let search_rect = Rect::from_min_size(filter_rect.min, vec2(search_w, 42.0));
                crate::app::library_search(
                    ui,
                    search_rect,
                    Id::new(("library_search", kind)),
                    &mut self.lib_query,
                    match kind {
                        Some(ItemKind::Doc) => "Search documents…",
                        Some(ItemKind::Note) => "Search notes…",
                        Some(ItemKind::Script) => "Search scripts…",
                        None => "Search everything…",
                    },
                );

                let sort_rect = Rect::from_min_size(
                    pos2(filter_rect.right() - 122.0, filter_rect.top()),
                    vec2(122.0, 42.0),
                );
                let fav_rect = Rect::from_min_size(
                    pos2(sort_rect.left() - 8.0 - 96.0, filter_rect.top()),
                    vec2(96.0, 42.0),
                );

                // Favorites toggle
                let fav_id = Id::new("library_favorites_toggle");
                let fav_resp = ui.interact(fav_rect, fav_id, Sense::click());
                if fav_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let ft = widgets::hover_amount(ui, fav_id, fav_resp.hovered());
                let fav_fill = if self.lib_fav_only {
                    theme::mix(theme::AMBER_SOFT, Color32::from_rgb(0xF7, 0xE6, 0xC8), ft)
                } else {
                    theme::mix(theme::CARD, theme::CARD_BRIGHT, ft)
                };
                let fav_border = if self.lib_fav_only {
                    theme::alpha(theme::AMBER, 0.5)
                } else {
                    theme::mix(theme::BORDER, theme::BORDER_STRONG, 0.4 + ft * 0.6)
                };
                ui.painter().rect_filled(fav_rect, CornerRadius::same(4), fav_fill);
                ui.painter().rect_stroke(
                    fav_rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0, fav_border),
                    StrokeKind::Inside,
                );
                let star_rect = Rect::from_center_size(pos2(fav_rect.left() + 21.0, fav_rect.center().y), vec2(15.0, 15.0));
                if self.lib_fav_only {
                    icons::paint(ui.painter(), Icon::StarFilled, star_rect, theme::AMBER, 1.7);
                } else {
                    icons::paint(ui.painter(), Icon::Star, star_rect, theme::MUTED, 1.7);
                }
                ui.painter().text(
                    pos2(fav_rect.left() + 35.0, fav_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Favorites",
                    theme::font(11.4, theme::Weight::SemiBold),
                    if self.lib_fav_only { theme::AMBER_INK } else { theme::INK_SOFT },
                );
                if fav_resp.clicked() {
                    self.lib_fav_only = !self.lib_fav_only;
                }

                // Sort toggle
                let sort_id = Id::new("library_sort_toggle");
                let sort_resp = ui.interact(sort_rect, sort_id, Sense::click());
                if sort_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let st = widgets::hover_amount(ui, sort_id, sort_resp.hovered());
                ui.painter().rect_filled(
                    sort_rect,
                    CornerRadius::same(4),
                    theme::mix(theme::CARD, theme::CARD_BRIGHT, st),
                );
                ui.painter().rect_stroke(
                    sort_rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0, theme::mix(theme::BORDER, theme::BORDER_STRONG, 0.4 + st * 0.6)),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    pos2(sort_rect.left() + 14.0, sort_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Sort",
                    theme::font(10.4, theme::Weight::SemiBold),
                    theme::MUTED,
                );
                ui.painter().text(
                    pos2(sort_rect.left() + 42.0, sort_rect.center().y),
                    Align2::LEFT_CENTER,
                    self.lib_sort.label(),
                    theme::font(11.6, theme::Weight::SemiBold),
                    theme::INK,
                );
                icons::paint(
                    ui.painter(),
                    Icon::ChevronDown,
                    Rect::from_center_size(pos2(sort_rect.right() - 18.0, sort_rect.center().y), vec2(12.0, 12.0)),
                    theme::MUTED,
                    1.9,
                );
                if sort_resp.clicked() {
                    self.lib_sort = match self.lib_sort {
                        LibSort::Recent => LibSort::Title,
                        LibSort::Title => LibSort::Recent,
                    };
                }

                // Filter + sort items
                let q = self.lib_query.trim().to_ascii_lowercase();
                let mut items: Vec<Item> = self
                    .ws
                    .items
                    .iter()
                    .filter(|item| item.kind != ItemKind::Script)
                    .filter(|item| match kind {
                        Some(k) => item.kind == k,
                        None => true,
                    })
                    .filter(|item| !self.lib_fav_only || item.favorite)
                    .filter(|item| match self.lib_tag.as_deref() {
                        Some(tag) => item.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)),
                        None => true,
                    })
                    .filter(|item| {
                        if q.is_empty() {
                            return true;
                        }
                        item.title.to_ascii_lowercase().contains(&q)
                            || item.body.to_ascii_lowercase().contains(&q)
                            || item.tags.iter().any(|t| t.to_ascii_lowercase().contains(&q))
                    })
                    .cloned()
                    .collect();
                match self.lib_sort {
                    LibSort::Recent => items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
                    LibSort::Title => items.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
                }

                // Result count, tucked before the filters
                let count_text = format!("{} {}", items.len(), if items.len() == 1 { "item" } else { "items" });
                let count_font = theme::font(10.8, theme::Weight::Medium);
                let count_w = widgets::text_width(ui.painter(), &count_text, &count_font);
                if fav_rect.left() - 12.0 - count_w > search_rect.right() + 12.0 {
                    ui.painter().text(
                        pos2(fav_rect.left() - 14.0, filter_rect.center().y),
                        Align2::RIGHT_CENTER,
                        count_text,
                        count_font,
                        theme::MUTED,
                    );
                }

                // ---------------- Tag chips ----------------
                if !all_tags.is_empty() {
                    ui.add_space(9.0);
                    let (tags_rect, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
                    let font = theme::font(10.8, theme::Weight::SemiBold);
                    let mut x = tags_rect.left();
                    let mut idx = 0usize;
                    // "All" chip
                    {
                        let label = "All tags";
                        let cw = widgets::text_width(ui.painter(), label, &font) + 24.0;
                        let rect = Rect::from_min_size(pos2(x, tags_rect.top()), vec2(cw, 28.0));
                        let id = Id::new("lib_tag_all");
                        let resp = ui.interact(rect, id, Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let selected = self.lib_tag.is_none();
                        paint_tag_chip(ui, rect, id, label, selected, resp.hovered());
                        if resp.clicked() {
                            self.lib_tag = None;
                        }
                        x += cw + 6.0;
                    }
                    for tag in &all_tags {
                        let label = format!("#{tag}");
                        let cw = widgets::text_width(ui.painter(), &label, &font) + 22.0;
                        if x + cw > tags_rect.right() - 36.0 {
                            let more = format!("+{}", all_tags.len() - idx);
                            ui.painter().text(
                                pos2(tags_rect.right(), tags_rect.center().y),
                                Align2::RIGHT_CENTER,
                                more,
                                theme::font(10.6, theme::Weight::SemiBold),
                                theme::MUTED,
                            );
                            break;
                        }
                        let rect = Rect::from_min_size(pos2(x, tags_rect.top()), vec2(cw, 28.0));
                        let id = Id::new(("lib_tag", tag));
                        let resp = ui.interact(rect, id, Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let selected = self.lib_tag.as_deref() == Some(tag.as_str());
                        paint_tag_chip(ui, rect, id, &label, selected, resp.hovered());
                        if resp.clicked() {
                            self.lib_tag = if selected { None } else { Some(tag.clone()) };
                        }
                        x += cw + 6.0;
                        idx += 1;
                    }
                }

                // ---------------- Grid or empty state ----------------
                let filtered = !q.is_empty() || self.lib_tag.is_some() || self.lib_fav_only;
                if items.is_empty() {
                    ui.add_space(14.0);
                    let (empty_rect, _) = ui.allocate_exact_size(vec2(width, 300.0), Sense::hover());
                    self.library_empty(ui, empty_rect, kind, edit_kind, filtered, now);
                } else {
                    for (row_idx, chunk) in items.chunks(2).enumerate() {
                        if row_idx == 0 {
                            ui.add_space(14.0);
                        } else {
                            ui.add_space(CARD_GAP);
                        }
                        let (row_rect, _) = ui.allocate_exact_size(vec2(width, CARD_H), Sense::hover());
                        let card_w = (width - CARD_GAP) * 0.5;
                        for (col, item) in chunk.iter().enumerate() {
                            let card_rect = Rect::from_min_size(
                                pos2(row_rect.left() + col as f32 * (card_w + CARD_GAP), row_rect.top()),
                                vec2(card_w, CARD_H),
                            );
                            let current_view = View::Library(kind);
                            widgets::in_rect(ui, card_rect, |ui| {
                                self.library_card(ui, card_rect, item, &current_view, now);
                            });
                        }
                    }
                }
                ui.add_space(10.0);
                let _ = top;
            });
    }

    fn library_empty(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        view_kind: Option<ItemKind>,
        edit_kind: ItemKind,
        filtered: bool,
        now: f64,
    ) {
        paint_card(ui.painter(), r, 6, theme::CARD, theme::BORDER);
        let cx = r.center().x;
        let mid = r.center().y - 12.0;
        let icon = if filtered {
            Icon::Search
        } else {
            edit_kind.icon()
        };
        let soft = if filtered { theme::CARD_SOFT } else { edit_kind.soft() };
        let ink = if filtered { theme::MUTED } else { edit_kind.ink() };
        ui.painter().circle_filled(pos2(cx, mid - 42.0), 28.0, soft);
        icons::paint(
            ui.painter(),
            icon,
            Rect::from_center_size(pos2(cx, mid - 42.0), vec2(23.0, 23.0)),
            ink,
            1.8,
        );
        let (title, sub) = if filtered {
            (
                "Nothing matches those filters.".to_string(),
                "Try another word, tag, or clear the filters to see everything again.".to_string(),
            )
        } else {
            (
                format!("A quiet shelf, for now."),
                format!(
                    "Create your first {} and it will show up here, ready whenever you are.",
                    edit_kind.singular()
                ),
            )
        };
        ui.painter().text(
            pos2(cx, mid + 8.0),
            Align2::CENTER_CENTER,
            title,
            theme::display(25.0),
            theme::INK,
        );
        ui.painter().text(
            pos2(cx, mid + 34.0),
            Align2::CENTER_CENTER,
            sub,
            theme::font(11.6, theme::Weight::Medium),
            theme::MUTED,
        );
        let btn_rect = Rect::from_center_size(pos2(cx, mid + 76.0), vec2(140.0, 38.0));
        if filtered {
            if widgets::button(
                ui,
                btn_rect,
                Id::new("library_clear_filters"),
                "Clear filters",
                None,
                BtnKind::Light,
                theme::font(12.0, theme::Weight::SemiBold),
                true,
            )
            .clicked()
            {
                self.lib_query.clear();
                self.lib_tag = None;
                self.lib_fav_only = false;
                let _ = view_kind;
            }
        } else {
            let label = format!("New {}", edit_kind.singular());
            if widgets::button(
                ui,
                btn_rect,
                Id::new(("library_empty_new", edit_kind.singular())),
                &label,
                Some(Icon::Plus),
                BtnKind::Primary,
                theme::font(12.2, theme::Weight::Bold),
                true,
            )
            .clicked()
            {
                self.open_new_item(edit_kind, now);
            }
        }
    }

    fn library_card(&mut self, ui: &mut Ui, r: Rect, item: &Item, back: &View, now: f64) {
        let id = Id::new(("library_card", &item.id));
        let resp = ui.interact(r, id, Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let t = widgets::hover_amount(ui, id, resp.hovered());
        let kind = item.kind;
        let base_fill = if kind == ItemKind::Note { theme::NOTE_BG } else { theme::CARD };
        let fill = theme::mix(base_fill, theme::CARD_BRIGHT, t);
        let border = theme::mix(theme::BORDER, kind.accent(), t * 0.45);
        let shadow_rect = r.translate(vec2(0.0, -2.0 * t));
        paint_card(ui.painter(), shadow_rect, 6, fill, border);

        let left = r.left() + 20.0;
        let right = r.right() - 20.0;

        // Header row: kind tile + label, star + trash
        let tile = Rect::from_center_size(pos2(left + 17.0, r.top() + 36.0), vec2(34.0, 34.0));
        ui.painter().rect_filled(tile, CornerRadius::same(4), kind.soft());
        icons::paint(
            ui.painter(),
            kind.icon(),
            Rect::from_center_size(tile.center(), vec2(16.0, 16.0)),
            kind.ink(),
            1.85,
        );
        let label = match kind {
            ItemKind::Doc => "DOCUMENT",
            ItemKind::Note => "NOTE",
            ItemKind::Script => "SCRIPT",
        };
        widgets::tracked_text(
            ui.painter(),
            tile.right() + 10.0,
            r.top() + 31.5,
            label,
            theme::font(8.5, theme::Weight::Bold),
            kind.ink(),
            1.25,
            Align::LEFT,
        );
        if kind == ItemKind::Script {
            let lang = item.lang();
            widgets::tracked_text(
                ui.painter(),
                tile.right() + 10.0,
                r.top() + 42.5,
                &lang.label().to_uppercase(),
                theme::font(7.6, theme::Weight::SemiBold),
                theme::MUTED,
                1.0,
                Align::LEFT,
            );
        }

        let trash_rect = Rect::from_center_size(pos2(right - 14.0, r.top() + 36.0), vec2(28.0, 28.0));
        let star_rect = Rect::from_center_size(pos2(trash_rect.left() - 6.0 - 14.0, r.top() + 36.0), vec2(28.0, 28.0));
        let trash_resp = widgets::icon_button(
            ui,
            trash_rect,
            Id::new(("library_trash", &item.id)),
            Icon::Trash,
            IconBtnKind::Danger,
            14.5,
            9,
            true,
        );
        let star_id = Id::new(("library_star", &item.id));
        let star_resp = ui.interact(star_rect, star_id, Sense::click());
        if star_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let st = widgets::hover_amount(ui, star_id, star_resp.hovered());
        if item.favorite || st > 0.001 {
            ui.painter().rect_filled(
                star_rect,
                CornerRadius::same(3),
                if item.favorite {
                    theme::mix(theme::AMBER_SOFT, Color32::from_rgb(0xF7, 0xE6, 0xC8), st)
                } else {
                    theme::alpha(theme::CARD_SOFT, st)
                },
            );
        }
        let star_icon_rect = Rect::from_center_size(star_rect.center(), vec2(15.0, 15.0));
        if item.favorite {
            icons::paint(ui.painter(), Icon::StarFilled, star_icon_rect, theme::AMBER, 1.7);
        } else {
            icons::paint(
                ui.painter(),
                Icon::Star,
                star_icon_rect,
                theme::mix(theme::FAINT, theme::INK_SOFT, st),
                1.75,
            );
        }

        // Title
        let title_font = theme::display(23.0);
        let title_raw = if item.title.trim().is_empty() {
            kind.default_title()
        } else {
            item.title.trim()
        };
        let title = widgets::ellipsize(ui.painter(), title_raw, &title_font, right - left);
        ui.painter().text(
            pos2(left, r.top() + 61.0),
            Align2::LEFT_TOP,
            title,
            title_font,
            theme::INK,
        );

        // Excerpt
        let stripped = model::strip_markdown(&item.body);
        let excerpt = if stripped.is_empty() {
            "Nothing written yet — open to start.".to_string()
        } else {
            stripped
        };
        let (ex_font, ex_color, ex_lh) = if kind == ItemKind::Script {
            (theme::mono(10.8), theme::INK_SOFT, 17.0)
        } else {
            (theme::font(11.9, theme::Weight::Medium), theme::INK_SOFT, 18.5)
        };
        paint_clipped_paragraph(
            ui.painter(),
            pos2(left, r.top() + 94.0),
            &excerpt,
            ex_font,
            ex_color,
            right - left,
            ex_lh,
        );

        // Bottom row: tags left, meta right
        let bottom_cy = r.bottom() - 22.0;
        let tag_font = theme::font(9.9, theme::Weight::SemiBold);
        let mut tag_x = left;
        for tag in item.tags.iter().take(2) {
            let label = format!("#{tag}");
            let tw = widgets::text_width(ui.painter(), &label, &tag_font);
            let cw = tw + 16.0;
            if tag_x + cw > right - 110.0 {
                break;
            }
            let chip = Rect::from_min_size(pos2(tag_x, bottom_cy - 10.0), vec2(cw, 20.0));
            ui.painter().rect_filled(chip, CornerRadius::same(7), kind.soft());
            ui.painter().text(
                chip.center(),
                Align2::CENTER_CENTER,
                label,
                tag_font.clone(),
                kind.ink(),
            );
            tag_x += cw + 5.0;
        }
        let now_dt = Local::now();
        let meta = match kind {
            ItemKind::Script => format!(
                "{} · {}",
                item.lang().label(),
                model::relative_time(item.updated_at, now_dt)
            ),
            _ => format!(
                "{} words · {} · {}",
                model::word_count(&item.body),
                model::read_minutes(model::word_count(&item.body)),
                model::relative_time(item.updated_at, now_dt)
            ),
        };
        let meta_font = theme::font(10.2, theme::Weight::Medium);
        let meta = widgets::ellipsize(ui.painter(), &meta, &meta_font, (right - tag_x).max(100.0));
        ui.painter().text(
            pos2(right, bottom_cy),
            Align2::RIGHT_CENTER,
            meta,
            meta_font,
            theme::MUTED,
        );

        let _ = item_meta(item, now_dt);
        let _ = kind_noun(kind);

        if star_resp.clicked() {
            if let Some(target) = self.ws.items.iter_mut().find(|i| i.id == item.id) {
                target.favorite = !target.favorite;
                self.mark_dirty();
            }
        } else if trash_resp.clicked() {
            self.request_delete_item(&item.id);
        } else if resp.clicked() {
            self.open_editor(&item.id, back.clone(), now);
        }
    }
}

fn paint_tag_chip(ui: &Ui, rect: Rect, id: Id, label: &str, selected: bool, hovered: bool) {
    let t = widgets::hover_amount(ui, id, hovered);
    let fill = if selected {
        theme::GREEN_SOFT
    } else {
        theme::mix(theme::CARD, theme::CARD_BRIGHT, t)
    };
    let border = if selected {
        theme::alpha(theme::GREEN, 0.45)
    } else {
        theme::mix(theme::BORDER, theme::BORDER_STRONG, t)
    };
    let text = if selected { theme::GREEN_DARK } else { theme::mix(theme::MUTED, theme::INK, t) };
    ui.painter().rect_filled(rect, CornerRadius::same(4), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::font(10.8, theme::Weight::SemiBold),
        text,
    );
}
