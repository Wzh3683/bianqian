<script setup lang="ts">
import { useTaskStore } from "../stores/tasks";
import { api } from "../api/tasks";

const store = useTaskStore();

function onPin() {
  store.togglePin();
}

function onMinimize() {
  api.minimize();
}

function onClose() {
  api.hideToTray();
}

function resetTheme() {
  store.themeColor = "#fdf6d8";
}

function toggleDeleted() {
  store.activeTab = store.activeTab === "deleted" ? "pending" : "deleted";
}
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>便签</span>
    <div class="actions">
      <div class="theme-group" title="主题颜色">
        <span class="theme-label">主题</span>
        <label class="color-swatch">
          <input
            type="color"
            :value="store.themeColor"
            @input="(e) => (store.themeColor = (e.target as HTMLInputElement).value)"
          />
        </label>
        <button
          class="btn reset-theme"
          title="恢复默认黄色主题"
          @click="resetTheme"
        >
          <svg viewBox="0 0 16 16" width="12" height="12">
            <path
              d="M2.5 8a5.5 5.5 0 0110.3-2.5H10.5a.5.5 0 000 1h3a.5.5 0 00.5-.5v-3a.5.5 0 00-1 0v1.8A6.5 6.5 0 1013.3 11a.5.5 0 00-.8-.6A5.5 5.5 0 112.5 8z"
              fill="currentColor"
            />
          </svg>
        </button>
      </div>
      <button
        class="btn dark-toggle"
        :title="store.darkMode ? '切换亮色模式' : '切换深色模式'"
        @click="store.toggleDarkMode()"
      >
        <svg v-if="!store.darkMode" viewBox="0 0 16 16" width="14" height="14">
          <path d="M6 .278a.768.768 0 01.08.858 7.208 7.208 0 00-.878 3.46c0 4.021 3.278 7.277 7.318 7.277.527 0 1.04-.055 1.533-.16a.787.787 0 01.81.316.733.733 0 01-.031.893A8.349 8.349 0 018.344 16C3.734 16 0 12.286 0 7.71 0 4.266 2.114 1.312 5.124.06A.752.752 0 016 .278z" fill="currentColor"/>
        </svg>
        <svg v-else viewBox="0 0 16 16" width="14" height="14">
          <path d="M8 12a4 4 0 100-8 4 4 0 000 8zM8 0a.5.5 0 01.5.5v2a.5.5 0 01-1 0v-2A.5.5 0 018 0zm0 13a.5.5 0 01.5.5v2a.5.5 0 01-1 0v-2A.5.5 0 018 13zm8-5a.5.5 0 01-.5.5h-2a.5.5 0 010-1h2a.5.5 0 01.5.5zM3 8a.5.5 0 01-.5.5h-2a.5.5 0 010-1h2A.5.5 0 013 8zm10.657-5.657a.5.5 0 010 .707l-1.414 1.415a.5.5 0 11-.707-.708l1.414-1.414a.5.5 0 01.707 0zm-9.193 9.193a.5.5 0 010 .707L3.05 13.657a.5.5 0 01-.707-.707l1.414-1.414a.5.5 0 01.707 0zm9.193 2.121a.5.5 0 01-.707 0l-1.414-1.414a.5.5 0 01.707-.707l1.414 1.414a.5.5 0 010 .707zM4.464 4.465a.5.5 0 01-.707 0L2.343 3.05a.5.5 0 11.707-.707l1.414 1.414a.5.5 0 010 .708z" fill="currentColor"/>
        </svg>
      </button>
      <button
        class="btn pin"
        :class="{ active: store.alwaysOnTop }"
        :title="store.alwaysOnTop ? '取消置顶' : '置顶'"
        @click="onPin"
      >
        <svg viewBox="0 0 16 16" width="15" height="15">
          <path
            d="M9.828.722a.5.5 0 01.354.146l4.95 4.95a.5.5 0 010 .707c-.48.48-1.072.588-1.503.588-.177 0-.335-.018-.46-.039l-3.134 3.134a5.927 5.927 0 01.16 1.013c.046.702-.032 1.687-.72 2.375a.5.5 0 01-.707 0l-2.829-2.828-3.182 3.182c-.195.195-1.219.902-1.414.707-.195-.195.512-1.22.707-1.414l3.182-3.182-2.828-2.829a.5.5 0 010-.707c.688-.688 1.673-.767 2.375-.72.343.018.677.075 1.013.16l3.134-3.133a2.78 2.78 0 01-.04-.461c0-.43.108-1.022.589-1.503a.5.5 0 01.353-.146z"
            fill="currentColor"
          />
        </svg>
      </button>
      <button
        class="btn trash-btn"
        :class="{ active: store.activeTab === 'deleted' }"
        title="已删除"
        @click="toggleDeleted"
      >
        <svg viewBox="0 0 16 16" width="14" height="14">
          <path d="M5.5 5.5A.5.5 0 016 6v6a.5.5 0 01-1 0V6a.5.5 0 01.5-.5zm2.5 0a.5.5 0 01.5.5v6a.5.5 0 01-1 0V6a.5.5 0 01.5-.5zm3 .5a.5.5 0 00-1 0v6a.5.5 0 001 0V6z" fill="currentColor"/>
          <path fill-rule="evenodd" d="M14.5 3a1 1 0 01-1 1H13v9a2 2 0 01-2 2H5a2 2 0 01-2-2V4h-.5a1 1 0 010-2h3a1 1 0 011-1h3a1 1 0 011 1h3a1 1 0 011 1zM4.118 4L4 4.059V13a1 1 0 001 1h6a1 1 0 001-1V4.059L11.882 4H4.118z" fill="currentColor"/>
        </svg>
      </button>
      <button class="btn" title="最小化" @click="onMinimize">
        <svg viewBox="0 0 12 12" width="13" height="13">
          <rect x="2" y="6" width="8" height="1" fill="currentColor" />
        </svg>
      </button>
      <button class="btn close" title="隐藏到托盘" @click="onClose">
        <svg viewBox="0 0 12 12" width="11" height="11">
          <path
            d="M1 1 L11 11 M11 1 L1 11"
            stroke="currentColor"
            stroke-width="1.5"
            fill="none"
            stroke-linecap="round"
          />
        </svg>
      </button>
    </div>
  </header>
</template>
