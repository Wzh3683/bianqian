<script setup lang="ts">
import { ref } from "vue";
import { useTaskStore } from "../stores/tasks";

const store = useTaskStore();
const content = ref("");
const source = ref("");
const detail = ref("");
const expanded = ref(false);

async function submit() {
  const text = content.value.trim();
  if (!text) return;
  await store.addTask(
    text,
    store.selectedUrgency,
    source.value,
    detail.value,
  );
  content.value = "";
  source.value = "";
  detail.value = "";
  expanded.value = false;
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    submit();
  }
}
</script>

<template>
  <div class="new-task-area">
    <div class="new-task">
      <input
        v-model="content"
        class="new-task-input"
        type="text"
        placeholder="新建任务，回车添加"
        @keydown="onKeydown"
      />
      <button
        class="expand-btn"
        :class="{ active: expanded }"
        title="展开更多"
        @click="expanded = !expanded"
      >
        <svg viewBox="0 0 16 16" width="12" height="12">
          <path
            d="M8 10L3 5h10z"
            fill="currentColor"
          />
        </svg>
      </button>
      <button class="add-btn" :disabled="!content.trim()" @click="submit">
        添加
      </button>
    </div>
    <div v-if="expanded" class="new-task-extra">
      <input
        v-model="source"
        class="extra-input"
        type="text"
        placeholder="任务来源人（可选）"
      />
      <textarea
        v-model="detail"
        class="extra-textarea"
        placeholder="任务详细内容（可选）"
        rows="2"
      />
    </div>
  </div>
</template>
