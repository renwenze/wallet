# Vibe-Coded Single-File HTML Collection · 单文件 HTML 工具集

> **🚧 Status: Continuously Updated · 持续更新中**
> New standalone `.html` micro-tools are continuously vibe-coded and added here whenever new research, productivity, or daily-life needs arise.
> 随着日常科研、写作与生活灵感不断涌现，本目录下的零依赖单文件 `.html` 小工具将**持续更新扩充中**……

<p>
  <a href="#-english-catalog">🌐 English Catalog</a> · <a href="#-中文工具图鉴">🇨🇳 中文工具图鉴</a>
</p>

---

<a id="-english-catalog"></a>

## 🌐 English Catalog

Every `.html` file in this directory is a **100% self-contained, zero-build single-file web application** (all HTML, CSS, SVG graphics, Canvas animations, and Web Audio synthesis packed into one file):
- **Use Standalone**: Download any single `.html` file and double-click it to open in Safari, Chrome, or Edge on any OS.
- **Use Inside Wallet**: Drag any `.html` file into **Wallet.app** (or drop it into `~/Library/Application Support/Wallet/tools/`) for unified macOS desktop access without rebuilding any installer.

### 1. Academic & Writing Productivity

#### 📄 [`latex-diff.html`](./latex-diff.html) — *LaTeX Visual Diff (Bilingual 中文 / EN)*
- **What it solves**: Quickly inspecting token-level and line-level edits between two versions of a LaTeX manuscript before submission or during co-author revisions — without running `latexdiff` or a local TeX distribution.
- **Highlights**: LaTeX-aware tokenizer, side-by-side and unified diff views, **bilingual UI (`中文 | EN`) with 100% English exports in `EN` mode**, actual in-document structural numbering (`§1`, `Eq. (1)`, `Fig. 1`, `Table 1`, `Ref [2]`) alongside exact line numbers, and multi-format **Diff-Only Result export** (offline multi-page A4 **PDF**, Markdown, standalone HTML, TeX, and `-U0` patch).

#### 📚 [`bib-diff.html`](./bib-diff.html) — *BibTeX Entry-First Diff (Bilingual 中文 / EN)*
- **What it solves**: Comparing two `.bib` bibliography files without false alarms from reordered entries, pinpointing added/deleted citations and field-level upgrades (e.g. `@misc` arXiv preprint → `@inproceedings` accepted venue).
- **Highlights**: **Bilingual UI (`中文 | EN`) with pure-English exports in `EN` mode**; prioritizes grouping & exporting by **BibTeX Entry (`@type{key}`)** and changed fields (showing actual entry index & exact line ranges), automatically falling back to line numbers when no BibTeX entries exist; supports offline multi-page A4 **PDF**, Markdown, HTML, `.bib`, and `.diff` diff-only exports.

#### 🔬 [`research-briefing.html`](./research-briefing.html) — *Daily Academic Briefing (Nature / Science Style)*
- **What it solves**: Filtering daily noise across **LLM frontiers/architectures**, **Autonomous Agents (interaction, memory, safety)**, and **Human-Computer Interaction (HCI)** into one calm morning issue.
- **Highlights**:
  - **Once-Per-Day Edition Lock (`06:00 → 06:00`)**: Generates at most one cached edition per day from the past 24 hours of arXiv, HuggingFace Daily Papers, OpenAlex, GitHub repositories, and Hacker News launches.
  - **Editorial Synthesis (Optional)**: Works out-of-the-box with zero API keys; optionally accepts a local-only DeepSeek API key (stored strictly in local `localStorage`) for *Nature/Science News & Views*-style bilingual commentary.

---

### 2. Daily Broadsheet

#### 🗞️ [`xinan-evening-news.html`](./xinan-evening-news.html) — *6:00 AM Daily Broadsheet Newspaper*
- **What it solves**: Turning fragmented 24-hour news streams into a tactile, finite morning newspaper page rather than an endless doomscroll.
- **Highlights**: Classic Chinese broadsheet multi-column layout, strict `06:00 → 06:00` daily edition lock (one edition per day), zero-key live feeds, and optional local DeepSeek chief-editor prose typesetting.

---

### 3. Focus, Cognitive Benchmark & AI Waiting Lounge

#### ☕ [`waiting-lounge.html`](./waiting-lounge.html) — *Waiting Lounge (While Waiting for AI)*
- **What it solves**: Keeping your mind engaged — without losing your train of thought — during 30-second to 5-minute AI code/paper generation waits.
- **Highlights**:
  - **Context Anchor & Wait Timer**: Jot down *"What task am I waiting on?"* at the top bar so you snap right back when the AI finishes.
  - **5 Micro-Zones**: (A) Braun-inspired tactile switchboard & magnetic particle canvas, (B) Color acuity test & auto-saved 2048, (C) 45 HCI / LLM / academic-writing flashcards, (D) `∞` smooth-pursuit eye-tracking & 4-4-4 box breathing, and (E) **Schulte Grid (`3×3`–`6×6`)** with persistent Personal Best (PB) and Ao5 records.

#### ⚡ [`human-benchmark.html`](./human-benchmark.html) — *8-in-1 Human Benchmark Suite*
- **What it solves**: Full offline recreation of the classic cognitive & reflex benchmark suite with local personal record tracking.
- **Highlights**: Includes all 8 tests — **Reaction Time** (zero-latency green trigger), **Sequence Memory**, **Aim Trainer**, **Number Memory**, **Verbal Memory** (bilingual word pools), **Chimp Test**, **Visual Memory**, and **Typing Test (WPM)** — complete with SVG Gaussian population percentile curves and exportable personal reports.

#### 🔮 [`meditation-orb.html`](./meditation-orb.html) — *Luminous Orb Focus & Meditation Timer*
- **What it solves**: Rapidly calming visual overload before deep writing or reading sessions.
- **Highlights**: Breathing luminous orb countdown timer paired with procedural Web Audio meditation soundscapes and one-click mute control.

---

### 4. Academic Rituals, Zen & Randomness

#### 🏛️ [`academic-shrine.html`](./academic-shrine.html) — *Electronic Academic Shrine*
- **What it solves**: A lighthearted yet authentically crafted traditional temple shrine for personal pre-submission prayers and mental calm.
- **Highlights**:
  - **Three-Tier Spirit Tablets**: Enshrine any of **17 individual target conferences & journals** (`ACM CCS`, `IEEE S&P`, `USENIX Security`, `NDSS`, `NeurIPS`, `ICML`, `ICLR`, `ACL`, `EMNLP`, `NAACL`, `TIFS`, `SIGIR`, `AAAI`, `TOCHI`, `IJHCS`, `CHI`, `CSCW`, or custom venues) on the highest central seat, flanked by **Editor / PC Chair** (left) and **Reviewers** (right).
  - **Full Temple Rituals & Robotic Monks**: Three-bow incense offering with rising smoke, **sandalwood wooden fish (`M`)**, **hanging bronze temple bell (`B`)**, **eternal butter lamps**, local wish plaques, fortune slips, and two interactive **Robotic Monk Attendants** (*Hui-Suan* & *Cheng-Shen*, supporting auto wooden-fish accompaniment).

#### 🪷 [`cyber-blessing.html`](./cyber-blessing.html) — *Cyber Blessing (Wooden Fish & Incense)*
- **What it solves**: A clean, minimalist sanctuary for tapping a digital wooden fish or lighting three sticks of sandalwood incense.
- **Highlights**: Web Audio hollow-wood resonance synthesis, three-bow incense lighting, and smooth Canvas smoke plume physics.

#### 🎲 [`call-for-random.html`](./call-for-random.html) — *Call for Random*
- **What it solves**: Quick, fair everyday randomization and tie-breaking in one place.
- **Highlights**: Cryptographic (`crypto.getRandomValues`) range & batch random number generator, 3D coin toss, interactive *Book of Answers*, and multi-dice roller.

> *✨ More single-file HTML tools are continuously being added (`🚧 Continuously Updated`).*

---

<a id="-中文工具图鉴"></a>

## 🇨🇳 中文工具图鉴

本文件夹（`html/`）收纳了所有通过 **Vibe Coding** 产出的**零外部依赖、纯单文件 `.html` 小工具**（每个工具的界面、排版、SVG 图形、Canvas 物理粒子与 Web Audio 音效全部内嵌在单独一个文件中）：
- **独立使用**：任意下载其中一个 `.html` 文件，在电脑上双击即可直接用浏览器离线/即开运行。
- **Wallet 集成使用**：将 `.html` 拖入 **Wallet** 桌面端（或放入 `~/Library/Application Support/Wallet/tools/`），无需重新编译打包 DMG 即可热加载归档。

> 📌 **更新状态：🚧 持续更新中** —— 每当日常科研或生活中冒出新的高频小需求，都会随时通过 Vibe Coding 写成新的单文件 `.html` 补充进此目录。

---

### 一、科研写作与学术追踪

#### 1. 📄 [`latex-diff.html`](./latex-diff.html) — **LaTeX 改动对比（可视化 Diff · 中英双语）**
- **解决痛点**：改论文或合作者审阅时，无需在本机配置复杂的 `latexdiff` / TeX 环境，粘贴新旧两版 LaTeX 源码即可直观查看精细到词元（Token）级的增删改对比。
- **核心特性**：支持 **`中文 | EN` 双语实时切换**（英文模式下所有导出报告均为 100% 纯英文，可直接用于国际会议/期刊 Rebuttal）；自动推算**文中实际结构编号**（`§2.1`、`公式 (1)` / `Eq. (1)`、`图 1`、`表 1`、`参考文献 [k]`）与**真实起止行号**；支持**仅含差异部分的 Diff Result 导出**（离线多页 A4 **PDF**、Markdown、彩色 HTML、仅差异 TeX 与零上下文补丁）。

#### 2. 📚 [`bib-diff.html`](./bib-diff.html) — **BibTeX 改动对比（文献条目级 Diff · 中英双语）**
- **解决痛点**：专门针对 `.bib` 参考文献库的独立对比工具，即使文献顺序被打乱也能按 Citation Key / DOI / 标题智能对齐，精准识别预印本转正（`@misc → @inproceedings`）、新增/删除条目与字段级微调。
- **核心特性**：支持 **`中文 | EN` 双语界面与纯英文导出**；比较与导出时**优先按 Bib 条目（`@type{key}`）及变动字段展示**（同时标注在文中的实际第几条文献与精确行号，无 Bib 条目时自动回退按行号展示）；同样内置离线多页 A4 **PDF**、Markdown、HTML、仅差异 `.bib` 与 `.diff` 导出。

#### 3. 🔬 [`research-briefing.html`](./research-briefing.html) — **科研早报（大模型 · 智能体 · 人机交互专刊）**
- **解决痛点**：每天面对海量预印本与开源仓库，聚焦追踪 **大模型（前沿与架构）**、**智能体（交互、记忆与安全）** 以及 **人机交互（HCI）交叉方向** 的过去 24 小时新进展与正式发布应用。
- **核心特性**：
  - *Nature / Science* 学术期刊级排版，严格遵循 **昨日 06:00 → 今日 06:00 每天最多定版一刊**（当日刷新秒开缓存，不重复拉取）。
  - 零 API Key 开箱直连 arXiv、HuggingFace Daily Papers、OpenAlex、GitHub 与 HN 新发布应用；亦可在本地填入个人 DeepSeek API Key（仅存于本机 `localStorage`，绝不写入文件）解锁学术主编深度导读。

---

### 二、每日定版资讯

#### 4. 🗞️ [`xinan-evening-news.html`](./xinan-evening-news.html) — **新安晚报（每日早六点定版新闻纸）**
- **解决痛点**：告别算法无限刷屏，把过去 24 小时（昨日早六点至今日早六点）的新闻浓缩进一张有版面秩序、读完即止的传统报章。
- **核心特性**：拟真纸媒报头、报耳与多栏排版，每天最多生成一版并本地落盘定格；默认免 Key 直连电讯源，同样支持本地可选接入 DeepSeek 总编润色成报章专栏与时评。

---

### 三、专注冥想、认知基准与「等 AI 候机室」

#### 5. ☕ [`waiting-lounge.html`](./waiting-lounge.html) — **Waiting Lounge（等 AI 候机室）**
- **解决痛点**：等大模型思考、跑代码或编译的 30 秒～5 分钟空档，刷短视频容易彻底断掉心流；这里提供「轻量解压又不丢上下文」的专属微休息站。
- **核心特性**：
  - **顶部思维锚点 + 等待计时器**：随手记下一句「我刚在等 AI 跑什么」，切回来一秒接上思路。
  - **五大微互动舱**：① 博朗风机械拨杆开关阵列与磁吸粒子画布；② 色彩敏锐度测试与自动存档 2048；③ 45 张 HCI / 大模型 / 英文论文高频句式闪卡；④ `∞` 轨迹护眼追随与 `4-4-4` 呼吸引导；⑤ **`3×3`～`6×6` 舒尔特方格（Schulte Grid）**（自动记录各阶最佳成绩 PB、近 5 次均值 Ao5 与历史曲线）。

#### 6. ⚡ [`human-benchmark.html`](./human-benchmark.html) — **Human Benchmark（八项人类认知与反应基准）**
- **解决痛点**：单文件完整复现经典的 8 项神经反射、空间闪存与工作记忆基准测试，所有成绩长期保存在本地。
- **核心特性**：包含 **反应速度（Reaction Time）**、**序列记忆（Sequence Memory）**、**瞄准训练（Aim Trainer）**、**数字记忆（Number Memory）**、**词汇记忆（中英双词库 Verbal Memory）**、**黑猩猩测试（Chimp Test）**、**视觉记忆（Visual Memory）** 与 **打字测速（Typing WPM）**，每项均配有人群正态分布超越百分比曲线与一键档案导出。

#### 7. 🔮 [`meditation-orb.html`](./meditation-orb.html) — **发光小球冥想（专注力倒计时训练）**
- **解决痛点**：写论文焦虑或注意力涣散时，通过呼吸节律光球做短时视觉锚定冥想。
- **核心特性**：自定义倒计时、柔和光晕呼吸律动、离线 Web Audio 合成冥想环境音景（支持随时手动开关音乐）。

---

### 四、学术祈福、电子禅意与随机工具

#### 8. 🏛️ [`academic-shrine.html`](./academic-shrine.html) — **电子佛龛（顶会 · 主编 · 审稿人祈福殿）**
- **解决痛点**：赶 Due 投稿与等审稿期间的个人赛博祈福与静心空间，整体参照传统寺庙大殿仪轨设计。
- **核心特性**：
  - **三尊阶梯神位**：最上方正中大牌位可自由切换奉上 **17 个独立目标顶会与顶刊**（`ACM CCS`、`IEEE S&P`、`USENIX Security`、`NDSS`、`NeurIPS`、`ICML`、`ICLR`、`ACL`、`EMNLP`、`NAACL`、`TIFS`、`SIGIR`、`AAAI`、`TOCHI`、`IJHCS`、`CHI`、`CSCW`，亦支持自定义输入），下层左配 **`主编 · PC Chair`**、右配 **`全体审稿诸公 / Reviewer #2`**，支持三尊同敬或专敬单尊。
  - **全套随堂法器与机巧僧侣随侍**：支持三拜请香插炉升烟、**敲紫檀木鱼（键 `M`）**、**撞青铜大梵钟（键 `B`）**、**点莲花长明灯（添香油亮殿）**、悬挂本机祈愿红牌与佛前求签；更有左右两位**机器人僧侣（「慧算」与「澄审」）**随侍行礼、开示护稿并可代敲木鱼伴读。

#### 9. 🪷 [`cyber-blessing.html`](./cyber-blessing.html) — **电子祈福（电子木鱼与敬香祈愿）**
- **解决痛点**：轻量纯粹的日常敲木鱼积功德与三拜敬香小页面。
- **核心特性**：物理木腔双共振峰合成音效、三鞠躬插香动画与实时袅袅青烟粒子。

#### 10. 🎲 [`call-for-random.html`](./call-for-random.html) — **Call for Random（随机数 · 硬币 · 答案之书 · 骰子）**
- **解决痛点**：把日常做决定或实验抽样常用的四种随机工具合而为一。
- **核心特性**：基于加密级随机源的范围/不重复批量随机数生成、立体翻转抛硬币、翻阅《答案之书》以及多颗骰子投掷统计。

---

*🚧 **持续更新中（Continuously Updated）**：后续新的 Vibe-Coded 单文件 `.html` 工具将继续在此目录归档更新。*
