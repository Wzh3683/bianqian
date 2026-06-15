<script setup lang="ts">
import { useTaskStore } from "../stores/tasks";
import TaskItem from "./TaskItem.vue";

const store = useTaskStore();
</script>

<template>
  <div class="task-list">
    <div v-if="store.visibleTasks.length === 0" class="empty">
      {{ store.activeTab === "pending" ? "暂无待办任务" : store.activeTab === "done" ? "暂无已完成任务" : "暂无已删除任务" }}
    </div>
    <TransitionGroup name="task">
      <TaskItem v-for="t in store.visibleTasks" :key="t.id" :task="t" />
    </TransitionGroup>
  </div>
</template>
