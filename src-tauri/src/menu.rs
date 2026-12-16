use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};

fn show_window(app: &AppHandle, label: &str) {
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn open_url(app: &AppHandle, url: &str) {
    use tauri_plugin_opener::OpenerExt;
    let _ = app.opener().open_url(url, None::<&str>);
}

pub fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        "open-main" => show_window(app, "main"),
        "open-server" => show_window(app, "server"),
        "show-processing" => {
            show_window(app, "main");
            let _ = app.emit_to("main", "main-route", "home");
        }
        "show-server-list" => {
            show_window(app, "main");
            let _ = app.emit_to("main", "main-route", "server");
        }
        "show-ps4" => show_window(app, "ps4"),
        "show-info" => show_window(app, "info"),
        "help-changelog" => open_url(
            app,
            "https://github.com/Gkiokan/ps4-remote-pkg-sender/blob/master/Changelog.md",
        ),
        "help-troubleshoot" => open_url(
            app,
            "https://github.com/Gkiokan/ps4-remote-pkg-sender/blob/master/Troubleshoot.md",
        ),
        "help-github" => open_url(app, "https://github.com/Gkiokan/ps4-remote-pkg-sender"),
        "help-report" => open_url(
            app,
            "https://github.com/Gkiokan/ps4-remote-pkg-sender/issues",
        ),
        "quit" => {
            if let Some(state) = app.try_state::<crate::state::AppState>() {
                let handle = state.server.lock().ok().and_then(|mut g| g.take());
                if let Some(h) = handle {
                    tauri::async_runtime::spawn(async move {
                        h.stop().await;
                    });
                }
            }
            app.exit(0);
        }
        _ => {}
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_main = MenuItem::with_id(
        app,
        "open-main",
        "Open PS4 Remote PKG Installer",
        true,
        None::<&str>,
    )?;
    let open_server = MenuItem::with_id(app, "open-server", "Open Server", true, None::<&str>)?;
    let proc_center = MenuItem::with_id(
        app,
        "show-processing",
        "Show Processing Center",
        true,
        None::<&str>,
    )?;
    let server_list = MenuItem::with_id(
        app,
        "show-server-list",
        "Show Server listed PKGs",
        true,
        None::<&str>,
    )?;
    let ps4_logs = MenuItem::with_id(app, "show-ps4", "PS4 API Logs", true, None::<&str>)?;
    let info = MenuItem::with_id(app, "show-info", "Info", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Application", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let sep4 = PredefinedMenuItem::separator(app)?;
    let items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = vec![
        &open_main,
        &open_server,
        &sep1,
        &proc_center,
        &server_list,
        &sep2,
        &ps4_logs,
        &sep3,
        &info,
        &sep4,
        &quit,
    ];
    let menu = Menu::with_items(app, &items)?;

    let icon = app.default_window_icon().cloned().unwrap_or_else(|| {
        tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))
            .expect("bundled tray icon is valid png")
    });

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .menu(&menu)
        .on_menu_event(|app, event| {
            handle_menu_event(app, event.id().as_ref());
        })
        .build(app)?;
    Ok(())
}

pub fn setup_app_menu(app: &AppHandle) -> tauri::Result<()> {
    let open_main = MenuItem::with_id(
        app,
        "open-main",
        "Open PS4 Remote PKG Installer",
        true,
        None::<&str>,
    )?;
    let open_server = MenuItem::with_id(app, "open-server", "Open Server", true, None::<&str>)?;
    let proc_center = MenuItem::with_id(
        app,
        "show-processing",
        "Show Processing Center",
        true,
        None::<&str>,
    )?;
    let server_list = MenuItem::with_id(
        app,
        "show-server-list",
        "Show Server listed PKGs",
        true,
        None::<&str>,
    )?;
    let ps4_logs = MenuItem::with_id(app, "show-ps4", "PS4 API Logs", true, None::<&str>)?;
    let info = MenuItem::with_id(app, "show-info", "Info", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let sep4 = PredefinedMenuItem::separator(app)?;
    let sep5 = PredefinedMenuItem::separator(app)?;
    let undo = PredefinedMenuItem::undo(app, None)?;
    let redo = PredefinedMenuItem::redo(app, None)?;
    let cut = PredefinedMenuItem::cut(app, None)?;
    let copy = PredefinedMenuItem::copy(app, None)?;
    let paste = PredefinedMenuItem::paste(app, None)?;
    let select_all = PredefinedMenuItem::select_all(app, None)?;
    let help_changelog =
        MenuItem::with_id(app, "help-changelog", "Changelog", true, None::<&str>)?;
    let help_troubleshoot = MenuItem::with_id(
        app,
        "help-troubleshoot",
        "Troubleshooting Guide",
        true,
        None::<&str>,
    )?;
    let help_github = MenuItem::with_id(
        app,
        "help-github",
        "GitHub",
        true,
        None::<&str>,
    )?;
    let help_report = MenuItem::with_id(
        app,
        "help-report",
        "Report an Issue",
        true,
        None::<&str>,
    )?;

    let app_items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = vec![
        &open_main,
        &open_server,
        &sep1,
        &proc_center,
        &server_list,
        &sep2,
        &ps4_logs,
        &sep3,
        &quit,
    ];
    let edit_items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = vec![
        &undo,
        &redo,
        &sep4,
        &cut,
        &copy,
        &paste,
        &select_all,
    ];
    let help_items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = vec![
        &info,
        &sep5,
        &help_changelog,
        &help_troubleshoot,
        &help_github,
        &help_report,
    ];
    let app_menu = Submenu::with_items(app, "Application", true, &app_items)?;
    let edit_menu = Submenu::with_items(app, "Edit", true, &edit_items)?;
    let help_menu = Submenu::with_items(app, "Help", true, &help_items)?;
    let items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = vec![&app_menu, &edit_menu, &help_menu];
    let menu = Menu::with_items(app, &items)?;
    app.set_menu(menu)?;
    Ok(())
}
