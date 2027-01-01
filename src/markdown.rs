//! A compact, good-looking markdown renderer for the Read/Preview mode.

use crate::theme::{self, alpha};
use crate::widgets;
use eframe::egui::{
    Align, Color32, CornerRadius, FontId, Label, Layout, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, pos2, text::{LayoutJob, TextFormat}, vec2,
};

#[derive(Clone, Debug)]
struct Inline {
    text: String,
    bold: bool,
    italic: bool,
    code: bool,
    strike: bool,
    link: Option<String>,
}

impl Inline {
    fn plain(&self) -> bool {
        !self.bold && !self.italic && !self.code && !self.strike && self.link.is_none()
    }
}

fn emit(spans: &mut Vec<Inline>, text: &str, bold: bool, italic: bool, code: bool, strike: bool, link: Option<String>) {
    if text.is_empty() {
        return;
    }
    spans.push(Inline {
        text: text.to_string(),
        bold,
        italic,
        code,
        strike,
        link,
    });
}

fn parse_inline(input: &str) -> Vec<Inline> {
    let b = input.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut spans: Vec<Inline> = Vec::new();
    let mut buf = String::new();
    let mut bold = false;
    let mut italic = false;
    let mut code = false;
    let mut strike = false;

    let flush = |spans: &mut Vec<Inline>, buf: &mut String, bold: bool, italic: bool, code: bool, strike: bool| {
        if buf.is_empty() {
            return;
        }
        let mut text = std::mem::take(buf);
        // Merge adjacent plain runs with identical styling for better wrapping.
        if let Some(last) = spans.last_mut() {
            if last.bold == bold && last.italic == italic && last.code == code && last.strike == strike && last.link.is_none() {
                last.text.push_str(&text);
                return;
            }
        }
        if code {
            // Keep spaces outside the highlighted chip.
            let leading = text.len() - text.trim_start().len();
            let trailing = text.len() - text.trim_end().len();
            let lead = &text[..leading];
            let trail = &text[text.len() - trailing..];
            let core = text[leading..text.len() - trailing].to_string();
            if !lead.is_empty() {
                emit(spans, lead, bold, italic, false, strike, None);
            }
            emit(spans, &core, bold, italic, true, strike, None);
            if !trail.is_empty() {
                emit(spans, trail, bold, italic, false, strike, None);
            }
            text.clear();
        } else {
            emit(spans, &text, bold, italic, false, strike, None);
        }
    };

    while i < n {
        let c = b[i];
        if c == b'`' {
            flush(&mut spans, &mut buf, bold, italic, code, strike);
            code = !code;
            i += 1;
            continue;
        }
        if code {
            let ch = input[i..].chars().next().unwrap();
            buf.push(ch);
            i += ch.len_utf8();
            continue;
        }
        if c == b'*' && i + 1 < n && b[i + 1] == b'*' {
            flush(&mut spans, &mut buf, bold, italic, code, strike);
            bold = !bold;
            i += 2;
            continue;
        }
        if c == b'~' && i + 1 < n && b[i + 1] == b'~' {
            flush(&mut spans, &mut buf, bold, italic, code, strike);
            strike = !strike;
            i += 2;
            continue;
        }
        if c == b'*' {
            flush(&mut spans, &mut buf, bold, italic, code, strike);
            italic = !italic;
            i += 1;
            continue;
        }
        if c == b'[' {
            // [label](url)
            if let Some(close) = input[i + 1..].find(']') {
                let close_idx = i + 1 + close;
                if close_idx + 1 < n && b[close_idx + 1] == b'(' {
                    if let Some(paren) = input[close_idx + 2..].find(')') {
                        let paren_idx = close_idx + 2 + paren;
                        let label = &input[i + 1..close_idx];
                        let url = &input[close_idx + 2..paren_idx];
                        if !label.is_empty() && !url.is_empty() && !url.contains('\n') {
                            flush(&mut spans, &mut buf, bold, italic, code, strike);
                            emit(&mut spans, label, bold, italic, false, strike, Some(url.to_string()));
                            i = paren_idx + 1;
                            continue;
                        }
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        buf.push(ch);
        i += ch.len_utf8();
    }
    flush(&mut spans, &mut buf, bold, italic, code, strike);
    spans
}

fn is_heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hashes) {
        let rest = &trimmed[hashes..];
        if rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t') {
            return Some((hashes, rest.trim()));
        }
    }
    None
}

fn is_hr(line: &str) -> bool {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    t.len() >= 3 && (t.chars().all(|c| c == '-') || t.chars().all(|c| c == '*') || t.chars().all(|c| c == '_'))
}

fn list_item(line: &str) -> Option<(ListKind, String)> {
    let t = line.trim_start();
    let indent = line.len() - t.len();
    if let Some(rest) = t.strip_prefix("- [ ] ").or_else(|| t.strip_prefix("* [ ] ")) {
        return Some((ListKind::Task(false), rest.to_string()));
    }
    if let Some(rest) = t.strip_prefix("- [x] ").or_else(|| t.strip_prefix("- [X] ")).or_else(|| t.strip_prefix("* [x] ")).or_else(|| t.strip_prefix("* [X] ")) {
        return Some((ListKind::Task(true), rest.to_string()));
    }
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("+ ")) {
        let marker = if indent >= 2 { ListKind::NestedBullet } else { ListKind::Bullet };
        return Some((marker, rest.to_string()));
    }
    None
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum ListKind {
    Bullet,
    NestedBullet,
    Task(bool),
}

fn ordered_item(line: &str) -> Option<(String, String)> {
    let t = line.trim_start();
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 3 {
        return None;
    }
    let rest = &t[digits..];
    let after = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))?;
    Some((t[..digits].to_string(), after.to_string()))
}

fn render_inline_row(
    ui: &mut Ui,
    text: &str,
    size: f32,
    heading_level: Option<usize>,
    color: Color32,
    force_strike: bool,
    width: f32,
) {
    let spans = parse_inline(text);
    let serif_heading = matches!(heading_level, Some(1) | Some(2));
    ui.allocate_ui_with_layout(vec2(width.max(10.0), 0.0), Layout::top_down(Align::LEFT), |ui| {
        ui.set_width(width.max(10.0));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            for span in spans {
                let is_heading = heading_level.is_some();
                let font: FontId = if span.code {
                    if is_heading {
                        theme::mono_bold((size * 0.82).max(11.0))
                    } else {
                        theme::mono((size * 0.86).max(11.0))
                    }
                } else if serif_heading {
                    if span.italic {
                        theme::display_italic(size + 1.0)
                    } else {
                        theme::display(size)
                    }
                } else if span.italic {
                    theme::display_italic(size + 2.0)
                } else if span.bold {
                    theme::font(size, theme::Weight::Bold)
                } else {
                    theme::font(size, theme::Weight::Regular)
                };

                let mut col = if span.plain() { color } else if span.code { theme::VIOLET_INK } else if span.link.is_some() { theme::BLUE_INK } else { color };
                if force_strike || span.strike {
                    if span.plain() {
                        col = alpha(color, 0.62);
                    }
                }
                let mut rt = RichText::new(span.text.clone()).font(font).color(col);
                if span.code {
                    rt = rt.background_color(Color32::from_rgb(0xF0, 0xEB, 0xE1));
                }
                if span.link.is_some() {
                    rt = rt.underline();
                }
                if force_strike || span.strike {
                    rt = rt.strikethrough();
                }
                let label = Label::new(rt).wrap();
                if let Some(url) = span.link.as_ref() {
                    let resp = ui.add(label);
                    if resp.hovered() {
                        resp.on_hover_text(url);
                    }
                } else {
                    ui.add(label);
                }
            }
        });
    });
}

fn add_space(ui: &mut Ui, y: f32) {
    ui.add_space(y);
}

pub fn render_markdown(ui: &mut Ui, markdown: &str, base_size: f32, color: Color32) {
    let normalized = markdown.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let full_w = ui.available_width();
    let mut i = 0usize;
    let mut first_block = true;

    while i < lines.len() {
        let raw = lines[i];
        let line = raw.trim_end();
        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block
        if line.trim_start().starts_with("```") {
            let mut lang = line.trim_start().trim_start_matches("```").trim().to_string();
            let mut code_lines: Vec<&str> = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            if !first_block {
                add_space(ui, 10.0);
            }
            let code = code_lines.join("\n");
            let font_size = 12.5;
            let line_h = 20.0;
            let mut job = LayoutJob::default();
            job.append(
                &code,
                0.0,
                TextFormat {
                    font_id: theme::mono(font_size),
                    color: theme::CODE_TEXT,
                    ..Default::default()
                },
            );
            job.wrap.max_width = (full_w - 26.0).max(50.0);
            job.wrap.max_rows = usize::MAX;
            let galley = ui.fonts(|f| f.layout_job(job));
            let header_h = if lang.is_empty() { 0.0 } else { 24.0 };
            let height = 16.0 + header_h + galley.size().y.max(line_h) + 14.0;
            let (rect, _) = ui.allocate_exact_size(vec2(full_w, height), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(4), theme::CODE_BG);
            p.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, theme::CODE_LINE), StrokeKind::Inside);
            if !lang.is_empty() {
                lang.make_ascii_lowercase();
                widgets::tracked_text(
                    p,
                    rect.left() + 16.0,
                    rect.top() + 12.0,
                    &lang.to_uppercase(),
                    theme::font(9.0, theme::Weight::SemiBold),
                    theme::CODE_MUTED,
                    1.1,
                    Align::LEFT,
                );
            }
            let clip = Rect::from_min_max(
                pos2(rect.left() + 16.0, rect.top() + 10.0 + header_h),
                pos2(rect.right() - 10.0, rect.bottom() - 8.0),
            );
            let cp = p.with_clip_rect(clip);
            cp.galley(pos2(rect.left() + 16.0, rect.top() + 12.0 + header_h), galley, theme::CODE_TEXT);
            first_block = false;
            add_space(ui, 10.0);
            continue;
        }

        // Heading
        if let Some((level, content)) = is_heading(line) {
            if !first_block {
                add_space(ui, if level <= 2 { 14.0 } else { 10.0 });
            }
            let size = match level {
                1 => 34.0,
                2 => 27.0,
                3 => 18.0,
                4 => 15.5,
                _ => 14.0,
            };
            render_inline_row(ui, content, size, Some(level), color, false, full_w);
            // Small flourish under H1/H2
            if level <= 2 {
                add_space(ui, 6.0);
                let w = if level == 1 { 42.0 } else { 28.0 };
                let (r, _) = ui.allocate_exact_size(vec2(full_w, 3.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(Rect::from_min_size(pos2(r.left(), r.top()), vec2(w, 2.0)), CornerRadius::same(1), alpha(theme::GREEN, 0.55));
            } else {
                add_space(ui, 3.0);
            }
            add_space(ui, 6.0);
            first_block = false;
            i += 1;
            continue;
        }

        // Horizontal rule
        if is_hr(line) {
            add_space(ui, 10.0);
            let (r, _) = ui.allocate_exact_size(vec2(full_w, 12.0), Sense::hover());
            ui.painter().line_segment(
                [pos2(r.left(), r.center().y), pos2(r.right(), r.center().y)],
                Stroke::new(1.0, theme::BORDER),
            );
            add_space(ui, 10.0);
            i += 1;
            continue;
        }

        // Blockquote
        if line.trim_start().starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                let t = lines[i].trim_start().trim_start_matches('>').trim();
                quote_lines.push(t);
                i += 1;
            }
            if !first_block {
                add_space(ui, 8.0);
            }
            let joined = quote_lines.join(" ");
            let text_x = 24.0;
            let text_w = (full_w - text_x - 16.0).max(40.0);
            let measure = ui.painter().layout(joined.clone(), theme::font(base_size, theme::Weight::Regular), theme::INK_SOFT, text_w);
            let height = measure.size().y.max(base_size * 1.4) + 24.0;
            let (rect, _) = ui.allocate_exact_size(vec2(full_w, height), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(0xEE, 0xF3, 0xE9));
            let bar = Rect::from_min_size(pos2(rect.left() + 11.0, rect.top() + 11.0), vec2(3.0, rect.height() - 22.0));
            p.rect_filled(bar, CornerRadius::same(2), theme::GREEN);
            let inner = Rect::from_min_max(
                pos2(rect.left() + text_x, rect.top() + 11.0),
                pos2(rect.right() - 14.0, rect.bottom() - 8.0),
            );
            widgets::in_rect(ui, inner, |ui| {
                render_inline_row(ui, &joined, base_size, None, theme::INK_SOFT, false, text_w);
            });
            add_space(ui, 10.0);
            first_block = false;
            continue;
        }

        // Task + bullet lists
        if list_item(line).is_some() {
            if !first_block {
                add_space(ui, 5.0);
            }
            while i < lines.len() {
                let Some((kind, content)) = list_item(lines[i]) else {
                    break;
                };
                match kind {
                    ListKind::Task(done) => {
                        ui.horizontal_top(|ui| {
                            ui.add_space(4.0);
                            let (r, _) = ui.allocate_exact_size(vec2(17.0, 22.0), Sense::hover());
                            let box_rect = Rect::from_center_size(pos2(r.left() + 7.5, r.top() + 11.0), vec2(14.0, 14.0));
                            widgets::paint_square_check(ui.painter(), box_rect, done);
                            ui.add_space(5.0);
                            let w = ui.available_width() - 6.0;
                            render_inline_row(ui, &content, base_size, None, if done { alpha(color, 0.62) } else { color }, done, w);
                        });
                    }
                    ListKind::Bullet | ListKind::NestedBullet => {
                        let indent = if kind == ListKind::NestedBullet { 20.0 } else { 0.0 };
                        ui.horizontal_top(|ui| {
                            ui.add_space(5.0 + indent);
                            let (r, _) = ui.allocate_exact_size(vec2(14.0, 22.0), Sense::hover());
                            ui.painter().circle_filled(pos2(r.left() + 5.0, r.top() + 11.5), 2.6, theme::GREEN);
                            ui.add_space(6.0);
                            let w = ui.available_width() - 6.0;
                            render_inline_row(ui, &content, base_size, None, color, false, w);
                        });
                    }
                }
                add_space(ui, 4.0);
                i += 1;
            }
            add_space(ui, 5.0);
            first_block = false;
            continue;
        }

        // Ordered list
        if ordered_item(line).is_some() {
            if !first_block {
                add_space(ui, 5.0);
            }
            while i < lines.len() {
                let Some((num, content)) = ordered_item(lines[i]) else {
                    break;
                };
                ui.horizontal_top(|ui| {
                    ui.add_space(5.0);
                    let (r, _) = ui.allocate_exact_size(vec2(24.0, 22.0), Sense::hover());
                    ui.painter().text(
                        pos2(r.left(), r.top() + 10.5),
                        eframe::egui::Align2::LEFT_CENTER,
                        format!("{num}."),
                        theme::font(base_size, theme::Weight::Bold),
                        theme::GREEN_DARK,
                    );
                    ui.add_space(5.0);
                    let w = ui.available_width() - 6.0;
                    render_inline_row(ui, &content, base_size, None, color, false, w);
                });
                add_space(ui, 4.0);
                i += 1;
            }
            add_space(ui, 5.0);
            first_block = false;
            continue;
        }

        // Paragraph: gather soft-wrapped lines until a blank or a new block.
        let mut para = String::new();
        while i < lines.len() {
            let l = lines[i].trim_end();
            let t = l.trim_start();
            if t.is_empty()
                || t.starts_with("```")
                || is_heading(l).is_some()
                || is_hr(l)
                || t.starts_with('>')
                || list_item(l).is_some()
                || ordered_item(l).is_some()
            {
                break;
            }
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(t);
            i += 1;
        }
        if !first_block {
            add_space(ui, 5.0);
        }
        render_inline_row(ui, &para, base_size, None, color, false, full_w);
        add_space(ui, 6.0);
        first_block = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_parser_handles_bold_italic_code_and_links() {
        let spans = parse_inline("A **bold** and *soft* note with `code` and [a link](https://example.com).");
        assert!(spans.iter().any(|s| s.bold && s.text == "bold"));
        assert!(spans.iter().any(|s| s.italic && s.text == "soft"));
        assert!(spans.iter().any(|s| s.code && s.text == "code"));
        assert!(spans.iter().any(|s| s.link.as_deref() == Some("https://example.com") && s.text == "a link"));
    }

    #[test]
    fn inline_parser_keeps_unknown_markers_as_text() {
        let spans = parse_inline("2 * 3 = 6 and [not a link]");
        let joined: String = spans.iter().map(|s| s.text.as_str()).collect();
        assert!(joined.contains("2 "));
        assert!(joined.contains("not a link"));
    }
}
