# 官网重写实施计划（Rune Components Docs）

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> 执行方式：本计划由当前会话内联执行（用户已确认「写设计文档、实施计划并开始实现」）。按仓库规则，未获用户明确要求前不执行 git commit。

**Goal:** 移除零依赖静态官网，用 `rune-components` 自身重写一套可桌面运行、可 wasm 浏览器预览的组件文档官网（首页 / 组件总览 / 组件详情含约 40 个实时示例 / 指南 / Token）。

**Architecture:** 新增 workspace 成员 `website/`（包 `rune-website`，cdylib+rlib+bin）。视图全部用 `rune-components` 构建，状态在 `SiteState`，路由由 URL（`cx.current_url()`）驱动、点击导航通过 `Tx::push_url`；新增 `scripts/website.mjs` 构建 wasm 并本地服务于 4173 端口；`scripts/check.sh` 第 6 步改为新站单测 + 无头场景冒烟。

**Tech Stack:** Rust 2024 / rune（固定 rev 0d37cf92）/ rune-components / rune-icons / rune-tokens / wasm32 + wasm-bindgen / Node 脚本。

**Spec:** `docs/superpowers/specs/2026-12-30-website-rewrite-design.md`

## Global Constraints

- 颜色、字号、尺寸、文案只读 `&Theme`（`t.colors / t.typography / t.radius / t.metrics / t.labels`），禁止裸色值。
- 单文件 ≤ 800 行；`#![forbid(unsafe_code)]`；源码按域拆分。
- 不修改 `examples/web-preview` 与 `scripts/web-preview.mjs`。
- 不修改组件库 crate 的公共 API（除非发现缺陷，另行说明）。
- 提交信息遵循 Conventional Commits，但仅当用户要求时提交。
- 不提交密钥、绝对路径。

---

### Task 1: 移除旧静态站并搭建 `rune-website` 骨架 + 预览脚本

**Files:**
- Delete: `website/` 全部旧文件（`index.html`、`components.html`、`guide.html`、`maintenance.html`、`styles.css`、`site.js`、`serve.mjs`、`check.mjs`、`sync-assets.mjs`、`data/components.js`、`assets/*.png`）
- Modify: `Cargo.toml`（members 增加 `"website"`）
- Create: `website/Cargo.toml`、`website/src/lib.rs`、`website/src/main.rs`、`website/web/index.html`、`scripts/website.mjs`

**Interfaces:**
- Produces: `rune_website::start()`（桌面与 wasm 共用入口）；`node scripts/website.mjs [--release] [--build-only] [--serve-only] [--port N]`，产物目录 `target/website/`，默认端口 4173。
- Consumes: `rune::run(AppSpec::new(...))`、`wasm_bindgen(start)`。

- [ ] **Step 1:** 删除旧 `website/` 内容；在根 Cargo.toml members 末尾加 `"website"`。
- [ ] **Step 2:** 创建 `website/Cargo.toml`：

```toml
[package]
name = "rune-website"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false
description = "Official website for rune-components, built with rune-components itself."

[lib]
crate-type = ["cdylib", "rlib"]

[[bin]]
name = "rune-website"
path = "src/main.rs"

[dependencies]
rune = { workspace = true }
rune-components = { workspace = true }
rune-icons = { workspace = true }
rune-tokens = { workspace = true }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = { workspace = true }
```

- [ ] **Step 3:** `website/src/lib.rs` 最小版：`#![forbid(unsafe_code)]`，`#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))] pub fn start() { rune::run(spec()); }`，先放占位 view（`col().padding(32.0).child(text("Rune Components"))`），`main.rs` 调 `rune_website::start()`。
- [ ] **Step 4:** `website/web/index.html` 复制 `examples/web-preview/web/index.html` 结构，标题改 `Rune Components`。
- [ ] **Step 5:** 新建 `scripts/website.mjs`（由 `scripts/web-preview.mjs` 派生）：包名 `rune-website`、wasm 文件 `rune_website.wasm`、输出 `target/website`、模板 `website/web/index.html`、默认端口 `4173`；serve 时若路径无扩展名且文件不存在则回退返回 `index.html`（SPA fallback）；其余 TYPES、wasmBindgen()、日志前缀 `[website]` 照搬。
- [ ] **Step 6:** 验证：`cargo check -p rune-website --all-targets`、`cargo test -p rune-website` 通过。

---

### Task 2: 目录数据 `catalog.rs`（128 项 / 10 分类）

**Files:**
- Create: `website/src/catalog.rs`
- Test: `website/src/catalog.rs` 内 `#[cfg(test)] mod tests`

**Interfaces:**
- Produces:
  - `pub const VERSION: &str = "0.3.0";`
  - `pub const ICON_COUNT: usize = 101;`
  - `pub enum ComponentStatus { Stable, Partial }`，`impl ComponentStatus { pub fn label(self) -> &'static str }`
  - `pub struct ComponentMeta { pub id: &'static str, pub name: &'static str, pub status: ComponentStatus, pub summary: &'static str, pub api: &'static str, pub demo: Option<DemoId> }`
  - `pub struct Category { pub id: &'static str, pub title: &'static str, pub subtitle: &'static str, pub items: &'static [ComponentMeta] }`
  - `pub const CATALOG: &[Category] = &[...];`
  - `pub fn total() -> usize`、`pub fn find(id: &str) -> Option<(&'static Category, &'static ComponentMeta)>`、`pub fn neighbors(id: &str) -> (Option<&'static ComponentMeta>, Option<&'static ComponentMeta>)`、`pub fn category_index(id: &str) -> Option<usize>`
- 迁移规则：从旧 `website/data/components.js` 逐项搬 10 个分类（id 保持 `foundation` `actions` `inputs` `selects` `display` `navigation` `overlays` `layout` `charts` `heavy`），每项 `name/status/summary/api` 原样保留；`id` 由 `name` 生成 kebab-case（取 `/` 前主名、去括号、`ToggleGroup`→`toggle-group`、`OTPInput`→`otp-input`，重复则加分类前缀），完成后跑单测确认唯一。
- Demo 归属：为 §5 列表中 40 项填 `demo: Some(DemoId::X)`，其余 `None`。

- [ ] **Step 1:** 写单测：
```rust
#[test]
fn catalog_has_ten_categories_and_128_items() {
    assert_eq!(CATALOG.len(), 10);
    let count: usize = CATALOG.iter().map(|c| c.items.len()).sum();
    assert_eq!(count, 128);
    for c in CATALOG { assert!(!c.items.is_empty(), "category {} is empty", c.id); }
}

#[test]
fn ids_are_unique_kebab_case_and_statuses_valid() {
    let mut seen = std::collections::HashSet::new();
    for c in CATALOG {
        for item in c.items {
            assert!(seen.insert(item.id), "duplicate id {}", item.id);
            assert!(item.id.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-'), "bad id {}", item.id);
            let _ = item.status.label();
        }
    }
}

#[test]
fn catalog_matches_readme_and_changelog() {
    let readme = include_str!("../../README.md").replace(['`', '*'], "");
    for c in CATALOG {
        for item in c.items {
            let primary = item.name.split(" / ").next().unwrap();
            let primary = primary.split('(').next().unwrap().trim();
            assert!(readme.contains(primary), "README missing {}", primary);
        }
    }
    let changelog = include_str!("../../CHANGELOG.md");
    assert!(changelog.contains(&format!("[{}]", VERSION)), "CHANGELOG missing [{}]", VERSION);
}
```
- [ ] **Step 2:** 跑 `cargo test -p rune-website` 确认失败（模块不存在）。
- [ ] **Step 3:** 用脚本从旧 `components.js` 生成 Rust 条目文本（一次性 node 脚本打印到终端后粘贴进 `catalog.rs`），补 `find/neighbors/total`。
- [ ] **Step 4:** 跑 `cargo test -p rune-website` 通过；若 README 缺名，按旧 check.mjs 结果核对（旧站门禁本就要求通过，预期无需改 README）。

---

### Task 3: 路由 `route.rs`

**Files:**
- Create: `website/src/route.rs`

**Interfaces:**
- Produces:
  - `#[derive(Clone, Debug, PartialEq, Eq)] pub enum Route { Home, Components, Component(String), Guide, Tokens, NotFound(String) }`
  - `impl Route { pub fn from_path(path: &str) -> Route; pub fn path(&self) -> String; pub fn nav_label(&self) -> &'static str; pub fn title(&self) -> String }`
  - `pub fn path_from_url(url: &str) -> String`（剥离 scheme/host、query、fragment；`http://127.0.0.1:4173/components/button?x=1#top` → `/components/button`；相对 `/guide` 原样规范化）
  - `pub fn navigate<S: 'static>(s: &mut S, route: Route, tx: &mut rune::Tx)` 由 `view.rs` 用闭包封装（不放进 route.rs 以免泛型状态耦合）。
- 规则：`"" | "/" | "/index.html"` → Home；`/components` → Components；`/components/{id}`（非空）→ Component(id)（是否存在由页面层用 `catalog::find` 判定，不存在渲染 404）；`/guide` → Guide；`/tokens` → Tokens；其它 → NotFound(path)。

- [ ] **Step 1:** 写单测（往返、未知路径、带 query/fragment 的完整 URL）。
- [ ] **Step 2:** 实现 `route.rs` 并跑 `cargo test -p rune-website` 通过。

---

### Task 4: 状态、公共 UI 与页面装配 + 首页

**Files:**
- Create: `website/src/state.rs`、`website/src/ui.rs`、`website/src/view.rs`、`website/src/pages/mod.rs`、`website/src/pages/home.rs`
- Modify: `website/src/lib.rs`（`mod` 声明、AppSpec 场景）

**Interfaces:**
- `state.rs`:
  - `pub struct SiteState { pub dark: bool, pub route: Route, pub catalog_search: TextEdit, pub palette_open: bool, pub palette_query: TextEdit, pub palette_active: Option<String>, pub demo: DemoState }`
  - `impl Default`（`dark: true`，`route: Home`，`catalog_search: TextEdit::new("")`，`palette_query: TextEdit::new("")`）；`pub fn theme(&self) -> &'static Theme`（`OnceLock` 缓存明暗，同 Gallery `theme()`）；`pub fn toggle_theme(&mut self)`（切换并尝试 `rune::web::storage::set("rc-theme", ...)`，忽略错误；`Default` 中尝试 `storage::get("rc-theme")` 读到 `"light"` 时 `dark=false`）。
- `ui.rs`:
  - `pub fn chrome(s: &SiteState, route: &Route, body: El, layer: &mut Vec<El>) -> El` 或拆分：`header(s, t, route, &mut actions)`、`footer(t)`、`nav_link(t, label, target, active, route_owned) -> El`；
  - `pub fn page_header(t: &Theme, title: &str, description: &str) -> El`
  - `pub fn status_badge(t: &Theme, status: ComponentStatus) -> El`
  - `pub fn code_panel(t: &Theme, code: &str) -> El`（等宽字体文本 + `CopyButton`，用 `surface_sunken` 底、圆角、内边距；不依赖 CodeBlock 语言高亮）
  - `pub fn demo_card(t: &Theme, title: &str, desc: &str, preview: El, code: Option<&str>) -> El`（标题/说明 + 预览区 + 可选代码区）
  - `pub fn side_anchor(t: &Theme, title: &str, entries: &[(String, String)]) -> El`（`Anchor` 或自建列表；条目点击用 `ScrollArea` 内部锚点/或列表项，实际跳转若 API 不支持则用 `Anchor` 组件）。
  - 导航点击闭包签名统一：`move |s: &mut SiteState, tx: &mut Tx| { navigate_to(s, Route::Components, tx); }`，其中 `fn navigate_to(s: &mut SiteState, route: Route, tx: &mut Tx) { let _ = tx.push_url(&route.path()); s.route = route; }`。
- `view.rs`:
  - `pub fn view(s: &SiteState, cx: &mut Cx<SiteState>) -> El`
  - 路由来源：`let route = cx.current_url().map(|u| Route::from_path(&path_from_url(u))).unwrap_or_else(|| s.route.clone());`
  - 布局：`col().w_full().h_full().fill(t.colors.canvas)` → 顶栏（固定高度，不随滚动）→ `ScrollArea::vertical().key(format!("page-scroll-{}", route.key())).grow(1.0).min_h(0.0)` 包裹 `col().items_center().padding(...)` 内容（最大宽约 1200）→ 页脚 → 浮层：`OverlayHost`（layer 区）+ CommandPalette。
  - 路由分发：Home / Components / Component(id) / Guide / Tokens / NotFound → 404 视图（`Result` 或 `Empty` + 「返回组件总览」按钮）。
- 场景：`AppSpec` 的 `scenes`：`default`、`home`、`home-light`、`components`、`components-light`、`component-button`、`component-table`、`guide`、`tokens`、`tokens-light`、`not-found`；同时补 `min_size: Some((960.0, 640.0))`、窗口 `(1280.0, 860.0)`、标题 `Rune Components`。

- [ ] **Step 1:** 实现 `state.rs`（DemoState 先空结构）、`ui.rs` 的顶栏/页脚/导航/页面标题/状态徽章/代码面板/示例卡。
- [ ] **Step 2:** 实现 `pages/home.rs`：Hero、指标条（`Statistic` 4 个）、特性卡片（`Card` 4 张）、快速开始代码卡（`CopyButton`）、精选实时预览（先复用后续 demos 的 Button / Switch / Slider / Progress，若 demos 未就绪先放按钮导航卡，Task 9/10 完成后替换）。
- [ ] **Step 3:** 实现 `view.rs` 装配与路由分发（先分发 Home + 404 占位）。
- [ ] **Step 4:** 跑 `cargo check -p rune-website --all-targets` 通过；`cargo run -p rune-website -- --list-scenes` 列出场景。

---

### Task 5: 组件总览页 `pages/components.rs`

**Files:**
- Create: `website/src/pages/components.rs`

**Interfaces:**
- Consumes: `catalog::CATALOG`, `ui::*`, `SiteState`。
- 顶部：页头（标题「组件总览」+ 说明）+ 计数（过滤命中 / 128 项 / 10 分类）。
- 搜索：`SearchInput`（或复用 `TextInput` 带搜索图标）绑定 `s.catalog_search`，`on_change` 重绘；匹配规则：忽略大小写匹配 `name/summary/api/id`。
- 分类区：每个有命中的分类显示 `分类标题 + subtitle` 与卡片网格（用 `flex_wrap` 实现：每张卡 `width ~ 272.0` + `grow` 限宽或用行分组；简单做法：`row().flex_wrap().gap(12.0)` 每卡 `.w(260.0)`）。
- 卡片：`Card` 或自建可点击容器（`on_press` 需要 `Column`/容器点击 API——若 `Card` 无可点击事件，则卡内用 `Link` 或 `Button` 触发导航；查 `el()`/`col()` 的 `on_click` 是否可用，gallery 中 `ListRow` 可点击可参考），显示名称、状态徽章、摘要、有示例时的「可交互」小 Badge。
- 空结果：`Empty` 组件展示提示 + 清除搜索按钮。

- [ ] **Step 1:** 实现页面并接入 `view.rs` 分发。
- [ ] **Step 2:** `cargo check -p rune-website` 通过；headless 快照 `cargo run -p rune-website -- --scene components --snap website-components.png` 检查（目检图片）。

---

### Task 6: 组件详情页 `pages/component.rs`

**Files:**
- Create: `website/src/pages/component.rs`

**Interfaces:**
- `pub fn view(s: &SiteState, t: &Theme, id: &str, layer: &mut Vec<El>) -> El`
- 查找 `catalog::find(id)`；`None` → 404 视图。
- 顶部：`Breadcrumb`（组件 → 分类 → 名称，前两级可点击）；标题行 + 状态徽章；摘要；API 代码行（`code_panel` 紧凑版）。
- 布局：`row().items_start().gap(24.0).flex_wrap()`：主列 `grow(1.0).min_w(0.0)`（示例卡片区），右栏 `.w(240.0)`（本页锚点：各示例标题；同分类组件列表；上一项/下一项按钮）。
- 示例区：若 `meta.demo = Some(d)` → `demos::view(d, &mut DemoCtx { state, t, layer, ... })` 返回 `Vec<El>`（每个示例一张 `demo_card`）；无示例 → 说明卡（提示暂无在线示例 + 引导去指南/Gallery）。
- 分类内切换：`catalog::neighbors(id)` 提供 prev/next `ComponentMeta`，按钮 `on_press` 导航。
- 锚点跳转：若 `Anchor` 组件支持 `scroll_to`/id 定位，则按组件 API 接；否则本页锚点以「同页示例清单」呈现（列表项滚动目标用 `ScrollArea` 控制 API，不存在时保留为导航清单并说明）。

- [ ] **Step 1:** 实现页面与 `ScrollArea` 锚点（按可用 API 取舍）。
- [ ] **Step 2:** 接入 `view.rs`；headless 快照 `--scene component-button --snap website-component.png` 目检。

---

### Task 7: 指南页 `pages/guide.rs` + `content/guide.rs`

**Files:**
- Create: `website/src/content/mod.rs`、`website/src/content/guide.rs`、`website/src/pages/guide.rs`

**Interfaces:**
- `content/guide.rs`:
  ```rust
pub struct GuideSection { pub id: &'static str, pub title: &'static str, pub blocks: &'static [Block] }
pub enum Block { Paragraph(&'static str), Code { lang: &'static str, code: &'static str }, Tip(&'static str) }
pub const GUIDE: &[GuideSection] = &[ /* 8 章 */ ];
```
- 8 章：`install` 安装与依赖、`first-component` 最小示例、`theming` 主题与 Token、`forms` 表单与校验、`selects-overlays` 选择器与浮层、`gallery` Gallery 与快照、`testing` 测试与门禁、`deferred` 暂缓项与边界。文案从旧 `website/guide.html` 迁移，并把官网预览命令改为 `node scripts/website.mjs`；安装/最小示例以 README 快速开始为准（git 依赖 + `Theme` + `Button` 示例）。
- `pages/guide.rs`：左侧锚点栏（`col` 宽 220，列出 8 章）+ 右侧内容列（每章标题 + 段落/代码/提示块）。代码块用 `ui::code_panel`。
- 单测（`content/guide.rs`）：8 章、id 唯一、每章至少 1 个段落块、至少含 1 个 Code 块。

- [ ] **Step 1:** 读取旧 `website/guide.html` 正文迁移为结构化常量（旧文件在 Task 1 删除，迁移前先抄出文案；可从 git 历史取回参考）。
- [ ] **Step 2:** 实现页面并接入路由；`cargo test -p rune-website`、`cargo check` 通过。

---

### Task 8: Token 页 `pages/tokens.rs`

**Files:**
- Create: `website/src/pages/tokens.rs`

**Interfaces:**
- 读取 `&Theme` 实时值：
  - 语义色板 `t.colors`：按组展示（表面：canvas/surface/surface_raised/surface_sunken/surface_hover/surface_active/surface_disabled/overlay；文字：text/text_muted/text_subtle/text_disabled；边框：border/border_subtle/border_strong；强调：accent/accent_hover/accent_soft/on_accent；状态：success/warning/danger/info 各 `StatusPalette` 5 字段）。先 grep `Palette` 完整字段名再写全。
  - 每个色块：`el().size(56,56).radius(...).fill(color).border(...)` + 角色名（mono）+ `ui::hex6(color)`（`Color::hex()` 截 7 字符）。
  - 字体层级样张：`t.typography`（display/heading/subheading/body/small/caption/mono 等实际字段）逐项样例文本。
  - 圆角/间距/阴影/动效：读 `t.radius`、`t.metrics`、`t.spacing`、`t.elevation`、`t.motion` 实际字段生成样例块/说明。
  - 底部说明 `Theme::light()/dark()/from_palette()/from_kit()` 定制方式。
- 依赖明暗切换自然更新（view 每次用当前 `s.theme()` 重建）。

- [ ] **Step 1:** grep `crates/rune-tokens/src/theme.rs` 确认全部字段后实现页面。
- [ ] **Step 2:** 接入路由；快照 `--scene tokens --snap website-tokens.png` 与 `tokens-light` 目检。

---

### Task 9: 实时示例第一批（操作 / 输入 / 选择）

**Files:**
- Create: `website/src/demos/mod.rs`（`DemoId` 枚举、`DemoState`、`pub fn view(...)` 分发、`pub fn has_demo(id) -> bool`、`pub fn demo_count() -> usize`）
- Create: `website/src/demos/actions.rs`（Button、SegmentedControl、ToggleGroup、CopyButton）
- Create: `website/src/demos/inputs.rs`（TextInput、NumberInput、PasswordInput、TagsInput、Checkbox、RadioGroup、Switch、Slider、Rating）
- Create: `website/src/demos/selects.rs`（Select、MultiSelect、Combobox、DatePicker）

**Interfaces:**
- `DemoId` 枚举成员与 `catalog.rs` 中 `demo: Some(DemoId::X)` 对应：`Icon, Button, SegmentedControl, ToggleGroup, CopyButton, TextInput, NumberInput, PasswordInput, TagsInput, Checkbox, RadioGroup, Switch, Slider, Rating, Select, MultiSelect, Combobox, DatePicker, Badge, Alert, Accordion, Progress, Table, Statistic, CodeBlock, Tabs, Breadcrumb, Pagination, Steps, Dropdown, Dialog, Drawer, Toast, Tooltip, Popover, Toolbar, LineChart, BarChart, PieChart, AnsiLog`。
- `DemoState` 含各示例状态字段（参考 `examples/gallery/src/state.rs` 与对应页面复制/精简），例如：`clicks: u32`、`segment: usize`、`toggles: Vec<bool>`、`search: TextEdit`、`email: TextEdit`、`remember: bool`、`plan: String`、`notify: bool`、`volume: f32`、`rating: f32`（或 u8，以组件 API 为准）、`tags: Vec<String>`、`tags_open: bool`、`tags_selected: Vec<String>`、`role: String`、`role_open: bool`、`multi_open: bool`、`multi_search: TextEdit`、`city: String`、`city_edit: TextEdit`、`city_open: bool`、`date: … `（以 DatePicker API 与 Gallery 写法为准）、`password: TextEdit`、`number: TextEdit`、`checked: Vec<bool>` 等。
- 每个 demo 函数：`pub fn xxx(t: &Theme, d: &mut DemoState, layer: &mut Vec<El>) -> Vec<El>`，返回该组件的 1–2 张示例卡（用 `ui::demo_card`；代码片段用 `const CODE` 字符串）。
- `DemoState: Default` 初始化所有字段（直接`TextEdit::new("")` 等，不依赖运行环境）。

- [ ] **Step 1:** 读 `examples/gallery/src/pages/{actions,inputs,selects,forms}.rs` 与 `state.rs`，按组件真实 API 编写 `actions.rs`、`inputs.rs`、`selects.rs`。
- [ ] **Step 2:** `demos/mod.rs` 分发；`cargo check -p rune-website --all-targets` 通过。
- [ ] **Step 3:** 写单测：每个 `DemoId` 不重复；`catalog` 中 `Some(demo)` 数量 ≥ 30 且覆盖 10 个分类；`has_demo` 与 `DemoId::ALL` 一致。

---

### Task 10: 实时示例第二批（展示 / 导航 / 浮层 / 布局 / 图表 / 重型）

**Files:**
- Create: `website/src/demos/display.rs`（Icon、Badge、Alert、Accordion、Progress、Table、Statistic、CodeBlock）
- Create: `website/src/demos/navigation.rs`（Tabs、Breadcrumb、Pagination、Steps、Dropdown）
- Create: `website/src/demos/overlays.rs`（Dialog、Drawer、Toast、Tooltip、Popover）
- Create: `website/src/demos/data.rs`（Toolbar、LineChart、BarChart、PieChart、AnsiLog）

**Interfaces:**
- 同上 `pub fn xxx(t, d, layer) -> Vec<El>` 约定；浮层（Dialog/Drawer/Toast/Dropdown 菜单/Tooltip/Popover）需把层元素 push 到 `layer`（供 `view.rs` 挂 `OverlayHost`），参考 `examples/gallery/src/pages/{display,overlays,navigation,layout,advanced}.rs`。
- 额外 `DemoState` 字段：`icon_filter`?（可选）、`alert_visible: bool`、`open_sections: Vec<String>`、`progress: f32`、`tab: String`、`page: usize`、`step: usize`、`dialog_open: bool`、`dialog_name: TextEdit`、`drawer_open: bool`、`toast: Option<…>`、`toast_count: u32`、`popover_open: bool`、`dropdown_open: bool`、`last_action: String` 等（按实际页面 API 增删）。
- 首页「精选实时预览」替换为真实的 Button / Switch / Slider / Progress 示例（复用 demos 中状态）。

- [ ] **Step 1:** 读对应 gallery 页面源码，编写 4 个 demo 文件并接入分发。
- [ ] **Step 2:** `cargo check -p rune-website --all-targets` 通过；`cargo test -p rune-website` 通过。

---

### Task 11: 无头场景、交互测试与场景冒烟

**Files:**
- Modify: `website/src/lib.rs`（或独立 `website/src/app.rs`）：`pub fn spec() -> AppSpec<SiteState>` 暴露 scenes 列表。
- Test: `website/src/app.rs`（或 `lib.rs`）`#[cfg(test)] mod tests`

**Interfaces:**
- scenes（`&'static [(&'static str, fn(&mut SiteState))]`）：`default`、`home`、`home-light`、`components`、`components-light`、`component-button`、`component-table`、`component-icon`、`guide`、`guide-light`、`tokens`、`tokens-light`、`not-found`。
- 新增 `website/src/browser.rs`? 不需要；用 rune 的 `Runtime` 无头测试（参考 `examples/gallery/src/main.rs` 现有 tests）写 2–3 个冒烟测试：
  - 渲染 `components` 场景一帧不 panic；`home` 场景含「Rune Components」文本元素；
  - 导航场景：构造 `SiteState` 后调用一个纯函数 `navigate_state(&mut s, Route::Guide, &mut tx)`? 改为纯函数 `apply_navigation(&mut SiteState, Route)` 便于测试；browser 历史请求通过 `Runtime::take_history_requests` 验证 `tx.push_url`（若 Runtime 在 headless 里记录，需按 rune-el 文档断言）。
  - 如 Runtime API 在上述测试里编译/行为不符，则退化为：`cargo run -p rune-website -- --scene components --tree target/snaps/website-components.json` 作为脚本冒烟（check.sh 使用），单测只保留纯逻辑（catalog/route/guide/demo 映射）。

- [ ] **Step 1:** 实现 scenes 与 `spec()`。
- [ ] **Step 2:** 写单测并跑 `cargo test -p rune-website` 通过。
- [ ] **Step 3:** 运行 `cargo run -p rune-website -- --list-scenes` 和 `cargo run -p rune-website -- --scene components --tree target/snaps/website-components.json` 验证。

---

### Task 12: 质量门禁与文档同步

**Files:**
- Modify: `scripts/check.sh`（第 6 步）
- Modify: `README.md`、`AGENTS.md`、`docs/maintenance-plan.md`、`CHANGELOG.md`

**变更内容：**
- `scripts/check.sh` 第 6 步：
```sh
step "6/6 website checks (cargo test -p rune-website + headless scene)"
cargo test -p rune-website
cargo run -p rune-website -- --scene components --tree target/snaps/website-components.json
```
（若 Task 11 验证的命令形式不同，以实测可用命令为准。）
- `README.md`：目录结构 `website/` 描述改为 `rune-website` crate；预览命令 `node scripts/website.mjs`；组件清单同步说明改为 `website/src/catalog.rs`；删除 `website/assets`、`sync-assets.mjs` 等旧描述。
- `AGENTS.md`：Setup commands 官网行改 `node scripts/website.mjs`（构建 wasm 预览 4173）+ `cargo run -p rune-website`；Project layout 的 `website/` 条目更新；Testing instructions 官网校验改为 `cargo test -p rune-website`（或 check.sh 第 6 步）；「新增/修改组件需同步」列表把 `website/data/components.js` 改为 `website/src/catalog.rs`；删除「涉及官网截图时运行 sync-assets」。
- `docs/maintenance-plan.md`：文档表「官网」「官网资产」行、单一事实来源、版本级流程、变更流程第 7 步、发布流程、回滚/升级流程官网项、质量门禁表第 6 行、官网维护整节（构建/预览/目录结构/部署=上传 `target/website/` 静态产物，需 SPA fallback）全部改为新站口径。
- `CHANGELOG.md` `[Unreleased]`：`### Changed` 官网重写为 Rune 应用；`### Removed` 旧静态官网与脚本。
- [ ] **Step 1:** 完成上述文档与脚本修改。
- [ ] **Step 2:** `node -e` 或 grep 确认全仓不再引用 `website/check.mjs`、`website/sync-assets.mjs`、`website/serve.mjs`（设计/计划文档本身可保留历史描述）。

---

### Task 13: 全量验证

- [ ] `cargo fmt --all -- --check`（或 `cargo fmt --all` 后无 diff）
- [ ] `cargo test --workspace`
- [ ] `cargo check --workspace --all-targets`
- [ ] `cargo clippy --workspace --all-targets`（清零警告）
- [ ] `cargo run -p rune-website -- --list-scenes` 与各场景 `--snap` 截图抽查（home/components/component-button/guide/tokens，明暗各抽查）
- [ ] `node scripts/website.mjs --build-only` 成功；`node scripts/website.mjs --serve-only` 启动后浏览器实测（用 in-app browser）：导航、主题切换、搜索、示例交互、浮层、刷新直达 `/components/button`、后退/前进
- [ ] `bash scripts/check.sh`（Git Bash）全量通过
