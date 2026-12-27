use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

#[tauri::command]
pub(crate) async fn control_top_bar(window: WebviewWindow, action: String) -> Result<(), String> {
    match (window.label(), action.as_str()) {
        ("main", "open") | ("top-bar", "collapse" | "close" | "Library" | "Games" | "Websites" | "Windows Tools") => {}
        _ => return Err("Invalid top bar action".into()),
    }
    update(window.app_handle(), &action).map_err(|error| error.to_string())
}

fn update(app: &AppHandle, action: &str) -> tauri::Result<()> {
    let Some(main) = app.get_webview_window("main") else {
        return Ok(());
    };
    let Some(bar) = app.get_webview_window("top-bar") else {
        return Ok(());
    };

    match action {
        "open" => {
            if let Some(monitor) = main.current_monitor()?.or(main.primary_monitor()?) {
                let area = monitor.work_area();
                let scale = monitor.scale_factor();
                let width = ((570.0 * scale).round() as u32).min(area.size.width);
                bar.set_size(PhysicalSize::new(width, (52.0 * scale).round() as u32))?;
                bar.set_position(PhysicalPosition::new(
                    area.position.x + ((area.size.width - width) / 2) as i32,
                    area.position.y + (7.0 * scale).round() as i32,
                ))?;
            }
            bar.show()?;
            main.hide()?;
            bar.set_focus()
        }
        "collapse" => {
            main.hide()?;
            bar.set_focus()
        }
        "close" => {
            main.show()?;
            main.unminimize()?;
            bar.hide()?;
            main.set_focus()
        }
        page => {
            app.emit_to("main", "tray-action", page)?;
            main.show()?;
            main.unminimize()?;
            main.set_focus()
        }
    }
}
