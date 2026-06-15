<script setup lang="ts">
import { ref, nextTick } from "vue";
import { useTaskStore } from "../stores/tasks";
import type { Task } from "../api/tasks";

const props = defineProps<{ task: Task }>();
const store = useTaskStore();

const editing = ref(false);
const draft = ref(props.task.content);
const inputRef = ref<HTMLInputElement | null>(null);

const editingDetail = ref(false);
const draftDetail = ref(props.task.detail);
const detailRef = ref<HTMLTextAreaElement | null>(null);

const editingSource = ref(false);
const draftSource = ref(props.task.source);
const confirmDelete = ref(false);
let deleteTimer: ReturnType<typeof setTimeout> | null = null;

function requestDelete() {
  confirmDelete.value = true;
  deleteTimer = setTimeout(() => {
    confirmDelete.value = false;
  }, 3000);
}
function confirmRemove() {
  if (deleteTimer) clearTimeout(deleteTimer);
  confirmDelete.value = false;
  store.removeTask(props.task);
}
function cancelDelete() {
  if (deleteTimer) clearTimeout(deleteTimer);
  confirmDelete.value = false;
}

function formatTime(ms: number): string {
  const d = new Date(ms);
  const y = d.getFullYear();
  const m = (d.getMonth() + 1).toString().padStart(2, "0");
  const day = d.getDate().toString().padStart(2, "0");
  const hh = d.getHours().toString().padStart(2, "0");
  const mm = d.getMinutes().toString().padStart(2, "0");
  return `${y}-${m}-${day} ${hh}:${mm}`;
}

// --- content editing ---
async function startEdit() {
  draft.value = props.task.content;
  editing.value = true;
  await nextTick();
  inputRef.value?.focus();
  inputRef.value?.select();
}
async function commit() {
  const next = draft.value.trim();
  if (next && next !== props.task.content) {
    await store.editContent(props.task, next);
  }
  editing.value = false;
}
function cancel() {
  editing.value = false;
  draft.value = props.task.content;
}
function onKey(e: KeyboardEvent) {
  if (e.key === "Enter") commit();
  else if (e.key === "Escape") cancel();
}

// --- detail editing ---
async function startEditDetail() {
  draftDetail.value = props.task.detail;
  editingDetail.value = true;
  await nextTick();
  detailRef.value?.focus();
}
async function commitDetail() {
  if (draftDetail.value !== props.task.detail) {
    await store.editDetail(props.task, draftDetail.value);
  }
  editingDetail.value = false;
}
function cancelDetail() {
  editingDetail.value = false;
  draftDetail.value = props.task.detail;
}
function onDetailKey(e: KeyboardEvent) {
  if (e.key === "Escape") cancelDetail();
}

// --- source editing ---
async function startEditSource() {
  draftSource.value = props.task.source;
  editingSource.value = true;
}
async function commitSource() {
  if (draftSource.value !== props.task.source) {
    await store.editSource(props.task, draftSource.value);
  }
  editingSource.value = false;
}
function cancelSource() {
  editingSource.value = false;
  draftSource.value = props.task.source;
}
function onSourceKey(e: KeyboardEvent) {
  if (e.key === "Enter") commitSource();
  else if (e.key === "Escape") cancelSource();
}

function isDeleted() {
  return store.activeTab === "deleted";
}

let audioCtx: AudioContext | null = null;
function playCompleteSound() {
  try {
    if (!audioCtx) audioCtx = new AudioContext();
    const osc = audioCtx.createOscillator();
    const gain = audioCtx.createGain();
    osc.connect(gain);
    gain.connect(audioCtx.destination);
    osc.type = "sine";
    osc.frequency.setValueAtTime(880, audioCtx.currentTime);
    osc.frequency.exponentialRampToValueAtTime(1320, audioCtx.currentTime + 0.08);
    gain.gain.setValueAtTime(0.3, audioCtx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.01, audioCtx.currentTime + 0.3);
    osc.start(audioCtx.currentTime);
    osc.stop(audioCtx.currentTime + 0.3);
  } catch { /* ignore */ }
}

function onToggle() {
  if (!props.task.completed) playCompleteSound();
  store.toggleTask(props.task);
}
</script>

<template>
  <div class="task-item" :class="{ completed: task.completed, deleted: task.deleted }">
    <!-- checkbox (hidden for deleted) -->
    <button
      v-if="!isDeleted()"
      class="checkbox"
      :class="{ checked: task.completed }"
      @click="onToggle"
      :title="task.completed ? '取消完成' : '标记完成'"
    >
      <svg v-if="task.completed" viewBox="0 0 16 16" width="10" height="10">
        <path
          d="M2 8 L6 12 L14 4"
          stroke="white"
          stroke-width="2.5"
          fill="none"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </button>

    <div class="task-body">
      <!-- content -->
      <div class="task-content-row">
        <input
          v-if="editing"
          ref="inputRef"
          v-model="draft"
          class="task-edit"
          @blur="commit"
          @keydown="onKey"
        />
        <div
          v-else
          class="task-text"
          :class="{ dim: isDeleted() }"
          @dblclick="!isDeleted() && startEdit()"
        >
          {{ task.content }}
        </div>
        <!-- edit icon -->
        <button
          v-if="!editing && !isDeleted()"
          class="icon-btn edit-icon"
          title="编辑标题"
          @click="startEdit"
        >
          <svg viewBox="0 0 16 16" width="11" height="11">
            <path
              d="M11.5 1.5l3 3L5 14H2v-3L11.5 1.5zM13 4L12 3l-1 1 1 1 1-1z"
              fill="currentColor"
            />
          </svg>
        </button>
      </div>

      <!-- source line -->
      <div class="task-source-line" v-if="editingSource">
        <input
          v-if="editingSource"
          v-model="draftSource"
          class="inline-edit"
          @blur="commitSource"
          @keydown="onSourceKey"
          placeholder="来源人"
        />
        <button
          v-if="!editingSource && !isDeleted()"
          class="icon-btn edit-icon"
          title="编辑来源"
          @click="startEditSource"
        >
          <svg viewBox="0 0 16 16" width="9" height="9">
            <path
              d="M11.5 1.5l3 3L5 14H2v-3L11.5 1.5zM13 4L12 3l-1 1 1 1 1-1z"
              fill="currentColor"
            />
          </svg>
        </button>
      </div>

      <!-- detail line -->
      <div class="task-detail-line" v-if="task.detail || editingDetail || isDeleted()">
        <textarea
          v-if="editingDetail"
          ref="detailRef"
          v-model="draftDetail"
          class="detail-edit"
          rows="2"
          @blur="commitDetail"
          @keydown="onDetailKey"
          placeholder="详细内容"
        />
        <p
          v-else
          class="detail-text"
          :class="{ dim: isDeleted() }"
          @dblclick="!isDeleted() && startEditDetail()"
        >{{ task.detail || '（无详细内容）' }}</p>
        <button
          v-if="!editingDetail && !isDeleted()"
          class="icon-btn edit-icon"
          title="编辑详细内容"
          @click="startEditDetail"
        >
          <svg viewBox="0 0 16 16" width="9" height="9">
            <path
              d="M11.5 1.5l3 3L5 14H2v-3L11.5 1.5zM13 4L12 3l-1 1 1 1 1-1z"
              fill="currentColor"
            />
          </svg>
        </button>
      </div>

      <!-- meta -->
      <div class="task-meta">
        <span class="time">{{
          formatTime(
            task.deleted
              ? (task.deleted_at ?? task.created_at)
              : (task.completed_at ?? task.created_at)
          )
        }}</span>
        <span v-if="task.source && !editingSource" class="meta-dot">·</span>
        <span
          v-if="task.source && !editingSource"
          class="source-inline"
          :class="{ dim: isDeleted() }"
          @dblclick="!isDeleted() && startEditSource()"
        >来自 {{ task.source }}</span>
        <span v-if="task.deleted" class="deleted-tag">已删除</span>
      </div>
    </div>

    <!-- actions (only for non-deleted) -->
    <div v-if="!isDeleted()" class="task-actions">
      <button
        class="urgency-chip"
        :class="task.urgency"
        :title="`优先级：${task.urgency === 'high' ? '高' : task.urgency === 'medium' ? '中' : '低'}（点击切换）`"
        @click="store.cycleUrgency(task)"
      >
        {{
          task.urgency === "high"
            ? "高"
            : task.urgency === "medium"
              ? "中"
              : "低"
        }}
      </button>
      <div class="del-wrap">
        <button v-if="!confirmDelete" class="del-btn" title="删除" @click="requestDelete">×</button>
        <div v-else class="confirm-bubble">
          <button class="confirm-yes" @click="confirmRemove">确认</button>
          <button class="confirm-no" @click="cancelDelete">取消</button>
        </div>
      </div>
    </div>

    <!-- restore / perm-delete for deleted items -->
    <div v-else class="task-actions deleted-actions">
      <button class="action-btn restore-btn" title="恢复" @click="store.restoreTask(task)">
        恢复
      </button>
      <button
        class="action-btn permdel-btn"
        title="彻底删除"
        @click="store.permanentlyDeleteTask(task)"
      >
        彻底删除
      </button>
    </div>
  </div>
</template>
