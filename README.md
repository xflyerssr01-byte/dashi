# Mori

**A quieter workspace.** Mori is a native Windows desktop app written in Rust that brings docs, notes, runnable scripts, and a daily to-do list into one calm window — so you never have to switch apps to think, plan, write, or run something small.

The first thing you see on launch is **Momentum**: a wall of GitHub-style contribution squares. A square only turns green when *every* task due that day is checked off. When today goes green, the square pulses, confetti falls, and the sidebar ritual changes to “Today is green.”

## What's inside

- **Momentum heatmap (Home view)** — 16–30 weeks of history ending on the current week, laid out Monday–Sunday. Empty/future days are dark, planned-but-unfinished days are clay/amber, finished days are shades of green. Hover any square for a detail tooltip, click any square to open that day in the Planner. The side panel tracks today's progress, current/best streak, 30-day completion rate, and total green days.
- **Today's focus** — tick tasks inline on the dashboard, or add one with the composer row (category and priority chip cycle on click).
- **Planner** — per-day view with previous / Today / next navigation, a seven-day week strip, a task composer (title, category, priority; Enter or Add), the day's task list with delete confirmation, a “Day at a glance” donut, upcoming open tasks, and a rotating daily ritual card.
- **Documents & Notes** — a card library with search, tag filters, favourites, sorting, and a rich editor: large editable title, metadata, tag chips with inline add/remove, **Write / Preview** toggle with a custom markdown renderer (headings, quotes, lists, task lists, code fences, tables, inline formatting), and a markdown toolbar that inserts or wraps at the cursor.
- **Scripts** — a dark code workbench with a filename field, JavaScript / Python / PowerShell language chips (switching updates the extension and swaps starter code), syntax-highlighted editor with line-number gutter, console panel, Run button, and `Ctrl+Enter`. Scripts execute locally with `node`, `python -u`, or `powershell` for up to 15 seconds, with output streamed back into the console.
- **Command palette** — `Ctrl+K` to search and jump to anything: create a doc/note/script/task, open any item, or tick a task. Arrow keys navigate, Enter opens, Esc closes.
- **Everything else** — toast notifications, delete confirmation dialog, export any item as Markdown to `<data dir>/exports`, a one-click “open data folder” button, debounced autosave on every change (atomic write), and a saved-on-exit guarantee.

## Running

```powershell
cargo run --release
```

You need a Rust toolchain with a working linker.

- **MSVC toolchain (default on Windows):** install Visual Studio Build Tools with the “Desktop development with C++” workload, then `cargo run --release` works out of the box.
- **GNU toolchain (optional):** `rustup target add x86_64-pc-windows-gnu`, install MinGW-w64 (e.g. w64devkit), then point Cargo at its `gcc`:

  ```powershell
  $w = "C:\path\to\w64devkit"
  $env:Path = "$w\bin;$env:USERPROFILE\.cargo\bin;$env:Path"
  $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$w\bin\gcc.exe"
  cargo +stable-x86_64-pc-windows-gnu build --release
  ```

  The binary is `target\release\mori.exe` for either toolchain. No linker paths are stored in the repository.

### Script runtimes

The script runner shells out to whatever is on `PATH`:

| Language   | Command |
|------------|---------|
| JavaScript | `node <file>` |
| Python     | `python -u <file>` |
| PowerShell | `powershell -NoProfile -ExecutionPolicy Bypass -File <file>` |

New users start with a **clean workspace** — no pre-filled notes, scripts, tasks, or history. The heatmap begins empty, today is yours to plan, and everything you create is saved as you go.

### Scripts on first run

Each new script opens with a tiny runnable starter for its language, so you can press **Run** straight away if the matching runtime is installed (`node`, `python`, `powershell`).

### Tests

```powershell
cargo test --release
```

Covers the data model (clean first-run workspace, demo-seed shape, streaks, persistence round-trip, “a day is only green when every task is done”, deletion), editor markdown transforms, and the markdown renderer.

## Data & privacy

Mori is local-only. Its workspace lives in:

```
%LOCALAPPDATA%\Mori\workspace.json
```

Set `MORI_DATA_DIR` to point somewhere else (handy for testing or a portable setup). Exports go to `<data dir>\exports\`.

On first launch Mori creates `workspace.json` with an empty workspace — no demo docs, notes, scripts, tasks, or back-dated history — so a new user always gets a clean setup. After that, everything you change is saved automatically and restored on the next launch. To reset to a clean slate at any time, close Mori and delete `workspace.json` (and optionally the `exports` folder); the next launch starts fresh. If the file is ever unreadable, Mori keeps a `.json.bak` copy and starts clean.

## Project layout

```
src/
  main.rs       native window (eframe/egui + glow), icon, viewport setup
  app.rs        app state, autosave, layout root, header, overlays, shortcuts
  model.rs      Workspace / Item / Task / DayLog, first-run workspace, dates, persistence
  theme.rs      warm editorial cream + forest-green palette and bundled fonts
  sidebar.rs    floating sidebar, daily ritual card, profile row
  dashboard.rs  Momentum hero, heatmap, focus tasks, recent items, quick capture
  planner.rs    per-day planner, week strip, composer, task list, glance donut
  library.rs    document / note / script library with filters and cards
  editor.rs     prose editor (markdown toolbar + preview) and script workbench
  overlays.rs   command palette, New menu, confirm dialog, toasts, confetti
  highlight.rs  syntax highlighting for JS / Python / PowerShell
  markdown.rs   lightweight markdown renderer for Preview mode
  runner.rs     background script execution with a 15 second timeout
  icons.rs      hand-drawn vector icon set
  widgets.rs    custom-painted buttons, fields, chips, checkboxes, tooltips
assets/
  fonts/        Instrument Serif, Manrope, JetBrains Mono (bundled)
  icon.png / icon-64.png / icon.ico
```

## Keyboard shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+K` | Open / close the command palette |
| `Ctrl+S` | Save now (also saves automatically and on exit) |
| `Ctrl+Enter` | Run the open script |
| `Enter` | Submit task / tag, open the highlighted palette hit |
| `Esc` | Close palette, menu, or dialog |

## Design notes

- **Stack:** 100% Rust; `eframe` / `egui` 0.31 for immediate-mode UI, `serde`/`serde_json` for storage, `chrono` for dates.
- **Fit to screen:** the window prefers 1440×900 logical points and clamps itself on first frame to the monitor's work area (e.g. it fits comfortably at 1280×720 with 150% display scaling).
- **Brand:** Instrument Serif headlines, Manrope UI text, JetBrains Mono for code and keycaps; cream paper (`#F4F0E7`), deep forest greens (`#13241D` / `#14271F`), and living greens (`#248F5C`, `#4CD18A`, `#8EE3AE`).
- **No telemetry, no network, no accounts.** Everything stays on this device.
