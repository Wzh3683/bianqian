use crate::db::Db;
use crate::models::{validate_urgency, Task};
use tauri::{Manager, State};

#[tauri::command]
pub fn list_tasks(db: State<'_, Db>, completed: bool) -> Result<Vec<Task>, String> {
    db.list_tasks(completed).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_deleted_tasks(db: State<'_, Db>) -> Result<Vec<Task>, String> {
    db.list_deleted_tasks().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_task(
    db: State<'_, Db>,
    content: String,
    urgency: String,
    source: String,
    detail: String,
) -> Result<Task, String> {
    let content = content.trim();
    if content.is_empty() {
        return Err("content cannot be empty".into());
    }
    validate_urgency(&urgency)?;
    db.create_task(content, &urgency, source.trim(), detail.trim())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task_content(
    db: State<'_, Db>,
    id: i64,
    content: String,
) -> Result<(), String> {
    let content = content.trim();
    if content.is_empty() {
        return Err("content cannot be empty".into());
    }
    db.update_content(id, content).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task_detail(
    db: State<'_, Db>,
    id: i64,
    detail: String,
) -> Result<(), String> {
    db.update_detail(id, detail.trim())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task_source(
    db: State<'_, Db>,
    id: i64,
    source: String,
) -> Result<(), String> {
    db.update_source(id, source.trim())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task_urgency(
    db: State<'_, Db>,
    id: i64,
    urgency: String,
) -> Result<(), String> {
    validate_urgency(&urgency)?;
    db.update_urgency(id, &urgency).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_task(
    db: State<'_, Db>,
    id: i64,
    completed: bool,
) -> Result<Task, String> {
    db.set_completed(id, completed).map_err(|e| e.to_string())?;
    db.get_task(id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "task not found".into())
}

/// soft-delete
#[tauri::command]
pub fn delete_task(db: State<'_, Db>, id: i64) -> Result<(), String> {
    db.delete_task(id).map_err(|e| e.to_string())
}

/// restore soft-deleted task
#[tauri::command]
pub fn restore_task(db: State<'_, Db>, id: i64) -> Result<Task, String> {
    db.restore_task(id).map_err(|e| e.to_string())
}

/// permanently delete
#[tauri::command]
pub fn permanently_delete_task(db: State<'_, Db>, id: i64) -> Result<(), String> {
    db.permanently_delete_task(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_always_on_top(
    app: tauri::AppHandle,
    db: State<'_, Db>,
    pinned: bool,
) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.set_always_on_top(pinned).map_err(|e| e.to_string())?;
    }
    db.save_always_on_top(pinned).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_always_on_top(db: State<'_, Db>) -> Result<bool, String> {
    Ok(db
        .get_window_state()
        .map_err(|e| e.to_string())?
        .map(|s| s.always_on_top)
        .unwrap_or(false))
}

#[tauri::command]
pub fn minimize_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn hide_to_tray(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}
