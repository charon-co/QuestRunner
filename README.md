<div align="center">

<img src="public/icons/logo.png" alt="QuestRunner logo" width="128">

<h1>QuestRunner</h1>

<p><strong>Automated Discord Quest &amp; Activity Workspace</strong></p>

<p>Manage and track Discord video, stream, game, and activity quests from a fast, cross-platform desktop workspace.</p>

[![License: MIT](https://img.shields.io/badge/license-MIT-8b5cf6.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-8b5cf6.svg)](https://github.com/charon-co/QuestRunner/releases)
[![Tauri](https://img.shields.io/badge/tauri-2-blue.svg)](https://v2.tauri.app/)
[![Vue](https://img.shields.io/badge/vue-3.5-42b883.svg)](https://vuejs.org/)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

</div>

---

> [!NOTE]
> **Educational & Personal Use Only:** This project is provided for educational and personal automation research purposes. Users are responsible for complying with the terms of service of any third-party platform they interact with. All session data stays strictly local on your machine and is never sent to external servers.

---

## ✨ Key Features

- **⚡ Local Session Integration**
  - **Desktop Client Bridge:** Connects to your active local Discord or Vesktop session via Chrome DevTools Protocol (CDP), keeping session credentials strictly in memory.
  - **Multi-Account Workspace:** Switch between your own configured accounts and manage quests in one place.
- **🎯 Quest Automation & Queueing**
  - **Video, Stream, Game & Activity Quests:** Automate progress updates, track completion in real time, and manage a batch queue.
  - **90s Progress Watchdog:** Automatically detects stalled sessions early instead of waiting for full timeouts.
  - **Reward Claiming:** Claim completed quest rewards individually, in batch (**Claim All**), or via optional **Auto-Claim** (opening Discord if manual verification is required).
  - **Pacing & Feedback:** Optional randomized queue delays (3–10s) and synthesized Web Audio completion chimes.
- **🎮 Activity & Presence Simulator**
  - Launch a lightweight placeholder window (`stagecraft`) or broadcast Discord Rich Presence with configurable **Presence Elapsed Time** presets (`Now`, `30m ago`, `1h ago`, `3h ago`).
  - Configure automated rotations with the **Idle Playlist** (play/rest intervals and selection modes).
- **🌍 Global Quests, Console & Notifications**
  - View regional quest availability, inspect live client state, configure HTTP/SOCKS5 proxies, and dispatch status alerts to **System Notifications**, **Discord**, **Telegram**, or **Custom Webhooks**.
  - Supports **16 languages** and Dark/Light themes.

---

## 🏗️ Architecture

```text
QuestRunner
├─ src/                             — Vue 3, TypeScript, Pinia, TailwindCSS, vue-i18n
├─ src-tauri/                       — Tauri 2 Rust backend (API, CDP, RPC, proxy, updater, notifications)
├─ crates/discord-cdp-launch-core/  — Cross-platform Discord & Vesktop CDP discovery/launcher
├─ src-cdp-launcher/                — Standalone CDP bridge binary (waybridge)
└─ src-runner/                      — Lightweight placeholder window runner (stagecraft)
```

---

## 🛠️ Building from Source

### Prerequisites
- **Node.js** (v20+) & **pnpm** (`npm install -g pnpm`)
- **Rust** (`rustup`)
- **Platform dependencies:**
  - **Windows:** Visual Studio Build Tools (*Desktop development with C++*) & WebView2
  - **macOS:** Xcode Command Line Tools
  - **Linux:** Tauri system dependencies (`libwebkit2gtk-4.1-dev`, `libssl-dev`, etc.)

### Commands

```bash
# Install frontend dependencies
pnpm install

# Run in development mode
pnpm tauri:dev

# Build production installer / executable
pnpm tauri:build
```

---

## 📄 License

Licensed under the [MIT License](LICENSE).
