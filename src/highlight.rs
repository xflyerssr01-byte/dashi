//! A small, dependency-free syntax highlighter for the script workbench.

use crate::model::ScriptLang;
use crate::theme;
use eframe::egui::text::{LayoutJob, LayoutSection};
use eframe::egui::{Color32, FontId, TextFormat};

const C_KEYWORD: Color32 = Color32::from_rgb(0xFF, 0x8E, 0xA1);
const C_STRING: Color32 = Color32::from_rgb(0xD4, 0xE3, 0x8B);
const C_NUMBER: Color32 = Color32::from_rgb(0xF5, 0xB8, 0x72);
const C_COMMENT: Color32 = Color32::from_rgb(0x68, 0x89, 0x7B);
const C_FUNCTION: Color32 = Color32::from_rgb(0x7F, 0xD3, 0xF7);
const C_TYPE: Color32 = Color32::from_rgb(0xD9, 0xB8, 0xFF);
const C_VARIABLE: Color32 = Color32::from_rgb(0xFF, 0xD3, 0x8A);
const C_PUNCT: Color32 = Color32::from_rgb(0xA4, 0xBC, 0xAF);
const C_OPERATOR: Color32 = Color32::from_rgb(0xA9, 0xCB, 0xBA);
const C_PLAIN: Color32 = theme::CODE_TEXT;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Tk {
    Plain,
    Keyword,
    String,
    Number,
    Comment,
    Function,
    Type,
    Variable,
    Parameter,
    Punct,
    Operator,
}

impl Tk {
    fn color(self) -> Color32 {
        match self {
            Tk::Plain => C_PLAIN,
            Tk::Keyword => C_KEYWORD,
            Tk::String => C_STRING,
            Tk::Number => C_NUMBER,
            Tk::Comment => C_COMMENT,
            Tk::Function => C_FUNCTION,
            Tk::Type => C_TYPE,
            Tk::Variable => C_VARIABLE,
            Tk::Parameter => C_NUMBER,
            Tk::Punct => C_PUNCT,
            Tk::Operator => C_OPERATOR,
        }
    }

    fn bold(self) -> bool {
        matches!(self, Tk::Keyword | Tk::Function | Tk::Parameter)
    }
}

#[derive(Clone, Debug)]
struct Span {
    start: usize,
    end: usize,
    tk: Tk,
}

fn push_span(spans: &mut Vec<Span>, start: usize, end: usize, tk: Tk) {
    if start >= end {
        return;
    }
    if let Some(last) = spans.last_mut() {
        if last.tk == tk && last.end == start {
            last.end = end;
            return;
        }
    }
    spans.push(Span { start, end, tk });
}

fn lookup<'a>(list: &[&'a str], word: &str) -> bool {
    list.contains(&word)
}

fn next_non_space_byte(text: &str, mut i: usize) -> Option<u8> {
    let b = text.as_bytes();
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    b.get(i).copied()
}

fn scan_quoted(text: &str, start: usize, quote: u8, allow_newline: bool) -> usize {
    let b = text.as_bytes();
    let mut i = start + 1;
    while i < b.len() {
        let c = b[i];
        if c == b'\\' {
            i = (i + 2).min(b.len());
            continue;
        }
        if c == quote {
            return i + 1;
        }
        if c == b'\n' && !allow_newline {
            return i;
        }
        i += 1;
    }
    b.len()
}

fn scan_triple(text: &str, start: usize, quote: u8) -> usize {
    let b = text.as_bytes();
    let mut i = start + 3;
    while i + 2 < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == quote && b[i + 1] == quote && b[i + 2] == quote {
            return i + 3;
        }
        i += 1;
    }
    b.len()
}

fn scan_number(b: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.') {
        i += 1;
    }
    i
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$'
}

fn is_ident_continue(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

// ---------------------------------------------------------------------------
// JavaScript
// ---------------------------------------------------------------------------

const JS_KEYWORDS: &[&str] = &[
    "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
    "else", "export", "extends", "finally", "for", "function", "if", "import", "in", "instanceof",
    "let", "new", "return", "super", "switch", "this", "throw", "try", "typeof", "var", "void",
    "while", "with", "yield", "async", "await", "of", "static", "get", "set",
];
const JS_LITERALS: &[&str] = &["true", "false", "null", "undefined", "NaN", "Infinity"];

fn lex_js(text: &str) -> Vec<Span> {
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut spans = Vec::new();
    let mut expect_name = false;

    while i < n {
        let c = b[i];
        if c.is_ascii_whitespace() {
            let s = i;
            i += 1;
            while i < n && b[i].is_ascii_whitespace() {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Plain);
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'/' {
            let s = i;
            while i < n && b[i] != b'\n' {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Comment);
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'*' {
            let s = i;
            i += 2;
            while i + 1 < n && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(n);
            push_span(&mut spans, s, i, Tk::Comment);
        } else if c == b'\'' || c == b'"' || c == b'`' {
            let s = i;
            i = scan_quoted(text, i, c, c == b'`');
            push_span(&mut spans, s, i, Tk::String);
            expect_name = false;
        } else if c.is_ascii_digit() || (c == b'.' && i + 1 < n && b[i + 1].is_ascii_digit()) {
            let s = i;
            i = scan_number(b, i);
            push_span(&mut spans, s, i, Tk::Number);
        } else if is_ident_start(c) {
            let s = i;
            i += 1;
            while i < n && is_ident_continue(b[i]) {
                i += 1;
            }
            let word = &text[s..i];
            let tk = if lookup(JS_KEYWORDS, word) {
                expect_name = word == "function" || word == "class";
                Tk::Keyword
            } else if lookup(JS_LITERALS, word) {
                expect_name = false;
                Tk::Type
            } else if expect_name {
                expect_name = false;
                Tk::Function
            } else if next_non_space_byte(text, i) == Some(b'(') {
                Tk::Function
            } else {
                Tk::Plain
            };
            push_span(&mut spans, s, i, tk);
        } else if matches!(c, b'(' | b')' | b'{' | b'}' | b'[' | b']' | b',' | b';' | b'.') {
            push_span(&mut spans, i, i + 1, Tk::Punct);
            i += 1;
        } else if matches!(
            c,
            b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~' | b'?' | b':'
        ) {
            let s = i;
            i += 1;
            while i < n
                && matches!(
                    b[i],
                    b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~' | b'?'
                )
            {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Operator);
        } else {
            let s = i;
            let ch_len = text[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
            i += ch_len;
            push_span(&mut spans, s, i, Tk::Plain);
        }
    }
    spans
}

// ---------------------------------------------------------------------------
// Python
// ---------------------------------------------------------------------------

const PY_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield", "match",
    "case",
];
const PY_LITERALS: &[&str] = &["True", "False", "None"];

fn is_py_prefix(c: u8) -> bool {
    matches!(c, b'r' | b'R' | b'b' | b'B' | b'f' | b'F' | b'u' | b'U')
}

fn lex_py(text: &str) -> Vec<Span> {
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut spans = Vec::new();
    let mut expect_name = false;

    while i < n {
        let c = b[i];
        if c.is_ascii_whitespace() {
            let s = i;
            i += 1;
            while i < n && b[i].is_ascii_whitespace() {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Plain);
        } else if c == b'#' {
            let s = i;
            while i < n && b[i] != b'\n' {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Comment);
        } else if c == b'\'' || c == b'"' {
            let s = i;
            let triple = i + 2 < n && b[i + 1] == c && b[i + 2] == c;
            i = if triple { scan_triple(text, i, c) } else { scan_quoted(text, i, c, false) };
            push_span(&mut spans, s, i, Tk::String);
            expect_name = false;
        } else if is_py_prefix(c) {
            // String prefix such as f"..." or rb'...'
            let mut j = i;
            while j < n && j - i < 2 && is_py_prefix(b[j]) {
                j += 1;
            }
            if j < n && (b[j] == b'\'' || b[j] == b'"') {
                let q = b[j];
                let s = i;
                let triple = j + 2 < n && b[j + 1] == q && b[j + 2] == q;
                i = if triple { scan_triple(text, j, q) } else { scan_quoted(text, j, q, false) };
                push_span(&mut spans, s, i, Tk::String);
                expect_name = false;
                continue;
            }
            // Otherwise fall through to identifier handling.
            let s = i;
            i += 1;
            while i < n && is_ident_continue(b[i]) {
                i += 1;
            }
            let word = &text[s..i];
            let tk = if lookup(PY_KEYWORDS, word) {
                expect_name = word == "def" || word == "class";
                Tk::Keyword
            } else if lookup(PY_LITERALS, word) {
                Tk::Type
            } else if expect_name {
                expect_name = false;
                if word.chars().next().map(|ch| ch.is_uppercase()).unwrap_or(false) {
                    Tk::Type
                } else {
                    Tk::Function
                }
            } else if next_non_space_byte(text, i) == Some(b'(') {
                Tk::Function
            } else {
                Tk::Plain
            };
            push_span(&mut spans, s, i, tk);
        } else if c.is_ascii_digit() || (c == b'.' && i + 1 < n && b[i + 1].is_ascii_digit()) {
            let s = i;
            i = scan_number(b, i);
            push_span(&mut spans, s, i, Tk::Number);
        } else if c == b'@' && i + 1 < n && (b[i + 1].is_ascii_alphabetic() || b[i + 1] == b'_') {
            let s = i;
            i += 2;
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.') {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Function);
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let s = i;
            i += 1;
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &text[s..i];
            let tk = if lookup(PY_KEYWORDS, word) {
                expect_name = word == "def" || word == "class";
                Tk::Keyword
            } else if lookup(PY_LITERALS, word) {
                expect_name = false;
                Tk::Type
            } else if word == "self" || word == "cls" {
                Tk::Variable
            } else if expect_name {
                expect_name = false;
                if word.chars().next().map(|ch| ch.is_uppercase()).unwrap_or(false) {
                    Tk::Type
                } else {
                    Tk::Function
                }
            } else if next_non_space_byte(text, i) == Some(b'(') {
                Tk::Function
            } else {
                Tk::Plain
            };
            push_span(&mut spans, s, i, tk);
        } else if matches!(c, b'(' | b')' | b'{' | b'}' | b'[' | b']' | b',' | b';' | b'.') {
            push_span(&mut spans, i, i + 1, Tk::Punct);
            i += 1;
        } else if matches!(
            c,
            b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~' | b'?' | b':'
        ) {
            let s = i;
            i += 1;
            while i < n
                && matches!(
                    b[i],
                    b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~' | b'?'
                )
            {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Operator);
        } else {
            let s = i;
            let ch_len = text[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
            i += ch_len;
            push_span(&mut spans, s, i, Tk::Plain);
        }
    }
    spans
}

// ---------------------------------------------------------------------------
// PowerShell
// ---------------------------------------------------------------------------

const PS_KEYWORDS: &[&str] = &[
    "begin", "break", "catch", "class", "continue", "data", "define", "do", "dynamicparam", "else",
    "elseif", "end", "enum", "exit", "filter", "finally", "for", "foreach", "from", "function", "if",
    "in", "param", "process", "return", "switch", "throw", "trap", "try", "until", "using", "var",
    "while", "hidden", "static",
];
const PS_LITERALS: &[&str] = &["$true", "$false", "$null"];

fn lex_ps(text: &str) -> Vec<Span> {
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut spans = Vec::new();
    let mut expect_name = false;

    while i < n {
        let c = b[i];
        if c.is_ascii_whitespace() {
            let s = i;
            i += 1;
            while i < n && b[i].is_ascii_whitespace() {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Plain);
        } else if c == b'<' && i + 1 < n && b[i + 1] == b'#' {
            let s = i;
            i += 2;
            while i + 1 < n && !(b[i] == b'#' && b[i + 1] == b'>') {
                i += 1;
            }
            i = (i + 2).min(n);
            push_span(&mut spans, s, i, Tk::Comment);
        } else if c == b'#' {
            let s = i;
            while i < n && b[i] != b'\n' {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Comment);
        } else if c == b'\'' || c == b'"' {
            let s = i;
            i = scan_quoted(text, i, c, true);
            push_span(&mut spans, s, i, Tk::String);
            expect_name = false;
        } else if c == b'$' {
            let s = i;
            i += 1;
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b':' || b[i] == b'{' || b[i] == b'}') {
                i += 1;
            }
            let word = &text[s..i];
            let tk = if lookup(PS_LITERALS, word) {
                Tk::Type
            } else {
                Tk::Variable
            };
            push_span(&mut spans, s, i, tk);
        } else if c == b'-' && i + 1 < n && b[i + 1].is_ascii_alphabetic() {
            let s = i;
            i += 2;
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'-') {
                i += 1;
            }
            let word = &text[s..i];
            let word_lower = word.to_ascii_lowercase();
            let is_known_op = matches!(
                word_lower.as_str(),
                "-eq" | "-ne" | "-gt" | "-ge" | "-lt" | "-le" | "-like" | "-match" | "-and" | "-or" | "-not" | "-replace" | "-contains" | "-in" | "-is" | "-as" | "-f"
            );
            push_span(&mut spans, s, i, if is_known_op { Tk::Operator } else { Tk::Parameter });
        } else if c.is_ascii_digit() {
            let s = i;
            i = scan_number(b, i);
            push_span(&mut spans, s, i, Tk::Number);
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let s = i;
            let mut j = i + 1;
            while j < n && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            // Cmdlet style names like Write-Host / Get-Date.
            if j < n && b[j] == b'-' && j + 1 < n && b[j + 1].is_ascii_alphabetic() {
                j += 2;
                while j < n && (b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b'-') {
                    j += 1;
                }
            }
            i = j;
            let word = &text[s..i];
            let lower = word.to_ascii_lowercase();
            let tk = if lookup(PS_KEYWORDS, &lower) {
                expect_name = lower == "function" || lower == "filter";
                Tk::Keyword
            } else if word.contains('-') {
                Tk::Function
            } else if expect_name {
                expect_name = false;
                Tk::Function
            } else if next_non_space_byte(text, i) == Some(b'(') {
                Tk::Function
            } else {
                Tk::Plain
            };
            push_span(&mut spans, s, i, tk);
        } else if matches!(c, b'(' | b')' | b'{' | b'}' | b'[' | b']' | b',' | b';' | b'.') {
            push_span(&mut spans, i, i + 1, Tk::Punct);
            i += 1;
        } else if matches!(
            c,
            b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~' | b'?' | b':'
        ) {
            let s = i;
            i += 1;
            while i < n
                && matches!(
                    b[i],
                    b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~' | b'?'
                )
            {
                i += 1;
            }
            push_span(&mut spans, s, i, Tk::Operator);
        } else {
            let s = i;
            let ch_len = text[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
            i += ch_len;
            push_span(&mut spans, s, i, Tk::Plain);
        }
    }
    spans
}

// ---------------------------------------------------------------------------
// Layout jobs
// ---------------------------------------------------------------------------

fn build_job(text: &str, spans: &[Span], font_size: f32, line_height: Option<f32>, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.wrap.max_rows = usize::MAX;
    for span in spans {
        let font: FontId = if span.tk.bold() {
            theme::mono_bold(font_size)
        } else {
            theme::mono(font_size)
        };
        let format = TextFormat {
            font_id: font,
            color: span.tk.color(),
            line_height,
            ..Default::default()
        };
        job.sections.push(LayoutSection {
            leading_space: 0.0,
            byte_range: span.start..span.end,
            format,
        });
    }
    // Sections cover the full text; append the text via `job.text`.
    job.text = text.to_string();
    job
}

pub fn highlight_code(text: &str, lang: ScriptLang, font_size: f32, line_height: Option<f32>, wrap_width: f32) -> LayoutJob {
    let spans = match lang {
        ScriptLang::JavaScript => lex_js(text),
        ScriptLang::Python => lex_py(text),
        ScriptLang::PowerShell => lex_ps(text),
    };
    build_job(text, &spans, font_size, line_height, wrap_width)
}

/// Highlight a fenced code block using a language label from markdown.
pub fn highlight_fence(text: &str, lang_label: &str, font_size: f32, line_height: Option<f32>) -> LayoutJob {
    match lang_label.trim().to_ascii_lowercase().as_str() {
        "js" | "javascript" | "mjs" | "cjs" => highlight_code(text, ScriptLang::JavaScript, font_size, line_height, f32::INFINITY),
        "py" | "python" => highlight_code(text, ScriptLang::Python, font_size, line_height, f32::INFINITY),
        "ps" | "ps1" | "powershell" | "pwsh" => highlight_code(text, ScriptLang::PowerShell, font_size, line_height, f32::INFINITY),
        _ => plain_code_job(text, font_size, line_height, f32::INFINITY, C_PLAIN),
    }
}

pub fn plain_code_job(text: &str, font_size: f32, line_height: Option<f32>, wrap_width: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.wrap.max_rows = usize::MAX;
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: theme::mono(font_size),
            color,
            line_height,
            ..Default::default()
        },
    );
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizers_cover_the_whole_text_without_panicking() {
        let samples = [
            (ScriptLang::JavaScript, "// hi\nconst x = `ok ${1 + 2}`;\nconsole.log(\"done\", 42);\n"),
            (ScriptLang::Python, "# hi\nprint(f\"value {1 + 2}\")\n\"\"\"doc\"\"\"\n"),
            (ScriptLang::PowerShell, "# hi\n$items = @(\"a\", \"b\")\nWrite-Host \"$($items.Count)\" -ForegroundColor Green\n"),
        ];
        for (lang, text) in samples {
            let job = highlight_code(text, lang, 13.5, Some(22.0), f32::INFINITY);
            let covered: usize = job.sections.iter().map(|s| s.byte_range.len()).sum();
            assert_eq!(covered, text.len());
            assert_eq!(job.text, text);
        }
    }
}
