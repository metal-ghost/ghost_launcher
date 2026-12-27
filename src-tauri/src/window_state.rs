//! Restore window placement before the first show, and persist the last normal
//! rectangle in the portable configuration.
use serde::{Deserialize, Serialize};
use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};
use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewWindow, WindowEvent};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Placement {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
}
struct TrackedPlacement {
    normal: Placement,
    revision: u64,
}
struct NormalPlacement(Arc<Mutex<TrackedPlacement>>);

fn load() -> Option<Placement> {
    serde_json::from_value(super::config::load_window(&super::base()).ok()??).ok()
}

fn save(state: Placement) {
    if let Ok(serde_json::Value::Object(data)) = serde_json::to_value(state) {
        let _ = super::config::save_window(&super::base(), data);
    }
}

fn current(window: &WebviewWindow, maximized: bool) -> Option<Placement> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    Some(Placement {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized,
    })
}

#[tauri::command]
pub(crate) async fn dock_window(window: WebviewWindow, edge: String) -> Result<(), String> {
    if !matches!(edge.as_str(), "left" | "right" | "top" | "bottom") {
        return Err("Invalid desktop edge".into());
    }
    let monitor = window.current_monitor().map_err(|e| e.to_string())?
        .ok_or("Current monitor unavailable")?;
    let area = monitor.work_area();
    if window.is_maximized().map_err(|e| e.to_string())? {
        window.unmaximize().map_err(|e| e.to_string())?;
    }
    let placement = current(&window, false).ok_or("Window geometry unavailable")?;
    let width = placement.width.min(area.size.width);
    let height = placement.height.min(area.size.height);
    let right = area.position.x.saturating_add((area.size.width - width) as i32);
    let bottom = area.position.y.saturating_add((area.size.height - height) as i32);
    let x = match edge.as_str() {
        "left" => area.position.x,
        "right" => right,
        _ => placement.x.clamp(area.position.x, right),
    };
    let y = match edge.as_str() {
        "top" => area.position.y,
        "bottom" => bottom,
        _ => placement.y.clamp(area.position.y, bottom),
    };
    if width != placement.width || height != placement.height {
        window.set_size(PhysicalSize::new(width, height)).map_err(|e| e.to_string())?;
    }
    window.set_position(PhysicalPosition::new(x, y)).map_err(|e| e.to_string())
}
pub(crate) fn persist_current(window: &WebviewWindow) {
    let maximized = window.is_maximized().unwrap_or(false);
    let placement = if !maximized && !window.is_minimized().unwrap_or(false) {
        current(window, false)
    } else {
        None
    };
    let Some(state) = window.try_state::<NormalPlacement>() else {
        if let Some(placement) = placement {
            save(placement);
        }
        return;
    };
    if let Ok(mut tracked) = state.inner().0.lock() {
        tracked.revision += 1;
        if let Some(placement) = placement {
            tracked.normal = placement;
        }
        save(Placement {
            maximized,
            ..tracked.normal
        });
    };
}

fn visible_on_monitor(window: &WebviewWindow, geometry: &Placement) -> bool {
    if !(700..=12000).contains(&geometry.width) || !(450..=9000).contains(&geometry.height) {
        return false;
    }
    // Require a substantial visible region, even after a monitor is unplugged.
    let Ok(monitors) = window.available_monitors() else {
        return false;
    };
    monitors.iter().any(|monitor| {
        let p = monitor.position();
        let s = monitor.size();
        let left = (geometry.x as i64).max(p.x as i64);
        let top = (geometry.y as i64).max(p.y as i64);
        let right = (geometry.x as i64 + geometry.width as i64).min(p.x as i64 + s.width as i64);
        let bottom = (geometry.y as i64 + geometry.height as i64).min(p.y as i64 + s.height as i64);
        right - left >= 160 && bottom - top >= 100
    })
}

pub(crate) fn install(app: &mut tauri::App) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    let saved = load();
    let valid = saved.filter(|p| visible_on_monitor(&window, p));
    if let Some(p) = valid {
        // Restore the normal rectangle first. Maximized windows keep their
        // previous non-maximized rectangle for subsequent Restore operations.
        window.set_size(PhysicalSize::new(p.width, p.height))?;
        window.set_position(PhysicalPosition::new(p.x, p.y))?;
        if p.maximized {
            window.maximize()?;
        }
    } else {
        // Corrupt/outdated placement or unplugged display: use a safe position.
        window.center()?;
    }

    let initial = valid
        .or_else(|| current(&window, false))
        .unwrap_or(Placement {
            x: 100,
            y: 100,
            width: 1150,
            height: 760,
            maximized: false,
        });
    let normal = Arc::new(Mutex::new(TrackedPlacement {
        normal: Placement {
            maximized: false,
            ..initial
        },
        revision: 0,
    }));
    app.manage(NormalPlacement(normal.clone()));
    // One debounce worker, rather than a new thread for every pixel moved.
    let (sender, receiver) = mpsc::channel::<u64>();
    let tracked = normal.clone();
    thread::spawn(move || {
        let mut pending = None;
        loop {
            match receiver.recv_timeout(Duration::from_millis(750)) {
                Ok(revision) => pending = Some(revision),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(revision) = pending.take() {
                        if let Ok(placement) = tracked.lock() {
                            if placement.revision == revision {
                                save(placement.normal);
                            }
                        }
                    }
                }
            }
        }
    });
    let event_window = window.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            if event_window.is_maximized().unwrap_or(false)
                || event_window.is_minimized().unwrap_or(false)
            {
                return;
            }
            if let Some(p) = current(&event_window, false) {
                if let Ok(mut guard) = normal.lock() {
                    guard.normal = p;
                    guard.revision += 1;
                    let _ = sender.send(guard.revision);
                }
            }
        }
        WindowEvent::CloseRequested { .. } => {
            persist_current(&event_window);
        }
        _ => {}
    });
    // Tray setup decides whether to show the window.
    Ok(())
}
