<script setup lang="ts">
import { useTaskStore } from "../stores/tasks";
import type { Urgency } from "../api/tasks";

const store = useTaskStore();
const levels: { key: Urgency; label: string }[] = [
  { key: "high", label: "高" },
  { key: "medium", label: "中" },
  { key: "low", label: "低" },
];
</script>

<template>
  <div class="urgency-bar">
    <button
      v-for="lv in levels"
      :key="lv.key"
      class="urgency-btn"
      :class="[lv.key, { active: store.selectedUrgency === lv.key }]"
      @click="store.selectedUrgency = lv.key"
    >
      {{ lv.label }}
    </button>
  </div>
</template>
