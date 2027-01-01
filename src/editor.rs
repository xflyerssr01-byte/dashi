//! The editor: a centred prose surface for docs and notes.

use crate::app::{EditorSession, PlanmeApp, View};
use crate::icons::{self, Icon};
use crate::markdown;
use crate::model::{self, ItemKind};
use crate::theme;
use crate::widgets::{self, BtnKind, FieldStyle, IconBtnKind};
use chrono::{Datelike, Local};
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::widgets::text_edit::TextEditState;
use eframe::egui::{
    self, Align, Align2, Color32, Context, CornerRadius, CursorIcon, FontId, Frame, Galley, Id,
    Key, Margin, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2,
};
use std::sync::Arc;

const BODY_ID_PREFIX: &str = "editor_body";
const CODE_LINE_H: f32 = 21.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditorAction {
    Back,
    Export,
    Delete,
    Favorite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MdAction {
    H2,
    H3,
    Bold,
    Italic,
    Code,
    Quote,
    Bullet,
    Task,
    Ordered,
    CodeBlock,
    Divider,
    Link,
}

type Sel = (usize, usize);

// ---------------------------------------------------------------------------
// Markdown text transforms (cursor positions are character indices)
// ---------------------------------------------------------------------------

fn byte_of_char(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn char_of_byte(s: &str, byte_idx: usize) -> usize {
    let byte_idx = byte_idx.min(s.len());
    s[..byte_idx].chars().count()
}

fn wrap_selection(text: &mut String, start: usize, end: usize, before: &str, after: &str, placeholder: &str) -> Sel {
    let bs = byte_of_char(text, start);
    let be = byte_of_char(text, end).max(bs);
    let selected = text[bs..be].to_string();
    let inner = if selected.is_empty() { placeholder.to_string() } else { selected };
    let inserted = format!("{before}{inner}{after}");
    text.replace_range(bs..be, &inserted);
    let inner_start = start + before.chars().count();
    let inner_end = inner_start + inner.chars().count();
    (inner_start, inner_end)
}

fn set_line_prefix(text: &mut String, start: usize, end: usize, new_prefix: &str, strip: &[&str]) -> Sel {
    let bs = byte_of_char(text, start);
    let be = byte_of_char(text, end).max(bs);
    let line_start = text[..bs].rfind('\n').map(|i| i + 1).unwrap_or(0);
    // Strip any existing list/heading markers from the start of the line.
    let mut content_start = line_start;
    loop {
        let rest = &text[content_start..];
        let mut matched = false;
        for p in strip {
            if rest.starts_with(p) {
                content_start += p.len();
                matched = true;
                break;
            }
        }
        if !matched {
            break;
        }
    }
    let line_end = text[content_start..]
        .find('\n')
        .map(|i| content_start + i)
        .unwrap_or(text.len());
    let rest_of_line = text[content_start..line_end].to_string();
    let offset_start = char_of_byte(&rest_of_line, bs.saturating_sub(content_start).min(rest_of_line.len()));
    let offset_end = char_of_byte(&rest_of_line, be.saturating_sub(content_start).min(rest_of_line.len()));
    let new_line = format!("{new_prefix}{rest_of_line}");
    text.replace_range(line_start..line_end, &new_line);
    let base = char_of_byte(text, line_start) + new_prefix.chars().count();
    (base + offset_start, base + offset_end.max(offset_start))
}

fn apply_md_action(text: &mut String, sel: Sel, action: MdAction) -> Sel {
    let (start, end) = sel;
    let line_markers: &[&str] = &["# ", "## ", "### ", "#### ", "> ", "- [ ] ", "- ", "* ", "1. "];
    match action {
        MdAction::H2 => set_line_prefix(text, start, end, "## ", &["### ", "## ", "# ", "#### ", "> ", "- [ ] ", "- ", "1. "]),
        MdAction::H3 => set_line_prefix(text, start, end, "### ", &["### ", "## ", "# ", "#### ", "> ", "- [ ] ", "- ", "1. "]),
        MdAction::Quote => set_line_prefix(text, start, end, "> ", line_markers),
        MdAction::Bullet => set_line_prefix(text, start, end, "- ", line_markers),
        MdAction::Task => set_line_prefix(text, start, end, "- [ ] ", line_markers),
        MdAction::Ordered => set_line_prefix(text, start, end, "1. ", line_markers),
        MdAction::Bold => wrap_selection(text, start, end, "**", "**", "bold text"),
        MdAction::Italic => wrap_selection(text, start, end, "*", "*", "italic text"),
        MdAction::Code => wrap_selection(text, start, end, "`", "`", "code"),
        MdAction::CodeBlock => wrap_selection(text, start, end, "```\n", "\n```", "code here"),
        MdAction::Link => wrap_selection(text, start, end, "[", "](https://)", "link text"),
        MdAction::Divider => {
            let bs = byte_of_char(text, start);
            let be = byte_of_char(text, end).max(bs);
            let ins = "\n\n---\n\n";
            text.replace_range(bs..be, ins);
            let c = start + ins.chars().count();
            (c, c)
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

impl PlanmeApp {
    pub fn editor_ui(&mut self, ui: &mut Ui, content: Rect, now: f64) {
        if self.editor.is_none() {
            return;
        }
        let width = content.width();
        let back_target = match &self.editor_back {
            View::Dashboard => "Home".to_string(),
            View::Planner => "Today".to_string(),
            View::Library(Some(ItemKind::Doc)) => "Documents".to_string(),
            View::Library(Some(ItemKind::Note)) => "Notes".to_string(),
            View::Library(Some(ItemKind::Script)) => "Scripts".to_string(),
            View::Library(None) => "Library".to_string(),
            View::Editor => "Back".to_string(),
        };

        let mut action: Option<EditorAction> = None;
        let ctx = ui.ctx().clone();

        {
            let sess = self.editor.as_mut().unwrap();
            ScrollArea::vertical()
                .id_salt(("editor_scroll", &sess.id))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    ui.set_width(width);
                    editor_topbar(ui, width, sess, &back_target, &mut action);
                    ui.add_space(12.0);
                    match sess.kind {
                        ItemKind::Doc | ItemKind::Note => doc_editor(ui, width, sess, &mut action),
                        ItemKind::Script => doc_editor(ui, width, sess, &mut action),
                    }
                    ui.add_space(10.0);
                });
        }

        match action {
            Some(EditorAction::Back) => self.close_editor(),
            Some(EditorAction::Export) => self.export_current(now),
            Some(EditorAction::Delete) => {
                if let Some(sess) = self.editor.as_ref() {
                    let id = sess.id.clone();
                    self.request_delete_item(&id);
                }
            }
            Some(EditorAction::Favorite) => {
                if let Some(sess) = self.editor.as_mut() {
                    sess.favorite = !sess.favorite;
                }
            }
            None => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Top bar
// ---------------------------------------------------------------------------

fn editor_topbar(ui: &mut Ui, width: f32, sess: &mut EditorSession, back_target: &str, action: &mut Option<EditorAction>) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
    let cy = rect.center().y;

    // Back button
    let back_rect = Rect::from_min_size(pos2(rect.left(), cy - 19.0), vec2(96.0, 38.0));
    if widgets::button(
        ui,
        back_rect,
        Id::new("editor_back"),
        "Back",
        Some(Icon::ArrowLeft),
        BtnKind::Light,
        theme::font(12.2, theme::Weight::SemiBold),
        true,
    )
    .on_hover_text(format!("Back to {back_target}"))
    .clicked()
    {
        *action = Some(EditorAction::Back);
    }

    // Right-side actions
    let del_rect = Rect::from_min_size(pos2(rect.right() - 92.0, cy - 19.0), vec2(92.0, 38.0));
    let export_rect = Rect::from_min_size(pos2(del_rect.left() - 8.0 - 100.0, cy - 19.0), vec2(100.0, 38.0));
    let fav_rect = Rect::from_min_size(pos2(export_rect.left() - 8.0 - 38.0, cy - 19.0), vec2(38.0, 38.0));

    if widgets::button(
        ui,
        del_rect,
        Id::new("editor_delete"),
        "Delete",
        Some(Icon::Trash),
        BtnKind::Danger,
        theme::font(12.2, theme::Weight::SemiBold),
        true,
    )
    .on_hover_text("Delete this item")
    .clicked()
    {
        *action = Some(EditorAction::Delete);
    }
    if widgets::button(
        ui,
        export_rect,
        Id::new("editor_export"),
        "Export",
        Some(Icon::Export),
        BtnKind::Light,
        theme::font(12.2, theme::Weight::SemiBold),
        true,
    )
    .on_hover_text("Save a copy to the exports folder")
    .clicked()
    {
        *action = Some(EditorAction::Export);
    }
    let star_hover = sess.favorite;
    let fav_resp = widgets::icon_button(
        ui,
        fav_rect,
        Id::new("editor_favorite"),
        if sess.favorite { Icon::StarFilled } else { Icon::Star },
        if sess.favorite { IconBtnKind::Card } else { IconBtnKind::Card },
        17.0,
        12,
        true,
    )
    .on_hover_text(if sess.favorite { "Remove from favorites" } else { "Add to favorites" });
    if sess.favorite {
        // Amber tint for an active favorite.
        let t = widgets::hover_amount(ui, Id::new("editor_favorite"), fav_resp.hovered());
        ui.painter().rect_filled(
            fav_rect,
            CornerRadius::same(4),
            theme::mix(theme::AMBER_SOFT, Color32::from_rgb(0xF7, 0xE6, 0xC8), t),
        );
        icons::paint(
            ui.painter(),
            Icon::StarFilled,
            Rect::from_center_size(fav_rect.center(), vec2(17.0, 17.0)),
            theme::AMBER,
            1.8,
        );
    }
    let _ = star_hover;
    if fav_resp.clicked() {
        *action = Some(EditorAction::Favorite);
    }

    // Breadcrumb
    let crumb_left = back_rect.right() + 18.0;
    let crumb_right = fav_rect.left() - 16.0;
    if crumb_right - crumb_left > 140.0 {
        let p = ui.painter();
        let icon_rect = Rect::from_center_size(pos2(crumb_left + 8.0, cy), vec2(15.0, 15.0));
        icons::paint(p, sess.kind.icon(), icon_rect, sess.kind.ink(), 1.8);
        let section = sess.kind.plural();
        let sfont = theme::font(11.6, theme::Weight::SemiBold);
        let s_rect = p.text(
            pos2(icon_rect.right() + 8.0, cy),
            Align2::LEFT_CENTER,
            section,
            sfont.clone(),
            theme::MUTED,
        );
        let slash_x = s_rect.right() + 9.0;
        p.text(pos2(slash_x, cy), Align2::LEFT_CENTER, "/", sfont.clone(), theme::FAINT);
        let title_x = slash_x + 14.0;
        let title_font = theme::font(11.6, theme::Weight::SemiBold);
        let title_raw = if sess.title.trim().is_empty() { sess.kind.default_title() } else { sess.title.trim() };
        let title = widgets::ellipsize(p, title_raw, &title_font, (crumb_right - title_x).max(20.0));
        p.text(pos2(title_x, cy), Align2::LEFT_CENTER, title, title_font, theme::INK);
    }
}

// ---------------------------------------------------------------------------
// Doc & note editor
// ---------------------------------------------------------------------------

fn doc_editor(ui: &mut Ui, width: f32, sess: &mut EditorSession, action: &mut Option<EditorAction>) {
    let outer_margin = 28i8;
    let inner_w = (width - outer_margin as f32 * 2.0).max(120.0);
    let col_w = (inner_w - 40.0).min(840.0).max(120.0);
    let side_pad = ((inner_w - col_w) * 0.5).max(0.0);

    Frame::new()
        .fill(theme::CARD_BRIGHT)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(outer_margin, 26))
        .shadow(theme::card_shadow())
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner_w);
            // Centre the writing column inside the card.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if side_pad > 0.5 {
                    ui.add_space(side_pad);
                }
                ui.allocate_ui_with_layout(vec2(col_w, 0.0), egui::Layout::top_down(Align::LEFT), |ui| {
                    ui.set_width(col_w);
                    doc_editor_inner(ui, col_w, sess, action);
                });
            });
        });
}

fn doc_editor_inner(ui: &mut Ui, col_w: f32, sess: &mut EditorSession, action: &mut Option<EditorAction>) {
    let kind = sess.kind;
    let ctx = ui.ctx().clone();

    // ---- Row 1: kind badge + Write/Preview segmented toggle ----
    let (top_rect, _) = ui.allocate_exact_size(vec2(col_w, 32.0), Sense::hover());
    {
        let tile = Rect::from_min_size(pos2(top_rect.left(), top_rect.top() + 2.0), vec2(28.0, 28.0));
        let p = ui.painter();
        p.rect_filled(tile, CornerRadius::same(3), kind.soft());
        icons::paint(
            p,
            kind.icon(),
            Rect::from_center_size(tile.center(), vec2(15.0, 15.0)),
            kind.ink(),
            1.85,
        );
        widgets::tracked_text(
            p,
            tile.right() + 9.0,
            top_rect.top() + 9.0,
            match kind {
                ItemKind::Doc => "DOCUMENT",
                ItemKind::Note => "NOTE",
                ItemKind::Script => "SCRIPT",
            },
            theme::font(8.6, theme::Weight::Bold),
            kind.ink(),
            1.35,
            Align::LEFT,
        );

        // Segmented control
        let seg_w = 152.0;
        let seg = Rect::from_min_size(pos2(top_rect.right() - seg_w, top_rect.top()), vec2(seg_w, 32.0));
        let p = ui.painter();
        p.rect_filled(seg, CornerRadius::same(4), theme::CARD_SOFT);
        p.rect_stroke(seg, CornerRadius::same(4), Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        let half = (seg.width() - 4.0) * 0.5;
        for (i, (label, icon, preview)) in [("Write", Icon::Edit, false), ("Preview", Icon::Eye, true)].into_iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(seg.left() + 2.0 + i as f32 * half, seg.top() + 2.0),
                vec2(half, seg.height() - 4.0),
            );
            let id = Id::new(("editor_mode", label));
            let resp = ui.interact(r, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let selected = sess.preview == preview;
            let t = widgets::hover_amount(ui, id, resp.hovered());
            let p = ui.painter();
            if selected {
                p.rect_filled(r, CornerRadius::same(3), theme::CARD_BRIGHT);
                p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, theme::BORDER_STRONG), StrokeKind::Inside);
            } else if t > 0.001 {
                p.rect_filled(r, CornerRadius::same(3), theme::alpha(theme::CARD_BRIGHT, t * 0.6));
            }
            let fg = if selected {
                theme::INK
            } else {
                theme::mix(theme::MUTED, theme::INK, t)
            };
            let font = theme::font(11.3, if selected { theme::Weight::Bold } else { theme::Weight::Medium });
            let tw = widgets::text_width(p, label, &font);
            let start = r.center().x - (tw + 20.0) * 0.5;
            icons::paint(
                p,
                icon,
                Rect::from_center_size(pos2(start + 6.5, r.center().y), vec2(13.0, 13.0)),
                fg,
                1.85,
            );
            p.text(pos2(start + 19.0, r.center().y), Align2::LEFT_CENTER, label, font, fg);
            if resp.clicked() {
                sess.preview = preview;
            }
        }
    }

    ui.add_space(8.0);

    // ---- Title ----
    let title_id = Id::new(("editor_title", &sess.id));
    let want_title_focus = sess.focus_title;
    sess.focus_title = false;
    let title_font = theme::display(46.0);
    let title_out = TextEdit::singleline(&mut sess.title)
        .id(title_id)
        .frame(false)
        .margin(Margin::same(0))
        .font(title_font.clone())
        .text_color(theme::INK)
        .hint_text(
            egui::RichText::new(kind.default_title())
                .font(title_font)
                .color(theme::alpha(theme::FAINT, 0.65)),
        )
        .desired_width(col_w)
        .show(ui);
    if want_title_focus {
        // New items open with the placeholder title selected, so the first
        // thing typed replaces "Untitled doc" instead of being appended to it.
        title_out.response.request_focus();
        let len = sess.title.chars().count();
        let mut state = TextEditState::load(&ctx, title_id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(len))));
        state.store(&ctx, title_id);
    }
    if title_out.response.has_focus() {
        let r = title_out.response.rect;
        ui.painter().line_segment(
            [pos2(r.left(), r.bottom() + 2.0), pos2(r.right(), r.bottom() + 2.0)],
            Stroke::new(1.0, theme::alpha(theme::BORDER, 0.0)),
        );
    }

    ui.add_space(4.0);

    // ---- Meta line ----
    {
        let (meta_rect, _) = ui.allocate_exact_size(vec2(col_w, 22.0), Sense::hover());
        let now_dt = Local::now();
        let words = model::word_count(&sess.body);
        let created = sess.created_at.with_timezone(&Local);
        let meta = if kind == ItemKind::Doc {
            format!(
                "{} words · {} min read · created {} {}, {} · edited {}",
                words,
                model::read_minutes(words),
                model::month_short(created.month()),
                created.day(),
                created.year(),
                model::relative_time(sess.updated_at, now_dt)
            )
        } else {
            format!(
                "{} words · created {} {}, {} · edited {}",
                words,
                model::month_short(created.month()),
                created.day(),
                created.year(),
                model::relative_time(sess.updated_at, now_dt)
            )
        };
        let font = theme::font(11.2, theme::Weight::Medium);
        let meta = widgets::ellipsize(ui.painter(), &meta, &font, col_w);
        ui.painter().text(
            pos2(meta_rect.left(), meta_rect.center().y),
            Align2::LEFT_CENTER,
            meta,
            font,
            theme::MUTED,
        );
    }

    ui.add_space(10.0);

    // ---- Tags ----
    let (tags_rect, _) = ui.allocate_exact_size(vec2(col_w, 30.0), Sense::hover());
    {
        let tag_font = theme::font(10.8, theme::Weight::SemiBold);
        let mut x = tags_rect.left();
        let mut remove: Option<usize> = None;
        for (i, tag) in sess.tags.iter().enumerate().take(7) {
            let label = format!("#{tag}");
            let tw = widgets::text_width(ui.painter(), &label, &tag_font);
            let w = tw + 34.0;
            if x + w > tags_rect.right() - 136.0 {
                break;
            }
            let chip = Rect::from_min_size(pos2(x, tags_rect.top() + 1.0), vec2(w, 28.0));
            let cid = Id::new(("editor_tag", i, tag));
            let resp = ui.interact(chip, cid, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let t = widgets::hover_amount(ui, cid, resp.hovered());
            let p = ui.painter();
            p.rect_filled(chip, CornerRadius::same(4), theme::mix(kind.soft(), theme::CARD_SOFT, t * 0.4));
            p.rect_stroke(
                chip,
                CornerRadius::same(4),
                Stroke::new(1.0, theme::alpha(kind.accent(), 0.16 + t * 0.2)),
                StrokeKind::Inside,
            );
            p.text(
                pos2(chip.left() + 10.0, chip.center().y),
                Align2::LEFT_CENTER,
                &label,
                tag_font.clone(),
                kind.ink(),
            );
            // Little x at the right edge
            let cx = chip.right() - 13.0;
            let cy = chip.center().y;
            let xc = theme::mix(theme::alpha(kind.ink(), 0.55), theme::RED, t);
            p.line_segment([pos2(cx - 3.2, cy - 3.2), pos2(cx + 3.2, cy + 3.2)], Stroke::new(1.5, xc));
            p.line_segment([pos2(cx + 3.2, cy - 3.2), pos2(cx - 3.2, cy + 3.2)], Stroke::new(1.5, xc));
            if resp.clicked() {
                remove = Some(i);
            } else if resp.hovered() {
                resp.clone().on_hover_text("Remove tag");
            }
            x += w + 6.0;
        }
        if let Some(i) = remove {
            sess.tags.remove(i);
        } else {
            // Add-tag field
            let field_w = 128.0_f32.min((tags_rect.right() - x).max(96.0));
            let field = Rect::from_min_size(pos2(x + 2.0, tags_rect.top() + 1.0), vec2(field_w, 28.0));
            let tag_id = Id::new(("editor_tag_input", &sess.id));
            let mut style = FieldStyle::light();
            style.fill = theme::CARD_SOFT;
            style.focus_fill = theme::CARD_BRIGHT;
            style.radius = 10;
            let resp = widgets::text_field(
                ui,
                field,
                tag_id,
                &mut sess.tag_input,
                "+ Add tag",
                theme::font(11.0, theme::Weight::Medium),
                style,
                10.0,
                8.0,
            );
            let submitted = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let comma = resp.changed() && sess.tag_input.ends_with(',');
            if comma {
                sess.tag_input.pop();
            }
            if submitted || comma {
                let raw = sess.tag_input.trim().trim_start_matches('#').to_lowercase();
                let cleaned: String = raw
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else if c == ' ' || c == '_' || c == '-' { '-' } else { '\0' })
                    .filter(|c| *c != '\0')
                    .collect();
                let cleaned = cleaned.trim_matches('-').to_string();
                if !cleaned.is_empty() && !sess.tags.iter().any(|t| t.eq_ignore_ascii_case(&cleaned)) {
                    sess.tags.push(cleaned);
                }
                sess.tag_input.clear();
                if submitted {
                    resp.request_focus();
                }
            }
        }
    }

    ui.add_space(14.0);

    // ---- Body ----
    let body_id = Id::new((BODY_ID_PREFIX, &sess.id));
    let inner_w = col_w - 48.0;
    let now_dt = Local::now();
    let font = theme::font(14.2, theme::Weight::Regular);
    let body_color = theme::INK_SOFT;
    let _ = now_dt;

    if sess.preview {
        Frame::new()
            .fill(theme::CARD)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(24, 22))
            .show(ui, |ui| {
                ui.set_width(col_w - 48.0);
                if sess.body.trim().is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Nothing to preview yet. Switch to Write and start with a sentence.")
                            .font(theme::font(13.0, theme::Weight::Medium))
                            .color(theme::MUTED),
                    );
                    ui.add_space(8.0);
                } else {
                    markdown::render_markdown(ui, &sess.body, 14.4, theme::INK_SOFT);
                }
            });
        ui.add_space(14.0);
        footer_helper_note(ui, col_w, "Preview updates as you write. Switch back to Write to edit.");
        return;
    }

    // Load the cursor before the text edit runs so toolbar actions can transform it.
    let pre_sel: Sel = if let Some(state) = TextEditState::load(&ctx, body_id) {
        if let Some(range) = state.cursor.char_range() {
            let [a, b] = range.sorted();
            (a.index, b.index)
        } else {
            (sess.body.chars().count(), sess.body.chars().count())
        }
    } else {
        let end = sess.body.chars().count();
        (end, end)
    };

    let mut pending_md: Option<MdAction> = None;
    // ---- Markdown toolbar ----
    {
        let (tb_rect, _) = ui.allocate_exact_size(vec2(col_w, 34.0), Sense::hover());
        let tools: [(MdAction, &str, &str, bool, bool); 12] = [
            (MdAction::H2, "H2", "Heading 2", false, false),
            (MdAction::H3, "H3", "Heading 3", false, false),
            (MdAction::Bold, "B", "Bold  **text**", true, false),
            (MdAction::Italic, "I", "Italic  *text*", false, true),
            (MdAction::Code, "Code", "Inline code  `code`", false, false),
            (MdAction::Quote, "Quote", "Blockquote", false, false),
            (MdAction::Bullet, "List", "Bulleted list", false, false),
            (MdAction::Task, "Task", "Checklist item  - [ ]", false, false),
            (MdAction::Ordered, "1.", "Numbered list", false, false),
            (MdAction::CodeBlock, "Block", "Code block", false, false),
            (MdAction::Divider, "Rule", "Divider", false, false),
            (MdAction::Link, "Link", "Link  [label](url)", false, false),
        ];
        let tb_font = theme::font(11.2, theme::Weight::SemiBold);
        let mono_font = theme::mono_bold(11.2);
        // Paint a soft backing strip for the toolbar.
        ui.painter().rect_filled(
            Rect::from_min_size(tb_rect.min, vec2(col_w, 34.0)),
            CornerRadius::same(4),
            theme::CARD_SOFT,
        );
        let mut x = tb_rect.left() + 5.0;
        for (i, (act, label, tip, bold, italic)) in tools.into_iter().enumerate() {
            let f = if label == "Code" || label == "Block" || label == "1." {
                mono_font.clone()
            } else if bold {
                theme::font(11.6, theme::Weight::Bold)
            } else if italic {
                theme::display_italic(14.0)
            } else {
                tb_font.clone()
            };
            let w = widgets::text_width(ui.painter(), label, &f) + 18.0;
            if x + w > tb_rect.right() - 4.0 {
                break;
            }
            let r = Rect::from_min_size(pos2(x, tb_rect.top() + 3.0), vec2(w, 28.0));
            let id = Id::new(("md_tool", i, label));
            let resp = ui.interact(r, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let t = widgets::hover_amount(ui, id, resp.hovered());
            let p = ui.painter();
            if t > 0.001 {
                p.rect_filled(r, CornerRadius::same(3), theme::mix(theme::CARD_SOFT, theme::CARD_BRIGHT, t));
                p.rect_stroke(
                    r,
                    CornerRadius::same(3),
                    Stroke::new(1.0, theme::alpha(theme::BORDER_STRONG, t)),
                    StrokeKind::Inside,
                );
            }
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                f,
                theme::mix(theme::INK_SOFT, theme::INK, t),
            );
            let resp = resp.on_hover_text(tip);
            if resp.clicked() {
                pending_md = Some(act);
            }
            x += w + 3.0;
        }
    }

    ui.add_space(10.0);

    let new_sel: Option<Sel> = pending_md.map(|act| apply_md_action(&mut sess.body, pre_sel, act));

    // ---- Writing surface ----
    let write_frame = Frame::new()
        .fill(theme::CARD_SOFT)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(24, 20))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner_w);
            // Warm selection + cursor colours for prose.
            let vis = ui.visuals_mut();
            vis.selection.bg_fill = Color32::from_rgba_unmultiplied(0x4C, 0xD1, 0x8A, 76);
            vis.selection.stroke = Stroke::new(1.0, theme::GREEN_DARK);
            vis.text_cursor.stroke = Stroke::new(1.8, theme::INK);
            let f = font.clone();
            let mut layouter = |ui: &Ui, text: &str, wrap_width: f32| -> Arc<Galley> {
                let job = widgets::prose_layout_job(text, f.clone(), theme::INK_SOFT, 27.0, wrap_width);
                ui.fonts(|fonts| fonts.layout_job(job))
            };
            let hint_font = theme::font(14.2, theme::Weight::Regular);
            let out = TextEdit::multiline(&mut sess.body)
                .id(body_id)
                .frame(false)
                .margin(Margin::same(0))
                .font(font.clone())
                .text_color(body_color)
                .hint_text(
                    egui::RichText::new("Start with a sentence. Markdown works here — headings, lists, quotes, and checklists.")
                        .font(hint_font)
                        .color(theme::FAINT),
                )
                .desired_width(inner_w)
                .desired_rows(9)
                .layouter(&mut layouter)
                .show(ui);
            let mut state = out.state;
            if let Some((s, e)) = new_sel {
                state
                    .cursor
                    .set_char_range(Some(CCursorRange::two(CCursor::new(s), CCursor::new(e))));
                state.store(&ctx, out.response.id);
                ctx.memory_mut(|m| m.request_focus(out.response.id));
            }
        });
    let _ = write_frame;

    ui.add_space(12.0);
    footer_helper_note(
        ui,
        col_w,
        "Autosaved locally  ·  Select text and use the toolbar to format it  ·  Ctrl+S to save now",
    );
    let _ = action;
}

fn footer_helper_note(ui: &mut Ui, col_w: f32, note: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(col_w, 22.0), Sense::hover());
    let font = theme::font(10.3, theme::Weight::Medium);
    let note = widgets::ellipsize(ui.painter(), note, &font, col_w);
    ui.painter().text(
        pos2(rect.center().x, rect.center().y),
        Align2::CENTER_CENTER,
        note,
        font,
        theme::FAINT,
    );
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_inserts_markers_and_selects_inner_text() {
        let mut text = "Hello world".to_string();
        let sel = apply_md_action(&mut text, (6, 11), MdAction::Bold);
        assert_eq!(text, "Hello **world**");
        assert_eq!(sel, (8, 13));
        let inner: String = text.chars().skip(sel.0).take(sel.1 - sel.0).collect();
        assert_eq!(inner, "world");
    }

    #[test]
    fn empty_selection_gets_placeholder_and_caret_inside() {
        let mut text = "a ".to_string();
        let sel = apply_md_action(&mut text, (2, 2), MdAction::Italic);
        assert_eq!(text, "a *italic text*");
        assert_eq!(sel, (3, 14));
    }

    #[test]
    fn headings_replace_existing_line_prefix() {
        let mut text = "Title\nBody line".to_string();
        let sel = apply_md_action(&mut text, (8, 8), MdAction::H2);
        assert_eq!(text, "Title\n## Body line");
        assert_eq!(sel, (11, 11));
        let sel2 = apply_md_action(&mut text, (11, 11), MdAction::Task);
        assert_eq!(text, "Title\n- [ ] Body line");
        assert_eq!(sel2, (14, 14));
    }

    #[test]
    fn divider_inserts_on_its_own_line() {
        let mut text = "above".to_string();
        let sel = apply_md_action(&mut text, (5, 5), MdAction::Divider);
        assert_eq!(text, "above\n\n---\n\n");
        assert_eq!(sel, (12, 12));
    }
}
