# Wallet. — Cross-Platform Desktop Hub for Vibe-Coded Single-File HTML Tools

<p align="center">
  <strong>Vibe-code any personal micro-tool as a single <code>.html</code> file. Drop it into Wallet. Run it natively across macOS, Windows &amp; Linux — zero installer rebuilds.</strong><br/>
  <sub>🚧 <em>The built-in <a href="./html/README.md"><code>html/</code> tool collection</a> is continuously updated as new daily needs arise · 单文件 HTML 工具集持续更新中</em></sub>
</p>

<p align="center">
  <a href="#-english">English</a> · <a href="#-简体中文">简体中文</a>
</p>

---

<a id="-english"></a>

## 🌐 English

### Core Philosophy: Vibe Coding × Single-File HTML × Wallet

In the era of AI-assisted **Vibe Coding**, the fastest, most durable unit of personal software is a **self-contained, single-file `.html`**. Whenever you have a specific daily need — a LaTeX diff viewer, a daily arXiv & GitHub research briefing, a meditation timer, a graded lottery box, or a cognitive benchmark — you can ask an AI to vibe-code the entire UI, styling, audio synthesis, and logic into **one zero-dependency `.html` file** in minutes.

However, scattering dozens of `.html` files across `Downloads/`, Desktop, and browser tabs quickly becomes messy. On the other hand, wrapping every micro-tool into its own Electron/Tauri app or rebuilding a `.dmg` installer every time you tweak a tool kills the spontaneity of Vibe Coding.

**Wallet** bridges these two worlds:
1. **Vibe-Code Once as `.html`**: Generate or edit pure standalone `.html` files for each of your personal workflows — no React build step, no `node_modules`, no bundler rot.
2. **Drop-in Cross-Platform Desktop Integration (Zero Rebuild)**: **Wallet** is an ultra-lightweight (~2 MB), Swiss-typographic native desktop container built on **Tauri v2 + Rust** for **macOS, Windows, and Linux**. Drop any `.html` file into Wallet (or its local `tools/` folder) and it immediately becomes an indexed, searchable native desktop module — **never rebuild `.dmg` / `.exe` / `.AppImage` just to add or update a tool**.
3. **100% Portable & Lock-in Free**: Wallet never modifies your `.html` files on disk. Every tool inside Wallet remains a pure single-file `.html` that you can still double-click in any browser or share via AirDrop/email.

```mermaid
flowchart LR
    A["💡 Personal Need / Idea"] -->|Vibe Coding with AI| B["📄 Single-File .html\n(HTML + CSS + JS in 1 file)"]
    B -->|Drag & Drop / File Picker / Finder| C["🗂️ ~/Library/Application Support/Wallet/tools/"]
    C -->|Auto-parse title & SVG icon| D["🖥️ Wallet macOS App\n(Instant Hot-Load · Zero DMG Rebuild)"]
```

---

### Key Features

- **Zero-Rebuild Hot Plugging**: Import `.html` / `.htm` files via drag-and-drop, native macOS file dialog (`⌘O`), or direct edits in Finder with 1-click sync (`↻`).
- **Automatic Metadata Discovery**: Wallet scans the `<head>` of each HTML file to automatically extract its title, subtitle (`<title>Title — Subtitle</title>` or `<meta name="description">`), and inline Data-URI SVG/PNG `<link rel="icon">`.
- **Non-Intrusive Runtime Bridge**: At load time (in memory only, leaving files untouched on disk), Wallet injects a lightweight bridge into the tool viewport so single-file HTML utilities get:
  - **Native macOS Save Dialogs** for `Blob` / `data:` `<a download>` exports.
  - **Persistent Local State** across sessions (`localStorage` / host origin storage).
  - **Global Workspace Shortcuts**: `⌘B` (Focus mode — collapse/expand sidebar), `⌘K` (Quick search), `⌘O` (Import new HTML).
- **Swiss International Typographic UI**: Minimalist grid index, keyboard-first navigation, and distraction-free full-bleed canvas for your active tool.

---

### Concrete Usage Guide

#### 1. Installing & Launching Wallet
- **Option A — Direct Prebuilt Installers (Repo Root & [GitHub Releases](https://github.com/renwenze/wallet/releases/tag/v0.1.0))**:
  - **Windows (x64)**: Run [`Wallet_0.1.0_x64-setup.exe`](./Wallet_0.1.0_x64-setup.exe) (~1.5 MB one-click NSIS installer), or double-click [`Wallet_0.1.0_x64_portable.exe`](./Wallet_0.1.0_x64_portable.exe) (zero-install portable `.exe`).
  - **macOS (Apple Silicon)**: Open [`Wallet_0.1.0_aarch64.dmg`](./Wallet_0.1.0_aarch64.dmg) (~1.8 MB) and drag **Wallet.app** into `/Applications`.
  - **Linux (Debian / Ubuntu x64)**: Download `Wallet_0.1.0_amd64.deb` from [GitHub Releases](https://github.com/renwenze/wallet/releases/tag/v0.1.0).
- **Option B — Run / Build from Source**:
  ```bash
  # Prerequisites: Rust toolchain (cargo) on macOS
  # 1. Run directly in development mode
  cd src-tauri
  cargo run

  # 2. Package macOS Wallet.app & .dmg installer (only needed when modifying Wallet host itself)
  npm run build:dmg
  ```

#### 2. Vibe-Coding a New Single-File HTML Tool
When prompting an AI (Claude, Gemini, ChatGPT, Cursor, Antigravity, etc.) to create a tool for Wallet, use a prompt template like:

> *"Build a standalone single-file `.html` tool for [your need] with all CSS and JS inline and zero external build dependencies. Set `<title>Tool Name — Short Subtitle</title>` and include an inline SVG data-URI `<link rel="icon" href="data:image/svg+xml,...">`."*

**Recommended `<head>` convention** (optional — Wallet gracefully falls back to the filename if omitted):
```html
<title>LaTeX Diff — Visual Side-by-Side Comparison</title>
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E...%3C/svg%3E">
```
- Wallet splits `<title>` on ` — `, ` - `, ` | `, or ` · ` into **Primary Name** and **Subtitle** in the sidebar index.

#### 3. Adding or Updating HTML Tools in Wallet (3 Ways)
All user tools live as plain `.html` files in your OS's standard application data directory:
- **macOS**: `~/Library/Application Support/Wallet/tools/`
- **Windows**: `%APPDATA%\Wallet\tools\`
- **Linux**: `~/.local/share/Wallet/tools/`
You can add or update tools anytime **without rebuilding Wallet**:
1. **Drag & Drop**: Drag one or more `.html` files directly onto Wallet's left sidebar.
2. **Import Button (`⌘O`)**: Click **`+ 导入 HTML 工具`** in the sidebar and pick `.html` files from anywhere on your Mac.
3. **Direct Finder / AI Agent Write**: Click **`DIR / 工具目录 ↗`** at the bottom-left of Wallet (or have your AI coding agent write directly into `~/Library/Application Support/Wallet/tools/`), then click **`SYNC / 刷新索引 ↻`** to hot-reload immediately.

#### 4. Keyboard Shortcuts
| Shortcut | Action |
| :--- | :--- |
| `⌘B` / `Ctrl+B` | Toggle Focus Mode (collapse / expand left index sidebar) |
| `⌘K` / `Ctrl+K` | Jump to tool search bar |
| `⌘O` / `Ctrl+O` | Open native file dialog to import `.html` tools |
| `Esc` | Clear search filter / close modal dialog |

---

### Included Vibe-Coded Single-File HTML Suite (`html/` · 🚧 Continuously Updated)

> 📖 **Detailed Tool Catalog**: See **[`html/README.md`](./html/README.md)** for a full bilingual guide to every standalone `.html` tool (🚧 *continuously updated with new vibe-coded utilities*).

All standalone single-file HTML utilities live cleanly under [`html/`](./html) (seeded into `~/Library/Application Support/Wallet/tools/` on first launch, and freely editable/removable thereafter; optional user API keys such as DeepSeek are stored strictly in local runtime `localStorage` and never in source files):

| File | Module | Description |
| :--- | :--- | :--- |
| `html/latex-diff.html` | **LaTeX Diff** | Bilingual (`中文` / `EN`) token-level visual diff viewer for LaTeX manuscripts with actual in-document section/equation/figure numbering, exact line numbers, and diff-only PDF/MD/HTML/TeX/Patch export (English mode exports 100% English reports). |
| `html/bib-diff.html` | **BibTeX Diff** | Bilingual (`中文` / `EN`) standalone `.bib` comparator prioritizing entry- & field-level diffs with actual entry index & line spans, automatic line-number fallback, and PDF/MD/HTML/`.bib`/`.diff` diff-only export. |
| `html/research-briefing.html` | **Research Briefing** | *Nature/Science*-styled daily 06:00 briefing aggregating arXiv, HuggingFace Daily Papers, OpenAlex, GitHub, and HN launches (optional local DeepSeek editorial synthesis). |
| `html/xinan-evening-news.html` | **Daily Broadsheet** | Traditional broadsheet newspaper layout locking one edition per day (`06:00 → 06:00`) from live news feeds. |
| `html/waiting-lounge.html` | **Waiting Lounge** | Micro-break space while waiting for AI generations: context anchor, Braun tactile switchboard, color acuity, 2048, HCI/AI flashcards, eye-care breathing, & Schulte Grid (`3×3`–`6×6`). |
| `html/human-benchmark.html` | **Human Benchmark** | Full 8-in-1 cognitive & reflex suite (Reaction Time, Sequence Memory, Aim Trainer, Number/Verbal/Visual Memory, Chimp Test, Typing WPM) with Gaussian percentile curves. |
| `html/call-for-random.html` | **Call for Random** | Cryptographic RNG, 3D coin toss, Book of Answers, and multi-dice roller. |
| `html/meditation-orb.html` | **Meditation Orb** | Focus countdown timer with breathing light orb and synthesized Web Audio soundscapes. |
| `html/cyber-blessing.html` | **Cyber Blessing** | Digital wooden fish & three-bow incense burner with real-time Web Audio & Canvas smoke simulation. |
| `html/academic-shrine.html` | **Academic Shrine** | Traditional three-tier shrine for 17 target conferences/journals, editors, and reviewers, complete with wooden fish, bronze bell, eternal lamps, and robotic monk attendants. |

---

<a id="-简体中文"></a>

## 🇨🇳 简体中文

### 核心理念：Vibe Coding 单文件 HTML × Wallet 桌面集成

在 AI 辅助编程（**Vibe Coding**）时代，满足个人日常需求最轻快、最不易腐烂的软件形态，就是一个**完全自包含的单文件 `.html`**：
每当你冒出一个具体的个人需求——无论是论文 LaTeX 改动对比、每天早上六点定版的 arXiv/GitHub 科研早报、等 AI 时的舒尔特方格候机室、认知与反应基准测试，还是投顶会前的电子佛龛——你都可以通过 Vibe Coding，在几分钟内让 AI 把全部界面、样式、音效合成与交互逻辑写进**单独一个 `.html` 文件**里，零构建链路、零外部依赖。

但如果几十个 `.html` 散落在桌面、下载目录和浏览器书签里，很快就会杂乱失序；反过来，如果每写一个小工具都要走一遍前端工程化构建，甚至每次新增工具都要重新编译打包一次 macOS `.dmg`，又彻底破坏了 Vibe Coding 即写即用的爽快感。

**Wallet** 的设计初衷正是把这两者完美结合：
1. **用 Vibe Coding 产出单文件 `.html`**：只管针对自己的真实需求生成独立 `.html` 小工具，无需配置复杂的工程脚手架。
2. **用 Wallet 跨平台桌面集成（零重打包）**：**Wallet** 是基于 **Tauri v2 + Rust** 构建的超轻量（仅约 2 MB）、瑞士国际主义网格风**跨平台（macOS / Windows / Linux）**桌面端容器。写好的 `.html` 拖进 Wallet 即刻归档运行，**永远不需要为了新增或修改某个小工具而重新编译打包 `.dmg` 或 `.exe`**。
3. **原文件零侵入、随时独立分享**：Wallet 不会篡改磁盘上的 `.html` 源文件。每个工具既能在 Wallet 中统一检索与沉浸使用，也能随时单独发给别人双击用浏览器打开。

---

### 具体使用方法

#### 1. 安装与启动 Wallet
- **方式一（直接下载现成安装包 —— 仓库根目录及 [GitHub Releases](https://github.com/renwenze/wallet/releases/tag/v0.1.0)）**：
  - **Windows (x64)**：直接运行 [`Wallet_0.1.0_x64-setup.exe`](./Wallet_0.1.0_x64-setup.exe)（仅约 1.5 MB 安装包），或直接双击免安装绿色单文件版 [`Wallet_0.1.0_x64_portable.exe`](./Wallet_0.1.0_x64_portable.exe)。
  - **macOS (Apple Silicon)**：打开 [`Wallet_0.1.0_aarch64.dmg`](./Wallet_0.1.0_aarch64.dmg)（约 1.8 MB），将 **Wallet.app** 拖入 `Applications` 即可。
  - **Linux (Debian / Ubuntu x64)**：前往 [GitHub Releases](https://github.com/renwenze/wallet/releases/tag/v0.1.0) 下载 `Wallet_0.1.0_amd64.deb`。
- **方式二（从源码运行或自行打包）**：
  ```bash
  # 环境要求：macOS + Rust (cargo)
  # 1. 开发模式直接编译启动
  cd src-tauri
  cargo run

  # 2. 打包生成 macOS Wallet.app 与 .dmg 镜像（仅在修改 Wallet 宿主外壳本身时才需执行）
  npm run build:dmg
  ```

#### 2. 如何 Vibe Coding 一个完美适配 Wallet 的单文件 HTML
当你让 AI 帮你写一个新的小工具时，只需告诉它生成**零外部构建依赖的单文件 `.html`**，并在 `<head>` 中带上标题与可选的 SVG 图标即可：

```html
<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8">
  <!-- Wallet 会自动按 " — "、" - "、" | " 或 " · " 拆分出侧边栏的「主标题」与「副标题」 -->
  <title>工具主名称 — 一句话功能副标题</title>
  <!-- 可选：内联 SVG Data URI 图标，Wallet 侧边栏会自动解析展示；未提供时自动生成首字几何徽标 -->
  <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E...%3C/svg%3E">
</head>
```

#### 3. 将单文件 HTML 加入或更新到 Wallet 的 3 种方式
Wallet 运行时读取的本地工具目录位于各系统标准用户数据路径下：
- **macOS**：`~/Library/Application Support/Wallet/tools/`
- **Windows**：`%APPDATA%\Wallet\tools\`
- **Linux**：`~/.local/share/Wallet/tools/`
平时新增或修改任何 HTML 工具，有 **3 种零编译热接入方式**：
1. **直接拖拽导入**：把 `.html` 文件直接拖进 Wallet 左侧索引栏，松手即归档并打开。
2. **文件选择器导入（`⌘O`）**：点击左侧边栏 **`导入 HTML 工具 +`** 按钮（或按 `⌘O`），支持一次多选导入。
3. **目录直写 / AI 直接落盘同步**：点击左下角 **`DIR / 工具目录 ↗`** 在 Finder 中打开 `tools` 文件夹（或者让你的 AI Agent 在 Vibe Coding 完成后直接把 `.html` 写入该目录），随后点击 **`SYNC / 刷新索引 ↻`**（或条目右侧的 **`↻`**）即可秒级热刷新。

#### 4. 宿主快捷键与内置桥接能力
- **`⌘B`**：专注模式开关（一键收起/展开左侧瑞士网格边栏，让当前 HTML 工具占满整块画布）
- **`⌘K`**：快速聚焦工具检索框（按名称、副标题或文件名过滤）
- **`⌘O`**：调起 macOS 原生文件选择框导入新 `.html`
- **原生文件导出桥接**：单文件 HTML 内常规的 `Blob` / `data:` `<a download="xxx">` 下载操作会被 Wallet 内存桥接层自动接管，调起 macOS 原生保存对话框落盘。

---

### 项目目录结构

```text
wallet/
├── html/                         # 独立的 Vibe-Coded 单文件 HTML 工具目录（🚧 持续更新中）
│   └── README.md                 # 各单文件 HTML 工具的中英双语详细介绍图鉴
├── ui/                           # Wallet 宿主界面（瑞士国际主义平面网格风格，纯原生 HTML/CSS/JS）
├── src-tauri/                    # Tauri v2 Rust 后端（目录扫描、<head> 元数据与图标解析、文件导入导出）
├── scripts/
│   └── build-dmg.sh              # macOS .app 签名与 .dmg 镜像一键打包脚本
└── Wallet_0.1.0_aarch64.dmg      # 开箱即用的 macOS Apple Silicon 安装包（~2.0 MB）
```

> 📖 **单文件 HTML 工具详细介绍**：查看 **[`html/README.md`](./html/README.md)** 了解每个内置 `.html` 小工具的解决痛点与交互特性（**🚧 持续更新中**）。

## License

MIT
