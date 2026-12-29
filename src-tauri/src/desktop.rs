//! Keeps a widget window on the desktop: behind every app, but still visible after Show Desktop.

use std::ptr::null_mut;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetClassNameW, GetForegroundWindow, GetMessageW, GetTopWindow, GetWindow,
    GetWindowLongPtrW, GetWindowTextLengthW, IsIconic, IsWindowVisible, KillTimer, SetTimer,
    SetWindowLongPtrW, SetWindowPos, EVENT_SYSTEM_FOREGROUND, GWL_EXSTYLE, GW_HWNDNEXT,
    HWND_BOTTOM, HWND_NOTOPMOST, MSG, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    WINEVENT_OUTOFCONTEXT, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::layer::{decide, Foreground, Kind, Layer};

static WIDGET: AtomicIsize = AtomicIsize::new(0);

/// The shell can raise the desktop shortly after the focus event, so look again.
const RECHECK_MS: [u32; 2] = [100, 400];

pub fn attach(hwnd: isize) {
    WIDGET.store(hwnd, Ordering::Relaxed);
    let widget = hwnd as HWND;
    keep_off_alt_tab(widget);
    place(widget, Layer::Bottom);
    std::thread::spawn(watch_foreground);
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
fn watch_foreground() {
    unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        update();
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn on_foreground(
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

fn update() {
    let widget = WIDGET.load(Ordering::Relaxed) as HWND;
    keep_off_alt_tab(widget);
    if let Some(layer) = decide(foreground(widget), &stack(widget)) {
        if layer == Layer::AboveDesktop { experiment(widget); } else { place(widget, layer); }
    }
}

fn place(widget: HWND, layer: Layer) {
    let after = match layer {
        Layer::Bottom => HWND_BOTTOM,
        // Windows ignores HWND_TOPMOST and HWND_TOP here while the desktop is raised. This one
        // works, and never leaves the widget always-on-top.
        Layer::AboveDesktop => HWND_NOTOPMOST,
    };
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
    unsafe { SetWindowPos(widget, after, 0, 0, 0, 0, flags) };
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
    let mut kinds = Vec::new();
    let mut hwnd = unsafe { GetTopWindow(null_mut()) };
    while !hwnd.is_null() {
        if hwnd != widget {
            kinds.push(classify(hwnd));
        }
        hwnd = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
    }
    kinds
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

fn above(widget: HWND) -> bool {
    let mut hwnd = unsafe { GetTopWindow(null_mut()) };
    while !hwnd.is_null() {
        if hwnd == widget { return true; }
        if classify(hwnd) == Kind::Desktop { return false; }
        hwnd = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
    }
    false
}

fn experiment(widget: HWND) {
    use std::io::Write;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let Ok(path) = std::env::var("DESKTOP_WIDGETS_TRACE") else { return };
    let n: u32 = std::fs::read_to_string(format!("{path}.n")).unwrap_or_default().trim().parse().unwrap_or(0);
    let before = above(widget);
    let sync = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let pos = |after: HWND, flags: u32| unsafe { SetWindowPos(widget, after, 0, 0, 0, 0, flags); };
    let find = |wanted: &dyn Fn(HWND) -> bool| unsafe {
        let mut h = GetTopWindow(null_mut());
        while !h.is_null() && !wanted(h) { h = GetWindow(h, GW_HWNDNEXT); }
        h
    };
    let is_top = |h: HWND| unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0 };
    let desktop = find(&|h| classify(h) == Kind::Desktop);
    if !before {
        match n {
            1 => pos(HWND_NOTOPMOST, sync),
            2 => pos(HWND_TOPMOST, sync),
            3 => { pos(HWND_TOPMOST, sync); pos(HWND_NOTOPMOST, sync); }
            4 => pos(find(&|h| class_name(h) == "Shell_TrayWnd"), sync),
            5 => { pos(find(&|h| class_name(h) == "Shell_TrayWnd"), sync); pos(HWND_NOTOPMOST, sync); }
            6 => unsafe {
                let mut h = GetWindow(desktop, GW_HWNDPREV);
                while !h.is_null() && !is_top(h) { h = GetWindow(h, GW_HWNDPREV); }
                pos(h, sync); pos(HWND_NOTOPMOST, sync);
            },
            7 => { pos(GetTopWindowSafe(), sync); pos(HWND_NOTOPMOST, sync); }
            8 => unsafe { ShowWindow(widget, SW_HIDE); ShowWindow(widget, SW_SHOWNOACTIVATE); pos(HWND_TOPMOST, sync); },
            9 => pos(HWND_TOPMOST, sync | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING),
            10 => unsafe { SetWindowLongPtrW(widget, GWLP_HWNDPARENT, desktop as isize); pos(HWND_TOP, sync); },
            _ => {}
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(20));
    let style = unsafe { GetWindowLongPtrW(widget, GWL_EXSTYLE) };
    let owner = unsafe { GetWindow(widget, GW_OWNER) };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "style S{n}: before={before} after={} ex=0x{style:X} desktop_top={} owner={}", above(widget), is_top(desktop), class_name(owner));
    }
}
#[allow(non_snake_case)]
fn GetTopWindowSafe() -> HWND { unsafe { GetTopWindow(null_mut()) } }
