<script setup lang="ts">
import { onMounted, watch } from "vue";
import { useTaskStore } from "./stores/tasks";
import TitleBar from "./components/TitleBar.vue";
import NewTaskInput from "./components/NewTaskInput.vue";
import Tabs from "./components/Tabs.vue";
import UrgencyBar from "./components/UrgencyBar.vue";
import TaskList from "./components/TaskList.vue";

const store = useTaskStore();

onMounted(() => {
  store.init();
});

watch(
  () => store.activeTab,
  (tab) => {
    if (tab === "done") store.ensureDoneLoaded();
    if (tab === "deleted") store.ensureDeletedLoaded();
  },
);
</script>

<template>
  <div class="app">
    <TitleBar />
    <template v-if="store.activeTab !== 'deleted'">
      <NewTaskInput />
      <UrgencyBar />
      <Tabs />
    </template>
    <TaskList />
  </div>
</template>
