# Changelog

本文件记录 `rune-components` 的用户可见变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（0.x 阶段 minor 可含破坏性变更）。

## [Unreleased]

### Added

- **滚动条**：`ScrollArea` 与全部内置滚动视口（`AppShell`、`Sidebar`、`Tabs`、`VirtualList / VirtualGrid`、`CodeBlock`、`CodeEditor`、`DiffView`、`AnsiLog`、`Gantt`、`TimelineEditor`、`NodeGraph`，以及 `Select / MultiSelect / Combobox / Cascader / TreeSelect / Mentions` 下拉、`Transfer`、`TimePicker`、`CommandPalette`）新增自研 overlay 滚动条：内容溢出时显示 4pt 圆角滑块并随滚动 / 尺寸变化同帧跟随（`Live` + `on_scroll_offset`），支持拖动滑块、点击轨道居中跳转、滚轮在滚动条上仍滚动所属视口；纵向、横向与双轴各自独立。
- `ScrollArea::key(...)`：设置滚动视口 key（默认 `scroll-area`），外壳与滚动条按 `{key}-area`、`{key}-scrollbar`、`{key}-scrollbar-x` 派生。

### Fixed

- 滚动视口方向：垂直滚动容器改为纵向布局（`ScrollArea`、`AppShell`、`Sidebar`、`VirtualList / VirtualGrid`、`CodeBlock`、`CodeEditor`、`DiffView`、`AnsiLog`、`NodeGraph`），修复 Flex Row 拉伸唯一子项导致内容高度被限制在视口内、Gallery 各页面无法滚动的问题；横向滚动容器（`Tabs`、`Gantt`、`TimelineEditor`）改为显式行布局。
- `VirtualList` / `VirtualGrid` 的虚拟行容器由 `el()`（横向 Row）改为 `col()`，行按纵向排列并按视口高度挂载可见窗口；新增 `virtual_list_stacks_rows_vertically_and_scrolls` 回归测试。
- Gallery 新增滚轮滚动回归测试（`gallery_pages_scroll_with_the_wheel`）与滚动条联动测试（`gallery_scroll_bar_follows_wheel_and_drag`），并将 `navigation.json` 的滚轮方向修正为覆盖「滚动到表格行 → 回到标签栏」的完整路径；`ScrollArea` 新增纵向 / 横向拖动与轨道跳转单测。

## [0.2.0] - 2026-12-28

设计文档 §5 全部组件行（P0–P3）落地：补齐 P0 暂缓细节与动效，并新增 83 项组件能力（目录共 127 项 / 10 分类）。

### Added

- **图标**：`rune-icons` 扩充到 101 个（新增 IMAGE、PLAY、PAUSE、BOLD、ITALIC、CODE、TABLE、GLOBE、SHIELD、ZAP、HEART、FLAG、SEND、TERMINAL、UNDO / REDO 等 35 个）。
- **Actions**：`ButtonGroup`、`SplitButton`、`CopyButton`；`Button` / `IconButton` 增加按压缩放微动效。
- **Foundation**：`AspectRatio`。
- **Forms & Inputs**：`PasswordInput`（显隐切换 + 强度条）、`SearchInput`（快捷键键帽）、`MaskedInput`（模板掩码）、`OTPInput`、`TagsInput`、`Rating`（半星 / 清除）、`ColorPicker`（HSV 区域 + 色相 / 透明度 + Hex + 预设）、`Transfer`（双栏搜索、全选半选、批量移动）、`ShortcutRecorder`、`FindBar`、`Upload`、`Mentions`。
- **Selectors & Date/Time**：`Cascader`、`TreeSelect`、`Calendar`、`DatePicker`、`DateRangePicker`、`TimePicker`、`DateTimePicker`、`MonthPicker`、`YearPicker`，以及 `Date` / `DateRange` / `TimeValue` 纯函数模块。
- **Display**：`Avatar / AvatarGroup`、`Statistic`、`Result`、`Descriptions`、`Timeline`、`Kbd`、`Image`、`VirtualList / VirtualGrid`、`Tree / TreeTable`、`Carousel`、`QRCode`（内置字节模式编码器）、`Watermark`、`CodeBlock`（语法高亮 + 行号 + 复制）、`Markdown`、`DataGrid`（类型化列、搜索、排序、聚合、分页、多选）。
- **Navigation**：`Breadcrumb`、`Pagination`、`Steps`、`Sidebar`、`CommandPalette`、`Menubar`、`Anchor`。
- **Feedback & Overlays**：`ConfirmDialog`、`Drawer`、`Sheet`、`Popconfirm`、`HoverCard`、`Notification / NotificationRegion`、`Tour`、`LoadingOverlay`、`Timeout`（倒计时助手）。
- **Layout**：`AppShell`、`Titlebar`、`Toolbar`、`Page`、`SplitView`、`Sticky`、`BackTop`、`NavigationStack / MasterDetail`。
- **Charts**：`LineChart / AreaChart`、`BarChart`、`PieChart / DonutChart`、`ScatterChart`、`RadarChart`、`Heatmap`、`Gauge`、`Sparkline`（基于 `Shape` 的矢量渲染）。
- **Editors & Heavy**：`CodeEditor`、`RichTextEditor`、`Kanban`、`EventCalendar`、`Gantt`、`NodeGraph`、`TimelineEditor`、`MediaViewer`、`DiffView`、`AnsiLog`。
- **Gallery**：新增 `inputs-extra`、`display-extra`、`feedback`、`layout`、`advanced` 5 个页面及明暗场景（共 14 页 / 40 场景），新增 4 条交互回归脚本（共 14 条）。
- **Tone / Labels**：`Labels` 新增搜索、日期、上传、强度、步骤等文案模板。

### Changed

- **TextInput / TextArea**：新增 `copyable()` / `copy_label()` / `on_copy()` 复制按钮与 `Live` 交叉淡入对勾反馈；`TextArea` 新增 `show_count()` / `max_len()`。
- **NumberInput**：新增 `.scrub(true)` 拖拽步进；修复步进按钮多处理器只保留最后一个的问题（改为链式）。
- **Slider / RangeSlider**：新增 `.show_ticks()` 与 `.marks([...])`。
- **Select / MultiSelect / Combobox**：支持 `SelectOption::group("分组")` 标题（过滤时自动隐藏空分组）；选项超过 48 项时改用 `virtual_rows_erased` 虚拟滚动；`Combobox` 新增 `.active()` / `.on_active()` 与方向键 / Home / End / Enter 键盘高亮（自动滚动到可见）。
- **Menu**：新增子菜单（`MenuItem::submenu(...)` + `.submenu_open()` / `.on_submenu()`），支持悬停打开、点击切换与嵌套选择后关闭。
- **Tabs**：新增 `.reorderable(true)` / `.on_reorder(...)` 拖拽重排（`Live` 偏移跟手）与 `.scrollable(true)` 横向溢出滚动，选中时自动滚动到可见标签。
- **Toast**：新增 `.progress(fraction)` 计时进度条、`.on_hover_change(...)` 悬停钩子；根结构改为卡片（状态语义与 `clip_rounded` 保留）。
- **Table**：新增 `TableFilter` 筛选行、`group_by` 分组折叠、分页、`TableAggregate` 页脚聚合、`TableDensity` 密度与 `TableState` 的筛选 / 分页 / 分组状态 API。
- **动效**：Popover / Select / Combobox / Dropdown / Menubar 增加缩放进出场过渡；Dialog 遮罩淡入 + 面板缩放；Drawer / Sheet 沿边缘滑入；Toast / Notification 偏移滑入。

### Known limitations

- `DataGrid` 为客户端管线，暂无列宽拖拽 / 列设置菜单 / 内联编辑；`RichTextEditor` 为 Markdown 风格内联样式编辑器；`CodeEditor` 无折叠 / 自动缩进。
- `Upload` 不打开系统文件选择器；`BackTop` 与 `LoadingOverlay` 的可见性 / 延迟由应用状态驱动。
- `QRCode` 支持版本 1–6（ECC L，最多 134 字节）；`Markdown` 不渲染原始 HTML；`Cascader` 无搜索过滤；`Charts` 无悬停十字线。
- `Toast` / `Notification` 自动消失由应用配合 `Timeout` + `AppSpec::poll` 驱动。

## [0.1.0] - 2026-12-28

首个可用版本：自研 design tokens、图标集与 P0 基础组件全部落地，附 Gallery 与官网。

### Added

- **rune-tokens**：`Theme`（`Palette`、`Typography`、`Radius`、`Spacing`、`Elevation`、`Motion`、`Metrics`、`Labels`）；内置 `Theme::light()` / `Theme::dark()`（Aurora 主题）；`Theme::from_palette(PaletteSeed)` 自动推导表面层级、强调色与状态色，并保持正文 / 弱文本对比度；`Theme::from_kit(&Kit)`（feature `kit`）导入 `rune-kit` 主题实现同窗口混用。
- **rune-icons**：66 个 16px 描边图标（`rune::Icon` 静态量）、`ALL`、`by_name`、`IconRegistry`。
- **rune-components 原语**：`VisuallyHidden`（`visually_hidden` / `sr_only`）、`FocusScope`、`OverlayHost`（`overlay_root`）、`Presence`、`ScrollArea`、`Collapse`、`Stack` / `Cluster` / `Center`。
- **Actions**：`Button`（7 变体 × 5 尺寸，icon / loading / disabled / shortcut）、`IconButton`、`Link`、`SegmentedControl`、`ToggleGroup`。
- **Forms & Inputs**：`Form` / `FormItem` / `FormList` / `FormActions`；`FormState`、`ValidateOn`、`Rule`（required / min_len / max_len / email / url / min / max / same_as / pattern / custom + `.message()`）、`FieldError`、`FieldValue`；`TextInput`（leading / trailing / clearable / show_count / max_len / invalid / read_only / secure）、`TextArea`（rows / max_rows）、`NumberInput`（min / max / step / precision / 步进按钮 / on_value）、`Checkbox` / `CheckboxGroup`、`RadioGroup`、`Switch`、`Slider`、`RangeSlider`。
- **Selectors**：`Select`、`MultiSelect`、`Combobox`（锚定弹层、搜索过滤、清空、禁用项、键盘 / 点击外部 / Esc 关闭）。
- **Display**：`Card`、`Alert` / `Callout`、`Badge` / `Tag`、`Divider`、`List` / `ListItem` / `ListRow`、`Empty`、`Progress` / `ProgressCircle` / `Spinner`、`Skeleton` / `SkeletonGroup`、`Accordion`、`Table`（`TableState` 排序切换、行选择 / 全选、空态、自定义单元格）。
- **Navigation**：`Tabs` / `TabItem`（图标、计数、可关闭）、`Menu` / `MenuItem` / `MenuEntry`（分组、分隔、复选、危险项、快捷键）、`Dropdown`、`ContextMenu` + `context_menu_target`。
- **Feedback & Overlays**：`Dialog`（modal、焦点圈闭、`focus_return`）、`Toast` / `ToastRegion`、`Tooltip`（方向、延迟、快捷键键帽）、`Popover`。
- **Gallery**：`examples/gallery`（9 个页面、27 个明暗场景）、10 个 `--script` 交互回归脚本、`check.mjs` 自动断言 runner。
- **官网**：`website/` 零依赖静态站（首页 / 组件目录 / 上手指南 / 维护计划），内置 `sync-assets.mjs`、`check.mjs`、`serve.mjs`。
- **文档**：`README.md`、`docs/maintenance-plan.md`、组件库设计文档更新为已落地状态。

### Known limitations

- `TextInput` 未内置 copy 按钮；`TextArea` 未内置计数。
- `Slider` / `RangeSlider` 无刻度与标记。
- `Select` / `MultiSelect` 无选项分组与虚拟滚动；`Combobox` 方向键高亮由应用接线。
- `Menu` 无子菜单；`Tabs` 无拖拽重排与溢出折叠。
- `Toast` 无内置自动消失计时器（生命周期由应用状态管理）。
- `Table` 为基础版，筛选 / 分页 / 分组 / 聚合与 DataGrid v2 属于后续里程碑；P1–P3 组件尚未实现。
