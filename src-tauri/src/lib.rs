mod commands;
mod db;
mod models;
mod tray;

use db::Db;
use tauri::{Manager, PhysicalPosition, PhysicalSize, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let mut db_path = app
                .path()
                .app_data_dir()
                .expect("cannot resolve app data dir");
            db_path.push("bianqian.db");
            let db = Db::open(&db_path).expect("failed to open database");

            if let Some(window) = app.get_webview_window("main") {
                if let Ok(Some(state)) = db.get_window_state() {
                    // Get monitor size to validate position
                    if let Some(monitor) = window.primary_monitor().unwrap_or_else(|_| window.current_monitor().unwrap_or(None)) {
                        let monitor_size = monitor.size();
                        let monitor_pos = monitor.position();
                        
                        let mut x = state.x.unwrap_or(100);
                        let mut y = state.y.unwrap_or(100);
                        let w = state.w.unwrap_or(360) as u32;
                        let h = state.h.unwrap_or(480) as u32;

                        // Ensure window is on-screen
                        let max_x = monitor_pos.x + monitor_size.width as i32 - 100;
                        let max_y = monitor_pos.y + monitor_size.height as i32 - 100;
                        x = x.clamp(monitor_pos.x, max_x);
                        y = y.clamp(monitor_pos.y, max_y);

                        let _ = window.set_size(PhysicalSize::new(w, h));
                        let _ = window.set_position(PhysicalPosition::new(x, y));
                    }
                    if state.always_on_top {
                        let _ = window.set_always_on_top(true);
                    }
                }
            }

            app.manage(db);
            tray::build_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                let _ = window.hide();
                api.prevent_close();
            }
            WindowEvent::Moved(pos) => {
                if let Some(db) = window.app_handle().try_state::<Db>() {
                    let _ = db.save_window_state(Some(pos.x), Some(pos.y), None, None);
                }
                if let Some(db) = window.app_handle().try_state::<Db>() {
                    if let Ok(size) = window.outer_size() {
                        let _ = db.save_window_state(
                            Some(pos.x),
                            Some(pos.y),
                            Some(size.width as i32),
                            Some(size.height as i32),
                        );
                    }
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(db) = window.app_handle().try_state::<Db>() {
                    if let Ok(pos) = window.outer_position() {
                        let _ = db.save_window_state(
                            Some(pos.x),
                            Some(pos.y),
                            Some(size.width as i32),
                            Some(size.height as i32),
                        );
                    }
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_tasks,
            commands::list_deleted_tasks,
            commands::create_task,
            commands::update_task_content,
            commands::update_task_detail,
            commands::update_task_source,
            commands::update_task_urgency,
            commands::toggle_task,
            commands::delete_task,
            commands::restore_task,
            commands::permanently_delete_task,
            commands::set_always_on_top,
            commands::get_always_on_top,
            commands::minimize_window,
            commands::hide_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
