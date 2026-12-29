//! Keeps a widget window on the desktop: behind every app, but still visible after Show Desktop.

use std::ptr::null_mut;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetClassNameW, GetForegroundWindow, GetMessageW, GetTopWindow, GetWindow,
    GetWindowLongPtrW, GetWindowTextLengthW, IsIconic, IsWindowVisible, KillTimer, SetTimer,
    SetWindowLongPtrW, SetWindowPos, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_MINIMIZESTART, GWL_EXSTYLE, GW_HWNDNEXT,
    HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST, MSG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    WINEVENT_OUTOFCONTEXT, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::layer::{decide, Foreground, Kind, Layer};

static WIDGET: AtomicIsize = AtomicIsize::new(0);

/// The shell can raise the desktop shortly after the focus event, so look again.
const RECHECK_MS: [u32; 2] = [100, 400];

/// Safety net for desktop changes that send no event. Only does work while the desktop has focus.
const DESKTOP_CHECK_MS: u32 = 1000;

pub fn attach(hwnd: isize) {
    WIDGET.store(hwnd, Ordering::Relaxed);
    let widget = hwnd as HWND;
    keep_off_alt_tab(widget);
    place(widget, Layer::Bottom);
    std::thread::spawn(watch_desktop);
}

/// The window library rewrites these styles whenever it shows or changes the window, so this
/// must run after the window is shown and is repeated on every update.
fn keep_off_alt_tab(widget: HWND) {
    unsafe {
        let current = GetWindowLongPtrW(widget, GWL_EXSTYLE);
        let wanted = (current | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize) & !(WS_EX_APPWINDOW as isize);
        if wanted != current {
            SetWindowLongPtrW(widget, GWL_EXSTYLE, wanted);
        }
    }
}

/// Focus events are delivered to the thread that asked for them, which must run a message loop.
fn watch_desktop() {
    unsafe {
        // Minimize events matter because Show Desktop does not move focus if the desktop already has it.
        for (first, last) in [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        ] {
            SetWinEventHook(first, last, null_mut(), Some(on_change), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        SetTimer(null_mut(), 0, DESKTOP_CHECK_MS, Some(on_desktop_check));
        update();
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn on_change(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    update();
    for delay in RECHECK_MS {
        SetTimer(null_mut(), 0, delay, Some(on_recheck));
    }
}

unsafe extern "system" fn on_recheck(_hwnd: HWND, _message: u32, id: usize, _time: u32) {
    KillTimer(null_mut(), id);
    update();
}

unsafe extern "system" fn on_desktop_check(_hwnd: HWND, _message: u32, _id: usize, _time: u32) {
    if foreground(WIDGET.load(Ordering::Relaxed) as HWND) == Foreground::Desktop {
        update();
    }
}

fn update() {
    let widget = WIDGET.load(Ordering::Relaxed) as HWND;
    keep_off_alt_tab(widget);
    if let Some(layer) = decide(foreground(widget), &stack(widget)) {
        place(widget, layer);
    }
}

fn place(widget: HWND, layer: Layer) {
    match layer {
        Layer::Bottom => move_to(widget, HWND_BOTTOM),
        Layer::AboveDesktop if is_above_desktop(widget) => {}
        Layer::AboveDesktop => {
            // While the desktop is raised, Windows ignores either request on its own. Together they
            // work, and the widget does not stay always-on-top. Verified by scripts/smoke-test.ps1.
            move_to(widget, HWND_TOPMOST);
            move_to(widget, HWND_NOTOPMOST);
        }
    }
}

fn move_to(widget: HWND, after: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    unsafe { SetWindowPos(widget, after, 0, 0, 0, 0, flags) };
}

fn is_above_desktop(widget: HWND) -> bool {
    let first = windows().find(|hwnd| *hwnd == widget || classify(*hwnd) == Kind::Desktop);
    first == Some(widget)
}

fn foreground(widget: HWND) -> Foreground {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() || hwnd == widget {
        return Foreground::Shell;
    }
    match class_name(hwnd).as_str() {
        "Progman" | "WorkerW" => Foreground::Desktop,
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow"
        | "XamlExplorerHostIslandWindow" => Foreground::Shell,
        _ => Foreground::App,
    }
}

fn stack(widget: HWND) -> Vec<Kind> {
    windows().filter(|hwnd| *hwnd != widget).map(classify).collect()
}

/// Every top-level window, topmost first.
fn windows() -> impl Iterator<Item = HWND> {
    let some = |hwnd: HWND| (!hwnd.is_null()).then_some(hwnd);
    let top = unsafe { GetTopWindow(null_mut()) };
    std::iter::successors(some(top), move |hwnd| some(unsafe { GetWindow(*hwnd, GW_HWNDNEXT) }))
}

fn classify(hwnd: HWND) -> Kind {
    unsafe {
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || is_cloaked(hwnd) {
            return Kind::Ignored;
        }
        if matches!(class_name(hwnd).as_str(), "Progman" | "WorkerW") {
            return Kind::Desktop;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 || GetWindowTextLengthW(hwnd) == 0 {
            return Kind::Ignored;
        }
    }
    Kind::App
}

/// Store apps and windows on other virtual desktops report as visible but are cloaked.
unsafe fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    let result = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
    result == 0 && cloaked != 0
}

fn class_name(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}
