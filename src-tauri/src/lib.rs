mod commands;
mod device;
mod menu;
mod state;

use tauri::Manager;

fn create_windows(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let main = tauri::WebviewWindowBuilder::new(
        app,
        "main",
        tauri::WebviewUrl::App("index.html#/home".into()),
    )
    .title("PS4 Remote PKG Sender V2")
    .inner_size(1300.0, 800.0)
    .min_inner_size(600.0, 600.0)
    .decorations(false)
    .build()?;
    let _ = main;

    let _server = tauri::WebviewWindowBuilder::new(
        app,
        "server",
        tauri::WebviewUrl::App("index.html#/app/server".into()),
    )
    .title("Server")
    .inner_size(800.0, 500.0)
    .visible(false)
    .build()?;

    let _info = tauri::WebviewWindowBuilder::new(
        app,
        "info",
        tauri::WebviewUrl::App("index.html#/info".into()),
    )
    .title("Info")
    .inner_size(500.0, 600.0)
    .visible(false)
    .build()?;

    let _ps4 = tauri::WebviewWindowBuilder::new(
        app,
        "ps4",
        tauri::WebviewUrl::App("index.html#/ps4".into()),
    )
    .title("PS4")
    .inner_size(800.0, 800.0)
    .visible(false)
    .build()?;

    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::config_load,
            commands::config_save,
            commands::scan_library,
            commands::create_item_from_dragged_file,
            commands::create_item_from_url,
            commands::expand_dropped_paths,
            commands::get_item_sfo,
            commands::list_network_interfaces,
            commands::get_file_size,
            commands::platform_info,
            commands::server_start,
            commands::server_stop,
            commands::server_restart,
            commands::server_status,
            commands::server_set_base_files,
            commands::server_set_dragged_files,
            commands::server_refresh_lists,
            commands::server_add_dragged_paths,
            commands::check_heartbeat,
            commands::queue_get_state,
            commands::queue_add,
            commands::queue_remove,
            commands::queue_start,
            commands::queue_pause,
            commands::queue_stop,
            commands::queue_resume,
            commands::queue_unregister,
            commands::queue_is_installed,
            commands::queue_find,
            commands::queue_fetch_task_info,
            commands::queue_reset_all,
            commands::queue_reset_installed,
            commands::queue_clear_finished,
            commands::queue_set_scanner,
            commands::queue_scanner_next,
            commands::ps4_check,
            commands::ps4_is_installed,
            commands::ps5_check,
            commands::ps5_install,
            commands::goldhen_check,
            commands::goldhen_install,
            commands::hb_store_list,
            commands::check_latest_release,
            commands::tracking_config,
            commands::select_directory,
            commands::open_external,
            commands::open_download_window,
            commands::download_direct,
            commands::notify,
            commands::window_control,
            commands::show_window,
            commands::quit_app,
            commands::ps4_log,
        ])
        .setup(|app| {
            create_windows(app)?;
            let handle = app.handle().clone();
            state::setup_state(&handle)?;
            if let Err(e) = menu::setup_app_menu(&handle) {
                eprintln!("failed to setup app menu: {e}");
            }
            if let Err(e) = menu::setup_tray(&handle) {
                eprintln!("failed to setup tray: {e}");
            }
            use tauri_plugin_notification::NotificationExt;
            let _ = handle
                .notification()
                .builder()
                .title("PS4 Remote PKG Sender")
                .body("Welcome to PS4 Remote PKG Installer. Start your Remote Package Installer App on your PS4 and add your PKG files here. Have fun.")
                .show();
            Ok(())
        })
        .on_menu_event(|app, event| {
            menu::handle_menu_event(app, event.id().as_ref());
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let label = window.label();
                if matches!(label, "main" | "server" | "info" | "ps4") {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            {
                if let tauri::RunEvent::Reopen { .. } = event {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = (app, event);
            }
        });
}
