import { defineStore } from "pinia";
import { ref, computed, watch } from "vue";
import { api, type Task, type Urgency } from "../api/tasks";

const URGENCY_RANK: Record<Urgency, number> = { high: 1, medium: 2, low: 3 };

function sortPending(list: Task[]): Task[] {
  return [...list].sort((a, b) => {
    const r = URGENCY_RANK[a.urgency] - URGENCY_RANK[b.urgency];
    return r !== 0 ? r : a.created_at - b.created_at;
  });
}

function sortDone(list: Task[]): Task[] {
  return [...list].sort(
    (a, b) => (b.completed_at ?? 0) - (a.completed_at ?? 0),
  );
}

function loadTheme(): string {
  try {
    return localStorage.getItem("themeColor") || "#fff8b8";
  } catch {
    return "#fff8b8";
  }
}

function saveTheme(color: string) {
  try {
    localStorage.setItem("themeColor", color);
  } catch { /* ignore */ }
}

function loadUrgency(): Urgency {
  try {
    const v = localStorage.getItem("lastUrgency") as Urgency;
    return v && ["high", "medium", "low"].includes(v) ? v : "medium";
  } catch {
    return "medium";
  }
}

function saveUrgency(urgency: Urgency) {
  try {
    localStorage.setItem("lastUrgency", urgency);
  } catch { /* ignore */ }
}

function loadDarkMode(): boolean {
  try {
    return localStorage.getItem("darkMode") === "true";
  } catch {
    return false;
  }
}

function saveDarkMode(dark: boolean) {
  try {
    localStorage.setItem("darkMode", String(dark));
  } catch { /* ignore */ }
}

export const useTaskStore = defineStore("tasks", () => {
  const pending = ref<Task[]>([]);
  const done = ref<Task[]>([]);
  const deleted = ref<Task[]>([]);
  const alwaysOnTop = ref(false);
  const activeTab = ref<"pending" | "done" | "deleted">("pending");
  const selectedUrgency = ref<Urgency>(loadUrgency());
  const doneLoaded = ref(false);
  const deletedLoaded = ref(false);
  const themeColor = ref(loadTheme());
  const darkMode = ref(loadDarkMode());
  const searchQuery = ref("");

  watch(themeColor, (c) => {
    saveTheme(c);
    applyTheme(c);
  }, { immediate: true });

  watch(selectedUrgency, (u) => {
    saveUrgency(u);
  });

  watch(darkMode, (d) => {
    saveDarkMode(d);
    applyDarkMode(d);
  }, { immediate: true });

  function applyDarkMode(dark: boolean) {
    document.documentElement.classList.toggle("dark", dark);
  }

  function applyTheme(hex: string) {
    if (darkMode.value) return;
    const root = document.documentElement;
    root.style.setProperty("--bg", hex);
    root.style.setProperty("--border", darken(hex, 0.15));
    root.style.setProperty("--bg-soft", lighten(hex, 0.06));
  }

  async function loadPending() {
    pending.value = sortPending(await api.listTasks(false));
  }

  async function loadDone() {
    done.value = sortDone(await api.listTasks(true));
    doneLoaded.value = true;
  }

  async function loadDeleted() {
    deleted.value = await api.listDeletedTasks();
    deletedLoaded.value = true;
  }

  async function ensureDoneLoaded() {
    if (!doneLoaded.value) await loadDone();
  }

  async function ensureDeletedLoaded() {
    if (!deletedLoaded.value) await loadDeleted();
  }

  async function init() {
    const [p, top] = await Promise.all([
      api.listTasks(false),
      api.getAlwaysOnTop().catch(() => false),
    ]);
    pending.value = sortPending(p);
    alwaysOnTop.value = top;
  }

  async function addTask(
    content: string,
    urgency: Urgency,
    source: string,
    detail: string,
  ) {
    const task = await api.createTask(content, urgency, source, detail);
    pending.value = sortPending([...pending.value, task]);
  }

  async function toggleTask(task: Task) {
    const next = !task.completed;
    const updated = await api.toggleTask(task.id, next);
    if (next) {
      pending.value = pending.value.filter((t) => t.id !== task.id);
      if (doneLoaded.value) {
        done.value = sortDone([updated, ...done.value]);
      }
    } else {
      done.value = done.value.filter((t) => t.id !== task.id);
      pending.value = sortPending([...pending.value, updated]);
    }
  }

  async function editContent(task: Task, content: string) {
    await api.updateTaskContent(task.id, content);
    patchInList(task, { content });
  }

  async function editDetail(task: Task, detail: string) {
    await api.updateTaskDetail(task.id, detail);
    patchInList(task, { detail });
  }

  async function editSource(task: Task, source: string) {
    await api.updateTaskSource(task.id, source);
    patchInList(task, { source });
  }

  function patchInList(task: Task, patch: Partial<Task>) {
    const target = task.completed
      ? done.value
      : task.deleted
        ? deleted.value
        : pending.value;
    const i = target.findIndex((t) => t.id === task.id);
    if (i >= 0) target[i] = { ...target[i], ...patch };
  }

  async function cycleUrgency(task: Task) {
    const order: Urgency[] = ["high", "medium", "low"];
    const idx = order.indexOf(task.urgency);
    const next = order[(idx + 1) % order.length];
    await api.updateTaskUrgency(task.id, next);
    if (task.completed) {
      patchInList(task, { urgency: next });
    } else {
      pending.value = sortPending(
        pending.value.map((t) =>
          t.id === task.id ? { ...t, urgency: next } : t,
        ),
      );
    }
  }

  async function removeTask(task: Task) {
    await api.deleteTask(task.id);
    if (task.completed) {
      done.value = done.value.filter((t) => t.id !== task.id);
    } else {
      pending.value = pending.value.filter((t) => t.id !== task.id);
    }
    if (deletedLoaded.value) {
      deleted.value = [
        { ...task, deleted: true, deleted_at: Date.now() },
        ...deleted.value,
      ];
    }
  }

  async function restoreTask(task: Task) {
    const restored = await api.restoreTask(task.id);
    deleted.value = deleted.value.filter((t) => t.id !== task.id);
    if (restored.completed) {
      if (doneLoaded.value) done.value = sortDone([restored, ...done.value]);
    } else {
      pending.value = sortPending([...pending.value, restored]);
    }
  }

  async function permanentlyDeleteTask(task: Task) {
    await api.permanentlyDeleteTask(task.id);
    deleted.value = deleted.value.filter((t) => t.id !== task.id);
  }

  async function togglePin() {
    const next = !alwaysOnTop.value;
    await api.setAlwaysOnTop(next);
    alwaysOnTop.value = next;
  }

  function toggleDarkMode() {
    darkMode.value = !darkMode.value;
  }

  const visibleTasks = computed(() => {
    let list: Task[];
    switch (activeTab.value) {
      case "pending":
        list = pending.value;
        break;
      case "done":
        list = done.value;
        break;
      case "deleted":
        list = deleted.value;
        break;
      default:
        list = [];
    }
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return list;
    return list.filter(
      (t) =>
        t.content.toLowerCase().includes(q) ||
        t.source.toLowerCase().includes(q) ||
        t.detail.toLowerCase().includes(q),
    );
  });

  const pendingCount = computed(() => pending.value.length);
  const deletedCount = computed(() => deleted.value.length);

  return {
    pending,
    done,
    deleted,
    alwaysOnTop,
    activeTab,
    selectedUrgency,
    themeColor,
    darkMode,
    searchQuery,
    visibleTasks,
    pendingCount,
    deletedCount,
    init,
    loadPending,
    loadDone,
    loadDeleted,
    ensureDoneLoaded,
    ensureDeletedLoaded,
    addTask,
    toggleTask,
    editContent,
    editDetail,
    editSource,
    cycleUrgency,
    removeTask,
    restoreTask,
    permanentlyDeleteTask,
    togglePin,
    toggleDarkMode,
  };
});

function darken(hex: string, amount: number): string {
  const { h, s, l } = hexToHsl(hex);
  return hslToHex(h, s, Math.max(0, l - amount));
}
function lighten(hex: string, amount: number): string {
  const { h, s, l } = hexToHsl(hex);
  return hslToHex(h, s, Math.min(1, l + amount));
}
function hexToHsl(hex: string): { h: number; s: number; l: number } {
  let r = 0, g = 0, b = 0;
  const hx = hex.replace("#", "");
  if (hx.length === 3) {
    r = parseInt(hx[0] + hx[0], 16) / 255;
    g = parseInt(hx[1] + hx[1], 16) / 255;
    b = parseInt(hx[2] + hx[2], 16) / 255;
  } else {
    r = parseInt(hx.substring(0, 2), 16) / 255;
    g = parseInt(hx.substring(2, 4), 16) / 255;
    b = parseInt(hx.substring(4, 6), 16) / 255;
  }
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  let h = 0, s = 0;
  const l = (max + min) / 2;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case r: h = ((g - b) / d + (g < b ? 6 : 0)) / 6; break;
      case g: h = ((b - r) / d + 2) / 6; break;
      case b: h = ((r - g) / d + 4) / 6; break;
    }
  }
  return { h, s, l };
}
function hslToHex(h: number, s: number, l: number): string {
  const hue2rgb = (p: number, q: number, t: number) => {
    if (t < 0) t += 1; if (t > 1) t -= 1;
    if (t < 1 / 6) return p + (q - p) * 6 * t;
    if (t < 1 / 2) return q;
    if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
    return p;
  };
  let r: number, g: number, b: number;
  if (s === 0) { r = g = b = l; } else {
    const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
    const p = 2 * l - q;
    r = hue2rgb(p, q, h + 1 / 3);
    g = hue2rgb(p, q, h);
    b = hue2rgb(p, q, h - 1 / 3);
  }
  const toHex = (x: number) =>
    Math.round(x * 255).toString(16).padStart(2, "0");
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`;
}
