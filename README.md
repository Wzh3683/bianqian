# 便签

**打开软件迅速，数据保存在本地。**

一款基于 Tauri 2 + Vue 3 的轻量级桌面便签 / Todo 应用。启动速度快，所有数据使用 SQLite 存储在本地，无需联网，保护隐私。

## 功能特点

- 快速启动，轻量不占资源
- 数据完全本地存储（SQLite），无需联网
- 系统托盘常驻，随时唤起
- 支持任务分类与紧急度标记
- 自定义无边框窗口，仿便签风格

## 技术栈

- **前端**：Vue 3 + TypeScript + Pinia
- **后端**：Tauri 2 (Rust)
- **数据库**：SQLite（通过 rusqlite）

## 开发

```bash
# 安装依赖
npm install

# 启动开发模式
npm run tauri dev

# 构建安装包
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/nsis/` 目录下。

## 下载

前往 [Releases](../../releases) 页面下载最新版本的安装包。
