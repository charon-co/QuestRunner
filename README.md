<div align="center">

<img src="public/icons/logo.png" alt="QuestRunner logo" width="128">

<h1>QuestRunner</h1>

<p><strong>Automated Discord Quest &amp; Activity Workspace</strong></p>

<p>Complete Discord video, stream, game, and activity quests automatically—with direct reward claiming, zero-download game simulation, and a fast two-panel command center.</p>

[![License: MIT](https://img.shields.io/badge/license-MIT-8b5cf6.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-8b5cf6.svg)](https://github.com/charon-co/QuestRunner/releases)
[![Tauri](https://img.shields.io/badge/tauri-2-blue.svg)](https://v2.tauri.app/)
[![Vue](https://img.shields.io/badge/vue-3.5-42b883.svg)](https://vuejs.org/)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

</div>

---

> [!WARNING]
> **For educational purposes only.** Automating Discord quests may violate Discord's Terms of Service. You are solely responsible for how you use this software.

---

## ✨ Key Features

- **⚡ Flexible & Secure Sign-In**
  - **Auto-Detect:** Scans local Discord, Canary, PTB, Vesktop, Equibop, Legcord, ArmCord, and WebCord profiles using native OS vaults (Windows DPAPI, macOS Keychain, Linux Secret Service).
  - **CDP Auto-Login:** Connects directly to a running Discord/Vesktop client over Chrome DevTools Protocol—keeping tokens strictly in Rust memory.
  - **Manual Token:** Paste a token directly when needed.
- **🎯 Automated Quest Engine**
  - **Video & Stream Quests:** Progresses video quests (with configurable speed multiplier) and stream quests automatically.
  - **Game Quests (`PLAY_ON_DESKTOP`):** Supports **Process Simulation** (`stagecraft` dummy runner), **Direct Heartbeat** (with synthesized executable fingerprints), and **CDP Injection** (with anti-pause visibility hooks & `429` backoff).
  - **90s Heartbeat Watchdog:** Fails fast if Discord does not record progress within 90 seconds instead of stalling.
  - **One-Click & Auto Reward Claiming:** Claim individual rewards, use **Claim All** in Batch Actions, or enable **Auto-Claim** in Settings (falls back to Discord UI if a captcha is required).
  - **Smart Queue:** Batch-queue quests with optional **Random Queue Delay (3–10s)** and a **Web Audio completion chime**.
- **🎮 Game Simulator & Idle Playlist**
  - Simulate any detectable game without downloading it, or broadcast custom Discord Rich Presence with **Presence Elapsed Time** presets (`Now`, `30m ago`, `1h ago`, `3h ago`).
  - Automate multi-game rotation with the **Idle Playlist** (random/manual selection, play/rest timers, crash simulation).
- **🌍 Global Quests, Console & Notifications**
  - Browse worldwide quest availability, inspect live Discord renderer state via **Discord Console**, route traffic through System/HTTP/SOCKS5 proxies, and send alerts to **System Notifications**, **Discord**, **Telegram**, or **Custom Webhooks**.
  - Supports **16 languages** and Dark/Light themes.

---

## 🏗️ Architecture

```text
QuestRunner
├─ src/                        — Vue 3, TypeScript, Pinia, TailwindCSS, vue-i18n
├─ src-tauri/                  — Tauri 2 Rust backend (API, CDP, RPC, proxy, updater, notifications)
├─ crates/discord-cdp-launch-core/ — Cross-platform Discord & Vesktop CDP discovery/launcher
├─ src-cdp-launcher/           — Standalone CDP bridge binary (waybridge)
└─ src-runner/                 — Lightweight dummy game window runner (stagecraft)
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
