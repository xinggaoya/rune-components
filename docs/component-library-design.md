# Rune Components 组件库设计文档

> 状态：v0.2（§5 全部组件行 P0–P3 已按本文档落地实现，见 `README.md`；边界说明见 README 与 `CHANGELOG.md`）
> 关联：本仓库组件库实现（`crates/`、`examples/gallery/`、`website/`）；维护流程见 `docs/maintenance-plan.md`

---

## 1. 背景与目标

### 1.1 背景

Rune（`anomalyco/rune`）是一个原生 GPU 渲染的 Rust UI 框架：自带渲染器、文本整形、布局（Flex/Grid）、spring 动画、无障碍树、无头渲染与脚本回放工具，可运行在桌面、移动端与 Web。

官方组件库 `rune-kit` 已有 70+ 组件，重型组件非常完整（虚拟化 Table/Tree、DiffView、CodeEditor、Markdown+Mermaid+LaTeX、NodeGraph、Timeline、MediaViewer、ANSI 日志）。但对比 Ant Design / MUI / shadcn+Radix / Mantine 这类成熟通用库，仍有明显缺口：

- **表单体系**：没有 `Form` 容器、校验编排、字段注册、错误汇总、提交状态；只有单字段的 `Field` 展示。
- **导航 / 展示小件**：`Pagination`、`Breadcrumb`、`Steps`、`Empty`、`Result`、`Statistic`、`Avatar`、事件 `Timeline`、`Carousel`、`QRCode`、`Watermark`、可关闭 `Tag`。
- **组合输入**：`Transfer`、`Cascader`、`TreeSelect`、`Mentions`、`Rating`、`OTP/PIN`、`MaskedInput`、`Upload`。
- **反馈**：`Popconfirm`、`Tour`、命令面板、全局 Notification。
- **表格进阶**：内置筛选行、分页器、分组 / 聚合、列设置 UI、导出、编辑。
- **图表**：只有 Line / Bar；缺 Area、Pie/Donut、Scatter、Radar、Heatmap、Gauge、Sparkline。
- **富文本**：有 CodeEditor 与 Markdown，没有所见即所得编辑器。

前序验证结论：

1. 用 Rune 的 token 体系可以整体替换皮肤，主题派生已落地在 `crates/rune-tokens`。
2. 交互组件可完全基于 Rune 的 `El` 树与 `rune-headless` 行为原语实现，`Transfer` 等组件已落地在 `crates/rune-components` 并通过脚本化测试。
3. 组件缺失可以补齐，成本主要在细节打磨与一致性，而不是框架能力。

### 1.2 目标

- 做一套**完整、统一、可主题化、可访问、可测试**的通用组件库，工作名 **`rune-components`**。
- 覆盖成熟库同等广度的组件（第 5 节清单，113 行 / 约 120+ 个），并在同一套 API、主题、无障碍与动效规范下实现。
- 100% 使用 Rune 的 `El` 树与框架能力构建，不依赖任何其他 UI 框架或 Web 视图。
- 与 Rune 的无头工具链深度集成：每个组件自带 story、双主题快照、交互测试与 a11y golden。

### 1.3 非目标

- 不做 `rune-kit` 的 fork，不复制其源码。
- 不做 Web 专属组件或浏览器 DOM 组件。
- 首版不做 Figma 组件库、可视化搭建器、低代码协议。

---

## 2. 设计原则

1. **Token 先行**：颜色、字号、圆角、间距、阴影、动效只从 `Theme` 读取；组件内部不出现裸色值（布局常量除外）。
2. **受控优先**：有状态组件由应用持有 `XxxState`，组件是 `&State → El` 的纯渲染 + 事件回调，状态结构体可脱离运行时单测。
3. **Builder API**：`Component::new(必需参数)` → 链式可选参数 → `.build(&theme)`；浮层组件 `.build(&theme, &mut layer)` 并返回触发器。
4. **无障碍内建**：每个组件交付即带 role / accessible name / 状态、完整键盘地图、焦点管理；a11y 树产物纳入 CI golden。
5. **可测试性**：所有可交互节点有稳定 key；每个组件至少 1 个 story、1 组交互测试、明暗双主题快照。
6. **动效克制**：只使用 spring token；尊重 Reduce Motion；窗口静止时零重绘。
7. **可组合**：小而正确的原语 + 组合式构建器，拒绝"万能 props"。
8. **渐进加载**：按 feature 开关组件，重型依赖默认不编译。
9. **国际化就绪**：内建文案统一走可覆盖的 `Labels`；日期/数字格式接 CLDR。
10. **边界清晰**：组件库只做 UI 与交互，不做数据请求、路由、状态管理框架。

---

## 3. 总体架构

### 3.1 分层

```
┌────────────────────────────────────────────────────────────────┐
│ 应用模板 / 业务图案（Patterns：Settings、Login、Empty State …）   │
├────────────────────────────────────────────────────────────────┤
│ 组合组件（Command、Upload、Transfer、Cascader、DataGrid …）       │
├────────────────────────────────────────────────────────────────┤
│ 基础组件（Button、Input、Select、Menu、Dialog、Toast …）          │
├────────────────────────────────────────────────────────────────┤
│ 原语（Icon、FocusScope、OverlayHost、Presence、ScrollArea …）     │
├───────────────────────────┬────────────────────────────────────┤
│ tokens / 主题（自研）       │ behaviors（rune-headless，可替换）   │
├───────────────────────────┴────────────────────────────────────┤
│ rune：El / 布局 / 文本 / GPU / 动画 / 无障碍 / 无头运行时          │
└────────────────────────────────────────────────────────────────┘
```

### 3.2 crate 划分

| crate | 内容 | 依赖 |
|---|---|---|
| `rune-tokens` | `Theme`（Palette / Type / Radius / Elevation / Motion / Metrics / Labels）、内置明暗主题、`from_palette` 推导、密度与文本缩放、`Kit` 兼容导入 | `rune` |
| `rune-icons` | 图标注册表（SVG path → `Icon`），按集合拆 feature：outline / filled / brand / file-type | `rune` |
| `rune-components` | 主库：primitives + 全部通用组件，按 feature 分区 | `rune`, `rune-tokens`, `rune-icons`, `rune-headless` |
| `rune-charts` | 图表套件（基于 Rune 的 Shape / Canvas / 动画） | `rune`, `rune-tokens` |
| `rune-editor` | CodeEditor、RichTextEditor、Markdown 编辑扩展（P3） | `rune`, `rune-components` |
| `rune-components-i18n` | 语言包（基于 `rune-i18n` 的 CLDR 能力） | `rune-i18n` |
| `examples/gallery` | 全组件 Gallery、快照与交互脚本 | 全部 |

`rune-components` 源码布局：

```
src/
  lib.rs                 # 重导出（一行一个、按字母排序）+ feature gate
  primitives/            # icon, focus_scope, overlay_host, presence, scroll_area, visually_hidden, collapse
  actions/               # button, icon_button, button_group, split_button, link, copy_button, toggle_group
  input/                 # text_input, text_area, number_input, password, search, masked, otp
  choice/                # checkbox, checkbox_group, radio_group, switch, rating, slider, range_slider
  select/                # select, multi_select, combobox, cascader, tree_select, mentions, tags_input, transfer
  date/                  # date_picker, date_range_picker, time_picker, datetime_picker, month_year_picker, calendar
  form/                  # form, form_item, form_list, state, validation
  display/               # card, badge, avatar, statistic, empty, result, list, descriptions, timeline, carousel,
                         #   qr_code, watermark, image, keybind, code_block, markdown
  data/                  # table, data_grid, tree, tree_table, virtual_list, pagination, progress, skeleton, diff_view
  navigation/            # tabs, breadcrumb, steps, menu, dropdown, context_menu, menubar, sidebar, anchor, command
  feedback/              # alert, toast, notification, dialog, confirm, popover, tooltip, hover_card, drawer, sheet,
                         #   popconfirm, tour
  shell/                 # app_shell, page, toolbar, titlebar, split_view, split_pane, navigation_stack, master_detail
```

约定（延续 Rune 自身工程约束）：

- 每个组件一个目录：`mod.rs` + 子模块 + `<name>_tests.rs`；单文件 ≤ 800 行（不含测试）。
- 组件内部键固定小写英文：`control`、`label`、`panel`、`footer`…，作用域挂在组件 key 下。
- 新增组件同步：`lib.rs` 重导出、gallery story、文档注释示例、a11y golden。

### 3.3 依赖策略（决策点，默认选 A）

| 方案 | 做法 | 优点 | 代价 |
|---|---|---|---|
| **A. 务实自研（推荐）** | 只依赖 `rune` 本体 + `rune-headless`（无样式行为状态机，可做薄封装）；tokens、主题、图标、组件全部自研 | 完全掌控 API/主题/一致性；仍复用官方无障碍行为 | 工作量最大；需跟进 rune pre-release |
| B. 完全从零 | 连 `rune-headless` 也不用，roving focus / floating placement / dismiss 全部自研 | 零 companion 依赖 | 成本最高，远离官方演进 |
| C. 扩展包 | 依赖 `rune-kit-core` 的 `Kit` 与组件，只补缺件 | 最快 | 不是统一组件库，受制于上游 API |

选 **A**。同时提供 `rune-tokens::from_kit(&Kit)` 互操作导入，使本库组件与 `rune-kit` 组件可在同一窗口共享同一套颜色。

### 3.4 Feature 划分（示意）

```toml
[features]
default = ["theme-light", "theme-dark", "icons-outline", "core"]
core = []                 # P0 基础集（不含重点组件）
form = []
date = []
upload = []
charts = ["dep:rune-charts"]
code-editor = []
data-grid = []
markdown = []
all = ["form", "date", "upload", "charts", "code-editor", "data-grid", "markdown"]
```

原则：仅用按钮/输入框的应用编译体积应保持最小；重型组件单独 feature。

---

## 4. API 规范

### 4.1 组件形态

**① 无状态展示 / 操作**（Button、Badge、Card、Alert…）

```rust
Button::new("Save").variant(ButtonVariant::Primary).icon(&icons::CHECK).on_press(|s: &mut App| s.save()).build(t)
```

**② 受控有状态**（Form、Select、DatePicker、DataGrid、Transfer…）：应用持有 `XxxState`

```rust
struct App { form: FormState, role: SelectState }

Form::new("signup", &s.form)
    .on_submit(|s: &mut App, tx: &mut Tx| { /* validate + submit */ })
    .child(FormItem::new("email", "Email").required(true).control(TextInput::new("email")))
    .child(FormItem::new("role", "Role").control(Select::new("role", &["Admin", "Member"])))
    .footer(FormActions::new("Create account").cancel("Cancel"))
    .build(t)
```

**③ 浮层**（Dialog、Popover、Menu、Select 下拉、Toast…）：`.build(t, &mut layer)`，由 `root(body, layer)` 统一挂载

```rust
Dialog::new("invite", "Invite teammate")
    .open(s.invite_open)
    .on_close(|s: &mut App| s.invite_open = false)
    .width(420.0).fit().body_padded(true)
    .child(...)
    .footer(...)
    .build(t, &mut layer);
```

### 4.2 状态结构体规范

- 命名：`XxxState`；纯数据 + 纯方法，可脱离 Rune 运行时单测。
- 复杂交互提供显式状态机：`step(&mut State, Event) -> Effects<Effect>`（沿用 `rune-headless` 惯例），异步结果用 `Attempt` 防过期写回。
- `Default` 表示空/初始状态；提供 `reset()`；需要"脏检查"的组件提供 `is_dirty()`。
- 嵌套状态通过访问器接入：`fn(&mut S) -> &mut XxxState`（Gallery 的 Transfer 已验证）。
- 可序列化状态（`serde` feature）用于持久化（表格列宽、折叠面板等）。

### 4.3 事件回调

- 常规：`on_press(|s: &mut S|)`、`on_change(|s: &mut S, value|)`、`on_xxx_tx(|s, tx|)`（需要发焦点/通知时用）。
- 组件只回传语义事件，不替应用写业务字段。
- 需要类型擦除时用 `Acts` / `TxHandler::from_erased` / `EditLens::from_erased`（与官方惯例一致）。

### 4.4 Key 与可测试性

- 组件接受 `.key("...")`；内部节点键固定；**列表行必须调用方提供稳定 key**。
- 所有可交互节点必须有稳定 key，供 `--script`、`Runtime::find`、自动化测试与无障碍自动化 ID 使用。
- 命名建议：`{域}-{部件}`（`invite`, `row-42`, `dialog-cancel`）。

### 4.5 主题规范

- 组件只接受 `&Theme`，不接收裸色值（除显式语义覆盖：`Badge::tone(Tone::Danger)`）。
- `Theme` 由 `from_palette(PaletteSeed)` 生成语义 token，再 pin 品牌 token；字段全部公开以支持结构体更新语法。
- `ControlSize` 五档（Mini/Small/Regular/Large/ExtraLarge）+ `Density`（Compact/Default/Comfortable）；所有尺寸经 `Theme.metrics` 可覆盖。
- 内置主题：`light` / `dark`；可选 `high-contrast`、`compact`。
- 文本对比度：正文 ≥ 4.5:1、弱文本 ≥ 3:1，`Theme::legible_text()` 自动钳制。

```rust
let mut t = Theme::from_palette(PaletteSeed {
    bg: hex("#080a10"), fg: hex("#edeff7"), accent: hex("#5662ee"),
});
t.radius = Radius { xs: 4.0, sm: 6.0, md: 10.0, lg: 12.0, xl: 16.0 };
t.metrics.button.regular = ButtonMetrics { height: 32.0, padding_x: 14.0, .. };
```

（可参考 `crates/rune-tokens/src/theme.rs` 的落地写法：表面层级、accent 系主按钮/开关/滑杆、胶囊 Badge、凹槽 SegmentedControl、复选框等。）

### 4.6 无障碍规范（组件完成定义的一部分）

- 语义：role / accessible name / 状态（checked、expanded、selected、invalid、required、modal、live region）。
- 键盘地图：Enter/Space 激活、方向键导航、Home/End、Escape 关闭、Tab 顺序、modal 焦点圈闭、关闭后焦点归还触发者。
- 列表类：roving tabindex + typeahead；错误文案用 `aria-describedby` 关联，错误汇总用 live region 播报。
- 禁用项保留在无障碍树中并正确标注 `disabled`。
- 动效：Reduce Motion 下只保留淡入淡出；不依赖动画传达状态。

### 4.7 动效规范

- Spring token：`snappy`（控件反馈）、`default`（展开/收起）、`gentle`（浮层）。
- `Presence` 原语保留退场元素；keyed 列表重排用 transition；共享元素过渡用 matched。
- 悬停/滚动/拖拽等高频交互走 live 值（`El::live_*`），零视图重建。
- 任何组件不得在静止状态触发持续重绘。

### 4.8 i18n 规范

- 内建文案集中在 `Labels` 结构体，默认英文，可整体替换或按 key 覆盖。
- 日期、时间、数字、货币走 `rune-i18n`（CLDR）格式化；RTL 由框架 `dir` 支持。
- 组件不硬编码展示文案；placeholder 由调用方传入。

---

## 5. 组件清单（完整目录）

优先级：**P0** = v0.1 必须交付；**P1** = v0.2 通用库标配补齐；**P2** = v0.3 组合型/进阶；**P3** = 重型与生态。状态列说明该组件由应用持有的状态或关键设计点。

### 5.1 基础原语与布局（Foundation）

| 组件 | 职责 | 状态 / 关键点 | 阶段 |
|---|---|---|---|
| `Theme` | Token 集 + 明暗主题 + 调色板生成 + 尺寸密度 | 只读 `&Theme` | P0 |
| `Icon` / `IconRegistry` | SVG 图标渲染与集合注册 | 静态 `Icon`，按需 feature | P0 |
| `VisuallyHidden` | 仅屏幕阅读器可见内容 | — | P0 |
| `FocusScope` | 焦点圈闭、初始焦点、关闭归还 | 包裹器 El | P0 |
| `OverlayHost` | 浮层栈、层序、互斥、滚动锁定、进出场 | 由 `root(body, layer)` 承载 | P0 |
| `Presence` | 退场保留 + 动画结束卸载 | 过渡状态机 | P0 |
| `ScrollArea` | 统一滚动条样式与边缘渐隐 | 滚动条样式 token | P0 |
| `Collapse` | 高度过渡容器 | spring token | P0 |
| `Stack` / `Cluster` / `Center` | 常用 Flex 布局助手 | 轻封装 `row/col` | P0 |
| `Space` / `Flex` | 等距布局与声明式单轴弹性容器（方向、换行、间距、主 / 交轴对齐） | 轻封装 `row/col` | P1 |
| `InfiniteScroll` | 触底加载滚动视口（阈值触发 `on_load`、加载页脚与结束文案） | 滚动观察 | P2 |
| `ConfigProvider` | 应用级配置预设：语言包、圆角、字号与尺寸覆盖合并为主题 | 纯配置 | P1 |
| `AspectRatio` | 固定宽高比容器 | — | P1 |
| `Affix` / `Sticky` | 吸顶/吸底 | 滚动观察 | P2 |

### 5.2 操作与按钮（Actions）

| 组件 | 职责 | 状态 / 关键点 | 阶段 |
|---|---|---|---|
| `Button` | 变体（primary/secondary/soft/outline/ghost/danger/link）× 5 尺寸；loading、disabled、icon、快捷键提示 | 纯展示；按压态内置 | P0 |
| `IconButton` | 仅图标按钮，强制可访问名称 | 同上 | P0 |
| `Link` | 行内链接（外链、下划线、图标） | — | P0 |
| `ToggleGroup` / `SegmentedControl` | 分段选择 / 开关组（单选、多选、图标） | 受控选中索引 | P0 |
| `ButtonGroup` / `SplitButton` | 按钮组 / 带下拉的主按钮 | 受控 open | P1 |
| `CopyButton` | 复制并短暂确认 | `CopyButtonState` | P1 |
| `FloatButton` | 四角浮动操作按钮（圆形 / 胶囊、按压回调或 `scroll_to` 回顶） | 可见性开关 | P2 |
| `BackTop` | 回到顶部 | 滚动阈值 | P2 |

### 5.3 表单与输入（Forms & Inputs）

| 组件 | 职责 | 状态 / 关键点 | 阶段 |
|---|---|---|---|
| `Form` / `FormItem` / `FormList` | 表单容器、字段项、数组字段 | `FormState`（见第 6 节） | P0 |
| `TextInput` | 单行输入：prefix/suffix/clear/copy/计数/校验态/只读 | `TextEdit` 绑定 | P0 |
| `TextArea` | 多行：auto-grow、行数范围、计数、回车策略 | `TextEdit` 绑定 | P0 |
| `NumberInput` | 数值：步进、范围、精度、格式化、拖拽 scrub | `NumberInputState` | P0 |
| `PasswordInput` | 密文输入 + 显隐切换 + 强度提示 | `TextEdit` 绑定 | P1 |
| `SearchInput` | 搜索框：清除、快捷键、提交 | `TextEdit` 绑定 | P1 |
| `MaskedInput` | 模板掩码输入（电话、卡号、日期） | 掩码状态机 | P1 |
| `OTPInput` | 验证码分段输入、粘贴分发 | 分段状态 | P2 |
| `Checkbox` / `CheckboxGroup` | 复选、半选（indeterminate）、全选组 | 受控布尔/集合 | P0 |
| `RadioGroup` | 单选组（描述、禁用、表面变体） | 受控值 | P0 |
| `Switch` | 开关（紧凑/标准/扁平） | 受控布尔 | P0 |
| `Slider` / `RangeSlider` | 单值/区间滑块，刻度、标记 | 受控数值 | P0 |
| `Rating` | 星级评分，支持半星、清除 | 受控数值 | P1 |
| `Select` / `MultiSelect` | 下拉选择：搜索、分组、清空、禁用项、虚拟化 | `SelectState` | P0 |
| `Popselect` | 弹出单选面板（Popover 承载选项列表：选中标记、说明、分组） | 受控 open | P1 |
| `Combobox` / `Autocomplete` | 可输入筛选、异步选项、自由输入 | `ComboboxState` | P0 |
| `TagsInput` | 多值标签输入（回车/粘贴拆分、校验） | 标签集合 | P1 |
| `ColorPicker` | HSV/Hex/RGB 编辑、预设色板、吸管 | `ColorPickerState` | P1 |
| `DatePicker` / `DateRangePicker` | 日历面板、月/年切换、禁用日期 | `DatePickerState` | P1 |
| `TimePicker` / `DateTimePicker` | 时间/日期时间组合，时制可配 | 时间状态 | P1 |
| `Calendar` | 独立日历（单选/范围/多选） | `CalendarState` | P1 |
| `MonthPicker` / `YearPicker` | 月/年选择面板 | — | P2 |
| `Transfer` | 穿梭框：双栏搜索、全选半选、批量移动、禁用项 | `TransferState` | P1 |
| `Cascader` | 级联多列选择 | 路径状态 | P2 |
| `TreeSelect` | 树形下拉选择 | 树状态 | P2 |
| `Mentions` | @ 提及（弹出列表 + 触发符） | 提及状态 | P2 |
| `Upload` | 文件选择/拖拽上传/文件列表/进度/校验 | `UploadState` + 文件对话框 | P2 |
| `ShortcutRecorder` | 快捷键录制与校验 | 录制状态机 | P2 |
| `FindBar` | 页内查找条（匹配计数、上一个/下一个） | 查找状态 | P2 |

### 5.4 展示（Display）

| 组件 | 职责 | 状态 / 关键点 | 阶段 |
|---|---|---|---|
| `Card` | 标题、描述、尾部、可选强调条 | 纯展示 | P0 |
| `Alert` / `Callout` | 语义横幅（info/success/warning/danger），可关闭、可带操作 | 纯展示 | P0 |
| `Badge` / `Tag` | 状态徽章、可关闭标签 | 纯展示 | P0 |
| `Divider` | 分割线（水平/垂直/带文字） | — | P0 |
| `List` / `ListRow` | 列表：分组、搜索、选中、尾部操作、空态 | 选中状态 | P0 |
| `Empty` | 空状态（图标、标题、描述、操作） | 纯展示 | P0 |
| `Progress` / `ProgressCircle` | 线性/环形进度，确定与不确定 | 纯展示 | P0 |
| `Skeleton` | 骨架屏（文本、圆形、矩形） | — | P0 |
| `Spinner` / `Loader` | 加载指示 | — | P0 |
| `Avatar` / `AvatarGroup` | 头像（图片/首字母/图标）、溢出折叠 | — | P1 |
| `Statistic` | 统计数值（前后缀、趋势） | — | P1 |
| `Result` | 结果页（成功/失败/403/404） | — | P1 |
| `Descriptions` | 键值描述列表（响应式列数） | — | P1 |
| `Timeline` | 事件时间轴（状态色、图标、时间） | — | P1 |
| `Keybind` / `Kbd` | 键帽展示 | — | P1 |
| `Image` | 图片容器：加载态、失败态、缩放预览 | 加载状态 | P1 |
| `Collapse` / `Accordion` | 折叠面板（单选/多选模式） | 受控展开集合 | P0 |
| `Table`（基础） | 声明式列、排序回调、行选择、空态 | `TableState` | P0 |
| `VirtualList` / `VirtualGrid` | 通用虚拟化列表/网格（定高、变高、瀑布流） | 滚动/窗口状态 | P1 |
| `Tree` / `TreeTable` | 虚拟化树、复选、懒加载、拖拽 | `TreeModel` | P1 |
| `Carousel` | 轮播（自动播放、指示器、键盘） | 索引状态 | P2 |
| `QRCode` | 二维码渲染（Canvas） | — | P2 |
| `Watermark` | 水印覆盖层 | — | P2 |
| `CodeBlock` | 语法高亮代码块（可复制、行号） | 高亮服务 | P2 |
| `Markdown` | Markdown 渲染（GFM 表格、代码高亮、可选 Mermaid/数学） | 渲染缓存 | P2 |
| `Ellipsis` | 单行 / 多行省略文本、悬停提示与外部展开 | 受控 `expanded` | P1 |
| `Typography` | 排印组件：`Title` H1–H6、`Text`、`Paragraph`、`Blockquote` | 纯展示 | P1 |
| `GradientText` | 线性渐变文字（角度与色标可配） | 纯展示 | P2 |
| `NumberAnimation` | 数值展示与变化纵向滚动（千分位、精度、前后缀） | 纯展示 | P2 |
| `Marquee` | 无缝循环跑马灯（方向、时长、间距） | 共享时钟循环 | P2 |
| `Time` | 日期 / 时间 / 相对日展示与模式格式化 | 纯展示 | P1 |
| `Countdown` / `CountdownState` | 实时倒计时（`AppSpec::poll` 驱动、暂停 / 继续 / 重启） | `CountdownState` | P2 |
| `Equation` | 原生数学排版（TeX 子集：分式、根号、上下标、希腊字母） | 纯展示 | P2 |
| `DataGrid` | 声明式数据表格 v2（见第 7 节） | `DataGridState` | P2 |
| `DiffView` | 文本差异视图（unified/split） | `DiffState` | P3 |
| `AnsiLog` | 终端日志（ANSI、过滤、搜索） | `AnsiLogState` | P3 |

### 5.5 导航（Navigation）

| 组件 | 职责 | 状态 / 关键点 | 阶段 |
|---|---|---|---|
| `Tabs` / `TabStrip` | 标签页：Line / Bar / Card / Segment 四形态、四向位置、尺寸、增删、悬停切换、拖拽重排、溢出、图标 | 受控激活值 | P0 |
| `Menu` | 垂直/水平/内嵌/折叠菜单、子菜单、复选与单选项 | `MenuState` | P0 |
| `Dropdown` | 下拉菜单触发器（对齐、定位、点外关闭） | 受控 open | P0 |
| `ContextMenu` | 右键菜单（坐标锚定、子菜单） | 请求状态 | P0 |
| `Sidebar` / `Sidenav` | 可折叠侧栏：分组、行、折叠/拖拽 | 折叠状态 | P1 |
| `Breadcrumb` | 面包屑（分隔符、省略折叠、下拉） | — | P1 |
| `Pagination` | 分页器（页码、跳转、每页条数、总数） | 受控 page/page_size | P1 |
| `Steps` | 步骤条（水平/垂直、状态、可点击、描述） | 受控当前步 | P1 |
| `CommandPalette` | 命令面板（见第 8 节） | `CommandState` | P1 |
| `Menubar` | 应用菜单栏（桌面原生或自绘） | `MenubarState` | P2 |
| `Anchor` / `TOC` | 锚点目录（滚动联动高亮） | 滚动观察 | P2 |
| `AppShell` / `Page` / `Toolbar` / `Titlebar` | 应用外壳骨架与标题栏 | — | P2 |
| `SplitView` / `SplitPane` | 可拖拽分栏（记忆尺寸） | `PaneState` | P2 |
| `NavigationStack` / `MasterDetail` | 移动式导航栈 / 主从布局 | 栈状态 | P3 |

### 5.6 反馈与浮层（Feedback & Overlays）

| 组件 | 职责 | 状态 / 关键点 | 阶段 |
|---|---|---|---|
| `Dialog` | 模态/非模态对话框：尺寸、footer、关闭策略、焦点圈闭 | 受控 open | P0 |
| `Toast` / `ToastStack` | 轻提示：队列、计时进度、hover/focus 暂停、动作按钮 | `ToastStackState` | P0 |
| `Tooltip` | 悬停/聚焦提示（12 向定位、延迟、快捷键展示） | 悬停状态 | P0 |
| `Popover` | 锚定浮层（12 向、点击外部关闭、Esc、受控） | 受控 open | P0 |
| `LoadingBar` | 顶部细加载条（确定进度 / 不确定循环） | 进度值 | P2 |
| `HoverCard` | 悬停卡片（延迟、富内容） | 悬停状态 | P1 |
| `AlertDialog` / `ConfirmDialog` | 确认对话框（危险操作、无取消） | 受控 open | P1 |
| `Drawer` | 抽屉（左/右/上/下、尺寸、遮罩） | 受控 open | P1 |
| `Sheet` | 移动端底部面板（档位、拖拽关闭） | 档位状态 | P2 |
| `Popconfirm` | 气泡确认（锚定触发器） | 受控 open | P2 |
| `Notification` | 角落通知中心（可堆叠、按 key 更新/关闭） | `NotificationState` | P2 |
| `Tour` | 新手引导（步骤、遮罩挖孔、上一步/下一步） | `TourState` | P2 |
| `LoadingOverlay` | 局部/全屏加载遮罩 | 受控布尔 | P2 |

### 5.7 数据可视化与重型组件（P3）

| 组件 | 职责 | 关键点 | 阶段 |
|---|---|---|---|
| `LineChart` / `AreaChart` | 折线/面积图 | 坐标轴、网格、图例、十字线 tooltip | P3 |
| `BarChart` | 柱状/条形、堆叠/分组 | 同上 | P3 |
| `PieChart` / `DonutChart` | 饼图/环图 | 扇区动画、中心标签 | P3 |
| `ScatterChart` | 散点图 | 点大小/颜色映射 | P3 |
| `RadarChart` | 雷达图 | 多边形、多系列 | P3 |
| `Heatmap` | 热力图 | 色阶、单元格 tooltip | P3 |
| `Gauge` / `Sparkline` | 仪表盘 / 迷你趋势线 | — | P3 |
| `CodeEditor` | 代码编辑：行号、折叠、gutter 标记、缩进 | 虚拟化 + 语法高亮 | P3 |
| `RichTextEditor` | 所见即所得（标题、列表、表格、图片、嵌入块） | 基于 `TextEdit` 富文本能力 | P3 |
| `Kanban` | 看板（列、卡片拖拽、WIP 限制） | 排序状态 | P3 |
| `Calendar`（事件） | 月/周/日事件日历 | 事件布局 | P3 |
| `Gantt` | 甘特图 | 时间轴 + 依赖线 | P3 |
| `NodeGraph` / `TimelineEditor` / `MediaViewer` | 节点编辑器 / 视频时间轴 / 媒体查看器 | 可后置或与上游互通 | P3 |

### 5.8 清单统计

| 阶段 | 清单行数 | 含义 |
|---|---|---|
| P0 | 42 | v0.1「可用」：基础 + 表单核心 + 高频组件 |
| P1 | 30 | v0.2「齐全」：成熟库标配补齐 |
| P2 | 25 | v0.3「完整」：组合件与进阶 |
| P3 | 16 | 重型/生态，按需推进 |
| 合计 | 113 行（部分行含多个组件，约 120+ 个） | |

---

## 6. 表单系统设计（核心补位）

### 6.1 数据模型

```rust
pub struct FormState {
    values: HashMap<String, FieldValue>,      // 或仅保存元信息，值留在应用字段
    touched: HashSet<String>,
    errors: HashMap<String, Vec<FieldError>>,
    submitting: bool,
    submit_count: u32,                        // 首次提交前不显示错误
}

pub struct FieldError {
    pub code: String,        // 机器可读：required / min_len / custom:xxx
    pub message: String,     // 展示文案（可为 Labels key，自动 i18n）
}

pub trait Rule: 'static {
    fn validate(&self, value: &FieldValue, form: &FormView<'_>) -> Result<(), FieldError>;
}
```

### 6.2 内置规则（组合器）

`Required`、`MinLen`、`MaxLen`、`Pattern`（正则）、`Email`、`Url`、`Min` / `Max`、`SameAs`（确认输入）、`Custom(闭包)`、`Async(闭包 + 去抖)`；规则列表按顺序短路，返回第一条错误。

### 6.3 校验时机

- `validate_on(Blur | Change | Submit)`，默认 Blur；
- 字段首次出错后自动切换为 change 即时复验；
- 提交时全量校验，失败则聚焦第一个错误字段并滚动到可见，同时通过 live region 播报"共 N 项错误"；
- 异步校验用最新答案生效（`Latest` / `Attempt`），过期结果丢弃；pending 状态驱动输入框尾部 spinner。

### 6.4 控件接入协议（所有输入组件实现）

```rust
pub trait FormControl {
    fn value(&self) -> FieldValue;
    fn set_value(&mut self, v: FieldValue);
    fn focus_key(&self) -> &str;              // 提交失败时的聚焦目标
    // 渲染时由 FormItem 注入：invalid、error ids（aria-describedby）、required、disabled/read_only
}
```

### 6.5 API 草案

```rust
Form::new("signup", &s.form)
    .validate_on(ValidateOn::Blur)
    .on_submit(|s: &mut App, tx: &mut Tx| { /* validate + submit */ })
    .child(FormItem::new("email", "Email")
        .required(true)
        .help("We only use this for receipts.")
        .rules([Rule::email(), Rule::max_len(120)])
        .control(TextInput::new("email").placeholder("name@example.com")))
    .child(FormItem::new("password", "Password")
        .required(true)
        .rules([Rule::min_len(8)])
        .control(PasswordInput::new("password")))
    .child(FormItem::new("plan", "Plan")
        .control(Select::new("plan", &["Free", "Pro"])))
    .footer(FormActions::new("Create account").cancel("Cancel"))
    .build(t)
```

### 6.6 数组字段

`FormList::new("members", &s.form)`：按行渲染子表单，支持增删行、行级错误定位（`members[2].email`）、整表校验上行索引。

### 6.7 验收标准

- blur/change/submit 三种时机、首次错误后即时复验、异步竞态、数组行级错误、重置与脏检查；
- 错误态：边框与文案 token 化，`aria-invalid` + `aria-describedby`，错误汇总 live region；
- 键盘：Tab 顺序自然、Enter 提交不误触、错误定位后焦点可见；
- 全部由无头 Runtime 单测覆盖。

---

## 7. DataGrid / Table 设计

### 7.1 两档定位

- **`Table`（P0）**：轻量声明式列 + 应用侧排序/数据，适合 ≤ 几百行。
- **`DataGrid`（P2）**：列定义 + 行模型管线 + 内置筛选/分页/分组/聚合/列设置，客户端或服务端混合。

### 7.2 列定义

```rust
DataGridColumn::new("title", "Title")
    .width(240.0)
    .sortable(true)
    .filterable(true)
    .pin_left()                         // 冻结左侧
    .cell(|row: &Task| text(row.title.clone()))
    .footer(Footer::sum("estimated_hours"));

DataGrid::new("tasks", &s.grid, &s.tasks)
    .columns(&COLUMNS)
    .on_query(|s: &mut App, q: TableQuery, tx: &mut Tx| { /* 服务端：加载 */ })
    .row_key(|t: &Task| t.id.to_string())
    .selection(Selection::Multi)
    .on_select(|s: &mut App, ids: &[String]| ...)
    .build(t)
```

### 7.3 行模型管线

`rows → filter → sort → group → aggregate → paginate`，每步可由应用接管（`on_query` 收到 `TableQuery { sort, filters, page, page_size }`）。聚合支持 `sum / avg / min / max / count / custom`。

### 7.4 功能清单

- 列：拖拽调宽、重排、显隐（列设置菜单）、冻结左/右、对齐、截断 + tooltip、单元格自定义渲染。
- 行：单/多选（含跨页保持、半选表头）、行展开、树形行（row nesting）、右键菜单、行密度（紧凑/默认/宽松）。
- 数据：排序（多列）、筛选（文本/枚举/数值范围/自定义面板）、分页（页码/每页条数/总数）、分组（可折叠组头）、加载/空/错误态。
- 编辑：单元格内联编辑（双击/Enter 进入、Esc 取消、Tab 提交并移动、粘贴 TSV 分发）。
- 性能：虚拟化行与列（沿用 `El::virtual_rows` / `virtual_cols`）；10 万行排序/筛选在后台线程（`rune::task::spawn` / `Latest`）完成，UI 线程零阻塞。
- 导出：`format_tsv` / CSV；复制选中单元格。

### 7.5 验收标准

- 10 万行滚动 p50 帧耗时与 `rune` 虚拟化基线持平；筛选/排序期间 UI 可交互；
- 表头/单元格无障碍语义（grid / row / columnheader / gridcell）与方向键导航完整；
- 列宽、排序、隐藏列可持久化（serde feature）。

---

## 8. 浮层、命令面板与提示体系

### 8.1 OverlayHost（浮层基础）

- 统一层栈：z 顺序、动画进出场、互斥策略（modal 存在时背景 `inert`）。
- 模态：焦点圈闭 → 关闭归还触发者 → 滚动锁定 → Esc / 点外关闭策略可配（`close_on_escape`、`close_on_outside`）。
- 锚定定位：12 向 `Placement`、翻转/夹紧边界、跟随滚动重新定位（复用 rune-headless 的 floating placement）。
- Toast / Notification 为全局队列区域，计时在 hover / focus 时暂停，带操作按钮。

### 8.2 CommandPalette

```rust
CommandPalette::new("cmd", &s.cmd)
    .commands(&COMMANDS)                 // &[Command]
    .open(s.cmd_open)
    .on_run(|s: &mut App, id: &str, tx: &mut Tx| { ... })
    .build(t, &mut layer);

pub struct Command {
    pub id: &'static str,
    pub title: &'static str,
    pub group: &'static str,             // 分组标题
    pub keywords: &'static [&'static str],
    pub shortcut: Option<&'static str>,  // 展示用；实际绑定由应用注册
    pub enabled: fn(&App) -> bool,       // when
}
```

- 能力：模糊匹配 + 高亮、分组、最近使用、快捷键展示、Enter 执行、Cmd/Ctrl+Enter 可选行为、嵌套页面（> 钻入子命令）。
- 无障碍：`role="combobox"` + `listbox`，激活项 `aria-activedescendant`，方向键移动，Esc 关闭。

### 8.3 Toast / Notification / Dialog 的关系

- `Toast`：瞬时反馈（成功/失败/撤销），右下角队列，可操作。
- `Notification`：更持久的通知中心（标题、正文、操作、按 key 更新/关闭）。
- `Dialog` / `AlertDialog`：需要用户决策的阻塞交互；`Popconfirm` 为轻量气泡版确认。

---

## 9. 代码组织结构示例

```
crates/rune-components/src/form/
├── mod.rs            # pub use；Form / FormItem 的构建入口
├── form.rs           # Form 容器布局 + 提交/重置
├── item.rs           # FormItem 渲染（label/help/error 注入）
├── list.rs           # FormList 数组字段
├── state.rs          # FormState / FieldValue / FieldError
├── validation.rs     # Rule trait + 内置规则
└── tests.rs          # 无头交互与规则单测
```

```rust
// src/button/mod.rs 片段
pub struct Button {
    label: String,
    variant: Variant,
    size: ControlSize,
    icon: Option<&'static Icon>,
    loading: bool,
    acts: Acts,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self { ... }
    pub fn variant(mut self, v: Variant) -> Self { ... }
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }
    pub fn build(self, t: &Theme) -> El { ... }
}
```

---

## 10. 质量体系与完成定义（DoD）

### 10.1 单个组件 DoD

- [ ] API 文档注释 + 可在 `cargo test --doc` 运行的最小示例
- [ ] 明暗双主题 gallery story 与快照（`--snap`）
- [ ] 交互测试（`Runtime` headless 或 `--script`）：正常、禁用、边界、键盘
- [ ] a11y golden：role / name / state / 焦点顺序
- [ ] 键盘地图与焦点管理
- [ ] i18n 文案入 `Labels`；RTL 与文本缩放不破版
- [ ] Reduce Motion 行为
- [ ] 性能：静止零重绘；体积归入对应 feature

### 10.2 仓库级 CI

- `cargo test`（含 doc tests）、`cargo clippy`、文件大小检查、未使用依赖检查
- 快照与 a11y golden 对比（差异需显式更新）
- 脚本回放回归（`--script` + `--tree` 断言）
- `RUNE_PINNED_REV` 一致性检查（rune 各依赖与 patch 同 rev）

### 10.3 测试金字塔

| 层 | 工具 | 覆盖 |
|---|---|---|
| 状态机单测 | `cargo test` | `XxxState` 纯逻辑（不依赖运行时） |
| 组件交互 | `Runtime` / `--script` | 点击、输入、键盘、焦点、异步 |
| 视觉 | `--snap` 双主题 | 布局、密度、长文本、RTL |
| 无障碍 | `--tree` / `accessibility_json` | 角色、名称、状态、live region |
| 性能 | perf profile / 提交计数 | 虚拟化、静止重绘、帧预算 |

---

## 11. 里程碑规划

| 阶段 | 范围 | 交付 / 验收 | 粗略量级 |
|---|---|---|---|
| **M0 骨架** | 工程骨架、`rune-tokens`、`rune-icons` 基础集、原语（FocusScope/OverlayHost/Presence/ScrollArea）、Button/IconButton/TextInput/Checkbox/Switch/Radio/Badge/Card/Divider/Alert、Gallery 与 CI | gallery 可运行，双主题快照 + 交互测试跑通 | 1 周 |
| **M1 表单与输入** | `Form` 体系（state/rules/FormItem/FormList）、Select/MultiSelect/Combobox、Slider/RangeSlider、NumberInput、DatePicker/TimePicker、Radio/Checkbox 组、Password/Search | 表单示例页（登录/设置）端到端通过；规则与异步校验测试 | 2–3 周 |
| **M2 导航与反馈** | Tabs、Menu/Dropdown/ContextMenu、Dialog/AlertDialog、Popover/Tooltip/HoverCard、Toast/ToastStack、Breadcrumb、Pagination、Steps、Sidebar、Drawer | 应用外壳模板可跑；焦点圈闭/归还与键盘测试 | 2–3 周 |
| **M3 组合件补齐** | Transfer、Cascader、TreeSelect、TagsInput、Mentions、OTP、Masked、Rating、ColorPicker、Upload、Calendar、Avatar、Statistic、Empty、Result、Timeline、Carousel、QRCode、Watermark、CommandPalette、Image、Keybind、Tree、VirtualList | P1 清单全部完成；成熟库对标清单无缺项 | 2–3 周 |
| **M4 数据重型** | DataGrid v2（筛选/分页/分组/聚合/列设置/编辑/导出）、TreeTable、`rune-charts`（Line/Area/Bar/Pie/Donut/Scatter/Radar/Heatmap/Gauge/Sparkline）、CodeBlock/Markdown、DiffView、AnsiLog | 10 万行基准达标；图表主题化 | 3–5 周 |
| **M5 生态** | 文档站（API + 指南 + 配方）、Playground/Story 浏览器、主题包与 `from_palette` 生成器、Figma tokens 导出、模板（Settings/Login/Dashboard）、语言包、v1.0 稳定 API | 公开发布质量 | 持续 |

最早可演示切片：**M0 结束（约 1 周）** 即可看到统一主题下的 12+ 个基础组件与 Gallery。

---

## 12. 风险与对策

| 风险 | 影响 | 对策 |
|---|---|---|
| Rune 处于 pre-release，API 可能破坏性变更 | 升级成本、CI 失效 | 固定 dev rev；rune 适配层集中在 `rune-tokens` 与 `primitives`；快照/脚本做升级护栏；按 rune 文档流程 bump rev |
| 组件广度大（113 行清单），范围蔓延 | 交付延期 | P0/P1 作为 v0.x 的完成线；DoD 约束；每阶段有可演示切片 |
| 自研行为逻辑（焦点/定位/键盘）出 bug | 可访问性退化 | 优先用 `rune-headless`；a11y golden + 键盘脚本测试 |
| 图表/编辑器等重组件性能 | 掉帧 | 独立 crate/feature；GPU 绘制（Shape/Canvas）；虚拟化；后台计算 |
| 主题/尺寸体系膨胀 | 组件不一致 | 所有视觉属性走 `Theme`；新增 token 需评审；调色板/密度用生成器 |
| 二进制体积与编译时间 | 应用集成成本 | 细粒度 feature；重型依赖默认关闭；`--profile perf` 基准 |
| 维护与文档滞后 | 采用门槛 | 组件模板脚本（生成目录、story、测试骨架）；文档示例进 doc test |
| 与 rune-kit 组件混用冲突 | 视觉割裂 | `from_kit(&Kit)` 互操作；独立 `OverlayHost` 层命名避免 key 冲突 |

---

## 13. 待确认决策（请评审）

| # | 问题 | 推荐默认 |
|---|---|---|
| 1 | crate / 项目正式名称与归属（是否开源） | 暂定 `rune-components`，后续再定 |
| 2 | 与 `rune-kit` 的关系：A 务实自研 / B 完全从零 / C 扩展包 | **A**（依赖 `rune` + `rune-headless`，自研 tokens 与全部组件；提供 `from_kit` 互操作） |
| 3 | 首期优先级：先做「补齐缺件」还是「统一自研全量替换」 | 按本文件 P0 → P1 顺序；缺件与基础件同批 |
| 4 | 目标平台优先级 | 桌面（Windows）优先验证，API 不写平台特判，跟随 Rune 全平台 |
| 5 | 是否需要与 `rune-kit` 组件同窗口混用 | 需要：`rune-tokens::from_kit` + 统一颜色 |
| 6 | v0.1 范围是否认可为 P0 清单（42 行）+ M0 先行 | 认可 |
