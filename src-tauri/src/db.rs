use crate::models::{now_ms, Task};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Db(pub Mutex<Connection>);

impl Db {
    pub fn open(path: &PathBuf) -> rusqlite::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS tasks (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                content      TEXT    NOT NULL,
                urgency      TEXT    NOT NULL CHECK(urgency IN ('high','medium','low')),
                source       TEXT    NOT NULL DEFAULT '',
                detail       TEXT    NOT NULL DEFAULT '',
                completed    INTEGER NOT NULL DEFAULT 0,
                deleted      INTEGER NOT NULL DEFAULT 0,
                created_at   INTEGER NOT NULL,
                completed_at INTEGER,
                deleted_at   INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_tasks_completed ON tasks(completed);
            CREATE TABLE IF NOT EXISTS window_state (
                id INTEGER PRIMARY KEY CHECK(id=1),
                x INTEGER, y INTEGER, w INTEGER, h INTEGER,
                always_on_top INTEGER DEFAULT 0
            );
            ",
        )?;
        // migrate existing tables: add columns if missing
        for col in &["source", "detail"] {
            conn.execute(
                &format!(
                    "ALTER TABLE tasks ADD COLUMN {} TEXT NOT NULL DEFAULT ''",
                    col
                ),
                [],
            )
            .ok();
        }
        conn.execute(
            "ALTER TABLE tasks ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .ok();
        conn.execute(
            "ALTER TABLE tasks ADD COLUMN deleted_at INTEGER",
            [],
        )
        .ok();
        // create index on deleted column (must be after ALTER TABLE migrations)
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_tasks_deleted ON tasks(deleted)",
            [],
        )
        .ok();
        Ok(Self(Mutex::new(conn)))
    }

    fn row_to_task(r: &rusqlite::Row) -> rusqlite::Result<Task> {
        Ok(Task {
            id: r.get(0)?,
            content: r.get(1)?,
            urgency: r.get(2)?,
            source: r.get::<_, String>(3).unwrap_or_default(),
            detail: r.get::<_, String>(4).unwrap_or_default(),
            completed: r.get::<_, i64>(5)? != 0,
            deleted: r.get::<_, i64>(6).unwrap_or(0) != 0,
            created_at: r.get(7)?,
            completed_at: r.get(8)?,
            deleted_at: r.get(9)?,
        })
    }

    const TASK_COLS: &'static str =
        "id, content, urgency, source, detail, completed, deleted, created_at, completed_at, deleted_at";

    pub fn list_tasks(&self, completed: bool) -> rusqlite::Result<Vec<Task>> {
        let conn = self.0.lock().unwrap();
        let sql = if completed {
            &format!(
                "SELECT {} FROM tasks WHERE completed = 1 AND deleted = 0 ORDER BY completed_at DESC",
                Self::TASK_COLS
            )
        } else {
            &format!(
                "SELECT {} FROM tasks WHERE completed = 0 AND deleted = 0 ORDER BY CASE urgency WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END, created_at ASC",
                Self::TASK_COLS
            )
        };
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map([], |r| Self::row_to_task(r))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn list_deleted_tasks(&self) -> rusqlite::Result<Vec<Task>> {
        let conn = self.0.lock().unwrap();
        let sql = format!(
            "SELECT {} FROM tasks WHERE deleted = 1 ORDER BY deleted_at DESC",
            Self::TASK_COLS
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map([], |r| Self::row_to_task(r))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn get_task(&self, id: i64) -> rusqlite::Result<Option<Task>> {
        let conn = self.0.lock().unwrap();
        let sql = format!(
            "SELECT {} FROM tasks WHERE id = ?1",
            Self::TASK_COLS
        );
        conn.query_row(&sql, params![id], |r| Self::row_to_task(r))
            .optional()
    }

    pub fn create_task(
        &self,
        content: &str,
        urgency: &str,
        source: &str,
        detail: &str,
    ) -> rusqlite::Result<Task> {
        let now = now_ms();
        let conn = self.0.lock().unwrap();
        conn.execute(
            "INSERT INTO tasks (content, urgency, source, detail, completed, deleted, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, 0, ?5)",
            params![content, urgency, source, detail, now],
        )?;
        let id = conn.last_insert_rowid();
        Ok(Task {
            id,
            content: content.to_string(),
            urgency: urgency.to_string(),
            source: source.to_string(),
            detail: detail.to_string(),
            completed: false,
            deleted: false,
            created_at: now,
            completed_at: None,
            deleted_at: None,
        })
    }

    pub fn update_content(&self, id: i64, content: &str) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET content = ?1 WHERE id = ?2",
            params![content, id],
        )?;
        Ok(())
    }

    pub fn update_detail(&self, id: i64, detail: &str) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET detail = ?1 WHERE id = ?2",
            params![detail, id],
        )?;
        Ok(())
    }

    pub fn update_source(&self, id: i64, source: &str) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET source = ?1 WHERE id = ?2",
            params![source, id],
        )?;
        Ok(())
    }

    pub fn update_urgency(&self, id: i64, urgency: &str) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET urgency = ?1 WHERE id = ?2",
            params![urgency, id],
        )?;
        Ok(())
    }

    pub fn set_completed(&self, id: i64, completed: bool) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        if completed {
            conn.execute(
                "UPDATE tasks SET completed = 1, completed_at = ?1 WHERE id = ?2",
                params![now_ms(), id],
            )?;
        } else {
            conn.execute(
                "UPDATE tasks SET completed = 0, completed_at = NULL WHERE id = ?1",
                params![id],
            )?;
        }
        Ok(())
    }

    /// soft-delete: mark as deleted, record timestamp
    pub fn delete_task(&self, id: i64) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET deleted = 1, deleted_at = ?1 WHERE id = ?2",
            params![now_ms(), id],
        )?;
        Ok(())
    }

    /// restore a soft-deleted task
    pub fn restore_task(&self, id: i64) -> rusqlite::Result<Task> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET deleted = 0, deleted_at = NULL WHERE id = ?1",
            params![id],
        )?;
        drop(conn);
        self.get_task(id)
            .map(|o| o.expect("task must exist after restore"))
    }

    /// permanently remove a task from the database
    pub fn permanently_delete_task(&self, id: i64) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_window_state(&self) -> rusqlite::Result<Option<WindowState>> {
        let conn = self.0.lock().unwrap();
        conn.query_row(
            "SELECT x, y, w, h, always_on_top FROM window_state WHERE id = 1",
            [],
            |r| {
                Ok(WindowState {
                    x: r.get(0)?,
                    y: r.get(1)?,
                    w: r.get(2)?,
                    h: r.get(3)?,
                    always_on_top: r.get::<_, i64>(4)? != 0,
                })
            },
        )
        .optional()
    }

    pub fn save_window_state(
        &self,
        x: Option<i32>,
        y: Option<i32>,
        w: Option<i32>,
        h: Option<i32>,
    ) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        let existing = conn
            .query_row(
                "SELECT always_on_top FROM window_state WHERE id = 1",
                [],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .unwrap_or(0);
        conn.execute(
            "INSERT INTO window_state (id, x, y, w, h, always_on_top)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET x=excluded.x, y=excluded.y, w=excluded.w, h=excluded.h",
            params![x, y, w, h, existing],
        )?;
        Ok(())
    }

    pub fn save_always_on_top(&self, on: bool) -> rusqlite::Result<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "INSERT INTO window_state (id, always_on_top) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET always_on_top = excluded.always_on_top",
            params![on as i64],
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct WindowState {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub w: Option<i32>,
    pub h: Option<i32>,
    pub always_on_top: bool,
}
