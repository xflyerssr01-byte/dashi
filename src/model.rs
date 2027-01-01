//! Data model, date helpers, local persistence, and first-run seed content.

use crate::icons::Icon;
use crate::theme;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate};
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const DATA_VERSION: u32 = 1;
const HISTORY_DAYS: i64 = 240;

// ---------------------------------------------------------------------------
// Generators & formatting
// ---------------------------------------------------------------------------

static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn new_id(prefix: &str) -> String {
    let n = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let t = Local::now().timestamp_millis() as u64;
    format!("{prefix}_{t:x}_{n:x}")
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn friendly_long_date(date: NaiveDate) -> String {
    format!("{}, {} {}", weekday_name(date), date.day(), month_name(date))
}

pub fn weekday_name(date: NaiveDate) -> &'static str {
    match date.weekday().num_days_from_monday() {
        0 => "Monday",
        1 => "Tuesday",
        2 => "Wednesday",
        3 => "Thursday",
        4 => "Friday",
        5 => "Saturday",
        _ => "Sunday",
    }
}

pub fn weekday_short(date: NaiveDate) -> &'static str {
    match date.weekday().num_days_from_monday() {
        0 => "Mon",
        1 => "Tue",
        2 => "Wed",
        3 => "Thu",
        4 => "Fri",
        5 => "Sat",
        _ => "Sun",
    }
}

pub fn month_name(date: NaiveDate) -> &'static str {
    match date.month() {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    }
}

pub fn month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

pub fn friendly_short_date(date: NaiveDate) -> String {
    format!("{}, {} {}", weekday_short(date), month_short(date.month()), date.day())
}

pub fn relative_time(then: DateTime<Local>, now: DateTime<Local>) -> String {
    let secs = now.signed_duration_since(then).num_seconds();
    if secs < 45 {
        return "just now".into();
    }
    let mins = secs / 60;
    if mins < 60 {
        return format!("{mins}m ago");
    }
    let hours = mins / 60;
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = hours / 24;
    if days == 1 {
        return "yesterday".into();
    }
    if days < 7 {
        return format!("{days}d ago");
    }
    let local = then.with_timezone(&Local);
    if local.year() == now.year() {
        format!("{} {}", month_short(local.month()), local.day())
    } else {
        format!("{} {}", month_short(local.month()), local.year())
    }
}

pub fn greeting_for_hour(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=16 => "Good afternoon",
        17..=21 => "Good evening",
        _ => "Still up",
    }
}

pub fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn initial_of(s: &str) -> String {
    s.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "M".into())
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "untitled".into()
    } else {
        trimmed
    }
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn read_minutes(words: usize) -> usize {
    ((words as f32 / 200.0).ceil() as usize).max(1)
}

/// Strip the most common markdown syntax to make a clean one-line preview.
pub fn strip_markdown(md: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for raw in md.lines() {
        let line = raw.trim();
        if line.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if line.is_empty() || line.chars().all(|c| c == '-' || c == '*' || c == '_') && line.len() >= 3 {
            continue;
        }
        let mut l = line.trim_start_matches('#').trim();
        l = l.trim_start_matches('>').trim();
        if let Some(rest) = l.strip_prefix("- [ ] ").or_else(|| l.strip_prefix("- [x] ")).or_else(|| l.strip_prefix("- [X] ")) {
            l = rest;
        } else if let Some(rest) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("+ ")) {
            l = rest;
        } else {
            let digits = l.chars().take_while(|c| c.is_ascii_digit()).count();
            if digits > 0 {
                let rest = &l[digits..];
                if let Some(stripped) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
                    l = stripped;
                }
            }
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(l);
    }
    // Inline syntax
    let cleaned = out
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace('`', "")
        .replace('*', "")
        .replace('_', " ");
    // Markdown links [label](url) -> label
    let mut result = String::new();
    let mut chars = cleaned.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            let mut label = String::new();
            let mut found = false;
            for n in chars.by_ref() {
                if n == ']' {
                    found = true;
                    break;
                }
                label.push(n);
            }
            if found && chars.peek() == Some(&'(') {
                let mut depth = 0;
                for n in chars.by_ref() {
                    if n == '(' {
                        depth += 1;
                    } else if n == ')' {
                        if depth == 0 {
                            break;
                        }
                        depth -= 1;
                    }
                }
                result.push_str(&label);
            } else {
                result.push('[');
                result.push_str(&label);
            }
        } else {
            result.push(c);
        }
    }
    while result.contains("  ") {
        result = result.replace("  ", " ");
    }
    result.trim().to_string()
}

pub fn ellipsize_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

pub fn excerpt(md: &str, max_chars: usize) -> String {
    ellipsize_chars(&strip_markdown(md), max_chars)
}

// ---------------------------------------------------------------------------
// Enums with presentation metadata
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ItemKind {
    Doc,
    Note,
    Script,
}

impl ItemKind {
    pub fn singular(self) -> &'static str {
        match self {
            ItemKind::Doc => "doc",
            ItemKind::Note => "note",
            ItemKind::Script => "script",
        }
    }

    pub fn plural(self) -> &'static str {
        match self {
            ItemKind::Doc => "Documents",
            ItemKind::Note => "Notes",
            ItemKind::Script => "Scripts",
        }
    }

    pub fn lowercase_plural(self) -> &'static str {
        match self {
            ItemKind::Doc => "documents",
            ItemKind::Note => "notes",
            ItemKind::Script => "scripts",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ItemKind::Doc => Icon::Doc,
            ItemKind::Note => Icon::Note,
            ItemKind::Script => Icon::Code,
        }
    }

    pub fn accent(self) -> Color32 {
        match self {
            ItemKind::Doc => theme::BLUE,
            ItemKind::Note => theme::CLAY,
            ItemKind::Script => theme::VIOLET,
        }
    }

    pub fn soft(self) -> Color32 {
        match self {
            ItemKind::Doc => theme::BLUE_SOFT,
            ItemKind::Note => theme::CLAY_SOFT,
            ItemKind::Script => theme::VIOLET_SOFT,
        }
    }

    pub fn ink(self) -> Color32 {
        match self {
            ItemKind::Doc => theme::BLUE_INK,
            ItemKind::Note => theme::CLAY_INK,
            ItemKind::Script => theme::VIOLET_INK,
        }
    }

    pub fn default_title(self) -> &'static str {
        match self {
            ItemKind::Doc => "Untitled doc",
            ItemKind::Note => "Untitled note",
            ItemKind::Script => "untitled.js",
        }
    }

    pub fn starter_body(self) -> &'static str {
        match self {
            ItemKind::Doc => "# Start with a thought\n\nWrite freely. Markdown works here — **bold**, *italic*, lists, and quotes.\n\n- [ ] Add your first point\n",
            ItemKind::Note => "A quick thought...\n\n- [ ] Turn this into a next step\n",
            ItemKind::Script => "// A fresh script. Press Run to see it come alive.\nconsole.log(\"Hello from Dashi\");\n",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScriptLang {
    JavaScript,
    Python,
    PowerShell,
}

impl ScriptLang {
    pub const ALL: [ScriptLang; 3] = [ScriptLang::JavaScript, ScriptLang::Python, ScriptLang::PowerShell];

    pub fn label(self) -> &'static str {
        match self {
            ScriptLang::JavaScript => "JavaScript",
            ScriptLang::Python => "Python",
            ScriptLang::PowerShell => "PowerShell",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            ScriptLang::JavaScript => "JS",
            ScriptLang::Python => "PY",
            ScriptLang::PowerShell => "PS",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            ScriptLang::JavaScript => "js",
            ScriptLang::Python => "py",
            ScriptLang::PowerShell => "ps1",
        }
    }

    pub fn runner_name(self) -> &'static str {
        match self {
            ScriptLang::JavaScript => "node",
            ScriptLang::Python => "python",
            ScriptLang::PowerShell => "powershell",
        }
    }

    pub fn starter_body(self) -> &'static str {
        match self {
            ScriptLang::JavaScript => "// A fresh script. Press Run to see it come alive.\nconsole.log(\"Hello from Dashi\");\n",
            ScriptLang::Python => "# A fresh Python script.\nprint(\"Hello from Dashi\")\n",
            ScriptLang::PowerShell => "# A fresh PowerShell script.\nWrite-Host \"Hello from Dashi\"\n",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "js" | "mjs" | "cjs" => Some(ScriptLang::JavaScript),
            "py" => Some(ScriptLang::Python),
            "ps1" => Some(ScriptLang::PowerShell),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    Work,
    Personal,
    Learning,
    Health,
}

impl Category {
    pub const ALL: [Category; 4] = [Category::Work, Category::Personal, Category::Learning, Category::Health];

    pub fn label(self) -> &'static str {
        match self {
            Category::Work => "Work",
            Category::Personal => "Personal",
            Category::Learning => "Learning",
            Category::Health => "Health",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Category::Work => theme::BLUE,
            Category::Personal => theme::CLAY,
            Category::Learning => theme::VIOLET,
            Category::Health => theme::GREEN,
        }
    }

    pub fn soft(self) -> Color32 {
        match self {
            Category::Work => theme::BLUE_SOFT,
            Category::Personal => theme::CLAY_SOFT,
            Category::Learning => theme::VIOLET_SOFT,
            Category::Health => theme::GREEN_SOFT,
        }
    }

    pub fn ink(self) -> Color32 {
        match self {
            Category::Work => theme::BLUE_INK,
            Category::Personal => theme::CLAY_INK,
            Category::Learning => theme::VIOLET_INK,
            Category::Health => theme::GREEN_DARK,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub const ALL: [Priority; 3] = [Priority::Low, Priority::Medium, Priority::High];

    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Priority::Low => theme::GREEN,
            Priority::Medium => theme::AMBER,
            Priority::High => theme::CLAY,
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Priority::Low => 0,
            Priority::Medium => 1,
            Priority::High => 2,
        }
    }
}

// ---------------------------------------------------------------------------
// Entities
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub id: String,
    pub kind: ItemKind,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub lang: Option<ScriptLang>,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}

impl Item {
    pub fn new(kind: ItemKind) -> Self {
        let now = Local::now();
        Self {
            id: new_id(match kind {
                ItemKind::Doc => "doc",
                ItemKind::Note => "note",
                ItemKind::Script => "script",
            }),
            kind,
            title: kind.default_title().to_string(),
            body: kind.starter_body().to_string(),
            tags: Vec::new(),
            favorite: false,
            lang: match kind {
                ItemKind::Script => Some(ScriptLang::JavaScript),
                _ => None,
            },
            created_at: now,
            updated_at: now,
        }
    }

    pub fn lang(&self) -> ScriptLang {
        self.lang.unwrap_or(ScriptLang::JavaScript)
    }

    pub fn is_untitled(&self) -> bool {
        let t = self.title.trim();
        t.is_empty() || t == ItemKind::Doc.default_title() || t == ItemKind::Note.default_title()
    }

    /// File name used when exporting this item.
    pub fn export_filename(&self) -> String {
        let base = slugify(self.title.trim());
        match self.kind {
            ItemKind::Doc | ItemKind::Note => format!("{base}.md"),
            ItemKind::Script => format!("{base}.{}", self.lang().extension()),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub category: Category,
    pub priority: Priority,
    pub due: NaiveDate,
    #[serde(default)]
    pub done: bool,
    pub created_at: DateTime<Local>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Local>>,
}

impl Task {
    pub fn new(title: &str, due: NaiveDate, category: Category, priority: Priority) -> Self {
        Self {
            id: new_id("task"),
            title: title.trim().to_string(),
            category,
            priority,
            due,
            done: false,
            created_at: Local::now(),
            completed_at: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayLog {
    pub planned: u32,
    pub done: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayStat {
    pub planned: u32,
    pub done: u32,
    pub from_tasks: bool,
}

impl DayStat {
    pub fn complete(self) -> bool {
        self.planned > 0 && self.done >= self.planned
    }

    pub fn remaining(self) -> u32 {
        self.planned.saturating_sub(self.done)
    }

    pub fn ratio(self) -> f32 {
        if self.planned == 0 {
            0.0
        } else {
            (self.done as f32 / self.planned as f32).clamp(0.0, 1.0)
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Workspace {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_owner")]
    pub owner: String,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub history: BTreeMap<NaiveDate, DayLog>,
}

fn default_version() -> u32 {
    DATA_VERSION
}

fn default_owner() -> String {
    "friend".into()
}

impl Workspace {
    // ---- persistence -----------------------------------------------------

    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut ws: Workspace = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        ws.version = DATA_VERSION;
        if ws.owner.trim().is_empty() {
            ws.owner = default_owner();
        }
        for item in &mut ws.items {
            if item.kind == ItemKind::Script && item.lang.is_none() {
                item.lang = Some(ScriptLang::JavaScript);
            }
        }
        Ok(ws)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---- queries ----------------------------------------------------------

    pub fn item_index(&self, id: &str) -> Option<usize> {
        self.items.iter().position(|i| i.id == id)
    }

    pub fn count_kind(&self, kind: ItemKind) -> usize {
        self.items.iter().filter(|i| i.kind == kind).count()
    }

    pub fn recent_items(&self, n: usize) -> Vec<&Item> {
        let mut list: Vec<&Item> = self.items.iter().collect();
        list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        list.truncate(n);
        list
    }

    pub fn all_tags(&self) -> Vec<String> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for item in &self.items {
            for tag in &item.tags {
                *counts.entry(tag.clone()).or_default() += 1;
            }
        }
        let mut tags: Vec<(String, usize)> = counts.into_iter().collect();
        tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        tags.into_iter().map(|(t, _)| t).collect()
    }

    pub fn first_name(&self) -> String {
        let name = self.owner.trim();
        if name.is_empty() {
            "friend".into()
        } else {
            capitalize_first(name.split_whitespace().next().unwrap_or(name))
        }
    }

    pub fn workspace_title(&self) -> String {
        let name = self.first_name();
        if name.to_ascii_lowercase().ends_with('s') {
            format!("{name}' space")
        } else {
            format!("{name}'s space")
        }
    }

    /// Tasks due on `date`, in the order they should be shown. The stored order
    /// is the display order (newest first, because `add_task` inserts at the
    /// front), which keeps rows still while you tick them off.
    pub fn tasks_for(&self, date: NaiveDate) -> Vec<&Task> {
        self.tasks.iter().filter(|t| t.due == date).collect()
    }

    pub fn open_task_count(&self, date: NaiveDate) -> usize {
        self.tasks.iter().filter(|t| t.due == date && !t.done).count()
    }

    /// The truthful state of a day: real tasks win; otherwise the stored day-log
    /// (seeded or recorded) describes what happened.
    pub fn day_stat(&self, date: NaiveDate) -> DayStat {
        let mut planned = 0;
        let mut done = 0;
        for task in &self.tasks {
            if task.due == date {
                planned += 1;
                if task.done {
                    done += 1;
                }
            }
        }
        if planned > 0 {
            return DayStat {
                planned,
                done,
                from_tasks: true,
            };
        }
        if let Some(log) = self.history.get(&date) {
            return DayStat {
                planned: log.planned,
                done: log.done,
                from_tasks: false,
            };
        }
        DayStat::default()
    }

    pub fn is_day_complete(&self, date: NaiveDate) -> bool {
        self.day_stat(date).complete()
    }

    pub fn earliest_date(&self) -> Option<NaiveDate> {
        let mut earliest: Option<NaiveDate> = self.history.keys().next().copied();
        for t in &self.tasks {
            earliest = Some(match earliest {
                Some(e) => e.min(t.due),
                None => t.due,
            });
        }
        earliest
    }

    /// Current run of green days. If today is not complete yet, yesterday's
    /// streak is still alive (just like a contributions graph).
    pub fn current_streak(&self, today: NaiveDate) -> u32 {
        let start = if self.is_day_complete(today) {
            today
        } else {
            match today.pred_opt() {
                Some(d) => d,
                None => return 0,
            }
        };
        let Some(earliest) = self.earliest_date() else {
            return 0;
        };
        let mut streak = 0;
        let mut d = start;
        while d >= earliest {
            if self.is_day_complete(d) {
                streak += 1;
                match d.pred_opt() {
                    Some(p) => d = p,
                    None => break,
                }
            } else {
                break;
            }
        }
        streak
    }

    pub fn best_streak(&self, today: NaiveDate) -> u32 {
        let Some(earliest) = self.earliest_date() else {
            return 0;
        };
        let mut best = 0;
        let mut run = 0;
        let mut d = earliest;
        while d <= today {
            if self.is_day_complete(d) {
                run += 1;
                best = best.max(run);
            } else {
                run = 0;
            }
            match d.succ_opt() {
                Some(n) => d = n,
                None => break,
            }
        }
        best
    }

    /// Share of planned days in the trailing window that turned fully green.
    pub fn completion_rate(&self, today: NaiveDate, window_days: i64) -> f32 {
        let start = today - Duration::days(window_days - 1);
        let mut planned_days = 0;
        let mut complete_days = 0;
        let mut d = start;
        while d <= today {
            let s = self.day_stat(d);
            if s.planned > 0 {
                planned_days += 1;
                if s.complete() {
                    complete_days += 1;
                }
            }
            d += Duration::days(1);
        }
        if planned_days == 0 {
            0.0
        } else {
            complete_days as f32 / planned_days as f32
        }
    }

    pub fn complete_days_since(&self, start: NaiveDate, end: NaiveDate) -> u32 {
        let mut count = 0;
        let mut d = start;
        while d <= end {
            if self.is_day_complete(d) {
                count += 1;
            }
            d += Duration::days(1);
        }
        count
    }

    // ---- mutations --------------------------------------------------------

    pub fn add_task(&mut self, title: &str, due: NaiveDate, category: Category, priority: Priority) -> Option<String> {
        let title = title.trim();
        if title.is_empty() {
            return None;
        }
        let task = Task::new(title, due, category, priority);
        let id = task.id.clone();
        // Newest first: the display order is the stored order.
        self.tasks.insert(0, task);
        Some(id)
    }

    /// Returns the new done state, or `None` if the task doesn't exist.
    pub fn toggle_task(&mut self, id: &str) -> Option<bool> {
        let task = self.tasks.iter_mut().find(|t| t.id == id)?;
        task.done = !task.done;
        task.completed_at = if task.done { Some(Local::now()) } else { None };
        Some(task.done)
    }

    pub fn remove_task(&mut self, id: &str) -> Option<Task> {
        let idx = self.tasks.iter().position(|t| t.id == id)?;
        Some(self.tasks.remove(idx))
    }
}

// ---------------------------------------------------------------------------
// Seeding
// ---------------------------------------------------------------------------

pub fn data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("DASHI_DATA_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    // Legacy names (the short-lived Planme build used PLANME_DATA_DIR, and
    // before that MORI_DATA_DIR). Honoured so existing setups and test
    // scripts keep pointing at the same folder.
    if let Ok(custom) = std::env::var("PLANME_DATA_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    if let Ok(custom) = std::env::var("MORI_DATA_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    if cfg!(windows) {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("Dashi");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("dashi");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/dashi");
    }
    PathBuf::from(".dashi")
}

/// Where a pre-rename build kept its workspace, if anywhere. Used once at boot
/// to migrate an existing Planme-era (or older Dashi/Mori-era) `workspace.json`
/// into the Dashi folder.
pub fn legacy_workspace_path() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("PLANME_DATA_DIR") {
        if !custom.trim().is_empty() {
            let p = PathBuf::from(custom).join("workspace.json");
            if p.exists() {
                return Some(p);
            }
        }
    }
    if let Ok(custom) = std::env::var("DASHI_DATA_DIR") {
        if !custom.trim().is_empty() {
            let p = PathBuf::from(custom).join("workspace.json");
            if p.exists() {
                return Some(p);
            }
        }
    }
    if let Ok(custom) = std::env::var("MORI_DATA_DIR") {
        if !custom.trim().is_empty() {
            let p = PathBuf::from(custom).join("workspace.json");
            if p.exists() {
                return Some(p);
            }
        }
    }
    if cfg!(windows) {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let p = PathBuf::from(local.clone()).join("Planme").join("workspace.json");
            if p.exists() {
                return Some(p);
            }
            let p = PathBuf::from(local).join("Mori").join("workspace.json");
            if p.exists() {
                return Some(p);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let p = PathBuf::from(home.clone()).join(".local/share/planme/workspace.json");
        if p.exists() {
            return Some(p);
        }
        let p = PathBuf::from(home).join(".local/share/mori/workspace.json");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn workspace_path(dir: &Path) -> PathBuf {
    dir.join("workspace.json")
}

pub fn seed_owner() -> String {
    let raw = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "friend".into());
    let name = raw.trim();
    if name.is_empty() {
        "friend".into()
    } else {
        name.to_string()
    }
}

impl Workspace {
    /// A clean slate for a new user: no demo items, no tasks, no history.
    pub fn blank(owner: String) -> Self {
        Self {
            version: DATA_VERSION,
            owner,
            items: Vec::new(),
            tasks: Vec::new(),
            history: BTreeMap::new(),
        }
    }

    /// Demo workspace used by the test-suite and design previews only. The app
    /// itself boots into [`Workspace::blank`] so every new user starts clean.
    #[allow(dead_code)]
    pub fn seeded(today: NaiveDate, owner: String) -> Self {
        let now = Local::now();
        let mut items = seed_items(now);
        items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        let mut tasks = seed_tasks(today, now);
        tasks.sort_by(|a, b| b.due.cmp(&a.due).then_with(|| a.done.cmp(&b.done)));
        let history = seed_history(today);
        Self {
            version: DATA_VERSION,
            owner,
            items,
            tasks,
            history,
        }
    }
}

fn seed_items(now: DateTime<Local>) -> Vec<Item> {
    let mut items = Vec::new();
    let mut push = |id: &str,
                    kind: ItemKind,
                    title: &str,
                    body: &str,
                    tags: &[&str],
                    favorite: bool,
                    lang: Option<ScriptLang>,
                    updated_mins: i64,
                    created_mins: i64| {
        items.push(Item {
            id: format!("seed_{id}"),
            kind,
            title: title.to_string(),
            body: body.trim().to_string(),
            tags: tags.iter().map(|s| s.to_string()).collect(),
            favorite,
            lang,
            created_at: now - Duration::minutes(created_mins),
            updated_at: now - Duration::minutes(updated_mins),
        });
    };

    // ------------------------------- DOCS -------------------------------
    let launch_brief = r#"# Launch brief: Dashi 1.0

> One calm window for the thinking, planning, and building that usually gets scattered across five tabs.

## The bet
People do not need another place to store files. They need a quieter surface that helps them **finish the thought** they are in.

## What ships
- **Dashboard first.** Momentum is the first thing you see when Dashi opens.
- **One editor, three modes.** Long-form docs, quick notes, and runnable scripts live side by side.
- **Green-day squares.** A day only turns green when every task planned for it is complete.

## Launch checklist
- [x] Write the positioning note
- [x] Polish the momentum grid
- [ ] Record a two-minute walkthrough
- [ ] Send the launch note to the team

## Open questions
1. Should empty days get a soft prompt, or stay quiet?
2. How much history should the grid show by default?
3. Which script runtime should be detected first?

*Owner: the Dashi team · Target: Friday*
"#;
    push(
        "launch_brief",
        ItemKind::Doc,
        "Launch brief: Dashi 1.0",
        launch_brief,
        &["work", "launch"],
        true,
        None,
        24,
        60 * 24 * 4,
    );

    let quiet_manifesto = r#"# The quiet productivity manifesto

Most tools compete for attention. They greet you with badges, banners, and three different places to start. **Dashi starts with proof that you are moving forward.**

## Four small beliefs
1. **See progress first.** Before inboxes or settings, show the days you showed up.
2. **Keep the making and the managing together.** A script, a note, and a task list should not need three apps.
3. **Make completion obvious.** Not 80% done. Not a grey badge. Green means every task is finished.
4. **Leave room to breathe.** Empty space is a feature, not a layout bug.

> Calm is not the absence of work. It is the absence of friction between you and the work.

## A green square is a kept promise
A contribution grid is not a scoreboard. It is a quiet record of days when you did what you said you would do. Some days will be brown. Start again tomorrow.
"#;
    push(
        "quiet_manifesto",
        ItemKind::Doc,
        "The quiet productivity manifesto",
        quiet_manifesto,
        &["ideas", "writing"],
        true,
        None,
        60 * 25,
        60 * 24 * 9,
    );

    let weekly_review = r#"# Weekly review ritual

Thirty minutes on Sunday evening to close the week and set up the next one.

## 1. Clear the decks
- [ ] Empty the notes inbox into docs or tasks
- [ ] Archive anything that no longer matters
- [ ] Check the calendar for surprises

## 2. Look back
- What moved forward this week?
- What took longer than expected, and why?
- Which day felt best? What made it work?

## 3. Choose the next focus
- Pick **one** outcome for the week
- Break it into tasks small enough to finish in a sitting
- Schedule the hardest task first

> If everything is a priority, the week chooses for you.
"#;
    push(
        "weekly_review",
        ItemKind::Doc,
        "Weekly review ritual",
        weekly_review,
        &["planning", "personal"],
        false,
        None,
        60 * 74,
        60 * 24 * 16,
    );

    let research = r#"# Research notes: how people capture ideas

## What we heard
Across twelve short conversations, the same pattern kept returning: people do not lose ideas because they forget them. They lose them because **capture takes too many decisions**.

- Where should this go — a doc, a note, or a task?
- Is this the right app?
- Should I format it now?

## Three useful patterns
1. **One front door.** A single shortcut that accepts any kind of thought.
2. **Rough first, tidy later.** Capture in plain text; shape it when you return.
3. **Visible follow-through.** Ideas that turn into tasks should show up in the same place.

## Implication for Dashi
Quick capture should create a doc, note, or script in one click, then get out of the way. The writing surface should be comfortable before it is clever.

*Method: 12 interviews, 30 minutes each, October–November.*
"#;
    push(
        "research_capture",
        ItemKind::Doc,
        "Research notes: how people capture ideas",
        research,
        &["research", "work"],
        false,
        None,
        60 * 87,
        60 * 24 * 21,
    );

    let onboarding = r#"# Client onboarding playbook

A calm first week makes the rest of the project easier.

## Before kickoff
- [x] Send the welcome note and calendar hold
- [ ] Share the shared folder and access checklist
- [ ] Confirm the decision-maker and feedback rhythm

## Kickoff agenda
1. What does success look like in eight weeks?
2. What has already been tried?
3. Who needs to be in the loop, and when?
4. What are the known constraints?

## First-week promises
- Reply within one working day
- Share a short written recap after every call
- Flag risks early, with a suggested next step

> Onboarding is not paperwork. It is the first demonstration of how you work.
"#;
    push(
        "onboarding",
        ItemKind::Doc,
        "Client onboarding playbook",
        onboarding,
        &["work", "writing"],
        false,
        None,
        60 * 112,
        60 * 24 * 30,
    );

    let reading = r#"# Reading list — winter 2026

Books for slow mornings and long train rides.

## In progress
- **The Creative Act** — Rick Rubin
- **Four Thousand Weeks** — Oliver Burkeman

## Up next
1. **The Overstory** — Richard Powers
2. **An Immense World** — Ed Yong
3. **The Art of Noticing** — Rob Walker

## Left margin notes
- Read one chapter before opening a screen in the morning.
- Keep a single note per book, not per chapter.
- If a book is not working after 60 pages, let it go.
"#;
    push(
        "reading_winter",
        ItemKind::Doc,
        "Reading list — winter 2026",
        reading,
        &["personal", "reading"],
        false,
        None,
        60 * 140,
        60 * 24 * 35,
    );

    // ------------------------------- NOTES ------------------------------
    let three_things = r#"This week was mostly about **making the important thing visible**.

1. A dashboard should answer *"Am I moving?"* before it asks anything else.
2. Finishing two small tasks beats starting five big ones.
3. A script that runs in the same window as your notes saves a surprising amount of context switching.

> Next week: protect the first ninety minutes of every workday.
"#;
    push(
        "three_things",
        ItemKind::Note,
        "Three things I learned this week",
        three_things,
        &["personal", "ideas"],
        true,
        None,
        135,
        60 * 24 * 5,
    );

    let priya = r#"Talked through the launch timeline for the first week of January.

**Agreed**
- Keep the first release small: dashboard, docs, notes, scripts, and daily tasks.
- Green only when *all* tasks for the day are complete.
- No accounts, no cloud, no noise. Everything stored locally.

**Follow-ups**
- Priya: review the walkthrough script by Wednesday.
- Me: tighten the empty states and first-run copy.
"#;
    push(
        "priya_call",
        ItemKind::Note,
        "Call with Priya — recap",
        priya,
        &["work", "meeting"],
        false,
        None,
        60 * 48,
        60 * 24 * 6,
    );

    let script_ideas = r#"Small scripts I want to keep beside my notes:

- **Standup generator** — turn three bullets into a tidy update.
- **Reading digest** — group the reading list by status.
- **Desk tidy plan** — sort downloads into folders without moving anything yet.
- **Focus blocks** — split a deep-work afternoon into timed sessions.

> Rule: if a script saves less than two minutes, keep it as a note.
"#;
    push(
        "script_ideas",
        ItemKind::Note,
        "Script ideas to try",
        script_ideas,
        &["ideas", "code"],
        false,
        None,
        60 * 72,
        60 * 24 * 8,
    );

    let gifts = r#"Things she mentioned in passing:

- A ceramic teapot with a removable infuser
- The illustrated bird guide from the museum shop
- Warm house slippers — size 38
- A photo book from the Ooty trip

> Ask Anna which book she already bought before ordering.
"#;
    push(
        "gift_ideas",
        ItemKind::Note,
        "Gift ideas for Amma",
        gifts,
        &["personal"],
        false,
        None,
        60 * 93,
        60 * 24 * 12,
    );

    let weekend = r#"A short list to make Monday softer.

- [ ] Change the bedsheets
- [ ] Buy vegetables and coffee
- [ ] Water the plants on the balcony
- [ ] Plan two screen-free hours
- [ ] Call home

*Leave one afternoon completely unplanned.*
"#;
    push(
        "weekend_reset",
        ItemKind::Note,
        "Weekend reset list",
        weekend,
        &["personal"],
        false,
        None,
        60 * 118,
        60 * 24 * 15,
    );

    let interview = r#"Questions that opened up real conversation lately:

1. What did you learn in the last year that changed how you work?
2. Tell me about a time you made something simpler than it needed to be.
3. What does a good Monday look like for you?
4. When did you last change your mind after hearing a better argument?
5. What would you like to get better at that this role can teach?

> Avoid puzzles. Ask about work they have actually done.
"#;
    push(
        "interview_qs",
        ItemKind::Note,
        "Interview questions to revisit",
        interview,
        &["work", "hiring"],
        false,
        None,
        60 * 150,
        60 * 24 * 18,
    );

    // ------------------------------ SCRIPTS -----------------------------
    let standup_js = r#"// Standup generator — fills in a tidy daily update from raw notes.
const yesterday = [
  "Shaped the momentum grid",
  "Added local autosave",
];
const today = [
  "Finish the launch brief",
  "Wire up the script runner",
];
const blockers = ["None — coffee is doing its job"];

const bullets = (items) => items.map((item) => `• ${item}`).join("\n");

const date = new Date().toLocaleDateString("en-GB", {
  weekday: "short",
  day: "numeric",
  month: "short",
});

console.log(`Standup — ${date}\n`);
console.log("Yesterday\n" + bullets(yesterday) + "\n");
console.log("Today\n" + bullets(today) + "\n");
console.log("Blockers\n" + bullets(blockers));
"#;
    push(
        "standup_js",
        ItemKind::Script,
        "standup.js",
        standup_js,
        &["work", "daily"],
        true,
        Some(ScriptLang::JavaScript),
        58,
        60 * 24 * 7,
    );

    let reading_py = r#"# Reading digest — groups a small shelf by status.
shelf = [
    {"title": "The Creative Act", "author": "Rick Rubin", "status": "reading", "pages": 112},
    {"title": "Four Thousand Weeks", "author": "Oliver Burkeman", "status": "reading", "pages": 48},
    {"title": "The Overstory", "author": "Richard Powers", "status": "next", "pages": 0},
    {"title": "An Immense World", "author": "Ed Yong", "status": "next", "pages": 0},
    {"title": "The Art of Noticing", "author": "Rob Walker", "status": "done", "pages": 224},
]

groups = {"reading": "Reading now", "next": "Up next", "done": "Finished"}

for key, heading in groups.items():
    books = [book for book in shelf if book["status"] == key]
    print(f"\n{heading} ({len(books)})")
    for book in books:
        marker = f"  ·  p.{book['pages']}" if book["pages"] else ""
        print(f"  - {book['title']} — {book['author']}{marker}")

reading_pages = sum(book["pages"] for book in shelf if book["status"] == "reading")
print(f"\nPages in progress: {reading_pages}")
"#;
    push(
        "reading_digest_py",
        ItemKind::Script,
        "reading_digest.py",
        reading_py,
        &["reading", "python"],
        false,
        Some(ScriptLang::Python),
        60 * 4,
        60 * 24 * 3,
    );

    let desk_ps = r#"# Desk tidy plan — a dry run. Nothing on disk is moved.
$downloads = @(
    "invoice_january.pdf", "dashi_logo.png", "standup_notes.docx",
    "screenshot_2026-12-21.png", "budget_2027.xlsx", "holiday_photo.jpg"
)

function Get-TargetFolder([string]$name) {
    switch ([System.IO.Path]::GetExtension($name).ToLower()) {
        ".pdf"  { "Documents" }
        ".docx" { "Documents" }
        ".xlsx" { "Spreadsheets" }
        ".png"  { "Pictures" }
        ".jpg"  { "Pictures" }
        default { "Archive" }
    }
}

Write-Host "Desk tidy plan (dry run)"
Write-Host "-------------------------"
foreach ($file in $downloads) {
    $folder = Get-TargetFolder $file
    Write-Host ("{0,-32} -> {1}" -f $file, $folder)
}
Write-Host "`nNo files were moved. Review, then edit the list to apply."
"#;
    push(
        "desk_tidy_ps",
        ItemKind::Script,
        "desk_tidy.ps1",
        desk_ps,
        &["personal", "powershell"],
        false,
        Some(ScriptLang::PowerShell),
        60 * 53,
        60 * 24 * 10,
    );

    let focus_js = r#"// Focus block builder — plans a gentle deep-work afternoon.
const sessionMinutes = 50;
const breakMinutes = 10;
const startHour = 13;
const startMinute = 30;
const blocks = 3;

const pad = (n) => String(n).padStart(2, "0");
const clock = (total) => `${pad(Math.floor(total / 60))}:${pad(total % 60)}`;
let minutes = startHour * 60 + startMinute;

for (let i = 1; i <= blocks; i++) {
  const from = minutes;
  const to = from + sessionMinutes;
  console.log(`Block ${i}: ${clock(from)} – ${clock(to)}  ·  deep work`);
  minutes = to + breakMinutes;
  if (i < blocks) {
    console.log(`Break  : ${clock(to)} – ${clock(minutes)}  ·  walk, water, breathe\n`);
  }
}

const total = blocks * sessionMinutes + (blocks - 1) * breakMinutes;
console.log(`\nTotal focus time: ${total} minutes`);
"#;
    push(
        "focus_blocks_js",
        ItemKind::Script,
        "focus_blocks.js",
        focus_js,
        &["focus", "javascript"],
        false,
        Some(ScriptLang::JavaScript),
        60 * 64,
        60 * 24 * 6,
    );

    let habit_py = r#"# Habit streak check — longest and current run of green days.
days = [True, True, False, True, True, True, True, True, False, True, True, True, True, True, True, True, True, False, True]

best = 0
run = 0
for done in days:
    run = run + 1 if done else 0
    best = max(best, run)

current = 0
for done in reversed(days):
    if not done:
        break
    current += 1

completed = sum(1 for done in days if done)
print(f"Days tracked : {len(days)}")
print(f"Green days   : {completed}")
print(f"Current run  : {current} days")
print(f"Best run     : {best} days")
print("Keep the chain gentle — a missed day is just a blank square.")
"#;
    push(
        "habit_streak_py",
        ItemKind::Script,
        "habit_streak.py",
        habit_py,
        &["python", "habit"],
        false,
        Some(ScriptLang::Python),
        60 * 84,
        60 * 24 * 13,
    );

    let quote_ps = r#"# Quote of the day — deterministic by the day of the month.
$quotes = @(
    "Small days, stacked up, become a life.",
    "Calm is the absence of friction between you and the work.",
    "Finish the thought before you start the next one.",
    "What gets a green square gets done.",
    "Start again tomorrow; the grid has room."
)

$index = ((Get-Date).Day - 1) % $quotes.Count
$today = Get-Date -Format "dddd, d MMMM"

Write-Host "Quote for $today"
Write-Host "----------------"
Write-Host $quotes[$index] -ForegroundColor Green
"#;
    push(
        "quote_of_day_ps",
        ItemKind::Script,
        "quote_of_day.ps1",
        quote_ps,
        &["daily", "powershell"],
        false,
        Some(ScriptLang::PowerShell),
        60 * 104,
        60 * 24 * 17,
    );

    items
}

fn seed_tasks(today: NaiveDate, now: DateTime<Local>) -> Vec<Task> {
    let make = |title: &str, due: NaiveDate, category: Category, priority: Priority, done: bool, mins_ago: i64, created_mins_ago: i64| Task {
        id: new_id("task"),
        title: title.to_string(),
        category,
        priority,
        due,
        done,
        created_at: now - Duration::minutes(created_mins_ago),
        completed_at: if done { Some(now - Duration::minutes(mins_ago)) } else { None },
    };

    // Pending first, then the two already ticked off; the stored order is the
    // order shown in Today's focus and the planner.
    vec![
        make(
            "Write launch-day notes",
            today,
            Category::Work,
            Priority::High,
            false,
            0,
            60 * 4,
        ),
        make(
            "Evening walk — 20 minutes",
            today,
            Category::Health,
            Priority::Low,
            false,
            0,
            60 * 3,
        ),
        make(
            "Outline the launch brief",
            today,
            Category::Work,
            Priority::High,
            true,
            185,
            60 * 7,
        ),
        make(
            "Review pull request #42",
            today,
            Category::Work,
            Priority::Medium,
            true,
            95,
            60 * 5,
        ),
        make(
            "Draft the v1.0 changelog",
            today + Duration::days(1),
            Category::Work,
            Priority::Medium,
            false,
            0,
            60 * 2,
        ),
        make(
            "Book dentist appointment",
            today + Duration::days(2),
            Category::Health,
            Priority::Low,
            false,
            0,
            60 * 2,
        ),
    ]
}

/// Deterministic six-month history that looks lived in: dense weekdays, quieter
/// weekends, a 14-day best streak, and a 6-day current streak that today can
/// extend to seven by turning today's square green.
fn seed_history(today: NaiveDate) -> BTreeMap<NaiveDate, DayLog> {
    let mut history = BTreeMap::new();
    for ago in 1..=HISTORY_DAYS {
        let d = today - Duration::days(ago);
        let k = d.num_days_from_ce() as u64;
        let h = splitmix64(k ^ 0x4D4F_5249_5345_4544);
        let h2 = splitmix64(k ^ 0xA5A5_5A5A_1357_9BDF);
        let weekday = d.weekday().num_days_from_monday();
        let weekend = weekday >= 5;

        let forced_green = (78..=91).contains(&ago) || (1..=6).contains(&ago);
        let forced_break = ago == 7 || ago == 77 || ago == 92;

        let log = if forced_green {
            let planned = if weekend { 1 + (h2 % 3) as u32 } else { 2 + (h2 % 4) as u32 };
            DayLog { planned, done: planned }
        } else if forced_break {
            if weekend {
                DayLog { planned: 0, done: 0 }
            } else {
                DayLog { planned: 3, done: 1 }
            }
        } else if weekend {
            if h % 100 < 58 {
                DayLog { planned: 0, done: 0 }
            } else {
                let planned = 1 + (h2 % 2) as u32;
                let roll = (h2 / 7) % 100;
                let done = if roll < 64 { planned } else { planned - 1 };
                DayLog { planned, done }
            }
        } else {
            let planned = 2 + (h2 % 4) as u32;
            let roll = (h / 13) % 100;
            if roll < 70 {
                DayLog { planned, done: planned }
            } else {
                let left = 1 + ((h2 / 11) % planned as u64) as u32;
                DayLog {
                    planned,
                    done: planned.saturating_sub(left),
                }
            }
        };
        history.insert(d, log);
    }
    history
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn empty_day_is_not_green() {
        let ws = Workspace {
            version: DATA_VERSION,
            owner: "test".into(),
            items: vec![],
            tasks: vec![],
            history: BTreeMap::new(),
        };
        let d = date(2026, 12, 27);
        let stat = ws.day_stat(d);
        assert_eq!(stat.planned, 0);
        assert!(!stat.complete());
        assert!(!ws.is_day_complete(d));
    }

    #[test]
    fn day_only_turns_green_when_every_task_is_done() {
        let d = date(2026, 12, 27);
        let mut ws = Workspace {
            version: DATA_VERSION,
            owner: "test".into(),
            items: vec![],
            tasks: vec![],
            history: BTreeMap::new(),
        };
        let a = ws.add_task("one", d, Category::Work, Priority::High).unwrap();
        let b = ws.add_task("two", d, Category::Work, Priority::Low).unwrap();
        assert!(!ws.is_day_complete(d));
        ws.toggle_task(&a);
        assert_eq!(ws.day_stat(d).done, 1);
        assert!(!ws.is_day_complete(d));
        ws.toggle_task(&b);
        assert!(ws.is_day_complete(d));
        ws.toggle_task(&b);
        assert!(!ws.is_day_complete(d));
    }

    #[test]
    fn tasks_override_history_for_the_same_day() {
        let d = date(2026, 12, 27);
        let mut history = BTreeMap::new();
        history.insert(d, DayLog { planned: 4, done: 4 });
        let mut ws = Workspace {
            version: DATA_VERSION,
            owner: "test".into(),
            items: vec![],
            tasks: vec![],
            history,
        };
        assert!(ws.is_day_complete(d));
        ws.add_task("fresh task", d, Category::Work, Priority::Low);
        assert!(!ws.is_day_complete(d));
        assert_eq!(ws.day_stat(d).planned, 1);
    }

    #[test]
    fn seed_produces_a_current_and_best_streak() {
        let today = date(2026, 12, 27);
        let ws = Workspace::seeded(today, "Jeevan".into());
        assert_eq!(ws.current_streak(today), 6);
        assert_eq!(ws.best_streak(today), 14);
        // Today's four seed tasks start half done.
        let stat = ws.day_stat(today);
        assert_eq!((stat.planned, stat.done), (4, 2));
        assert!(!ws.is_day_complete(today));
    }

    #[test]
    fn stripping_markdown_makes_a_readable_excerpt() {
        let md = "# Hello **world**\n\n- [x] ship `dashi`\n> and [link](https://example.com)";
        let s = strip_markdown(md);
        assert_eq!(s, "Hello world ship dashi and link");
    }

    #[test]
    fn seed_round_trips_through_json() {
        let today = date(2026, 12, 27);
        let ws = Workspace::seeded(today, "Jeevan".into());
        let json = serde_json::to_string(&ws).unwrap();
        let back: Workspace = serde_json::from_str(&json).unwrap();
        assert_eq!(back.items.len(), ws.items.len());
        assert_eq!(back.tasks.len(), ws.tasks.len());
        assert_eq!(back.current_streak(today), ws.current_streak(today));
    }

    #[test]
    fn blank_workspace_is_a_clean_slate() {
        let today = date(2026, 12, 27);
        let mut ws = Workspace::blank("new-user".into());
        // Nothing pre-filled: no items, tasks, or fabricated history.
        assert!(ws.items.is_empty());
        assert!(ws.tasks.is_empty());
        assert!(ws.history.is_empty());
        // Every metric starts at zero and nothing divides by zero.
        let stat = ws.day_stat(today);
        assert_eq!((stat.planned, stat.done), (0, 0));
        assert!(!ws.is_day_complete(today));
        assert_eq!(ws.current_streak(today), 0);
        assert_eq!(ws.best_streak(today), 0);
        assert_eq!(ws.completion_rate(today, 30), 0.0);
        assert_eq!(ws.earliest_date(), None);
        // The heatmap, planner, and library all read cleanly from it.
        assert!(ws.tasks_for(today).is_empty());
        assert!(ws.recent_items(3).is_empty());
        assert_eq!(ws.all_tags().len(), 0);
        assert_eq!(ws.count_kind(ItemKind::Doc), 0);
        // The first real task turns today clay, then green when completed.
        let id = ws.add_task("First step", today, Category::Work, Priority::Medium).unwrap();
        assert_eq!(ws.day_stat(today).planned, 1);
        assert!(!ws.is_day_complete(today));
        assert_eq!(ws.toggle_task(&id), Some(true));
        assert!(ws.is_day_complete(today));
        assert_eq!(ws.current_streak(today), 1);
        // A blank workspace round-trips through JSON like any other.
        let back: Workspace = serde_json::from_str(&serde_json::to_string(&ws).unwrap()).unwrap();
        assert_eq!(back.items.len(), 0);
        assert!(back.is_day_complete(today));
        assert_eq!(back.owner, "new-user");
    }
}
