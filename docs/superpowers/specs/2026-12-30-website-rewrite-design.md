# 官网重写设计（Rune Components Docs）

- 日期：2026-12-30
- 状态：已确认（用户确认设计后进入实施）
- 范围：移除旧零依赖静态官网 `website/`，用组件库自身（Rune 应用）重写为可预览、可交互的组件文档官网

## 1. 背景与目标

旧官网是零依赖静态 HTML（4 页 + 快照资产），不能体现组件库的交互能力，且维护时要靠 `sync-assets.mjs` 同步 Gallery 截图、`check.mjs` 校验链接与目录。新官网直接使用 `rune-components` 构建：

1. **整站即 Rune 应用**：同一套 Rust 视图可桌面运行（`cargo run -p rune-website`），也可编译 wasm32 在浏览器预览（`node scripts/website.mjs`）。
2. **参考 Ant Design 官网布局**：顶部导航 + 组件总览分组卡片 + 单组件多示例文档页 + 右侧锚点；局部参考 shadcn/ui 的明暗主题切换与预览卡。
3. **首版内容**：首页、组件总览（128 项 / 10 分类）、组件详情（约 40 个精选组件带实时可交互示例，覆盖全部 10 个分类）、指南、Token 页。旧「维护计划」页不上站，内容保留在 `docs/maintenance-plan.md`。
4. **彻底移除旧站**：删除 `website/` 下全部旧静态文件与资产；门禁 `scripts/check.sh` 第 6 步改为校验新站。

## 2. 非目标

- 不做 SSR / 搜索引擎收录（浏览器端为 canvas 渲染，rune Web 目标现状）。
- 不做移动端专属抽屉导航（窗口变窄时内容自动单列即可，首版不做折叠菜单）。
- 不保留旧站 URL（`/components.html`、`/guide.html` 等）。
- 不改变 `examples/web-preview` 与 `scripts/web-preview.mjs`。

## 3. 架构

### 3.1 Crate 与构建

- 新 crate：`website/`（package `rune-website`），加入根 `Cargo.toml` workspace members。
- `[lib] crate-type = ["cdylib", "rlib"]`：`src/lib.rs` 导出 `start()`，wasm32 下挂 `#[wasm_bindgen(start)]`；`src/main.rs` 调用 `rune_website::start()`，桌面可运行并可接受 `rune::run` 的无头参数（`--list-scenes` / `--scene` / `--snap` / `--tree`）。
- 依赖：`rune`、`rune-components`、`rune-icons`、`rune-tokens`（workspace）；wasm32 下 `wasm-bindgen`。
- `website/web/index.html`：最小加载页（沿用 web-preview 模板，标题改为 Rune Components，verifying 失败时展示错误文本）。
- 新增 `scripts/website.mjs`：与 `scripts/web-preview.mjs` 同流程（`cargo build -p rune-website --target wasm32-unknown-unknown` → `wasm-bindgen --target web --out-name app` → 复制 index.html 到 `target/website/`），本地静态服务默认 `http://127.0.0.1:4173/`；支持 `--release`、`--build-only`、`--serve-only`、`--port`；对无扩展名且不存在的路径回退 `index.html`（SPA fallback），保证刷新 `/components/button` 能回到应用。

### 3.2 路由

- `Route` 枚举：`Home`（`/`）、`Components`（`/components`）、`Component(String)`（`/components/{id}`）、`Guide`（`/guide`）、`Tokens`（`/tokens`）、`NotFound(String)`。
- `Route::from_path(path) -> Route` 与 `Route::path() -> String`，单元测试保证往返一致。
- 浏览器端：视图读取 `cx.current_url()` 解析路径为当前路由（URL 是唯一事实来源，`popstate` / 前进后退由 rune 运行时驱动重绘）；点击导航调用 rune 的 URL 导航 API（wasm 下 `push_url`）并同步更新状态。桌面端无 URL 时使用状态里的 `route`。
- 未知路径或未知组件 id → 404 视图（`Result` 或 `Empty` 组件 + 返回总览按钮），不 panic。

### 3.3 状态与主题

- `SiteState`：`dark`、`route`（桌面回退）、`catalog_search: TextEdit`、`palette_open` 等 UI 状态，以及 `demo: DemoState`（各示例的交互状态，按域分组在 `demos/`）。
- 主题缓存：与 Gallery 相同的 `OnceLock<Theme>` 缓存 `Theme::dark()/light()`；顶栏按钮切换。
- 明暗偏好：默认深色；浏览器端尝试用 `rune::web::storage` 读取/写入 `rc-theme`，失败时静默忽略（不阻塞渲染）。
- 浮层（Dialog、Drawer、Toast、Tooltip、Popover、CommandPalette、Dropdown 菜单等）统一挂到 `OverlayHost` / `layer: Vec<El>`，与 Gallery 一致。

## 4. 页面与视觉

### 4.1 全局顶栏（吸顶，高约 60px）

- 左：品牌标记（accent 渐变方块 + 图标）+ 「Rune Components」。
- 中：导航项「首页 / 组件 / 指南 / Token」，当前路由高亮（accent 文字 + 下划线或底色）。
- 右：搜索按钮（显示「搜索组件… ⌘K」，点击或快捷键打开 `CommandPalette`，可跳转页面与全部组件）、版本徽章 `v0.3.0`、主题切换图标按钮。
- 内容区最大宽度约 1200px 居中，页面底部有页脚（版权行、版本、仓库/文档链接文本）。

### 4.2 首页 `/`

1. Hero：大标题「Rune Components」+ 副标题（基于 Rune 的通用组件库）+ 简介；主按钮「开始使用」→ `/guide`、次按钮「组件总览」→ `/components`；徽章行（v0.3.0 · 128 项组件 · 10 分类 · 101 图标）。
2. 指标条：4 个 `Statistic`（128 组件 / 10 分类 / 101 图标 / 2 主题）。
3. 特性卡片网格（4 张）：Design Token（Aurora 明暗双主题、`from_palette` / `from_kit`）、完整组件体系（P0–P3）、无障碍与无头可测、Web 预览（同一视图桌面/浏览器）。
4. 快速开始代码卡：依赖片段与最小示例（带 `CopyButton`）。
5. 精选实时预览：Button、Switch、Slider、Progress 等 3–4 个可直接交互的卡片，点击可进入对应组件详情。

### 4.3 组件总览 `/components`

- 页头：标题、说明、计数（当前过滤结果数 / 128 项 / 10 分类）。
- 搜索框（`SearchInput`）：按组件名、摘要、API 关键字实时过滤；过滤后为空的分类隐藏，全部为空显示 `Empty`。
- 每个分类：分类标题 + 副标题 + 自动换行的卡片网格（每张卡片：组件名、状态徽章「稳定 / 部分完善」、摘要；整卡可点击进入 `/components/{id}`；有实时示例的组件显示小标记）。

### 4.4 组件详情 `/components/{id}`

- 面包屑：组件 / 分类名 / 组件名。
- 标题行：组件名 + 状态徽章；摘要；API 签名代码行（等宽，可复制）。
- 示例区：每个示例为一张卡片——示例标题与说明 + 预览区域（实时交互）+ 可选代码片段（`CodeBlock`）+ 复制按钮。
- 右侧栏（宽屏显示，窄屏落到内容下方）：本页锚点（各示例标题）；同分类组件列表（点击切换）；上一项 / 下一项组件。
- 无示例的组件：展示元信息、API 签名与提示「该组件的详细演示见 Gallery 或暂未提供在线示例」，并有同分类切换。

### 4.5 指南 `/guide`

分组：安装与依赖 / 最小示例 / 主题与 Token / 表单与校验 / 选择器与浮层 / Gallery 与快照 / 测试与门禁 / 暂缓项与边界。
- 左侧锚点栏列出全部章节（可点击跳转），内容区每章为标题 + 段落 + 代码块（带复制）+ 可选 `Callout` 提示。
- 文案从旧 `website/guide.html` 迁移更新（官网预览命令改为 `node scripts/website.mjs` 等）。

### 4.6 Token 页 `/tokens`

实时读取当前 `Theme`：
- 语义色板：按角色分组（表面/背景、文字、边框、强调、状态色 success/warning/danger/info 等），每个色块显示角色名与 `#rrggbb`，切换主题即时变化。
- 字体层级：display / heading / subheading / body / small / caption / mono 样张。
- 圆角、间距、阴影、动效（时长/缓动曲线代号）等 token 样例。
- 说明文字注明如何通过 `Theme::from_palette` / `from_kit` 定制。

## 5. 数据模型

- `catalog.rs`：
  - `ComponentStatus { Stable, Partial }`
  - `ComponentMeta { id: &'static str, name: &'static str, status: ComponentStatus, summary: &'static str, api: &'static str, demo: Option<DemoId> }`
  - `Category { id: &'static str, title: &'static str, subtitle: &'static str, items: &'static [ComponentMeta] }`
  - `CATALOG: &[Category]`（10 分类 / 128 项，迁移自旧 `website/data/components.js`）、`VERSION: &str = "0.3.0"`、`ICON_COUNT: usize = 101`。
  - 查询辅助：`find(id) -> Option<(&Category, &ComponentMeta)>`、`total()`、`neighbors(id) -> (Option<&ComponentMeta>, Option<&ComponentMeta>)`。
- `DemoId` 枚举列出所有带实时示例的组件；`demos::view(id, state, ...) -> Option<El>` 负责生成示例卡片；`ComponentMeta.demo == Some(id)` 与 demo 实现一一对应（单测保证）。
- 约 40 个实时示例（覆盖全部 10 分类）：
  - 基础与主题：Icon
  - 操作：Button、SegmentedControl、ToggleGroup、CopyButton
  - 表单与输入：TextInput、NumberInput、PasswordInput、TagsInput、Checkbox、RadioGroup、Switch、Slider、Rating
  - 选择器与日期时间：Select、MultiSelect、Combobox、DatePicker
  - 展示：Badge、Alert、Accordion、Progress、Table、Statistic、CodeBlock
  - 导航：Tabs、Breadcrumb、Pagination、Steps、Dropdown
  - 反馈与浮层：Dialog、Drawer、Toast、Tooltip、Popover
  - 应用布局：Toolbar
  - 图表：LineChart、BarChart、PieChart
  - 编辑器与重型组件：AnsiLog
  - 注：若个别示例受组件 API 复杂度限制，可在同一分类内替换为等价组件，数量保持约 40。

## 6. 代码结构（单文件 ≤ 800 行）

```
website/
  Cargo.toml
  web/index.html
  src/
    lib.rs            # start() 与 wasm_bindgen 入口
    main.rs           # 桌面 / 无头入口
    route.rs          # Route 枚举、解析/生成、导航辅助
    catalog.rs        # 10 分类 / 128 项元数据 + 查询
    content/{mod, guide}.rs   # 指南文案（结构化段落/代码/提示）
    state.rs          # SiteState + DemoState
    view.rs           # 顶栏 / 内容 / 页脚 / OverlayHost 装配
    ui.rs             # 站点公共 UI 构件（页头、DemoCard、代码块、锚点栏、页脚）
    pages/{mod, home, components, component, guide, tokens}.rs
    demos/{mod, actions, inputs, selects, display, navigation, overlays, data}.rs
```

## 7. 质量门禁与测试

- `cargo test -p rune-website`（不依赖 GPU）：
  1. 目录完整性：10 个分类、128 项、每分类非空、id 唯一且 kebab-case、状态仅两种。
  2. README 一致性：移植旧 `website/check.mjs` 规则——目录每个组件名主名（`/` 前、去括号）出现在 README.md 中；`VERSION` 出现在 `CHANGELOG.md` 的 `[version]` 段。
  3. Demo 映射：每个 `Some(DemoId)` 都有实现且 `DemoId` 无重复；带示例的组件数量 ≥ 30 且覆盖 10 个分类。
  4. 指南章节数与 id 唯一；路由 `from_path` / `path` 往返一致；未知路径落到 `NotFound`。
- `scripts/check.sh` 第 6 步改为：
  ```sh
  step "6/6 website checks (cargo test -p rune-website + headless scene)"
  cargo test -p rune-website
  cargo run -p rune-website -- --scene components --tree target/snaps/website-components.json
  ```
  具体场景名以实施为准（`--scene` 复用 `rune::run` 无头能力，其余场景用于本地截图抽查）。
- 构建验证：`node scripts/website.mjs --build-only` 成功（wasm 产物写入 `target/website/`）；`cargo clippy --workspace --all-targets` 清零。

## 8. 移除与文档同步清单

| 位置 | 变更 |
|---|---|
| `website/` 旧文件 | 全部删除：`index.html`、`components.html`、`guide.html`、`maintenance.html`、`styles.css`、`site.js`、`serve.mjs`、`check.mjs`、`sync-assets.mjs`、`data/components.js`、`assets/*.png` |
| `Cargo.toml` | workspace members 增加 `website` |
| `scripts/website.mjs` | 新增构建 + 预览 + SPA fallback |
| `scripts/check.sh` | 第 6 步改为新站校验 |
| `README.md` | 官网命令改为 `node scripts/website.mjs`；目录结构更新；组件清单同步说明改为 `website/src/catalog.rs` |
| `AGENTS.md` | 命令、结构、测试说明中官网相关内容更新（移除 `website/check.mjs`、`sync-assets.mjs`、`serve.mjs` 描述） |
| `docs/maintenance-plan.md` | 官网文档表、版本流程、发布流程、质量门禁、官网维护章节改为新站（wasm 构建产物 `target/website/`） |
| `CHANGELOG.md` | `[Unreleased]` 记录官网重写（Changed / Removed） |
| `examples/web-preview`、`scripts/web-preview.mjs` | 不变 |

## 9. 验证方式

1. `cargo test --workspace`、`cargo check --workspace --all-targets`、`cargo clippy --workspace --all-targets`。
2. `cargo run -p rune-website -- --list-scenes`，对各页面场景（如 `home` / `components` / `component-button` / `guide` / `tokens`）输出无头快照到 `target/snaps/` 并抽查。
3. `node scripts/website.mjs --build-only` 后用 `node scripts/website.mjs --serve-only` 启动本地服务，浏览器实测：顶栏导航、明暗切换、组件搜索与过滤、详情页示例交互、浮层、浏览历史前进后退与刷新直达。
4. `bash scripts/check.sh`（或在 Windows 上用 Git Bash）全量门禁。

## 10. 风险与应对

- **wasm 包体与构建时间**：debug wasm 较大（web-preview 约 110MB），本地预览可接受；发布用 `--release`。
- **canvas 渲染限制**：文本不可选中，代码片段均配 `CopyButton`；SEO 非目标。
- **URL 导航 API 跨端差异**：统一经 `route.rs` 的导航辅助，wasm 下用 rune URL API，非 wasm 回退内存路由；无头场景不依赖浏览器 history。
- **窄屏适配**：顶栏导航项在窄窗口下用横向滚动或折叠为图标按钮；详情页右栏在内容下方堆叠。
