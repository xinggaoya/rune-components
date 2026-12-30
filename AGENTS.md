# AGENTS.md

基于 [Rune](https://github.com/anomalyco/rune) 的通用组件库 workspace：自研 design tokens（Aurora Light / Dark）、图标集与完整组件体系（设计文档 §5 P0–P3 全部组件）。

## Setup commands

- 构建依赖: `cargo build`（rune 系列依赖固定到根 `Cargo.toml` 中的 git rev，首次构建需联网拉取）
- 启动 Gallery: `cargo run -p rune-gallery`
- Web 预览示例: `node scripts/web-preview.mjs`（构建 wasm32 并本地预览 `http://127.0.0.1:4174/`；需 `wasm32-unknown-unknown` 与 `wasm-bindgen-cli`，桌面同视图 `cargo run -p rune-web-preview`）
- 构建: `cargo build --workspace` / 发布构建 `cargo build --release`
- 测试: `cargo test --workspace`
- 全量门禁: `bash scripts/check.sh`（需 Git Bash / POSIX shell + Node；依次跑单测 → kit 互操作 → 全目标检查 → Gallery 构建 → 交互回归 → 官网校验，CI 执行同一脚本）
- Kit 互操作: `cargo check -p rune-tokens --features kit`
- Lint: `cargo clippy --workspace --all-targets`（提交前清零警告）
- 格式: `cargo fmt --all`（无自定义 rustfmt / clippy 配置，使用默认规则）
- 交互回归: `node examples/gallery/check.mjs`（需先 `cargo build -p rune-gallery`）
- 官网校验 / 同步资产 / 预览: `node website/check.mjs`、`node website/sync-assets.mjs`、`node website/serve.mjs`

## Project layout

- `crates/rune-tokens/` — `Theme`（Palette / Typography / Radius / Spacing / Elevation / Motion / Metrics / Labels），内置 Aurora Light / Dark、`from_palette`、`from_kit`（feature = "kit"）
- `crates/rune-icons/` — 101 个 16px 描边图标（`ALL` / `by_name` / `IconRegistry`）
- `crates/rune-components/` — 原语与全部组件，按域拆模块：`input/`、`choice/`、`form/`、`display/`、`navigation/`、`overlay/`、`primitives/` 及顶层 `button`、`layout`、`charts`、`heavy` 等
- `examples/gallery/` — 组件画廊（14 页面 × 明暗主题、40 个无头场景）；`scripts/*.json` 为 16 条交互回归脚本
- `examples/web-preview/` — Web 端启动预览示例（`rune-web-preview`，`cdylib` + `wasm-bindgen(start)` 入口；`web/index.html` 加载页）
- `website/` — 零依赖静态官网，无构建步骤；`data/components.js` 组件清单（128 项 / 10 分类），`assets/` 为 Gallery 快照白名单副本
- `scripts/check.sh` — 统一质量门禁；`scripts/web-preview.mjs` — 构建 wasm 预览并本地静态服务
- `docs/` — `component-library-design.md`（设计规范）、`maintenance-plan.md`（维护流程、DoD、发布与 Rune 升级 SOP）
- `.github/workflows/ci.yml` — Windows + Git Bash 上运行 `scripts/check.sh`

## Code style

- Rust edition 2024，workspace 版本 0.3.0；所有 rune 依赖共用根 `Cargo.toml` 中同一个 rev（当前 `0d37cf92…`），升级时同步修改。
- 组件统一 Builder API：`Xxx::new(…) → 链式配置 → .build(&Theme) → El`；浮层组件额外接收 `&mut Vec<El>` 并挂到 `OverlayHost` / `overlay_root`。
- 颜色、字号、尺寸、文案只读 `&Theme`（`t.colors` / `t.typography` / `t.radius` / `t.metrics` / `t.labels`），禁止裸色值；内置文案进 `Labels`。
- 按域放置源码，单文件 ≤ 800 行，超出拆目录；`lib.rs` 重导出按字母排序、一行一个；内部节点 key 稳定可测，禁用态保留在 a11y 树中。
- 新增 / 修改 `Palette` / `Metrics` / `Labels` 字段时，同步 `Theme::light()`、`dark()`、`from_palette()`、`from_kit()` 四处构造并补对比度单测。

## Testing instructions

- 单测：`cargo test --workspace`（表单状态 / 规则、TableState / DataGrid、日期与掩码、HSV、QR、TreeState、分页、token 对比度、图标校验等，`#[cfg(test)]` 与状态机同文件）。
- 交互回归：`node examples/gallery/check.mjs` 运行 `examples/gallery/scripts/*.json` 并断言输出；新交互组件需补 story、脚本与断言。
- 无头快照：`cargo run -p rune-gallery -- --list-scenes`、`--scene forms --snap forms.png`、`--script … --tree out.json`；快照输出在 `target/snaps/`，涉及官网截图时运行 `node website/sync-assets.mjs`。
- 新增 / 修改组件需同步：README 组件清单、`CHANGELOG.md` 的 `[Unreleased]`、`website/data/components.js`，并跑通 `bash scripts/check.sh`。
- 发布前额外检查：`cargo doc --workspace --no-deps` 无警告；明暗快照抽查。

## PR & commit conventions

- 提交信息沿用 Conventional Commits（`feat:` / `fix:` / `chore:` / `docs:` …，见 git 历史）。
- 用户可见变更记录到 `CHANGELOG.md`（Keep a Changelog 风格）；破坏性变更在 0.x 阶段于 `### Changed` / `### Breaking` 显式列出。

## Security

- 不提交密钥、访问令牌或本机绝对路径；`.gitignore` 目前仅忽略 `/target`。
- 依赖固定到 Git rev，不随意升级 rune rev；升级按 `docs/maintenance-plan.md` §5.3 的 SOP 执行。
