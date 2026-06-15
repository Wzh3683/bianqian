<script setup lang="ts">
import { ref } from "vue";
import { useTaskStore } from "../stores/tasks";

const store = useTaskStore();
const showSearch = ref(false);
</script>

<template>
  <div class="tabs-wrap">
    <div class="tabs">
      <button
        class="tab"
        :class="{ active: store.activeTab === 'pending' }"
        @click="store.activeTab = 'pending'"
      >
        未完成<span v-if="store.pendingCount > 0" class="badge">{{ store.pendingCount }}</span>
      </button>
      <span class="tab-divider"></span>
      <button
        class="tab"
        :class="{ active: store.activeTab === 'done' }"
        @click="store.activeTab = 'done'"
      >
        已完成
      </button>
      <span class="tab-divider"></span>
      <button
        class="search-toggle"
        :class="{ active: showSearch }"
        title="搜索"
        @click="showSearch = !showSearch; if (!showSearch) store.searchQuery = ''"
      >
        <svg viewBox="0 0 16 16" width="13" height="13">
          <path d="M11.742 10.344a6.5 6.5 0 10-1.397 1.398h-.001c.03.04.062.078.098.115l3.85 3.85a1 1 0 001.415-1.414l-3.85-3.85a1.007 1.007 0 00-.115-.1zM12 6.5a5.5 5.5 0 11-11 0 5.5 5.5 0 0111 0z" fill="currentColor"/>
        </svg>
      </button>
    </div>
    <div v-if="showSearch" class="search-bar">
      <input
        v-model="store.searchQuery"
        class="search-input"
        type="text"
        placeholder="搜索任务标题、来源、详情..."
        autofocus
      />
    </div>
  </div>
</template>
