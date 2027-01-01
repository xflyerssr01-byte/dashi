//! Application state, persistence loop, actions, and the root window frame.

use crate::model::{
    self, greeting_for_hour, seed_owner, Category, Item, ItemKind, Priority, ScriptLang, Workspace,
};
use crate::overlays::{Confirm, ConfirmKind, Toast, ToastKind};
use crate::runner::{self, RunOutcome};
use crate::theme;
use crate::widgets::{self, BtnKind, FieldStyle};
use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike};
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, Context, CornerRadius, CursorIcon, FontId, Frame,
    Id, Key, Layout, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2, pos2,
};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

pub const HEADER_H: f32 = 76.0;

// ---------------------------------------------------------------------------
// Small view-level enums & editor sessions
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Planner,
    Library(Option<ItemKind>),
    Editor,
}

impl View {
    pub fn is_editor(&self) -> bool {
        matches!(self, View::Editor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibSort {
    Recent,
    Title,
}

impl LibSort {
    pub fn label(self) -> &'static str {
        match self {
            LibSort::Recent => "Recent",
            LibSort::Title => "A–Z",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteTarget {
    Go(View),
    OpenItem(String),
    OpenTask(String),
    NewItem(ItemKind),
    NewTask,
    OpenToday,
}

#[derive(Clone, Debug)]
pub struct PaletteHit {
    pub icon: crate::icons::Icon,
    pub soft: Color32,
    pub ink: Color32,
    pub title: String,
    pub detail: String,
    pub target: PaletteTarget,
}

pub struct RunState {
    pub rx: Option<Receiver<RunOutcome>>,
    pub running: bool,
    pub output: String,
    pub success: Option<bool>,
    pub duration_ms: Option<u128>,
    pub timed_out: bool,
}

impl Default for RunState {
    fn default() -> Self {
        Self {
            rx: None,
            running: false,
            output: String::new(),
            success: None,
            duration_ms: None,
            timed_out: false,
        }
    }
}

pub struct EditorSession {
    pub id: String,
    pub kind: ItemKind,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub tag_input: String,
    pub favorite: bool,
    pub lang: Option<ScriptLang>,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
    pub preview: bool,
    pub focus_title: bool,
    pub run: RunState,
}

impl EditorSession {
    pub fn from_item(item: &Item, focus_title: bool) -> Self {
        Self {
            id: item.id.clone(),
            kind: item.kind,
            title: item.title.clone(),
            body: item.body.clone(),
            tags: item.tags.clone(),
            tag_input: String::new(),
            favorite: item.favorite,
            lang: item.lang,
            created_at: item.created_at,
            updated_at: item.updated_at,
            preview: false,
            focus_title,
            run: RunState::default(),
        }
    }

    pub fn lang_or_default(&self) -> ScriptLang {
        self.lang.unwrap_or(ScriptLang::JavaScript)
    }

    pub fn export_filename(&self) -> String {
        let base = model::slugify(self.title.trim());
        match self.kind {
            ItemKind::Doc | ItemKind::Note => format!("{base}.md"),
            ItemKind::Script => format!("{base}.{}", self.lang_or_default().extension()),
        }
    }
}

// ---------------------------------------------------------------------------
// The app
// ---------------------------------------------------------------------------

pub struct PlanmeApp {
    pub ws: Workspace,
    pub data_dir: PathBuf,
    pub data_path: PathBuf,
    pub view: View,
    pub editor: Option<EditorSession>,
    pub editor_back: View,
    pub today: NaiveDate,
    pub planner_date: NaiveDate,

    // Dashboard quick-add
    pub quick_title: String,
    pub quick_category: Category,
    pub quick_priority: Priority,

    // Planner composer
    pub task_title: String,
    pub task_category: Category,
    pub task_priority: Priority,
    pub focus_task_input: bool,

    // Library
    pub lib_query: String,
    pub lib_tag: Option<String>,
    pub lib_fav_only: bool,
    pub lib_sort: LibSort,

    // Overlays
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_sel: usize,
    pub palette_focus: bool,
    pub new_menu_open: bool,
    pub new_btn_rect: Rect,
    pub confirm: Option<Confirm>,
    pub toasts: Vec<Toast>,
    toast_seq: u64,

    // Persistence
    pub dirty: bool,
    pub dirty_since: Instant,
    pub next_save_attempt: Instant,
    pub last_saved: Option<DateTime<Local>>,
    pub save_error: Option<String>,

    // Celebration
    pub celebrate_started: Option<f64>,

    // Window
    window_fitted: bool,
}

impl PlanmeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        theme::install_fonts(ctx);
        theme::install_style(ctx);

        let today = Local::now().date_naive();
        let data_dir = model::data_dir();
        let data_path = model::workspace_path(&data_dir);
        let _ = std::fs::create_dir_all(&data_dir);

        // One-time migration from a pre-rename folder ("Dashi", or older
        // "Mori"): if there is no workspace yet but an older build left one
        // behind, carry it over so nobody loses their docs or history in the
        // rename to Planme.
        if !data_path.exists() {
            if let Some(legacy) = model::legacy_workspace_path() {
                if legacy != data_path {
                    let _ = std::fs::copy(&legacy, &data_path);
                }
            }
        }

        let mut boot_error: Option<String> = None;
        let ws = if data_path.exists() {
            match Workspace::load(&data_path) {
                Ok(ws) => ws,
                Err(err) => {
                    let backup = data_path.with_extension("json.bak");
                    let _ = std::fs::copy(&data_path, &backup);
                    boot_error = Some(format!(
                        "Couldn't read workspace.json ({err}). Started a fresh workspace and kept a backup."
                    ));
                    let fresh = Workspace::blank(seed_owner());
                    let _ = fresh.save(&data_path);
                    fresh
                }
            }
        } else {
            // New users start with a clean workspace: no demo notes, scripts,
            // tasks, or history. They build their own first day from scratch.
            let fresh = Workspace::blank(seed_owner());
            if let Err(err) = fresh.save(&data_path) {
                boot_error = Some(format!("Couldn't create workspace.json: {err}"));
            }
            fresh
        };

        let now = ctx.input(|i| i.time);
        let mut app = Self {
            ws,
            data_dir,
            data_path,
            view: View::Dashboard,
            editor: None,
            editor_back: View::Dashboard,
            today,
            planner_date: today,
            quick_title: String::new(),
            quick_category: Category::Work,
            quick_priority: Priority::Medium,
            task_title: String::new(),
            task_category: Category::Work,
            task_priority: Priority::Medium,
            focus_task_input: false,
            lib_query: String::new(),
            lib_tag: None,
            lib_fav_only: false,
            lib_sort: LibSort::Recent,
            palette_open: false,
            palette_query: String::new(),
            palette_sel: 0,
            palette_focus: false,
            new_menu_open: false,
            new_btn_rect: Rect::NOTHING,
            confirm: None,
            toasts: Vec::new(),
            toast_seq: 1,
            dirty: false,
            dirty_since: Instant::now(),
            next_save_attempt: Instant::now(),
            last_saved: Some(Local::now()),
            save_error: None,
            celebrate_started: None,
            window_fitted: false,
        };
        if let Some(msg) = boot_error {
            app.toast_at(msg, ToastKind::Error, now);
        }
        app
    }

    /// On launch, make sure the window fits whatever monitor it opened on (and
    /// fits above the taskbar), then centre it. On large displays the preferred
    /// 1440x900 size is kept untouched.
    fn fit_window(&mut self, ctx: &Context) {
        if self.window_fitted {
            return;
        }
        let vp = ctx.input(|i| i.viewport().clone());
        let (Some(mon), Some(inner)) = (vp.monitor_size, vp.inner_rect) else {
            return;
        };
        self.window_fitted = true;
        let outer = vp.outer_rect.unwrap_or(inner);
        let chrome_w = (outer.width() - inner.width()).max(0.0);
        let chrome_h = (outer.height() - inner.height()).max(0.0);
        // Breathing room around the window, plus space for the taskbar.
        let max_w = (mon.x - chrome_w - 32.0).max(960.0);
        let max_h = (mon.y - chrome_h - 56.0).max(560.0);
        let want_w = 1440.0_f32.min(max_w).floor();
        let want_h = 900.0_f32.min(max_h).floor();
        let resize = inner.width() > want_w + 1.0 || inner.height() > want_h + 1.0;
        let outer_w = want_w + chrome_w;
        let outer_h = want_h + chrome_h;
        let x = ((mon.x - outer_w) * 0.5).max(0.0).floor();
        let y = ((mon.y - outer_h) * 0.5 - 14.0).max(0.0).floor();
        if resize {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(want_w, want_h)));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(x, y)));
    }

    // -----------------------------------------------------------------------
    // Persistence
    // -----------------------------------------------------------------------
    pub fn mark_dirty(&mut self) {
        if !self.dirty {
            self.dirty = true;
            self.dirty_since = Instant::now();
        }
    }

    pub fn sync_editor(&mut self) {
        let Some(sess) = self.editor.as_mut() else {
            return;
        };
        let id = sess.id.clone();
        let mut changed = false;
        if let Some(item) = self.ws.items.iter_mut().find(|i| i.id == id) {
            if item.title != sess.title {
                item.title = sess.title.clone();
                changed = true;
            }
            if item.body != sess.body {
                item.body = sess.body.clone();
                changed = true;
            }
            if item.tags != sess.tags {
                item.tags = sess.tags.clone();
                changed = true;
            }
            if item.favorite != sess.favorite {
                item.favorite = sess.favorite;
                changed = true;
            }
            if item.lang != sess.lang {
                item.lang = sess.lang;
                changed = true;
            }
            if changed {
                let now = Local::now();
                item.updated_at = now;
                sess.updated_at = now;
            }
        } else {
            // The item was deleted while the editor was open.
            self.editor = None;
            if self.view.is_editor() {
                self.view = self.editor_back.clone();
            }
            return;
        }
        if changed {
            self.mark_dirty();
        }
    }

    pub fn save_now(&mut self) -> Result<(), String> {
        match self.ws.save(&self.data_path) {
            Ok(()) => {
                self.dirty = false;
                self.save_error = None;
                self.last_saved = Some(Local::now());
                Ok(())
            }
            Err(err) => {
                self.save_error = Some(err.clone());
                self.next_save_attempt = Instant::now() + Duration::from_secs(2);
                Err(err)
            }
        }
    }

    pub fn flush_save(&mut self, ctx: &Context) {
        if self.dirty {
            let due = self.dirty_since.elapsed() >= Duration::from_millis(650)
                && Instant::now() >= self.next_save_attempt;
            if due {
                let _ = self.save_now();
            }
            if self.dirty {
                ctx.request_repaint_after(Duration::from_millis(180));
            }
        }
    }

    fn save_before_exit(&mut self) {
        self.sync_editor();
        if self.dirty {
            let _ = self.save_now();
        }
    }

    // -----------------------------------------------------------------------
    // Toasts
    // -----------------------------------------------------------------------

    pub fn toast_at(&mut self, message: impl Into<String>, kind: ToastKind, now: f64) {
        self.toast_seq = self.toast_seq.wrapping_add(1);
        self.toasts.push(Toast {
            id: self.toast_seq,
            message: message.into(),
            kind,
            born: now,
        });
        if self.toasts.len() > 4 {
            let drop = self.toasts.len() - 4;
            self.toasts.drain(0..drop);
        }
    }

    // -----------------------------------------------------------------------
    // Navigation & editor lifecycle
    // -----------------------------------------------------------------------

    pub fn go(&mut self, view: View) {
        if self.view.is_editor() {
            self.sync_editor();
            self.editor = None;
        }
        self.view = view;
        self.new_menu_open = false;
    }

    pub fn open_editor(&mut self, id: &str, back: View, now: f64) {
        let back = if back == View::Editor {
            self.editor_back.clone()
        } else {
            back
        };
        self.sync_editor();
        let Some(item) = self.ws.items.iter().find(|i| i.id == id).cloned() else {
            self.toast_at("That item is no longer here.", ToastKind::Error, now);
            return;
        };
        self.editor = Some(EditorSession::from_item(&item, false));
        self.editor_back = back;
        self.view = View::Editor;
        self.new_menu_open = false;
        self.palette_open = false;
    }

    pub fn close_editor(&mut self) {
        self.sync_editor();
        self.editor = None;
        self.view = self.editor_back.clone();
        if self.view.is_editor() {
            self.view = View::Dashboard;
        }
    }

    pub fn open_new_item(&mut self, kind: ItemKind, now: f64) {
        let back = if self.view.is_editor() {
            self.editor_back.clone()
        } else {
            self.view.clone()
        };
        self.sync_editor();
        let item = Item::new(kind);
        let id = item.id.clone();
        self.ws.items.push(item.clone());
        self.mark_dirty();
        self.editor = Some(EditorSession::from_item(&item, true));
        self.editor_back = back;
        self.view = View::Editor;
        self.new_menu_open = false;
        self.palette_open = false;
        let _ = id;
        self.toast_at(
            format!("New {} created. Give it a name.", kind.singular()),
            ToastKind::Info,
            now,
        );
    }

    pub fn start_new_task(&mut self) {
        if self.view.is_editor() {
            self.sync_editor();
            self.editor = None;
        }
        self.view = View::Planner;
        self.planner_date = self.today;
        self.task_title.clear();
        self.task_category = Category::Work;
        self.task_priority = Priority::Medium;
        self.focus_task_input = true;
        self.new_menu_open = false;
        self.palette_open = false;
    }

    // -----------------------------------------------------------------------
    // Tasks
    // -----------------------------------------------------------------------

    pub fn add_quick_task(&mut self, now: f64) {
        let title = self.quick_title.trim().to_string();
        if title.is_empty() {
            return;
        }
        if self
            .ws
            .add_task(&title, self.today, self.quick_category, self.quick_priority)
            .is_some()
        {
            self.quick_title.clear();
            self.mark_dirty();
            let _ = now;
        }
    }

    pub fn add_planner_task(&mut self, now: f64) {
        let title = self.task_title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let date = self.planner_date;
        if self
            .ws
            .add_task(&title, date, self.task_category, self.task_priority)
            .is_some()
        {
            self.task_title.clear();
            self.mark_dirty();
            let _ = now;
        }
    }

    pub fn toggle_task(&mut self, id: &str, now: f64) {
        let Some(task) = self.ws.tasks.iter().find(|t| t.id == id).cloned() else {
            return;
        };
        let date = task.due;
        let was_complete = self.ws.is_day_complete(date);
        let Some(now_done) = self.ws.toggle_task(id) else {
            return;
        };
        self.mark_dirty();
        let is_complete = self.ws.is_day_complete(date);
        if now_done && !was_complete && is_complete {
            if date == self.today {
                self.start_celebration(now);
            } else {
                self.toast_at(
                    format!(
                        "{} is complete — every task done.",
                        model::friendly_long_date(date)
                    ),
                    ToastKind::Success,
                    now,
                );
            }
        }
    }

    fn start_celebration(&mut self, now: f64) {
        self.celebrate_started = Some(now);
        let stat = self.ws.day_stat(self.today);
        let msg = if stat.planned == 1 {
            "Today is green — your only task for today is done.".to_string()
        } else {
            format!(
                "Today is green — all {} tasks complete. Beautifully done.",
                stat.planned
            )
        };
        self.toast_at(msg, ToastKind::Success, now);
    }

    pub fn request_delete_task(&mut self, id: &str) {
        let Some(task) = self.ws.tasks.iter().find(|t| t.id == id) else {
            return;
        };
        let date_label = if task.due == self.today {
            "today's plan".to_string()
        } else {
            format!("the plan for {}", model::friendly_long_date(task.due))
        };
        self.confirm = Some(Confirm {
            title: "Delete this task?".into(),
            message: format!(
                "“{}” will be removed from {}. You can always add it again.",
                model::ellipsize_chars(&task.title, 64),
                date_label
            ),
            confirm_label: "Delete task".into(),
            kind: ConfirmKind::DeleteTask(id.to_string()),
        });
        self.new_menu_open = false;
        self.palette_open = false;
    }

    pub fn request_delete_item(&mut self, id: &str) {
        let Some(item) = self.ws.items.iter().find(|i| i.id == id) else {
            return;
        };
        self.confirm = Some(Confirm {
            title: format!("Delete this {}?", item.kind.singular()),
            message: format!(
                "“{}” will be permanently removed from this workspace. This can't be undone.",
                model::ellipsize_chars(&item.title, 72)
            ),
            confirm_label: "Delete forever".into(),
            kind: ConfirmKind::DeleteItem(id.to_string()),
        });
        self.new_menu_open = false;
        self.palette_open = false;
    }

    pub fn apply_confirm(&mut self, now: f64) {
        let Some(confirm) = self.confirm.take() else {
            return;
        };
        match confirm.kind {
            ConfirmKind::DeleteItem(id) => {
                let removed = self
                    .ws
                    .items
                    .iter()
                    .position(|i| i.id == id)
                    .map(|idx| self.ws.items.remove(idx));
                if let Some(item) = removed {
                    if self.editor.as_ref().map(|e| e.id == id).unwrap_or(false) {
                        self.editor = None;
                        let back = self.editor_back.clone();
                        self.view = if back.is_editor() {
                            View::Dashboard
                        } else {
                            back
                        };
                    }
                    self.mark_dirty();
                    self.toast_at(
                        format!("“{}” deleted.", model::ellipsize_chars(&item.title, 48)),
                        ToastKind::Info,
                        now,
                    );
                }
            }
            ConfirmKind::DeleteTask(id) => {
                if let Some(task) = self.ws.remove_task(&id) {
                    self.mark_dirty();
                    self.toast_at(
                        format!("Task “{}” deleted.", model::ellipsize_chars(&task.title, 48)),
                        ToastKind::Info,
                        now,
                    );
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Script running
    // -----------------------------------------------------------------------

    pub fn start_run(&mut self, now: f64, ctx: &Context) {
        let Some(sess) = self.editor.as_mut() else {
            return;
        };
        if sess.kind != ItemKind::Script || sess.run.running {
            return;
        }
        let lang = sess.lang_or_default();
        let code = sess.body.clone();
        let dir = self.data_dir.join("runs");
        let rx = runner::spawn_script(lang, code, &dir);
        sess.run.rx = Some(rx);
        sess.run.running = true;
        sess.run.output.clear();
        sess.run.success = None;
        sess.run.duration_ms = None;
        sess.run.timed_out = false;
        self.new_menu_open = false;
        self.palette_open = false;
        let _ = now;
        ctx.request_repaint();
    }

    pub fn poll_runner(&mut self, ctx: &Context, now: f64) {
        let Some(sess) = self.editor.as_mut() else {
            return;
        };
        if sess.kind != ItemKind::Script || !sess.run.running {
            return;
        }
        let mut done: Option<RunOutcome> = None;
        if let Some(rx) = sess.run.rx.as_ref() {
            match rx.try_recv() {
                Ok(outcome) => done = Some(outcome),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(50));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    done = Some(RunOutcome {
                        output: "The script runner stopped unexpectedly.".into(),
                        success: false,
                        timed_out: false,
                        duration_ms: 0,
                    });
                }
            }
        }
        if let Some(outcome) = done {
            sess.run.rx = None;
            sess.run.running = false;
            sess.run.output = outcome.output;
            sess.run.success = Some(outcome.success);
            sess.run.duration_ms = Some(outcome.duration_ms);
            sess.run.timed_out = outcome.timed_out;
            let name = sess.title.clone();
            if outcome.success {
                toast_queue(self, ToastKind::Success, now, format!("{name} finished cleanly."));
            } else if outcome.timed_out {
                toast_queue(
                    self,
                    ToastKind::Error,
                    now,
                    format!("{name} timed out after 15 seconds."),
                );
            } else {
                toast_queue(
                    self,
                    ToastKind::Error,
                    now,
                    format!("{name} exited with errors."),
                );
            }
        }
    }

    // -----------------------------------------------------------------------
    // Export / folders
    // -----------------------------------------------------------------------

    pub fn export_current(&mut self, now: f64) {
        let Some(sess) = self.editor.as_ref() else {
            return;
        };
        let filename = sess.export_filename();
        let content = match sess.kind {
            ItemKind::Doc | ItemKind::Note => {
                let trimmed = sess.body.trim_start();
                if trimmed.starts_with("# ") {
                    sess.body.clone()
                } else {
                    format!("# {}\n\n{}", sess.title.trim(), sess.body)
                }
            }
            ItemKind::Script => sess.body.clone(),
        };
        let dir = self.data_dir.join("exports");
        let result = (|| -> Result<PathBuf, String> {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let path = dir.join(&filename);
            std::fs::write(&path, content).map_err(|e| e.to_string())?;
            Ok(path)
        })();
        match result {
            Ok(path) => self.toast_at(
                format!("Exported to exports/{}", path.file_name().and_then(|n| n.to_str()).unwrap_or(&filename)),
                ToastKind::Success,
                now,
            ),
            Err(err) => self.toast_at(format!("Export failed: {err}"), ToastKind::Error, now),
        }
    }

    pub fn open_data_folder(&mut self, now: f64) {
        let _ = std::fs::create_dir_all(&self.data_dir);
        let dir = self.data_dir.clone();
        let mut cmd = if cfg!(windows) {
            let mut c = std::process::Command::new("explorer");
            c.arg(&dir);
            c
        } else if cfg!(target_os = "macos") {
            let mut c = std::process::Command::new("open");
            c.arg(&dir);
            c
        } else {
            let mut c = std::process::Command::new("xdg-open");
            c.arg(&dir);
            c
        };
        match cmd.spawn() {
            Ok(_) => {}
            Err(err) => self.toast_at(
                format!("Couldn't open the data folder: {err}"),
                ToastKind::Error,
                now,
            ),
        }
    }

    // -----------------------------------------------------------------------
    // Palette
    // -----------------------------------------------------------------------

    pub fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_sel = 0;
        self.palette_focus = true;
        self.new_menu_open = false;
    }

    pub fn palette_hits(&self, query: &str) -> Vec<PaletteHit> {
        let q = query.trim().to_ascii_lowercase();
        let now = Local::now();
        let mut hits: Vec<PaletteHit> = Vec::new();

        let mut commands: Vec<(&str, &str, crate::icons::Icon, Color32, Color32, PaletteTarget)> = vec![
            (
                "New document",
                "Create a long-form doc with markdown",
                crate::icons::Icon::Doc,
                theme::BLUE_SOFT,
                theme::BLUE_INK,
                PaletteTarget::NewItem(ItemKind::Doc),
            ),
            (
                "New note",
                "Capture a quick thought",
                crate::icons::Icon::Note,
                theme::CLAY_SOFT,
                theme::CLAY_INK,
                PaletteTarget::NewItem(ItemKind::Note),
            ),
            (
                "New script",
                "Write and run JS, Python, or PowerShell",
                crate::icons::Icon::Code,
                theme::VIOLET_SOFT,
                theme::VIOLET_INK,
                PaletteTarget::NewItem(ItemKind::Script),
            ),
            (
                "New task",
                "Plan something for today",
                crate::icons::Icon::Check,
                theme::GREEN_SOFT,
                theme::GREEN_DARK,
                PaletteTarget::NewTask,
            ),
            (
                "Go to Home",
                "Momentum grid and today's focus",
                crate::icons::Icon::Home,
                theme::GREEN_SOFT,
                theme::GREEN_DARK,
                PaletteTarget::Go(View::Dashboard),
            ),
            (
                "Go to Today",
                "Open the daily planner",
                crate::icons::Icon::Sun,
                theme::AMBER_SOFT,
                theme::AMBER_INK,
                PaletteTarget::OpenToday,
            ),
            (
                "Go to Documents",
                "Browse long-form docs",
                crate::icons::Icon::Doc,
                theme::BLUE_SOFT,
                theme::BLUE_INK,
                PaletteTarget::Go(View::Library(Some(ItemKind::Doc))),
            ),
            (
                "Go to Notes",
                "Browse quick notes",
                crate::icons::Icon::Note,
                theme::CLAY_SOFT,
                theme::CLAY_INK,
                PaletteTarget::Go(View::Library(Some(ItemKind::Note))),
            ),
            (
                "Go to Scripts",
                "Browse runnable scripts",
                crate::icons::Icon::Code,
                theme::VIOLET_SOFT,
                theme::VIOLET_INK,
                PaletteTarget::Go(View::Library(Some(ItemKind::Script))),
            ),
        ];

        if q.is_empty() {
            for (_, _, _, _, _, _) in commands.drain(..4) {
                // handled below through a fresh iterator-free approach
            }
            let defaults = [
                (
                    "New document",
                    "Create a long-form doc with markdown",
                    crate::icons::Icon::Doc,
                    theme::BLUE_SOFT,
                    theme::BLUE_INK,
                    PaletteTarget::NewItem(ItemKind::Doc),
                ),
                (
                    "New note",
                    "Capture a quick thought",
                    crate::icons::Icon::Note,
                    theme::CLAY_SOFT,
                    theme::CLAY_INK,
                    PaletteTarget::NewItem(ItemKind::Note),
                ),
                (
                    "New script",
                    "Write and run JS, Python, or PowerShell",
                    crate::icons::Icon::Code,
                    theme::VIOLET_SOFT,
                    theme::VIOLET_INK,
                    PaletteTarget::NewItem(ItemKind::Script),
                ),
                (
                    "New task",
                    "Plan something for today",
                    crate::icons::Icon::Check,
                    theme::GREEN_SOFT,
                    theme::GREEN_DARK,
                    PaletteTarget::NewTask,
                ),
            ];
            for (title, detail, icon, soft, ink, target) in defaults {
                hits.push(PaletteHit {
                    icon,
                    soft,
                    ink,
                    title: title.into(),
                    detail: detail.into(),
                    target,
                });
            }
            for item in self.ws.recent_items(3) {
                hits.push(PaletteHit {
                    icon: item.kind.icon(),
                    soft: item.kind.soft(),
                    ink: item.kind.ink(),
                    title: item.title.clone(),
                    detail: format!(
                        "{} · edited {}",
                        kind_noun(item.kind),
                        model::relative_time(item.updated_at, now)
                    ),
                    target: PaletteTarget::OpenItem(item.id.clone()),
                });
            }
            return hits;
        }

        let mut scored: Vec<(i32, PaletteHit)> = Vec::new();
        for (title, detail, icon, soft, ink, target) in commands {
            let lower = title.to_ascii_lowercase();
            let score = if lower == q {
                140
            } else if lower.starts_with(&q) {
                110
            } else if lower.contains(&q) {
                70
            } else if detail.to_ascii_lowercase().contains(&q) {
                24
            } else {
                0
            };
            if score > 0 {
                scored.push((
                    score,
                    PaletteHit {
                        icon,
                        soft,
                        ink,
                        title: title.into(),
                        detail: detail.into(),
                        target,
                    },
                ));
            }
        }
        for item in &self.ws.items {
            let title = item.title.to_ascii_lowercase();
            let mut score = 0;
            if title == q {
                score += 130;
            } else if title.starts_with(&q) {
                score += 100;
            } else if title.contains(&q) {
                score += 68;
            }
            if item.tags.iter().any(|t| t.to_ascii_lowercase().contains(&q)) {
                score += 48;
            }
            if item.body.to_ascii_lowercase().contains(&q) {
                score += 16;
            }
            if score > 0 {
                scored.push((
                    score,
                    PaletteHit {
                        icon: item.kind.icon(),
                        soft: item.kind.soft(),
                        ink: item.kind.ink(),
                        title: item.title.clone(),
                        detail: format!(
                            "{} · edited {}",
                            kind_noun(item.kind),
                            model::relative_time(item.updated_at, now)
                        ),
                        target: PaletteTarget::OpenItem(item.id.clone()),
                    },
                ));
            }
        }
        for task in &self.ws.tasks {
            let title = task.title.to_ascii_lowercase();
            let score = if title == q {
                120
            } else if title.starts_with(&q) {
                92
            } else if title.contains(&q) {
                62
            } else {
                0
            };
            if score > 0 {
                scored.push((
                    score,
                    PaletteHit {
                        icon: if task.done {
                            crate::icons::Icon::Check
                        } else {
                            crate::icons::Icon::Sun
                        },
                        soft: theme::GREEN_SOFT,
                        ink: theme::GREEN_DARK,
                        title: task.title.clone(),
                        detail: format!(
                            "Task · {} · {}",
                            if task.due == self.today {
                                "today".to_string()
                            } else {
                                model::friendly_short_date(task.due)
                            },
                            if task.done { "done" } else { "open" }
                        ),
                        target: PaletteTarget::OpenTask(task.id.clone()),
                    },
                ));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        hits = scored.into_iter().take(7).map(|(_, h)| h).collect();
        hits
    }

    pub fn activate_palette(&mut self, target: PaletteTarget, now: f64) {
        self.palette_open = false;
        match target {
            PaletteTarget::Go(view) => self.go(view),
            PaletteTarget::OpenToday => {
                self.planner_date = self.today;
                self.go(View::Planner);
            }
            PaletteTarget::OpenItem(id) => self.open_editor(&id, View::Editor, now),
            PaletteTarget::OpenTask(id) => {
                if let Some(task) = self.ws.tasks.iter().find(|t| t.id == id) {
                    let due = task.due;
                    self.planner_date = due;
                    self.go(View::Planner);
                }
            }
            PaletteTarget::NewItem(kind) => self.open_new_item(kind, now),
            PaletteTarget::NewTask => self.start_new_task(),
        }
    }

    // -----------------------------------------------------------------------
    // Keyboard shortcuts
    // -----------------------------------------------------------------------

    fn handle_shortcuts(&mut self, ctx: &Context, now: f64) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.confirm.is_some() {
                self.confirm = None;
            } else if self.palette_open {
                self.palette_open = false;
            } else if self.new_menu_open {
                self.new_menu_open = false;
            }
        }

        let toggle_palette = ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND, Key::K) || i.consume_key(Modifiers::CTRL, Key::K)
        });
        if toggle_palette && self.confirm.is_none() {
            if self.palette_open {
                self.palette_open = false;
            } else {
                self.open_palette();
            }
        }

        let save_key = ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND, Key::S) || i.consume_key(Modifiers::CTRL, Key::S)
        });
        if save_key {
            match self.save_now() {
                Ok(()) => self.toast_at("Workspace saved locally.", ToastKind::Success, now),
                Err(err) => self.toast_at(format!("Couldn't save: {err}"), ToastKind::Error, now),
            }
        }

        let run_key = self.view.is_editor()
            && self
                .editor
                .as_ref()
                .map(|e| e.kind == ItemKind::Script && !e.run.running)
                .unwrap_or(false)
            && !self.palette_open
            && self.confirm.is_none();
        if run_key {
            let pressed = ctx.input_mut(|i| {
                i.consume_key(Modifiers::COMMAND, Key::Enter)
                    || i.consume_key(Modifiers::CTRL, Key::Enter)
            });
            if pressed {
                self.start_run(now, ctx);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Root frame
    // -----------------------------------------------------------------------

    fn header_ui(&mut self, ui: &mut Ui, screen: Rect, now: f64) {
        let sb_w = sidebar_width(screen);
        let main_x = 14.0 + sb_w + 26.0;
        let main_r = screen.right() - 28.0;
        let top = 14.0;

        let date_line = format!(
            "{} · {} {} {}",
            model::weekday_name(self.today).to_ascii_uppercase(),
            self.today.day(),
            model::month_name(self.today).to_ascii_uppercase(),
            self.today.year()
        );
        widgets::tracked_text(
            ui.painter(),
            main_x,
            top + 4.0,
            &date_line,
            theme::font(9.3, theme::Weight::SemiBold),
            theme::MUTED,
            1.35,
            Align::LEFT,
        );

        let hour = Local::now().hour();
        let greeting = greeting_for_hour(hour);
        let prefix = format!("{greeting}, ");
        let name = format!("{}.", self.ws.first_name());
        let font = theme::display(35.0);
        let prefix_w = widgets::text_width(ui.painter(), &prefix, &font);
        let gy = top + 38.0;
        ui.painter().text(
            pos2(main_x, gy),
            Align2::LEFT_CENTER,
            &prefix,
            font,
            theme::INK,
        );
        ui.painter().text(
            pos2(main_x + prefix_w, gy + 1.0),
            Align2::LEFT_CENTER,
            &name,
            theme::display_italic(36.0),
            theme::GREEN_DARK,
        );

        // Right-side header controls
        let new_w = 106.0;
        let new_rect = widgets::rect(main_r - new_w, top + 15.0, new_w, 42.0);
        self.new_btn_rect = new_rect;
        let search_w = 262.0_f32.min((main_r - new_w - 16.0 - main_x - 250.0).max(170.0));
        let search_rect = widgets::rect(new_rect.left() - 10.0 - search_w, top + 15.0, search_w, 42.0);

        // Search pill
        let search_resp = ui.interact(search_rect, Id::new("header_search"), Sense::click());
        if search_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let st = widgets::hover_amount(ui, Id::new("header_search"), search_resp.hovered());
        let s_radius = CornerRadius::same(15);
        ui.painter().rect_filled(
            search_rect,
            s_radius,
            theme::mix(theme::CARD, theme::CARD_BRIGHT, st),
        );
        ui.painter().rect_stroke(
            search_rect,
            s_radius,
            Stroke::new(
                1.0,
                theme::mix(theme::BORDER, theme::BORDER_STRONG, st.max(0.2)),
            ),
            StrokeKind::Inside,
        );
        let s_icon = Rect::from_center_size(
            pos2(search_rect.left() + 21.0, search_rect.center().y),
            vec2(16.0, 16.0),
        );
        crate::icons::paint(
            ui.painter(),
            crate::icons::Icon::Search,
            s_icon,
            theme::mix(theme::MUTED, theme::INK, st),
            1.8,
        );
        ui.painter().text(
            pos2(search_rect.left() + 38.0, search_rect.center().y),
            Align2::LEFT_CENTER,
            "Search workspace",
            theme::font(12.5, theme::Weight::Medium),
            theme::mix(theme::MUTED, theme::INK_SOFT, st),
        );
        paint_keycap(
            ui.painter(),
            pos2(search_rect.right() - 48.0, search_rect.center().y),
            "Ctrl K",
            false,
        );
        if search_resp.clicked() {
            self.open_palette();
        }

        // New button
        let clicked = widgets::button(
            ui,
            new_rect,
            Id::new("header_new"),
            "New",
            Some(crate::icons::Icon::Plus),
            BtnKind::Primary,
            theme::font(13.2, theme::Weight::Bold),
            true,
        )
        .clicked();
        if clicked {
            self.new_menu_open = !self.new_menu_open;
            if self.new_menu_open {
                self.palette_open = false;
            }
            let _ = now;
        }
    }

    fn view_ui(&mut self, ui: &mut Ui, content: Rect, now: f64) {
        // Views lay themselves out inside a child UI pinned to `content`, so
        // unframed scroll areas start below the header instead of at the
        // top-left of the window.
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(content)
                .layout(Layout::top_down(Align::LEFT)),
            |ui| {
                ui.set_clip_rect(content);
                match self.view.clone() {
                    View::Dashboard => self.dashboard_ui(ui, content, now),
                    View::Planner => self.planner_ui(ui, content, now),
                    View::Library(kind) => self.library_ui(ui, content, kind, now),
                    View::Editor => self.editor_ui(ui, content, now),
                }
            },
        );
    }
}

impl eframe::App for PlanmeApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        let today_now = Local::now().date_naive();
        if today_now != self.today {
            if self.planner_date == self.today {
                self.planner_date = today_now;
            }
            self.today = today_now;
        }

        self.fit_window(ctx);
        self.poll_runner(ctx, now);
        self.handle_shortcuts(ctx, now);

        let ctx_for_panel = ctx.clone();
        CentralPanel::default()
            .frame(Frame::NONE.fill(theme::BG))
            .show(ctx, |ui| {
                let screen = ui.max_rect();
                paint_background(ui.painter(), screen);
                self.paint_sidebar(ui, screen, now);

                let main_x = 14.0 + sidebar_width(screen) + 26.0;
                let main_rect = Rect::from_min_max(
                    pos2(main_x, 14.0),
                    pos2(screen.right() - 28.0, screen.bottom() - 16.0),
                );
                self.header_ui(ui, screen, now);
                let content = Rect::from_min_max(
                    pos2(main_rect.left(), 14.0 + HEADER_H),
                    main_rect.max,
                );
                self.view_ui(ui, content, now);
                let _ = ctx_for_panel;
            });

        self.sync_editor();
        self.overlays(ctx, now);
        self.sync_editor();
        self.flush_save(ctx);

        if !self.toasts.is_empty() || self.celebrate_started.is_some() || self.editor.as_ref().map(|e| e.run.running).unwrap_or(false) {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_before_exit();
    }
}

impl Drop for PlanmeApp {
    fn drop(&mut self) {
        self.save_before_exit();
    }
}

// ---------------------------------------------------------------------------
// Shared helpers used by views & overlays
// ---------------------------------------------------------------------------

pub fn sidebar_width(screen: Rect) -> f32 {
    if screen.width() >= 1340.0 {
        236.0
    } else {
        218.0
    }
}

pub fn paint_background(painter: &egui::Painter, screen: Rect) {
    painter.rect_filled(screen, 0.0, theme::BG);
    // Soft editorial warmth: two barely-there washes of colour at the edges.
    let top_right = pos2(screen.right() - 40.0, screen.top() + 30.0);
    for i in 0..7 {
        let r = 260.0 - i as f32 * 28.0;
        painter.circle_filled(top_right, r, theme::alpha(Color32::from_rgb(0xFF, 0xFB, 0xF1), 0.018));
    }
    let bottom_left = pos2(screen.left() + 120.0, screen.bottom() - 30.0);
    for i in 0..5 {
        let r = 320.0 - i as f32 * 42.0;
        painter.circle_filled(bottom_left, r, theme::alpha(Color32::from_rgb(0xDD, 0xEA, 0xDC), 0.03));
    }
}

/// Soft layered drop shadow + card fill + hairline border.
pub fn paint_card(
    painter: &egui::Painter,
    rect: Rect,
    radius: u8,
    fill: Color32,
    border: Color32,
) {
    let rad = radius as f32;
    for (dy, grow, alpha) in [(3.0, 1.0, 10u8), (7.0, 4.0, 8), (12.0, 9.0, 5)] {
        let shadow = Rect::from_min_max(
            pos2(rect.left() - grow, rect.top() - grow + dy),
            pos2(rect.right() + grow, rect.bottom() + grow + dy),
        );
        let r = (rad + grow).round().clamp(0.0, 255.0) as u8;
        painter.rect_filled(
            shadow,
            CornerRadius::same(r),
            Color32::from_rgba_unmultiplied(0x2A, 0x22, 0x14, alpha),
        );
    }
    painter.rect_filled(rect, CornerRadius::same(radius), fill);
    if border.a() > 0 {
        painter.rect_stroke(
            rect,
            CornerRadius::same(radius),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }
}

/// Dark translucent shadow used for popovers and dialogs.
pub fn paint_popup(
    painter: &egui::Painter,
    rect: Rect,
    radius: u8,
    fill: Color32,
    border: Color32,
) {
    let rad = radius as f32;
    for (dy, grow, alpha) in [(5.0, 2.0, 22u8), (12.0, 8.0, 16), (22.0, 18.0, 10)] {
        let shadow = Rect::from_min_max(
            pos2(rect.left() - grow, rect.top() - grow + dy),
            pos2(rect.right() + grow, rect.bottom() + grow + dy),
        );
        let r = (rad + grow).round().clamp(100.0, 255.0) as u8;
        painter.rect_filled(
            shadow,
            CornerRadius::same(r),
            Color32::from_rgba_unmultiplied(0x1A, 0x16, 0x0E, alpha),
        );
    }
    painter.rect_filled(rect, CornerRadius::same(radius), fill);
    if border.a() > 0 {
        painter.rect_stroke(
            rect,
            CornerRadius::same(radius),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }
}

/// Paint a small keyboard keycap anchored vertically at `left_center`. Returns
/// its full rectangle.
pub fn paint_keycap(painter: &egui::Painter, left_center: Pos2, label: &str, dark: bool) -> Rect {
    let font = theme::mono(9.4);
    let tw = widgets::text_width(painter, label, &font);
    let w = (tw + 14.0).max(26.0);
    let h = 22.0;
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - h * 0.5), vec2(w, h));
    let (fill, border, text) = if dark {
        (theme::HERO_PANEL, theme::HERO_PANEL_LINE, theme::HERO_MUTED)
    } else {
        (
            Color32::from_rgb(0xF6, 0xF2, 0xEA),
            theme::mix(theme::BORDER, theme::BORDER_STRONG, 0.6),
            theme::MUTED,
        )
    };
    painter.rect_filled(rect, CornerRadius::same(6), fill);
    painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, border), StrokeKind::Inside);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text,
    );
    rect
}

/// Paint a wrapped paragraph with optional line height, returning its galley
/// rectangle at the provided top-left.
pub fn paint_wrapped(
    painter: &egui::Painter,
    top_left: Pos2,
    text: &str,
    font: FontId,
    color: Color32,
    wrap_width: f32,
    line_height: Option<f32>,
) -> Rect {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width.max(10.0);
    job.wrap.max_rows = usize::MAX;
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: font,
            color,
            line_height,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let rect = Rect::from_min_size(top_left, galley.size());
    painter.galley(top_left, galley, color);
    rect
}

/// One-line selection-style chip. `selected` switches it to the accent style.
pub fn cycle_chip(
    ui: &Ui,
    rect: Rect,
    id: Id,
    label: &str,
    dot: Color32,
    fill: Color32,
    text_color: Color32,
    font: FontId,
    selected: bool,
) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = widgets::hover_amount(ui, id, resp.hovered());
    let base_fill = if selected { fill } else { theme::CARD_SOFT };
    let hover_fill = if selected {
        theme::mix(fill, dot, 0.12)
    } else {
        theme::BG_DEEP
    };
    let border = if selected {
        theme::alpha(dot, 0.45)
    } else {
        theme::mix(theme::BORDER, theme::BORDER_STRONG, t)
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(11), theme::mix(base_fill, hover_fill, t));
    p.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let text = if selected { text_color } else { theme::mix(theme::INK_SOFT, theme::INK, t) };
    let tw = widgets::text_width(p, label, &font);
    let start = rect.center().x - (tw + 11.0) * 0.5;
    p.circle_filled(pos2(start + 3.0, rect.center().y), 3.0, dot);
    p.text(
        pos2(start + 11.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        text,
    );
    resp
}

/// Thin rounded bar with an optional filled fraction.
pub fn paint_progress(painter: &egui::Painter, rect: Rect, fraction: f32, track: Color32, fill: Color32) {
    let radius = CornerRadius::same((rect.height() * 0.5).round().clamp(1.0, 255.0) as u8);
    painter.rect_filled(rect, radius, track);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.001 {
        let w = (rect.width() * f).max(rect.height());
        let bar = Rect::from_min_size(rect.min, vec2(w.min(rect.width()), rect.height()));
        painter.rect_filled(bar, radius, fill);
    }
}

/// Paint an arc (progress ring segment) with rounded caps.
pub fn paint_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start: f32,
    end: f32,
    width: f32,
    color: Color32,
) {
    if end <= start + 0.0001 {
        return;
    }
    let steps = (((end - start).abs() / std::f32::consts::TAU) * 96.0).ceil().max(8.0) as usize;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start + (end - start) * t;
        pts.push(center + vec2(a.cos() * radius, a.sin() * radius));
    }
    if end - start >= std::f32::consts::TAU - 0.01 {
        painter.circle_stroke(center, radius, Stroke::new(width, color));
        return;
    }
    painter.add(egui::Shape::line(pts.clone(), Stroke::new(width, color)));
    painter.circle_filled(pts[0], width * 0.5, color);
    if let Some(last) = pts.last() {
        painter.circle_filled(*last, width * 0.5, color);
    }
}

/// A small helper for showing the default Markdown-ish preview inside dashboard
/// cards; intentionally lightweight.
pub fn excerpt_preview(md: &str, max_chars: usize) -> String {
    let stripped = model::strip_markdown(md);
    model::ellipsize_chars(&stripped, max_chars)
}

pub fn kind_noun(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Doc => "Document",
        ItemKind::Note => "Note",
        ItemKind::Script => "Script",
    }
}

pub fn kind_description(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Doc => "Long-form docs, guides, briefs, and playbooks",
        ItemKind::Note => "Quick thoughts, recaps, lists, and ideas",
        ItemKind::Script => "Runnable JavaScript, Python, and PowerShell",
    }
}

pub fn item_meta(item: &Item, now: DateTime<Local>) -> String {
    let edited = model::relative_time(item.updated_at, now);
    match item.kind {
        ItemKind::Doc | ItemKind::Note => {
            let words = model::word_count(&item.body);
            format!(
                "{} words · {} min read · edited {}",
                words,
                model::read_minutes(words),
                edited
            )
        }
        ItemKind::Script => format!(
            "{} · edited {}",
            item.lang().label(),
            edited
        ),
    }
}

/// Helper for the library filter bar.
pub fn ensure_lib_sort(sort: LibSort) -> LibSort {
    sort
}

/// A neutral full-width toolbar field used in the library.
pub fn library_search(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    text: &mut String,
    hint: &str,
) -> egui::Response {
    let resp = widgets::text_field(
        ui,
        rect,
        id,
        text,
        hint,
        theme::font(12.8, theme::Weight::Medium),
        FieldStyle::card(),
        36.0,
        12.0,
    );
    let icon_rect = Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), vec2(15.0, 15.0));
    crate::icons::paint(ui.painter(), crate::icons::Icon::Search, icon_rect, theme::MUTED, 1.8);
    resp
}

/// Converts a small helper queue pattern into a method-friendly borrow-free
/// toast push. Used by `poll_runner` while a session borrow is active.
pub fn toast_queue(app: &mut PlanmeApp, kind: ToastKind, now: f64, message: String) {
    app.toast_at(message, kind, now);
}
