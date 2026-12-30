# Rune Components 维护文档计划

> 版本：v3（对应组件库 v0.3.0 / P0–P3 全部组件行 + v0.3 后续增强）
> 适用仓库：`rune-components`（workspace：`crates/rune-tokens`、`crates/rune-icons`、`crates/rune-components`、`examples/gallery`、`website`）
> 关联文档：[组件库设计文档](component-library-design.md)、[组件库 README](../README.md)

---

## 1. 目的与范围

本计划规定 `rune-components` 在日常迭代中的**文档维护、质量门禁、版本发布与官网同步**流程，确保：

1. 代码、文档、官网、变更日志四者不漂移；
2. 每个组件以同一套完成定义（DoD）交付；
3. Rune 处于 pre-release（固定 dev rev）带来的升级成本可控；
4. 任何维护者按本计划可以在一天内完成一次小版本更新与官网发布。

范围覆盖本仓库全部 crate、Gallery 与官网。设计层面的决策仍以设计文档为准，本计划只规定“怎么维护”。

---

## 2. 文档体系与职责

| 文档 | 位置 | 读者 | 内容 | 更新时机 | 校验方式 |
|---|---|---|---|---|---|
| 设计文档 | `docs/component-library-design.md` | 维护者、评审 | 架构、API 规范、完整组件清单、路线图 | 架构 / API 规范 / 优先级变更时 | 评审 |
| 组件库 README | `README.md` | 使用者、贡献者 | 快速开始、结构、组件清单、暂缓项、Gallery 命令 | 每个里程碑 / 组件清单变化时 | `scripts/check.sh` 中的清单核对 |
| 维护计划（本文件） | `docs/maintenance-plan.md` | 维护者 | 流程、节奏、门禁、发布与官网维护 | 每季度复盘或流程变更时 | 评审 |
| 变更日志 | `CHANGELOG.md` | 使用者 | Keep a Changelog 风格的用户可见变更 | 每次合并用户可见变更时 | 发布前检查 |
| 组件 API 文档 | 各 crate `///` 注释（`cargo doc`） | 使用者 | 每个 `pub` 项的最小示例与语义 | 随代码同提交 | `cargo doc --no-deps` 无警告 |
| Gallery 场景与脚本 | `examples/gallery/src`、`examples/gallery/scripts` | 维护者 | 双主题快照场景 + 交互回归脚本 | 组件行为变化时同步增改 | `examples/gallery/check.mjs` |
| 官网 | `website/`（`rune-website`） | 外部使用者 | 首页、组件总览、组件详情（40 个实时示例）、上手指南、设计 Token | 随版本 / 组件状态变化同步 | `cargo test -p rune-website` + 官网无头场景 + 浏览器实测 |

**单一事实来源**：组件清单与状态由 README 的「已实现 / 暂缓细节」维护；官网 `website/src/catalog/`（`mod.rs` + `part1.rs` / `part2.rs`）为其对外投影，`cargo test -p rune-website`（`catalog_matches_readme_and_changelog`）负责核对两处状态不冲突。

---

## 3. 维护节奏（过程计划）

| 周期 | 触发 | 必做事项 | 产出 |
|---|---|---|---|
| **变更级（每次提交）** | 新增 / 修改组件或 token | 见 §4 流程；更新 CHANGELOG「未发布」段；受影响文档 / 官网数据同提交 | 通过门禁的提交 |
| **周常（每周一次）** | 固定巡检 | 运行 `scripts/check.sh`；抽查 3 张明暗快照（`target/snaps/`）；核对暂缓项清单与路线图；清理 `cargo clippy` 新告警 | 巡检记录（issue 或 PR 描述） |
| **版本级（每 4–6 周或达到里程碑）** | 发布 v0.x.0 | 定版号；CHANGELOG 定版；更新官网 `VERSION` 与指南文案；重渲官网无头快照抽查；按 §5 发布 | 标签 + 官网最新内容 |
| **季度（每 3 个月）** | 规划复盘 | 复审 P1 / P2 优先级；评估 Rune rev 升级；检查已废弃 API 的移除（§5.3）；修订本计划 | 新版设计文档 / 路线图 |

> 维护原则：**小步提交、同提交带文档**。不接受“先合代码、文档以后补”，因为官网与 CHANGELOG 均从仓库内文件派生。

---

## 4. 组件变更流程

### 4.1 新增组件

1. **立项**：对照设计文档 §5 清单确认归属域、优先级（P0–P3）与一行职责；在 README 暂缓项 / 路线图中找到对应条目。
2. **状态设计**：有状态组件先写 `XxxState` 纯数据结构（放在独立文件，可脱离运行时单测）；纯展示组件跳过。
3. **实现**：按设计文档 §3.2 的目录约定放入对应域（单文件 ≤ 800 行，超出拆目录）；所有颜色 / 字号 / 尺寸 / 文案只读 `&Theme`（`t.colors` / `t.typography` / `t.radius` / `t.metrics` / `t.labels`）；内部节点 key 稳定可测。
4. **导出与登记**：`lib.rs` 重导出（一行一个、按字母排序）；必要时新增 `Labels` 文案字段。
5. **Gallery**：在 `examples/gallery/src/pages/<域>.rs` 增加 story 面板（进入 `Page` 枚举与 `main.rs` 场景）；为交互补 `examples/gallery/scripts/*.json` 并在 `check.mjs` 中加断言。
6. **测试**：状态机 / 规则加 `#[cfg(test)]` 单测；跑 `scripts/check.sh`；渲染明暗快照并人工查看。
7. **文档**：更新 README 组件清单与暂缓项；`CHANGELOG.md` 未发布段新增条目；在 `website/src/catalog/` 增加组件元数据（`id` / 状态 / 摘要 / `api` / 可选 `demo`），需要实时示例时在 `website/src/demos/` 补 demo 并挂上 `DemoId`；需要时更新设计文档；官网指南补用法（若引入新模式）。

### 4.2 修改 / 修复组件

- 行为或 API 变化：同步更新 README 对应行、CHANGELOG、Gallery 脚本与断言、官网组件卡描述。
- 仅内部实现或视觉微调：重跑快照并抽查（官网组件页默认实时渲染组件，无需同步截图资产）。
- 修复缺陷：在 CHANGELOG `### Fixed` 下记录用户能感知的修复；补一条回归脚本或单测（至少其一）。

### 4.3 废弃 API

1. 在 rustdoc 与 CHANGELOG 标注 `Deprecated` 与替代方案；
2. 保留至少 2 个 minor 版本，期间不删除实现；
3. 到期后在 CHANGELOG `### Removed` 记录并更新本文档与设计文档。

### 4.4 新增 Token / Theme 字段

- `Palette` / `Metrics` / `Labels` 新增字段时：同步 `Theme::light()`、`Theme::dark()`、`Theme::from_palette()`、`Theme::from_kit()` 四处构造；
- 更新设计文档 §4.5 与官网「指南 › 主题」表格；
- 在 `rune-tokens` 单测中补充对比度断言（正文 ≥ 4.5:1、弱文本 ≥ 3.75:1 对白底仍 ≥ 3.5:1）。

---

## 5. 版本、发布与 Rune 升级

### 5.1 版本策略

- 组件库处于 `0.x`：minor 版本（0.1 → 0.2）允许新增组件与少量破坏性变更，须在 CHANGELOG 中显式列出 `### Changed` / `### Breaking`；
- patch 版本仅包含修复与文档更新；
- `rune` 依赖固定到 `rev`（当前 `0d37cf922cfcb891d4fad74a70f79cd95b99cd72`），workspace `Cargo.toml` 中所有 rune 依赖共用同一 rev。

### 5.2 发布步骤（检查单）

1. `scripts/check.sh` 全绿；
2. `cargo doc --workspace --no-deps` 无警告；
3. 更新 `CHANGELOG.md`：将「未发布」改为 `## [x.y.z] - YYYY-MM-DD`，并新开「未发布」空段；
4. 更新 `README.md` 中的组件清单 / 暂缓项；同步官网：`website/src/catalog/mod.rs` 的 `VERSION`、受影响组件元数据与指南文案，运行 `cargo test -p rune-website`；
5. 打标签（如 `rune-components-v0.2.0`）；官网用 `node scripts/website.mjs --build-only --release` 构建 `target/website/` 静态产物（托管方需把无扩展名路径回退到 `index.html`），可部署到任意静态托管。

### 5.3 Rune rev 升级 SOP

1. **同步 rev**：更新根目录 `Cargo.toml` 的 `[workspace.dependencies]` 中 `rune`、`rune-headless`、`rune-kit-core` 的 `rev`；
2. **编译**：`cargo check --workspace --all-targets`，处理适配层（`rune-tokens/src/theme.rs` 的 `from_kit`、`primitives`、`overlay` 下的 headless 调用点）；
3. **测试**：`cargo test --workspace`、`cargo check -p rune-tokens --features kit`；
4. **回归**：重新构建 Gallery，运行 `node examples/gallery/check.mjs`（15 条脚本断言），刷新 `target/snaps/` 并与上一版快照对比，差异需逐张确认；
5. **文档**：CHANGELOG `### Changed` 记录 rev 变化与行为差异；如有 API 变化更新 README / 官网；
6. **官网**：`cargo test -p rune-website`，并抽查 `node scripts/website.mjs` 浏览器预览。

---

## 6. 质量门禁

统一入口：`bash scripts/check.sh`（Git Bash / macOS / Linux；Windows 下即本仓库的 Git Bash）。它依次执行：

| 步骤 | 命令 | 通过标准 |
|---|---|---|
| 1. 单元测试 | `cargo test --workspace` | 全部通过（tokens 对比度、icons 校验、FormState / Rule、TableState） |
| 2. kit 互操作 | `cargo check -p rune-tokens --features kit` | 无错误 |
| 3. 全目标检查 | `cargo check --workspace --all-targets` | 无 error（警告应在提交前清零） |
| 4. 构建 Gallery | `cargo build -p rune-gallery` | 成功 |
| 5. 交互回归 | `node examples/gallery/check.mjs` | 15 条脚本全部通过，断言全部成立 |
| 6. 官网校验 | `cargo test -p rune-website` + `cargo run -p rune-website -- --scene components --tree target/snaps/website-components.json` | 目录 / 路由 / 指南 / README 一致，无头场景渲染通过 |

补充检查（周常 / 发布前人工执行）：

- `cargo clippy --workspace --all-targets`（无新增告警）；
- 明暗主题各抽 3 张快照检查（对比度、截断、空态）；
- `node scripts/website.mjs` 后在浏览器检查首页、组件总览、组件详情、指南与 Token 页，切换主题并搜索组件。

### 6.1 单个组件的完成定义（DoD 摘要）

- [ ] Builder API：`Xxx::new(…) → 链式配置 → .build(&Theme) → El`（浮层组件额外接收 `&mut Vec<El>`）；
- [ ] 只读 `Theme` token，无裸色值；内置文案进 `Labels`；
- [ ] 稳定 key；禁用态保留在 a11y 树；键盘可达（Enter / Space / 方向键 / Esc 按需）；
- [ ] 有 `#[cfg(test)]` 或脚本断言覆盖主路径与边界（禁用、空态、清空 / 重置）；
- [ ] Gallery story + 脚本（交互组件）+ 明暗快照已人工确认；
- [ ] README / CHANGELOG / 官网组件数据（`website/src/catalog/`）同步。

---

## 7. 官网维护

官网是 **`rune-website`**——用组件库自身构建的 Rune 应用（`website/`，同一套视图可桌面运行与 wasm 浏览器预览），不再有独立的静态 HTML / CSS / JS。

| 路径 | 作用 | 维护方式 |
|---|---|---|
| `website/src/catalog/mod.rs` + `part1.rs` / `part2.rs` | 组件目录（10 分类 / 128 项的 id、名称、状态、摘要、API、示例映射）与 `VERSION` | 组件变化时同提交更新；`cargo test -p rune-website` 校验与 README / CHANGELOG 一致 |
| `website/src/content/guide.rs` + `pages/guide.rs` | 上手指南（8 章：安装、最小示例、主题、表单、浮层、Gallery、测试、暂缓项） | 用法 / API 变化时更新 |
| `website/src/demos/` | 40 个组件的实时交互示例（按域分文件） | 组件行为变化时同步；`DemoId::key` 必须与目录 `id` 一致 |
| `website/src/pages/` | 首页、组件总览、组件详情、指南、Token 与 404 | 布局 / 文案调整时 |
| `website/src/{view,ui,state,route}.rs` | 顶栏 / 页脚 / 命令面板 / URL 路由 / 主题与示例状态 | 交互与导航调整时 |
| `website/web/index.html` | wasm 加载页 | 需要时 |
| `scripts/website.mjs` | 构建 wasm（`wasm32-unknown-unknown` + wasm-bindgen）并本地预览（默认 `http://127.0.0.1:4173`，SPA fallback） | 需要时 |

**官网更新流程**：

1. 组件有增删改：更新 `website/src/catalog/`（同步 `README.md` 清单与 `CHANGELOG.md`）；需要实时示例时在 `website/src/demos/` 增加 demo 并挂到 `ComponentMeta::demo`；
2. 版本号变化：更新 `website/src/catalog/mod.rs` 的 `VERSION` 与 `CHANGELOG.md` 的 `[version]` 段；
3. 用法 / API 变化：更新 `website/src/content/guide.rs`；
4. 运行 `cargo test -p rune-website`；
5. 视觉改动：`cargo run -p rune-website -- --scene <name> --snap target/snaps/website-<name>.png` 重渲首页 / 组件 / 详情 / 指南 / Token 场景（明暗各一）并人工抽查；
6. 浏览器实测：`node scripts/website.mjs`（或先 `--build-only` 再 `--serve-only`）后检查导航、主题切换、搜索与示例交互、刷新直达与前进后退；
7. 与代码同提交，随版本发布。

**部署**：`node scripts/website.mjs --build-only --release` 生成 `target/website/`（`index.html`、`app.js`、`app_bg.wasm`、`snippets/`），上传到任意静态托管，并把无扩展名路径回退到 `index.html`（`.wasm` 以 `application/wasm` 提供）。

**内容规范**：客观、可验证；不写未实现能力（未实现项放「暂缓细节 / 路线图」并标注）；代码示例必须能对应仓库中的真实 API。

---

## 8. 待办与路线图（维护视角）

| 状态 | 内容 | 计划 |
|---|---|---|
| ✅ v0.1.0 | P0 全部组件行 + Gallery + 官网 + 本文档 | 已完成 |
| ✅ v0.2.0 | P0 细节补齐（复制 / 计数 / 刻度 / 分组 / 虚拟滚动 / 子菜单 / 拖拽重排 / 计时进度 / Table 进阶）+ P1–P3 全部组件 + 动效对齐 + DataGrid | 已完成（2026-12-28） |
| ✅ v0.3.0 | 滚动条交互与动效、DataGrid 列宽拖拽 / 列设置 / 内联编辑、CodeEditor 自动缩进与括号配对、RichTextEditor 所见即所得、Charts 悬停十字线、Upload 系统文件选择器、BackTop 滚动观察、GitHub Actions CI 接入 | 已完成（2026-12-29） |
| ✅ v0.3.x | 后续增强：DataGrid 列重排 / 冻结列 / 导出 / 服务端分页、CodeEditor 折叠、RichTextEditor 表格 / 图片 / 嵌入、Calendar 三视图 / 禁用日期、TimePicker 12 小时三列、Upload 校验、无障碍与键盘补齐、clippy 清零（2026-12-29） | 已完成 |
| ✅ 官网 | 官网重写为 `rune-website`（用组件库自身构建的 Rune 应用：实时示例、无头场景、wasm 预览） | 已完成（2026-12-30） |
| ⏭ 后续增强 | Charts 缩放与其余图表悬停、快照 diff、i18n 语言包、主题包 | v0.4 |
| ⏭ 工程化 | Ubuntu CI 矩阵与系统依赖、`cargo doc` 发布、i18n 语言包、主题包 | 随 v0.4 |

每项进入开发前需回到设计文档 §5 核对范围，并遵守 §4 流程。

---

## 9. 风险与应对

| 风险 | 表现 | 应对 |
|---|---|---|
| Rune pre-release API 变动 | 升级 rev 后 headless / `El` 调用点编译失败 | §5.3 SOP；适配集中在 `rune-tokens`（`from_kit`）、`primitives`、`overlay` |
| 文档 / 官网漂移 | README 说已实现、官网没写；或反之 | 同提交更新；`cargo test -p rune-website` 核对组件清单；发布检查单 |
| 视觉回归 | 改主题 / token 后对比度或布局退化 | `rune-tokens` 对比度单测；快照人工抽查；官网无头快照抽查（`--scene <name> --snap target/snaps/...`） |
| 脚本断言过时 | 改 UI 后 `check.mjs` 失败 | 脚本即回归护栏：改行为必须同步改断言并在 CHANGELOG 说明 |
| 范围蔓延 | 维护者被 P1/P2 拖入 | 以设计文档优先级 + 本计划路线图为准，新需求先改文档再排期 |
| 官网无构建链导致重复劳动 | 多页面手工改同一内容 | 共享 `styles.css` / `site.js` / `data/components.js`；页面结构保持模板一致，数据集中 |

---

## 10. 角色与工具

- **维护者**：按 §4 流程提交、维护组件与文档、执行版本发布；每周巡检。
- **评审人**：核对 DoD、CHANGELOG、官网同步与快照差异。
- **工具链**：Rust/Cargo 1.100+（edition 2024）、Git Bash、Node.js 18+（仅用于脚本与官网校验/预览，零 npm 依赖）、Rune 无头快照与脚本回放（`--snap` / `--script` / `--tree`）。

## 11. 下一步（未来 4 周）

1. 为 CI 补充 Ubuntu 矩阵（安装 X11 / Wayland / fontconfig 等构建依赖）并接入 cargo 缓存；
2. 启动 v0.4 增强：Charts 缩放与其余图表悬停、快照 diff、i18n 语言包与主题包；
3. 快照 diff：将 `target/snaps/` 白名单快照与上一版对比，纳入发布检查单；
4. 官网增加版本化更新记录页（由 CHANGELOG 同步生成），并接入静态托管预览地址；
5. 月度复盘本计划，更新 §8 路线图与 §2 文档表。
