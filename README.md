# Planme

**A quieter workspace.** Planme brings docs, notes, and a daily to-do list into one calm window — on **Windows** (a native Rust desktop app with a Windows XP theme) and on **Android** (a native Kotlin/Jetpack Compose app) — so you never have to switch apps to think, plan, write, or run something small. Both platforms read and write the exact same `workspace.json` format.

The first thing you see on launch is **Momentum**: a wall of GitHub-style contribution squares. A square only turns green when *every* task due that day is checked off. When today goes green, the square pulses, confetti falls, and the sidebar ritual changes to “Today is green.”

## What's inside

- **Momentum heatmap (Home view)** — 16–30 weeks of history ending on the current week, laid out Monday–Sunday. Empty/future days are dark, planned-but-unfinished days are clay/amber, finished days are shades of green. Hover any square for a detail tooltip, click any square to open that day in the Planner. The side panel tracks today's progress, current/best streak, 30-day completion rate, and total green days.
- **Today's focus** — tick tasks inline on the dashboard, or add one with the composer row (category and priority chip cycle on click).
- **Planner** — per-day view with previous / Today / next navigation, a seven-day week strip, a task composer (title, category, priority; Enter or Add), the day's task list with delete confirmation, a “Day at a glance” donut, upcoming open tasks, and a rotating daily ritual card.
- **Documents & Notes** — a card library with search, tag filters, favourites, sorting, and a rich editor: large editable title, metadata, tag chips with inline add/remove, **Write / Preview** toggle with a custom markdown renderer (headings, quotes, lists, task lists, code fences, tables, inline formatting), and a markdown toolbar that inserts or wraps at the cursor.
- **Windows XP theme** — blank-white Luna styling (Tahoma text, square bevelled controls); XP blue is reserved for the Momentum progression grid, everything else stays white.
- **Command palette** — `Ctrl+K` to search and jump to anything: create a doc/note/task, open any item, or tick a task. Arrow keys navigate, Enter opens, Esc closes.
- **Everything else** — toast notifications, delete confirmation dialog, export any item as Markdown to `<data dir>/exports`, a one-click “open data folder” button, debounced autosave on every change (atomic write), and a saved-on-exit guarantee.
- **Android app + home-screen widgets** — the full workspace on your phone (Momentum, Planner, Documents/Notes library and editors) in the same cream-and-forest design, plus two Glance widgets to pin to your home screen: **Planme progress** (4×2 — today's done/planned count, progress bar, status line, streak, and next task) and **Planme today** (2×2 compact). Widgets refresh instantly whenever the app changes, at least every 30 minutes otherwise, and tapping one opens Planme on Today.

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

  The binary is `target\release\planme.exe` for either toolchain. No linker paths are stored in the repository.

### Scripts

Scripts were removed in Planme 1.1 (they weren't earning their keep) — docs, notes, and tasks remain, on both platforms. Old script entries in existing `workspace.json` files are simply ignored by the UI; nothing is deleted from your data, and code can still be kept as plain text inside docs and notes.

New users start with a **clean workspace** — no pre-filled notes, tasks, or history. The heatmap begins empty, today is yours to plan, and everything you create is saved as you go.

### Tests

```powershell
cargo test --release
```

Covers the data model (clean first-run workspace, demo-seed shape, streaks, persistence round-trip, “a day is only green when every task is done”, deletion), editor markdown transforms, and the markdown renderer.

## Android

The Android app (`android/`, package `com.planme.app`) is a native Kotlin + Jetpack Compose build of the same workspace: Momentum heatmap, Today's focus, Planner, the Documents/Notes library and editors, plus the home-screen widgets described above. Like desktop, it starts with a clean workspace — no demo data.

### Build & install

Requirements: the Android SDK with platform 36 and build-tools 36 (`sdkmanager "platforms;android-36" "build-tools;36.0.0"`, or install them via Android Studio's SDK Manager), and **JDK 21** on `JAVA_HOME`. The Gradle 8.14.3 wrapper's embedded Kotlin cannot yet parse newer JDK version strings (such as JDK 25) when compiling build scripts, so use JDK 21 (Temurin 21 works well); Android Studio's bundled JBR may be too new.

```powershell
cd android
$env:JAVA_HOME = "C:\path\to\jdk21"
# First setup only: point the build at your SDK via local.properties (sdk.dir=...)
# or set ANDROID_HOME instead.
.\gradlew.bat :app:assembleDebug
adb install -r app\build\outputs\apk\debug\app-debug.apk
```

`android\Planme-1.0.apk` is a ready-to-sideload build of this source. For a signed release build, create your own keystore, configure `signingConfigs` in `app\build.gradle.kts`, and run `:app:assembleRelease` (never commit keystores or `local.properties`).

### Home-screen widgets

1. Long-press an empty spot on your home screen and tap **Widgets**.
2. Open **Planme** and drag **Planme progress** (4×2) or **Planme today** (2×2) onto your home screen.
3. The widget shows today's `done/planned`, a progress bar, your current streak, and your next open task. It updates immediately when you tick or add tasks in the app, refreshes on its own at least every 30 minutes (including day rollover), and tapping it opens Planme on Today.

### Android notes

- Data lives in the app's internal storage as `workspace.json` — the identical schema the desktop app uses.
- The markdown editor works the same on Android (toolbar, Write/Preview, tags). Scripts were removed in 1.1 on Android too; code can still be kept as plain text inside docs and notes.

## Data & privacy

Planme is local-only. Its workspace lives in:

```
%LOCALAPPDATA%\Planme\workspace.json
```

Set `PLANME_DATA_DIR` to point somewhere else (handy for testing or a portable setup). The old `DASHI_DATA_DIR` and `MORI_DATA_DIR` names are still honoured for compatibility. Upgrading from a Dashi- or Mori-era build migrates `%LOCALAPPDATA%\Dashi\workspace.json` (or the older Mori folder) into the new `Planme` folder automatically on first launch. Exports go to `<data dir>\exports\`. On Android the same `workspace.json` lives in the app's internal storage.

On first launch Planme creates `workspace.json` with an empty workspace — no demo docs, notes, tasks, or back-dated history — so a new user always gets a clean setup. After that, everything you change is saved automatically and restored on the next launch. To reset to a clean slate at any time, close Planme and delete `workspace.json` (and optionally the `exports` folder); the next launch starts fresh. If the file is ever unreadable, Planme keeps a `.json.bak` copy and starts clean.

## Project layout

```
src/
  main.rs       native window (eframe/egui + glow), icon, viewport setup
  app.rs        app state, autosave, layout root, header, overlays, shortcuts
  model.rs      Workspace / Item / Task / DayLog, first-run workspace, dates, persistence
  theme.rs      Windows XP Luna palette (blank white + blue Momentum grid) and fonts
  sidebar.rs    floating sidebar, daily ritual card, profile row
  dashboard.rs  Momentum hero, heatmap, focus tasks, recent items, quick capture
  planner.rs    per-day planner, week strip, composer, task list, glance donut
  library.rs    document / note library with filters and cards
  editor.rs     prose editor (markdown toolbar + preview)
  overlays.rs   command palette, New menu, confirm dialog, toasts, confetti
  markdown.rs   lightweight markdown renderer for Preview mode
  icons.rs      hand-drawn vector icon set
  widgets.rs    custom-painted buttons, fields, chips, checkboxes, tooltips
assets/
  fonts/        Instrument Serif, Manrope, JetBrains Mono (bundled)
  icon.png / icon-64.png / icon.ico
android/        Android app (Kotlin + Jetpack Compose + Glance widgets)
  app/src/main/java/com/dashi/app/
    MainActivity.kt          single-activity Compose host
    model/Workspace.kt       same workspace.json schema + streak logic as desktop
    ui/                      Home, Planner, Library, Editor screens + theme
    widget/PlanmeWidgets.kt   home-screen widgets (progress 4×2 + compact 2×2)
  Planme-1.0.apk              ready-to-install build
```

## Keyboard shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+K` | Open / close the command palette |
| `Ctrl+S` | Save now (also saves automatically and on exit) |
| `Enter` | Submit task / tag, open the highlighted palette hit |
| `Esc` | Close palette, menu, or dialog |

## Design notes

- **Stack:** Windows — 100% Rust (`eframe` / `egui` 0.31 immediate-mode UI, `serde`/`serde_json` storage, `chrono` dates). Android — Kotlin + Jetpack Compose (Material 3, bundled Instrument Serif / Manrope / JetBrains Mono), Glance home-screen widgets, and `org.json` persistence in the identical `workspace.json` schema. The Android build uses Gradle 8.14.3 + AGP 8.13 + Kotlin 2.0.20 on JDK 21.
- **Fit to screen:** the window prefers 1440×900 logical points and clamps itself on first frame to the monitor's work area (e.g. it fits comfortably at 1280×720 with 150% display scaling).
- **Brand:** Windows XP theme on desktop — blank-white surfaces, Tahoma text, square bevelled controls; XP blue reserved for the Momentum progression grid and green reserved for completion. Android uses the matching blank-white look.
- **No telemetry, no network, no accounts.** Everything stays on this device.
