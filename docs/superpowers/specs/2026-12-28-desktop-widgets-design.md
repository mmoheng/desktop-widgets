# Desktop Widgets: design

Status: approved by Matt on December 28, 2026. "Desktop Widgets" is a working name.

## Why

Matt likes that macOS lets him keep apps such as the calendar visible on the desktop. Windows keeps its widgets in a side panel. This app puts Mac-style widgets on the Windows desktop, showing his own data.

Decided by Matt: Google Calendar, and approach 1 below. Everything else here is a proposal for him to approve or correct.

## Goals

- Four widgets on the wallpaper: calendar, clock, weather, PC stats.
- One matching, macOS-inspired look, using original artwork and icons.
- Light enough to leave running all day, including while gaming.
- Set up once; everything returns to its place after a restart.

## Non-goals for version 1

- Creating or editing calendar events.
- Reminders / Google Tasks (needs a full Google sign-in).
- A dock, top menu bar or search. Existing tools cover those.
- CPU temperatures and FPS. These need administrator rights and PC Performance Monitor already shows them.

## Anti-goals

Any of these would make it a failure even if it works:

- It covers or steals focus from other windows.
- It needs administrator rights.
- It leaks the private calendar address.
- It shows old data as though it were current.

## Approaches considered

1. **Small app using the web engine built into Windows (Tauri). Picked by Matt.** Light, good control of the look. Needs more Windows-specific work.
2. Same app with a bundled browser (Electron). Easier to build; larger download and more memory.
3. Rainmeter skin. Quickest; clumsy calendar and less Mac-like.

## What he sees

    +-----------------------------+  +-------------+
    | DECEMBER                    |  |    8:22     |
    |  S  M  T  W  T  F  S        |  |  Mon Dec 28 |
    |        1  2  3  4  5        |  +-------------+
    |  ...                        |  +-------------+
    | 27[28]29 30 31              |  | Weather     |
    |-----------------------------|  | 41  H48 L33 |
    | Today                       |  +-------------+
    | | 9:00  Example event       |  +-------------+
    | | 1:30  Example event       |  | CPU  12%    |
    | Tomorrow                    |  | RAM  46%    |
    | | All day  Example event    |  | GPU   3%    |
    +-----------------------------+  +-------------+

### Look

- Rounded frosted cards in small, medium and large.
- The frosting is a blurred crop of the actual wallpaper. Windows' own frosted effect turns solid when a window is not focused, which would be nearly always here. With an animated wallpaper, cards fall back to a plain translucent fill.
- Follows Windows light and dark mode.

### Behaviour

- Widgets sit above the wallpaper and below every other window. They do not appear in the taskbar or Alt+Tab and never take focus unprompted.
- They remain visible after Show Desktop (Win+D).
- Drag to move, snapping to a grid. Position is remembered per monitor. If a monitor is missing, its widgets move onto the main one.
- Right-click a widget: resize, remove, add widget, settings.
- A tray icon offers add widget, settings, hide all, quit.
- Start with Windows is a setting, on by default, using the normal per-user startup entry.
- Refreshing pauses while a fullscreen game or app is running.

### Widgets

| Widget | Shows | Click |
|---|---|---|
| Calendar | Small: today and next event. Medium: upcoming list. Large: month plus list | Opens Google Calendar in the browser |
| Clock | Time and date, 12-hour, optional analog face | Nothing |
| Weather | Now, high, low; larger sizes add hourly and 5-day | Opens the forecast in the browser |
| PC stats | CPU, memory, GPU load, network | Opens PC Performance Monitor, if he has pointed settings to it |

## Data

- **Calendar:** reads each calendar's "Secret address in iCal format". Several calendars are supported, each with a colour. Handles repeating, moved, cancelled, multi-day and all-day events, and time zones. Checks every 10 minutes and on demand; Google controls how quickly a change appears in that address.
- **Secret address:** entered in the app's settings, stored in Windows Credential Manager, never written to logs or the settings file, and only sent to Google.
- **Weather:** Open-Meteo, no account or key. He types a city. Fahrenheit by default.
- **PC stats:** read from Windows every 2 seconds without administrator rights. A value that cannot be read says "unavailable", never zero.
- **When offline:** keep the last result and show when it was last updated. A rejected calendar address says so plainly and links to settings.

## Building and testing

- New, separate private GitHub repository. Matt's PC Performance Monitor is not changed.
- Follow that project's pattern: every build and automated test runs on a real Windows machine through GitHub Actions, which produces the installer.
- Automated tests cover calendar parsing, time zones, layout and monitor changes, saved settings, and offline behaviour.
- Matt checks by hand: placement behind windows, Win+D, frosted look, restart, multiple monitors, gaming.
- The installer is unsigned, so Windows will show a SmartScreen warning.

## Order of work

1. One clock widget that sits correctly on the desktop and survives Win+D. This is the riskiest part, so it is tried on his PC before anything else is built.
2. Moving, sizes, settings, tray, startup.
3. Calendar.
4. Weather and PC stats.

## Left to the builder

Interface framework, exact spacing and type, file layout, and how the window is attached to the desktop.
