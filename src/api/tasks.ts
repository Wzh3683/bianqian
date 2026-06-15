import { invoke } from "@tauri-apps/api/core";

export type Urgency = "high" | "medium" | "low";

export interface Task {
  id: number;
  content: string;
  urgency: Urgency;
  source: string;
  detail: string;
  completed: boolean;
  deleted: boolean;
  created_at: number;
  completed_at: number | null;
  deleted_at: number | null;
}

export const api = {
  listTasks: (completed: boolean) =>
    invoke<Task[]>("list_tasks", { completed }),

  listDeletedTasks: () => invoke<Task[]>("list_deleted_tasks"),

  createTask: (
    content: string,
    urgency: Urgency,
    source: string,
    detail: string,
  ) => invoke<Task>("create_task", { content, urgency, source, detail }),

  updateTaskContent: (id: number, content: string) =>
    invoke<void>("update_task_content", { id, content }),

  updateTaskDetail: (id: number, detail: string) =>
    invoke<void>("update_task_detail", { id, detail }),

  updateTaskSource: (id: number, source: string) =>
    invoke<void>("update_task_source", { id, source }),

  updateTaskUrgency: (id: number, urgency: Urgency) =>
    invoke<void>("update_task_urgency", { id, urgency }),

  toggleTask: (id: number, completed: boolean) =>
    invoke<Task>("toggle_task", { id, completed }),

  deleteTask: (id: number) => invoke<void>("delete_task", { id }),

  restoreTask: (id: number) => invoke<Task>("restore_task", { id }),

  permanentlyDeleteTask: (id: number) =>
    invoke<void>("permanently_delete_task", { id }),

  setAlwaysOnTop: (pinned: boolean) =>
    invoke<void>("set_always_on_top", { pinned }),

  getAlwaysOnTop: () => invoke<boolean>("get_always_on_top"),

  minimize: () => invoke<void>("minimize_window"),
  hideToTray: () => invoke<void>("hide_to_tray"),
};
