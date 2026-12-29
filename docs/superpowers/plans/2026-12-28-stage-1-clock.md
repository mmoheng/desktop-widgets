# Stage 1: Desktop Clock Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** One clock widget that sits behind every window and stays visible after Show Desktop (Win+D).

**Architecture:** A Tauri window shows a plain HTML clock. A Windows-only thread listens for foreground changes and moves the widget to the bottom of the window stack, or above the desktop while the desktop is raised. The decision is a pure function, tested on any platform.

**Tech Stack:** Tauri 2, windows-sys, plain HTML/CSS/JS, node:test, GitHub Actions on windows-latest.

**Spec:** `docs/superpowers/specs/2026-12-28-desktop-widgets-design.md`

## Global Constraints

- No administrator rights.
- Not in the taskbar or Alt+Tab; never takes focus unprompted.
- 12-hour clock. Light and dark follow Windows.
- Original artwork only.
- Later stages: dragging, sizes, settings, startup, wallpaper frosting, other widgets.

## Review Focus

1. Clicking the wallpaper with windows open: widget stays behind them (Task 2 test).
2. Fullscreen game in front: widget never appears over it (Task 2 test).
3. Start menu opened after Win+D: widget does not vanish (Task 2 test).
4. Midnight and noon read 12, not 0 (Task 1 test).
5. PC wakes from sleep: the clock corrects itself within a second (Task 1; recalculated from the system time on every tick).

### Task 1: Clock face

**Files:** `ui/index.html`, `ui/style.css`, `ui/main.js`, `ui/lib/clock.js`; test `tests/clock.test.js`

**Produces:** `formatTime(date) -> "8:22"`, `formatDate(date) -> "Mon Dec 28"`, `msToNextSecond(date) -> number`

- [ ] Failing tests: 00:05 -> `12:05`, 12:00 -> `12:00`, 20:22 -> `8:22`; Dec 28 2026 -> `Mon Dec 28`; 250 ms past -> 750
- [ ] `npm test` fails, implement, `npm test` passes, commit

### Task 2: Layer decision

**Files:** `src-tauri/src/layer.rs` (tests inline)

**Produces:** `enum Foreground { Desktop, Shell, App }`, `enum Kind { Desktop, App, Ignored }`, `enum Layer { Bottom, AboveDesktop }`, `decide(Foreground, &[Kind]) -> Option<Layer>` (stack is topmost first; `None` = leave alone)

- [ ] Failing tests: raised desktop -> AboveDesktop; wallpaper click with app above desktop -> Bottom; App foreground -> Bottom always; Shell -> None; empty stack -> Bottom
- [ ] `cargo test` fails, implement, passes, commit

### Task 3: Windows integration

**Files:** `src-tauri/src/desktop.rs` (Windows only), `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`

**Consumes:** `layer::decide`. **Produces:** `desktop::attach(hwnd: isize)`

- [ ] Tool-window and no-activate styles, applied after the window is shown because showing it resets them; WinEvent foreground hook, re-checked at 100 ms and 400 ms because the shell raises the desktop after the event
- [ ] Window at the top right of the main monitor's work area; tray icon with Quit
- [ ] Type-check, commit

### Task 4: Windows build and check

**Files:** `.github/workflows/windows-build.yml`, `scripts/smoke-test.ps1`

- [ ] Workflow runs all tests, builds the app, runs the smoke test, uploads the app and a screenshot
- [ ] Smoke test asserts: window visible; tool-window style; Notepad above widget; after Show Desktop, widget above the desktop
- [ ] Workflow passes on GitHub

### Task 5: Matt's check

- [ ] He runs it, presses Win+D twice, opens windows over it, clicks the wallpaper, and plays something fullscreen
