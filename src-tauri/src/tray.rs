use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};

fn flag(name: &str) -> bool {
    crate::config::behavior_flag(crate::base(),name)
}
pub(crate) fn restore(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
#[tauri::command]
pub fn minimize_launcher(app: AppHandle) -> Result<(), String> {
    let w = app.get_webview_window("main").ok_or("Window unavailable")?;
    (if flag("minimizeToTray") { w.hide() } else { w.minimize() }).map_err(|e| e.to_string())
}
pub fn install(app: &mut tauri::App) -> tauri::Result<()> {
    let menu = Menu::new(app)?;
    for (id, label) in [("open","Open Launcher"),("library","Library"),("games","Games"),("settings","Settings"),("refresh","Refresh Library"),("exit","Exit")] {
        let item = MenuItem::with_id(app,id,label,true,None::<&str>)?;
        menu.append(&item)?;
    }
    let mut builder = TrayIconBuilder::with_id("ghost-launcher").tooltip("ghost_launcher").menu(&menu).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() { builder = builder.icon(icon.clone()); }
    builder.on_menu_event(|app,event| match event.id().as_ref() {
        "exit" => {
            if let Some(w) = app.get_webview_window("main") { crate::window_state::persist_current(&w); }
            app.exit(0);
        },
        "open" => restore(app),
        id => {
            restore(app);
            let page = match id {"library"=>"Library","games"=>"Games","settings"=>"Settings","refresh"=>"Refresh Library",_=>return};
            let _ = app.emit("tray-action",page);
        }
    }).on_tray_icon_event(|tray,event| {
        if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = event { restore(tray.app_handle()); }
    }).build(app)?;
    if let Some(w) = app.get_webview_window("main") {
        let window = w.clone();
        w.on_window_event(move |event| match event {
            WindowEvent::CloseRequested { api, .. } if flag("closeToTray") => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Resized(_) if window.is_minimized().unwrap_or(false) && flag("minimizeToTray") => {
                let _ = window.hide();
            }
            WindowEvent::Destroyed => window.app_handle().exit(0),
            _ => {}
        });
        if flag("startMinimized") && flag("minimizeToTray") { w.hide()?; }
        else if flag("startMinimized") { w.show()?; w.minimize()?; }
        else { w.show()?; }
    }
    Ok(())
}
