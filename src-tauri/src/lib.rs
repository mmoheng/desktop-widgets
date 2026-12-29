#[cfg(windows)]
mod desktop;
#[cfg_attr(not(windows), allow(dead_code))]
mod layer;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, LogicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const CLOCK_SIZE: (f64, f64) = (220.0, 140.0);
const MARGIN: f64 = 24.0;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            add_tray(app)?;
            let clock = add_clock(app)?;
            clock.show()?;
            #[cfg(windows)]
            desktop::attach(clock.hwnd()?.0 as isize);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Desktop Widgets could not start");
}

fn add_tray(app: &App) -> tauri::Result<()> {
    let quit = MenuItem::with_id(app, "quit", "Quit Desktop Widgets", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Desktop Widgets")
        .menu(&Menu::with_items(app, &[&quit])?)
        .on_menu_event(|app, event| {
            if event.id() == "quit" {
                app.exit(0);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn add_clock(app: &App) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, "clock", WebviewUrl::App("index.html".into()))
        .title("Desktop Widgets Clock")
        .inner_size(CLOCK_SIZE.0, CLOCK_SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    if let Some(monitor) = app.primary_monitor()? {
        let scale = monitor.scale_factor();
        let area = monitor.work_area();
        let origin = area.position.to_logical::<f64>(scale);
        let size = area.size.to_logical::<f64>(scale);
        let left = origin.x + size.width - CLOCK_SIZE.0 - MARGIN;
        window.set_position(LogicalPosition::new(left, origin.y + MARGIN))?;
    }
    Ok(window)
}
