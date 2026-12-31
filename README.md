# Rune Components

一套完全基于 [Rune](https://github.com/anomalyco/rune) 的 `El` 树与框架能力构建的通用组件库：自研 design tokens、图标集与完整组件体系（设计文档 §5 的 P0–P3 全部组件行），不依赖 `rune-kit`；行为原语（焦点圈闭、浮层定位、点击外部 / Esc 关闭、文本域无障碍语义）复用官方 `rune-headless`，并提供 `rune-tokens` 的 `kit` feature 把现有 `rune-kit` 主题导入为 `Theme`。

- 仓库：<https://github.com/xinggaoya/rune-components>（Apache-2.0 License）
- 设计文档：[`docs/component-library-design.md`](docs/component-library-design.md)
- 维护流程：[`docs/maintenance-plan.md`](docs/maintenance-plan.md)
- 官网（本地预览）：`node scripts/website.mjs`（构建 wasm 并在 http://127.0.0.1:4173/ 预览）；桌面运行 `cargo run -p rune-website`

## 目录结构

```
rune-components/               # 仓库根目录即组件库 workspace
├── Cargo.toml                 # workspace（固定 rune rev = 0d37cf92…）
├── README.md                  # 本文件：快速开始、组件清单、边界说明
├── CHANGELOG.md               # Keep a Changelog 风格的变更日志
├── docs/
│   ├── component-library-design.md  # 组件库设计文档
│   └── maintenance-plan.md    # 维护文档计划：文档体系、维护节奏、变更流程、发布与官网维护
├── scripts/
│   ├── check.sh               # 统一质量门禁（单测 + kit 互操作 + gallery 回归 + 官网校验）
│   ├── web-preview.mjs        # 构建 rune-web-preview wasm 并本地预览
│   └── website.mjs            # 构建 rune-website wasm 并本地预览官网（4173）
├── crates/
│   ├── rune-tokens/           # Theme：Palette / Typography / Radius / Spacing / Elevation / Motion / Metrics / Labels
│   │                          #   内置 Aurora Light / Dark、from_palette(PaletteSeed)、from_kit(&Kit)（feature = "kit"）
│   ├── rune-icons/            # 101 个 16px 描边图标（rune::Icon 静态量）+ ALL / by_name / IconRegistry
│   └── rune-components/       # 原语 + 全部组件（按域拆分为模块）
├── examples/
│   ├── gallery/               # 组件画廊（14 个页面 × 明暗主题、40 个无头场景）
│   │   ├── scripts/           # --script 交互回归脚本（16 条）
│   │   └── check.mjs          # 交互回归 runner：运行脚本并断言输出
│   └── web-preview/           # Web 端启动预览示例（wasm32 + wasm-bindgen,桌面与浏览器共用视图）
└── website/                   # 官网（rune-website：用组件库自身构建的 Rune 应用，桌面 + wasm 预览）
    ├── src/                   # catalog/（10 分类 128 项）· content/（指南）· demos/（40 个实时示例）· pages/（5 页）
    └── web/index.html         # wasm 加载页
```

`rune-components` 源码按域拆分：`button`、`toggle_group`、`button_group`、`copy_button`、`charts`、`heavy`、`layout`、`input/`（text、number、masked、tags、color_picker、transfer、date、cascader、advanced）、`choice/`（checkbox、radio、switch、slider、rating）、`form/`（rule、state、form）、`display/`（card、badge、alert、divider、empty、list、progress、skeleton、accordion、table、tree、data_grid、media、qr、misc）、`navigation/`（tabs、misc）、`overlay/`（popover、tooltip、menu、select、dialog、toast、feedback、command_palette）、`primitives/`。

## 快速开始

仓库为公开仓库，当前通过 Git 依赖接入（尚未发布到 crates.io）。需要 Rust 1.85+（edition 2024）与 Node（仅运行 Gallery 回归 / 官网脚本时需要）。

### 1. 添加依赖

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "0d37cf922cfcb891d4fad74a70f79cd95b99cd72" }
rune-components = { git = "https://github.com/xinggaoya/rune-components", branch = "main" }
```

`rune-components` 已重导出 `Theme`、`tokens` 与 `icons`，一般无需单独添加 `rune-tokens` / `rune-icons`。需要使用 `Theme::from_kit` 时，再添加并开启 `kit` feature：

```toml
rune-tokens = { git = "https://github.com/xinggaoya/rune-components", branch = "main", features = ["kit"] }
```

也可用 `rev = "<commit>"` 锁定提交；生产项目建议固定 `rev`。

### 2. 最小可运行应用

`src/main.rs`：

```rust
use rune::{AppSpec, Cx, El, TextEdit, col, text};
use rune_components::{Button, ButtonVariant, TextInput, Theme};

#[derive(Default)]
struct App {
    name: TextEdit,
}

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    let t = Theme::dark(); // 或 Theme::light() / Theme::from_palette(..)
    let greeting = if s.name.text.trim().is_empty() {
        "Hello, world".to_owned()
    } else {
        format!("Hello, {}", s.name.text.trim())
    };
    col()
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(12.0)
        .fill(t.colors.canvas)
        .child(text(greeting).font(t.typography.heading).color(t.colors.text))
        .child(
            TextInput::new(&s.name)
                .label("Name")
                .placeholder("Ada Lovelace")
                .on_edit(|s: &mut App| &mut s.name)
                .build(&t),
        )
        .child(
            Button::new("Clear")
                .variant(ButtonVariant::Secondary)
                .on_press(|s: &mut App| s.name.clear())
                .build(&t),
        )
}

fn main() {
    rune::run(AppSpec::new("Quickstart", (640.0, 360.0), App::default, view));
}
```

```sh
cargo run
```

### 3. 三种组件形态

- **展示 / 操作组件**：`Xxx::new(..) → 链式配置 → .build(&Theme) → El`，例如 `Button`、`Card`、`Badge`、`Alert`。
- **受控组件**：应用持有 `TextEdit`、`FormState`、`TableState`、`CalendarState` 等状态，通过回调写回；组件本身只读 `&Theme`。
- **浮层组件**（`Select` / `MultiSelect` / `Combobox` / `Cascader` / `TreeSelect` / `DatePicker` / `TimePicker` / `DateTimePicker` / `Dropdown` / `ContextMenu` / `Menubar` / `Popover` / `Dialog` / `ConfirmDialog` / `Drawer` / `Sheet` / `Popconfirm` / `HoverCard` / `Tour` / `CommandPalette` / `Toast` / `Notification` / `LoadingOverlay` / `BackTop`）把弹出层写入调用方传入的 `layer: &mut Vec<El>`，再统一挂载到窗口根部：

```rust
use rune::{El, Tx, col};
use rune_components::{Dialog, OverlayHost, ToastRegion};

let mut layer: Vec<El> = Vec::new();

Dialog::new("invite", "Invite teammate")
    .open(s.invite_open)
    .on_close(|s: &mut App| s.invite_open = false)
    .body_padded(true)
    .footer(footer_buttons)
    .build(&t, &mut layer);

if let Some(notice) = &s.notice {
    layer.push(ToastRegion::new().toast(notice.build(&t)).build());
}

let frame = /* 页面主体 */;
OverlayHost::new(frame).overlays(layer).build()
```

也可以直接用 `overlay_root(frame, layer)`。弹层自带锚定定位、自动翻转与点击外部 / Esc 关闭；`Dialog` / `Select` / `Dropdown` 等模态浮层提供焦点圈闭，`Popover` 默认非模态，可用 `.modal(true)` 开启。

### 4. 主题、图标与文案

```rust
use rune_components::Theme;
use rune_components::tokens::PaletteSeed;

let t = Theme::dark(); // 或 Theme::light()

let mut t = Theme::from_palette(PaletteSeed {
    bg: rune::hex("#080a10").unwrap(),
    fg: rune::hex("#edeff7").unwrap(),
    accent: rune::hex("#5662ee").unwrap(),
});
t.radius.lg = 12.0;
t.labels.close = "关闭".into(); // 所有内建文案都可通过 Labels 覆盖
t.labels = rune_components::tokens::Labels::zh_cn(); // 或一键切换全部内置简体中文文案（含月份/星期/日期模板）
```

- 图标集：`rune_components::icons::{ALL, by_name, IconRegistry}`，共 101 个 16px 描边图标。
- 所有颜色、字号、圆角、间距、阴影与文案只读 `&Theme`，不使用裸色值。
- 使用 `Theme::from_kit(&kit)` 可与 `rune-kit` 共享同一套外观。

### 5. 表单与校验

`FormState` 驱动校验时机与错误展示，`Form` 在提交时全量校验、写入错误、聚焦并滚动到首个无效字段，同时通过 live region 播报错误汇总；`on_submit` 只在全部规则通过后触发。

```rust
use rune::{Tx, col};
use rune_components::{FieldValue, Form, FormActions, FormItem, Rule, TextInput};

Form::new("signup", &s.form, |s: &mut App| &mut s.form)
    .on_submit(|s: &mut App, tx: &mut Tx| s.submit(tx))
    .child(
        FormItem::new("email", "Email")
            .required(true)
            .help("We only use this for receipts.")
            .rules([Rule::required(), Rule::email(), Rule::max_len(80)])
            .value(FieldValue::text(s.email.text.clone()))
            .control(
                TextInput::new(&s.email)
                    .label("Email")
                    .placeholder("name@example.com")
                    .invalid(s.form.is_invalid("email"))
                    .on_edit(|s: &mut App| &mut s.email)
                    .on_blur(|s: &mut App, _: &mut Tx| {
                        let rules = [Rule::required(), Rule::email(), Rule::max_len(80)];
                        s.form.validate_field("email", FieldValue::text(s.email.text.clone()), &rules, &t.labels);
                    })
                    .on_change(|s: &mut App, _: &mut Tx| {
                        let rules = [Rule::required(), Rule::email(), Rule::max_len(80)];
                        s.form.revalidate_field("email", FieldValue::text(s.email.text.clone()), &rules, &t.labels);
                    })
                    .build(&t),
            ),
    )
    .footer(FormActions::new("Create account"))
    .build(&t);
```

常用 `FormState` 能力：`ValidateOn::{Blur, Change, Submit}`、`validate_field` / `validate_field_in`、`revalidate_field` / `revalidate_field_in`、`validate_all`、`set_error`（异步 / 服务端错误立即可见）、`is_invalid` / `visible_error`、`reset`。

### 6. 克隆仓库与本地运行

```sh
git clone https://github.com/xinggaoya/rune-components.git
cd rune-components

cargo run -p rune-gallery      # 桌面组件画廊（14 页 × 明暗主题）
cargo run -p rune-web-preview  # Web 预览示例（桌面窗口）
node scripts/web-preview.mjs   # 构建 wasm 并在 http://127.0.0.1:4174/ 预览
cargo test --workspace         # 单测
bash scripts/check.sh          # 全量门禁（需 Git Bash / POSIX shell + Node）
cargo run -p rune-website      # 桌面运行官网
node scripts/website.mjs       # 构建官网 wasm 并在 http://127.0.0.1:4173/ 预览
```

## 全部组件

以下清单与官网组件目录 `website/src/catalog/`（143 项 / 10 分类）一致，由 `cargo test -p rune-website` 校验。

**Foundation（基础与主题）**：`Theme`、`Icon / IconRegistry`（101 个图标）、`AspectRatio`、`VisuallyHidden`（`visually_hidden` / `sr_only`）、`FocusScope`、`OverlayHost`（`overlay_root`）、`Presence`、`ScrollArea`（内置 overlay 滚动条、`key`、`on_scroll` 滚动观察）、`Collapse`、`Stack / Cluster / Center`、`Space`（横 / 纵向等距）、`Flex`（方向 / 换行 / 主交轴对齐）、`ConfigProvider`（语言包 / 圆角 / 字号 / 尺寸覆盖预设）。

**Actions（操作）**：`Button`（Primary/Secondary/Soft/Outline/Ghost/Danger/Link × 5 尺寸，icon、loading、disabled、shortcut、按压缩放）、`IconButton`、`Link`、`SegmentedControl`、`ToggleGroup`、`ButtonGroup`、`SplitButton`、`CopyButton`（复制后图标交叉淡入为对勾）、`FloatButton`（四角停靠浮动按钮，圆形 / 胶囊、`scroll_to` 回顶）。

**Forms & Inputs（表单与输入）**：`Form / FormItem / FormList`、`FormState / Rule`（required / min_len / max_len / email / url / min / max / same_as / pattern / custom + `.message()`）、`FieldError`、`FieldValue`、`FormActions`、`ValidateOn`；`TextInput`（leading / trailing / clearable / copyable 复制反馈 / show_count / max_len / invalid / read_only / secure）、`TextArea`（rows / max_rows / show_count / copyable）、`NumberInput`（min / max / step / precision / 步进按钮 / 拖拽 scrub）、`PasswordInput`（显隐切换 + 四段强度条）、`SearchInput`（清除 + 快捷键键帽）、`MaskedInput`（模板掩码 + `apply_mask`）、`OTPInput`（分段取码 + 完成回调）、`TagsInput`（回车 / 逗号提交、粘贴拆分、去重、退格删除末项、上限）、`Checkbox / CheckboxGroup`（indeterminate、select_all、勾选标记缩放过渡）、`RadioGroup`（选中圆点过渡）、`Switch`（滑块弹簧位移）、`Slider / RangeSlider`（show_ticks 刻度、marks 标注、min_gap；Slider 悬停 / 拖动数值气泡）、`Rating`（半星、清除）、`ColorPicker`（HSV 区域、色相 / 透明度滑条、Hex、预设）、`Transfer`（双栏搜索、全选半选、批量移动、禁用项）、`ShortcutRecorder`（快捷键录制与冲突校验）、`FindBar`（查找条，Esc 关闭 / Enter 下一项 / Shift+Enter 上一项）、`Upload`（拖拽区 + 文件列表进度 / 重试 / 删除 + `.pick()` 系统文件选择器 + 数量 / 大小校验）、`Mentions`（@ 提及 + `mention_query`）。

**Selectors & Date/Time（选择器与日期时间）**：`Popselect`（弹出单选列表）、`Select` / `MultiSelect` / `Combobox`（选项分组 `SelectOption::group`、长列表虚拟滚动、方向键 / Home / End / Enter 高亮与滚动；统一支持 `.size(ControlSize)` 与 `.loading(bool)`，`Select` 支持 `.clearable(true)` + `.on_clear(…)` 清除按钮，`MultiSelect` 多选摘要走 `Labels::multi_selected_summary` / `Labels::zh_cn()`）、`Cascader`（`.searchable(&TextEdit)` + `.on_search_edit(…)` 路径搜索、`ArrowDown` 进入结果与 Enter 选中、`.size`、清空触发 `on_change`）、`TreeSelect`、`Calendar`（日 / 月 / 年三视图；方向键 / Home / End / PageUp / PageDown 跨月键盘导航、禁用日期自动跳过、单一 Tab 停靠点）、`DatePicker` / `DateRangePicker` / `DateTimePicker`（禁用日期、月 / 年切换、`size(ControlSize)`、`on_clear` 同时清空 `CalendarState` 与清除按钮 key `{key}-clear`，共享日历键盘导航）、`TimePicker`（12 小时制 1–12 + AM/PM 三列、`size` / `on_clear`、列内方向键聚焦组）、`MonthPicker`、`MonthField`（表单式月份选择：触发器 + Popover + 月份网格，打开同步选中值年份、选月自动关闭、清空与 `size`）、`YearPicker`（含 `Date` / `DateRange` / `TimeValue` / `apply_mask` 等纯函数）。

**Display（展示）**：`Card`、`Alert / Callout`（进出场过渡）、`Badge / Tag`（`Badge::on_press` / `on_press_tx` 可点击徽章；标签文字可选中复制）、`Divider`、`List / ListRow`（`ListItem::on_press` / `on_press_tx` / `interactive`）、`Empty`、`Progress / ProgressCircle`（不确定态滑动段）、`Spinner`（旋转）、`Skeleton / SkeletonGroup`（柔光扫过）、`Accordion`、`Table`（排序、筛选行 `TableFilter`、分组折叠 `group_by`、分页、页脚聚合 `TableAggregate`、密度、行选择、内置横向滚动 `horizontal_scroll` / `min_width`，固定列宽自动计算最小内容宽度与 `{key}-scroll` / `{key}-scrollbar-x`；表头、文本单元格与页脚文字可选，跨单元格 / 行复制为制表符与换行分隔的表格文本）、`Avatar / AvatarGroup`、`Statistic`、`Result`、`Descriptions`、`Timeline`、`Kbd / Keybind`、`Image`（`.cover()` / `.stretch()` / `.fit(SurfaceFit)`、固定宽高比 `.aspect_ratio(f32)`、`.caption(…)` 说明文字、加载骨架与失败重试）、`VirtualList / VirtualGrid`（变高列表、稳定 key）、`Tree / TreeTable`（树语义、层级、方向键焦点组；Tree 支持 Right 展开 / 进入首个子节点、Left 折叠 / 回到父节点）、`Carousel`（指示点宽度过渡、键盘切换、`CarouselAutoplay` 自动播放助手）、`QRCode`（字节模式、ECC L/M/Q/H、版本 1–40 自动选版与 mask 评分）、`Watermark`（可配置平铺）、`CodeBlock`（行号同步滚动）、`Markdown`（标题、列表 / GFM 任务列表、引用、表格、代码块、行内样式、独立图片 figure 与行内图片、删除线、自动链接、脚注；不渲染原始 HTML）、`DataGrid`（类型化列、快速搜索、单列 / 多列排序、聚合、分页 / 服务端分页、多选、列宽拖拽、列设置、列重排、左右冻结列、TSV/CSV 导出、内联编辑）、`Ellipsis`（单行 / 多行省略与提示、外部展开）、`Typography`（`Title` H1–H6 / `Text` / `Paragraph` / `Blockquote`）、`GradientText`、`NumberAnimation`（数值变化纵向滚动）、`Marquee`（无缝循环跑马灯）、`Time`（日期 / 时间 / 相对日展示与模式格式化）、`Countdown / CountdownState`（AppSpec::poll 驱动的实时倒计时）、`Equation`（分式 / 根号 / 上下标 / 希腊字母的 TeX 子集原生排版）、`InfiniteScroll`（触底加载滚动视口）。

**Navigation（导航）**：`Tabs / TabStrip`（Line / Bar / Card / Segment 四形态、Top / Bottom / Left / Right 位置、ControlSize 尺寸、图标、计数、可关闭、可新增、悬停切换、对齐分布、拖拽重排、溢出滚动）、`Menu / MenuItem`（分组、分隔、复选、危险项、快捷键、子菜单，`ArrowRight` 进入子菜单 / `ArrowLeft` 返回父项）、`Dropdown`、`ContextMenu`、`Breadcrumb`、`Pagination`、`Steps`、`Sidebar / Sidenav`（折叠宽度弹簧）、`CommandPalette`（搜索、分组、方向键、回车执行）、`Menubar`、`Anchor / TOC`。

**Feedback & Overlays（反馈与浮层）**：`Dialog`（modal / 焦点圈闭 / focus_return / 缩放过渡）、`ConfirmDialog`、`Drawer`（四边滑入）、`Sheet`（拖拽手柄与档位吸附）、`Popconfirm`、`HoverCard`（打开 / 关闭延迟与悬停桥接）、`Toast / ToastRegion`（进度条 + `Timeout` 自动消失助手）、`Notification / NotificationRegion`、`Tour`、`LoadingOverlay`（`.delay_ms(ms)` 延迟显示，避免短暂加载闪烁）、`Tooltip`、`Popover`、`LoadingBar`（顶部细加载条，确定 / 不确定）。

**Layout（应用布局）**：`AppShell`、`Titlebar`、`Toolbar`、`Page`、`SplitView`（可拖拽分栏）、`Sticky`、`BackTop`（`scroll_to(key)` 平滑回顶，配合 `ScrollArea::on_scroll` 观察显隐）、`NavigationStack / MasterDetail`。

**Charts（图表）**：`LineChart / AreaChart`（悬停十字线、系列标记与 tooltip；`.zoom(f32)` / `.pan(f32)` 类别窗口）、`BarChart`（分组 / 堆叠，悬停高亮带与 tooltip；`.zoom` / `.pan`）、`PieChart / DonutChart`（悬停扇区高亮与 tooltip）、`ScatterChart`（最近点悬停标记与 tooltip）、`RadarChart`（顶点悬停标记与 tooltip）、`Heatmap`（单元格悬停高亮与提示）、`Gauge`（悬停中心读数提示）、`Sparkline`（悬停圆点与数值提示）。

**Editors & Heavy（编辑器与重型组件）**：`CodeEditor`（行号同步滚动、语法高亮、自动缩进、Tab 行缩进 / 反缩进、括号与引号自动配对、代码折叠）、`RichTextEditor`（基于 Rune 富文本模型的所见即所得编辑：粗体 / 斜体 / 下划线 / 行内代码 / 标题 / 引用 / 列表 / 表格 / 图片 / 嵌入块）、`Kanban`、`EventCalendar`、`Gantt`（依赖连线）、`NodeGraph`、`TimelineEditor`（标尺点击 / 拖动 seek）、`MediaViewer`（`on_reset` 与双击复位）、`DiffView`（unified / split）、`AnsiLog`（过滤 / 搜索 / `ansi_spans`）。

### 动效与交互细节

- 浮层进出场过渡：Popover / Select / Combobox / Dropdown / Menubar 使用 `Transition::scale(0.97)`，Dialog 面板缩放 0.96 + 遮罩淡入，Toast / Notification 偏移滑入，Drawer / Sheet 沿边缘滑入，Alert 纵向 8pt 偏移进出场。
- 循环动效：`Spinner` 与 `Button` 加载图标持续旋转（`LoopSpec::rotation(0.85)`）；不确定态 `Progress` 以 36% 宽亮色滑块往复滑动；`Skeleton / SkeletonGroup` 柔光扫过；均以 `.essential(true)` 在 Reduce Motion 下保留加载指示。
- 微交互：Button / IconButton 按压缩放（`press_scale`），Rating 星级悬停放大，CopyButton / TextInput 复制按钮图标交叉淡入对勾（`Live::pulse` 保持 1.4s）；Checkbox / Radio / Switch 使用 `hover_group` 让整行悬停时同步高亮控件描边，勾选标记与选中圆点以 `Transition::scale(...).allow_small_scale()` 缩放淡入淡出；List / Table / Tree / TreeTable / Accordion / Tabs / Transfer 交互行与折叠头、标签、关闭按钮补充按压填充；Kanban 箭头按钮按压反馈。
- 状态过渡：`OverlayHost` 根节点统一设置 `hover_motion_within`，Button / IconButton / Link / CopyButton、输入框与触发器边框、Select / Menu 选项、Tabs、Accordion、List、Table、Tree、Calendar 日期格等悬停状态层以 0.12s ease-out 淡入、0.10s ease-out 淡出，Reduce Motion 下自动收敛。
- 控件状态动画：Switch 滑块以 `motion.control` 弹簧在轨道内位移；Sidebar 折叠 / 展开以 `motion.disclosure` 弹簧动画宽度；Carousel 当前指示点在 8pt / 18pt 间平滑变宽；Slider 悬停或拖动时上方显示数值气泡（`Live` 0.1s ease-out 淡入，拖动期间保持）。
- TimelineEditor 标尺支持点击或拖动 seek（`on_seek` 秒数回调，播放头圆点手柄跟随）；MediaViewer 的 `on_reset` 同时绑定重置按钮与视口双击。
- Tabs 拖拽重排与 Kanban 卡片拖拽使用 `Live` 偏移实时跟手，松手后按槽位回调排序。
- Collapse / Accordion 使用 `animated_height_auto` 高度弹簧；DataGrid 列设置面板同样以高度弹簧展开 / 收起。
- 滚动条滑块悬停或按住时，用 0.14s ease-out 曲线加宽为 8pt 高亮胶囊并提亮，离开或松开后回落。
- Charts 悬停通过 `Live` 同帧更新高亮与浮层 tooltip（折线 / 面积 / 柱状图的十字线或高亮带、饼 / 环图扇区、散点最近点、雷达顶点、热力图单元格、仪表盘读数与迷你趋势线圆点），鼠标移动不触发视图重建；`LineChart / AreaChart / BarChart` 支持 `.zoom(f32)` / `.pan(f32)` 类别窗口并保持悬停索引同步。
- DataGrid 列宽拖拽悬停显示分隔线、拖动时实时跟随强调色指示线、松手提交、双击复位；内联编辑点击进入并全选原值，Enter / 失焦提交、Esc 取消、Tab 移动。
- RichTextEditor 工具栏实时高亮光标处已激活的格式（粗体 / 斜体 / 下划线 / 行内代码 / 标题 / 引用 / 列表）。

### 滚动条

- `ScrollArea` 与内置滚动视口（`AppShell`、`Sidebar`、`Tabs`、`VirtualList / VirtualGrid`、`CodeBlock`、`CodeEditor`、`DiffView`、`AnsiLog`、`Gantt`、`TimelineEditor`、`NodeGraph` 及各弹出列表、`Transfer`、`CommandPalette`）自带 overlay 滚动条：内容溢出时在视口边缘显示 4pt 圆角滑块（`text_muted` 55% 透明），随滚动与尺寸变化同帧移动，不触发视图重建；悬停或按住时加宽为 8pt 高亮胶囊（`text_muted` 85% 透明）并平滑缓动。
- 拖动滑块按比例滚动；点击轨道让滑块中心跳到指针处；滚轮位于滚动条上仍滚动所属视口。
- `ScrollArea::on_scroll(|s, pos, tx| …)` 在首次布局、滚动与尺寸变化时回调（仅改状态时提交视图，否则调用 `tx.live_only()`）；Gallery 用它驱动 `BackTop` 的显隐。
- 多实例通过 `ScrollArea::key(...)`（或组件自身 key）区分，派生 key 为 `{key}-area`、`{key}-scrollbar`（横向 `{key}-scrollbar-x`）与 `{key}-scrollbar-thumb`。

### 边界说明

- `DataGrid` 支持客户端筛选 / 多列排序 / 分页 / 聚合，也可通过 `.server_rows(total)` 配合 `on_sort` / `on_page` 接管服务端分页；列宽拖拽、列设置、列重排、左右冻结列、TSV/CSV 导出与内联编辑均可用。
- `RichTextEditor` 基于 Rune 富文本 `TextEdit`（marks / blocks），绑定请使用 `TextEdit::new(..).rich()` 或 `TextEdit::from_html(..)`；工具栏支持表格模板插入、图片与嵌入块 pill。`CodeEditor` 提供行号同步滚动、语法高亮、自动缩进、括号配对与基于 concealed 区间的真实折叠（`.folding(false)` 可关闭）。
- `Upload` 通过 `.pick()` 接入系统文件对话框（受 `multiple` 与 `accept` 过滤，所选路径与拖拽共用 `on_drop`）；Web / 移动端等无本地路径选择器的平台返回错误时不改变列表。`.max_files()` / `.max_file_size()` 提供行内与汇总校验反馈。
- `BackTop` 的显隐由 `ScrollArea::on_scroll` 或应用状态驱动；`LoadingOverlay::delay_ms(ms)` 通过 `enter_delay` 延迟显示；`Carousel::autoplay(seconds)` 由 `CarouselAutoplay::poll` 配合 `AppSpec::poll` 驱动。
- `QRCode` 支持字节模式、ECC L/M/Q/H 与版本 1–40 自动选版（标准 RS 分块交织、8 种 mask 评分、格式 / 版本信息 BCH），`QrMatrix` 可查询 `version()` / `ecc()`，也可用 `encode_qr_with(text, ecc)` 直接编码；`Markdown` 不渲染原始 HTML，支持 GFM 任务列表、独立图片 figure / 行内图片、`~~删除线~~`、`<https://…>` 自动链接与 `[^id]` 脚注，可用 `MarkdownOptions` 逐项关闭。
- `Image` 提供 `.cover()`（填充裁切）/ `.stretch()` / `.fit(SurfaceFit)`、`.aspect_ratio(f32)` 与 `.caption(…)`，加载中可标记 `busy`；像素数据仍由应用解码后通过 `.pixels(…)` 传入。
- `Combobox` 弹层不再覆盖全屏遮罩：点击输入框保持展开并聚焦，面板外点击关闭弹层且点击事件继续传递给下层控件。
- `Cascader` 搜索过滤匹配叶子路径标签与值（大小写不敏感），结果列表最多 260pt 高并滚动；`Charts` 全类型支持悬停高亮与 tooltip，`LineChart / AreaChart / BarChart` 另通过 `.zoom(f32)` / `.pan(f32)` 控制类别窗口（缩放比例与起始偏移，均为受控参数）。
- `Toast` / `Notification` 的自动消失由应用配合 `Timeout` 与 `AppSpec::poll` 驱动，组件渲染计时进度条。
- `TextArea` 的 `max_rows` 内部滚动由文本输入自身处理，不叠加 overlay 滚动条。
## Gallery

```sh
cargo run -p rune-gallery                                     # 桌面窗口
cargo run -p rune-gallery -- --list-scenes                    # 列出无头场景
cargo run -p rune-gallery -- --scene forms --snap forms.png   # 无头快照（2x）
cargo run -p rune-gallery -- --scene navigation \
  --script examples/gallery/scripts/navigation.json --tree out.json
```

页面（14 个）：`overview`、`actions`、`inputs`、`selects`、`forms`、`display`、`navigation`、`overlays`、`primitives`、`inputs-extra`、`display-extra`、`feedback`、`layout`、`advanced`。每个页面同时有 dark / light 场景，另有打开态场景（`selects-open`、`selects-multi-open`、`selects-combo-open`、`overlays-dialog`、`overlays-popover`、`overlays-dropdown`、`overlays-context`、`overlays-toast`、`feedback-confirm`、`feedback-drawer`、`feedback-palette`、`layout-menubar`）。

交互回归脚本（`examples/gallery/scripts/`，16 条）：

| 脚本 | 场景 | 覆盖 |
|---|---|---|
| `actions.json` | actions | Button、SegmentedControl、ToggleGroup、Link |
| `inputs.json` | inputs | TextInput 输入 / 清空、CheckboxGroup、RadioGroup |
| `selects.json` | selects | Select 搜索选择与清除、MultiSelect 勾选 / 清空、Combobox 输入筛选选择 |
| `form-errors.json` / `form-fill.json` | forms | 空提交校验（3 项必填 + 错误汇总）、填写后提交成功 + Toast |
| `form-widgets.json` | forms | FormList 增删行、表单内 Select、Reset |
| `navigation.json` | navigation | Tabs 切换 / 关闭 / 恢复、Accordion 展开、Table 排序与行选择 |
| `tabs-variants.json` | navigation | Tabs Bar / Card 形态切换、Left 位置切换与新增标签 |
| `popselect.json` | selects | Popselect 打开面板、选择选项并关闭 |
| `display-additions.json` | display | NumberAnimation 数值变化、Countdown 重启、排版 / 公式 / 无限滚动面板渲染 |
| `overlay-dialog.json` / `overlay-popover.json` / `overlay-dropdown.json` | overlays | Dialog 输入确认、Popover 应用、Dropdown 选菜单项 |
| `transfer.json` | inputs-extra | Transfer 勾选并移动到右栏、计数更新 |
| `month-field.json` | inputs-extra | MonthField 打开弹层、选择月份并自动关闭 |
| `palette.json` | feedback | CommandPalette 执行命令、关闭并弹出 Toast |
| `feedback.json` | feedback | ConfirmDialog 确认、Drawer 应用操作 |
| `table-advanced.json` | layout | 高级 Table 排序后翻页、分组与范围摘要 |
| `data-grid.json` | display-extra | DataGrid 列设置开关与隐藏列、Enter / Tab / Esc 内联编辑、列宽拖拽 / 双击复位 / 再次拖拽 |

## Web 预览示例

`examples/web-preview`（包名 `rune-web-preview`）是组件库的浏览器启动预览示例：同一份视图在桌面窗口与浏览器中渲染，包含 `TextInput`、`Button`、`Alert`、`Card`、`Checkbox`、`Switch`、`Badge`、`Progress` 与明暗主题切换。

```sh
node scripts/web-preview.mjs                # 构建 wasm（debug）并启动 http://127.0.0.1:4174/
node scripts/web-preview.mjs --release      # 使用 release 配置构建
node scripts/web-preview.mjs --port 8080    # 指定端口
node scripts/web-preview.mjs --build-only   # 仅构建到 target/web-preview/
node scripts/web-preview.mjs --serve-only   # 仅预览已有构建
cargo run -p rune-web-preview               # 原生桌面窗口运行同一视图
```

首次构建需要 `wasm32-unknown-unknown` 目标与匹配 `Cargo.lock`（0.2.131）的 wasm-bindgen CLI：

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
```

脚本执行 `cargo build -p rune-web-preview --target wasm32-unknown-unknown` 与 `wasm-bindgen --target web` 生成 `target/web-preview/`（`app.js` / `app_bg.wasm` / `snippets/`），复制 `examples/web-preview/web/index.html` 并通过内置 Node 静态服务提供（`.wasm` 为 `application/wasm`）。入口为 `#[wasm_bindgen(start)]` 的 `start()`，内部调用 `rune::run(AppSpec::new(..))`。

> **Release 构建提示**：若使用 `strip = true` 的 release profile，`wasm-bindgen` 会警告缺少 `target_features` section（运行不受影响）。需要消除警告时请关闭 strip 并在 `wasm-bindgen` 输出后再用 `wasm-opt` 优化体积；`rune-components` 当前一次引入全部组件，Web 产物约 20 MB 以上，轻量页面可关注后续按域 feature 拆分计划。

## 官网与维护

- **官网**（`website/`，`rune-website`）：整站由 `rune-components` 自身构建的 Rune 应用，参考 Ant Design 官方文档布局——顶部导航 + 首页 / 组件总览（搜索过滤，128 项 / 10 分类卡片）/ 组件详情（40 个实时交互示例 + API 签名 + 同分类导航）/ 上手指南 / 设计 Token 页，支持明暗主题切换、CommandPalette 搜索与 URL 路由（刷新直达、前进后退）。同一套视图可桌面运行（`cargo run -p rune-website`），也可由 `node scripts/website.mjs` 构建 wasm32 在浏览器预览（`http://127.0.0.1:4173/`，支持 SPA fallback 与 `--scene` 无头快照）。
- **维护文档计划**：见 [`docs/maintenance-plan.md`](docs/maintenance-plan.md)（文档体系、变更级/周常/版本级/季度节奏、组件 DoD、Rune rev 升级 SOP、质量门禁、官网更新流程、路线图、风险）。用户可见变更记录在 [`CHANGELOG.md`](CHANGELOG.md)。

```sh
bash scripts/check.sh               # 统一门禁：单测 → kit 互操作 → 全目标检查 → 构建 → 16 条脚本回归 → 官网校验
node examples/gallery/check.mjs     # 仅跑交互回归（需先 cargo build -p rune-gallery）
cargo test -p rune-website          # 官网目录 / 路由 / 指南 / README 一致性校验
cargo run -p rune-website           # 桌面运行官网
node scripts/website.mjs            # 构建官网 wasm 并在 http://127.0.0.1:4173/ 预览
cargo run -p rune-website -- --scene home --snap target/snaps/website-home.png  # 官网无头快照
```

## 测试

```sh
cargo test --workspace          # rune-tokens 对比度/派生、rune-icons 校验、FormState/Rule、TableState/DataGrid、
                                # 日期与掩码、HSV 往返、QR 矩阵、TreeState、Pagination 分段等单测
cargo check -p rune-tokens --features kit   # rune-kit Kit → Theme 互操作
```

无头交互回归见上方 Gallery 脚本；快照输出在 `target/snaps/`。
