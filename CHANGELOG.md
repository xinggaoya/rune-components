# Changelog

本文件记录 `rune-components` 的用户可见变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（0.x 阶段 minor 可含破坏性变更）。

## [Unreleased]

全组件交互细节与动效补全：加载 / 骨架屏 / 进度循环动效、表单控件状态反馈过渡、Slider 悬浮数值气泡、列表行按压反馈、时间轴 seek 与媒体视图复位等。

第二轮补全导航、图表与展示组件：Menu 子菜单键盘导航、全类型图表悬停与折线 / 柱状图缩放平移、Combobox 非阻塞外部点击、Markdown 扩展、Image 能力与 QRCode 全版本 ECC 编码。

### Added

- **Naive UI 对齐补充**：新增 `Ellipsis`（单行 / 多行省略、提示、外部展开）、`Typography`（`Title` H1–H6 / `Text` / `Paragraph` / `Blockquote`）、`GradientText`（线性渐变文字）、`NumberAnimation`（数值变化纵向滚动与千分位格式化）、`Marquee`（无缝循环跑马灯）、`LoadingBar`（顶部细加载条）、`FloatButton`（四角浮动操作按钮）、`Popselect`（弹出单选面板）、`Space` / `Flex`（声明式布局容器）与 `ConfigProvider`（语言包 / 圆角 / 字号 / 尺寸覆盖预设）。
- **Naive UI 对齐补充（续）**：新增 `Time`（本地化日期 / 时间、相对日与自定义模式）、`Countdown / CountdownState`（`AppSpec::poll` 驱动的实时倒计时、暂停 / 继续 / 重启）、`Equation`（TeX 子集原生数学排版：分式、根号、上下标、希腊字母与常用运算符）与 `InfiniteScroll`（距底阈值触发 `on_load`、加载页脚与结束文案）；`Labels` 新增 `yesterday / tomorrow / days_ago / in_days`。
- **Menu 子菜单键盘导航**：`Menu` 子菜单支持 `ArrowRight` 打开并聚焦首个子项、`ArrowLeft` 关闭并回焦父项，与鼠标悬停展开共存；子菜单面板记录父项关联以正确归还焦点。
- **Charts 全类型悬停与缩放平移**：`PieChart / DonutChart`（按角度与半径命中扇区）、`ScatterChart`（最近数据点标记）、`RadarChart`（顶点标记）、`Heatmap`（单元格高亮）、`Gauge`（中心读数提示）与 `Sparkline`（悬停圆点与数值提示）接管悬停高亮与浮层 tooltip（`Live` 同帧更新不触发重建）；`LineChart / AreaChart / BarChart` 新增 `.zoom(f32)` / `.pan(f32)` 类别窗口切片并与悬停索引同步。
- **Markdown 扩展**：`MarkdownOptions` 新增 `tasks / images / strikethrough / footnotes`（默认开启）；支持 GFM 任务列表 `- [ ]` / `- [x]`（checkbox 语义）、独立图片行渲染为 `figure` 与行内图片、`~~删除线~~`、`<https://…>` 自动链接，以及 `[^id]` 脚注定义 / 引用区块。
- **Image 能力补全**：新增 `.cover()`（`SurfaceFit::Fill`）、`.stretch()`、`.fit(SurfaceFit)`、`.aspect_ratio(f32)` 与 `.caption(…)`；加载态改用 `busy` 语义。
- **QRCode 全版本与 ECC**：新增 `QrEcc::{Low, Medium, Quartile, High}`、`QRCode::ecc(…)` 与 `encode_qr_with(text, ecc)`；支持字节模式、版本 1–40 自动选版、RS 分块交织、8 种 mask 评分与标准格式 / 版本信息；`QrMatrix` 新增 `version()` / `ecc()`。
- **Tests（Dialog 视口约束）**：新增 `tall_dialog_stays_inside_window_and_scrolls_body` 与 `short_dialog_still_hugs_content`，断言高弹窗被视口钳制且 body 可滚动、短弹窗不被拉伸。
- **Tests（导航 / 图表 / 展示）**：新增 `submenu_keyboard_right_enters_and_left_returns`、`pie_scatter_radar_and_heatmap_show_hover_tips`、`sparkline_hover_shows_marker_and_value_tip`、`zoom_and_pan_window_line_and_bar_categories`、`markdown_extensions_parse_tasks_images_strikethrough_and_footnotes` 与 4 项 QR 编码单测，并扩展 Combobox 外部点击断言（组件库单测 80 项通过）。
- **选择器一致性与新增能力**：`Select` / `MultiSelect` / `Combobox` 统一新增 `.size(ControlSize)` 与 `.loading(bool)`（加载时以旋转 spinner 取代箭头并抑制展开 / 筛选，标记 `busy`）；`Select` 新增 `.clearable(bool)` + `.on_clear(...)` 清除按钮（key `{key}-clear`）；`MultiSelect` 多选摘要迁入 `Labels::multi_selected_summary` 模板并补充 `Labels::zh_cn()` 中文文案。
- **Cascader 搜索与尺寸**：新增 `.searchable(&TextEdit)` / `.on_search_edit(...)` / `.size(ControlSize)`；按路径标签或值大小写不敏感匹配叶子路径，结果显示完整 `A / B / C` 路径，支持 `ArrowDown` 进入结果列表、`Enter` 选择首项与结果列表方向键导航；清空会触发 `on_change(Vec::new())`；组件状态转为 stable。
- **Calendar 键盘网格导航**：`CalendarState` 新增 `focused()` / `focus(date)` 键盘游标；`Calendar` 与 `DatePicker` / `DateRangePicker` / `DateTimePicker` 支持方向键（日 / 周）、`Home` / `End`（周首尾）、`PageUp` / `PageDown`（月）、`Shift+PageUp/PageDown`（年），自动跳过禁用日期、跨月切换视图，日期格仅保留单一 Tab 停靠点，RTL 下左右方向镜像；月 / 年选择网格与 `TimePicker` 三列改用 `focus_group` 方向键导航。
- **Tree 方向键展开折叠**：`Tree` 支持 `Right` 展开折叠节点或进入首个子节点、`Left` 折叠或回到父节点；展开按钮触发 `on_toggle` 的键盘路径（公开 API 签名不变）。
- **Table 横向滚动**：`Table` 默认启用内置横向滚动（`.horizontal_scroll(bool)` / `.min_width(f32)`）；固定列宽总和 + 未设宽列的最小宽度会自动换算为内容最小宽度，外层用 `ScrollArea::horizontal` 包裹 `{key}-grid`（视口 `{key}-scroll`、滚动条 `{key}-scrollbar-x`），宽表不再被 `clip_rounded` 裁掉右侧列，分页保持在卡片内不随内容横向滚走。
- **MonthField**：新增表单式月份选择组件（触发器 + Popover + `MonthPicker`），支持 `.label` / `.placeholder` / `.width` / `.size(ControlSize)` / `.disabled` / `.placement` / `.on_state` / `.on_toggle` / `.on_close` / `.on_select` / `.on_clear`，打开时自动把 `MonthPickerState.year` 同步为已选年份，选月后自动关闭（`.close_on_select(bool)`），清除按钮 key 为 `{key}-clear`。
- **Labels 中文本地化**：`Labels::zh_cn()` 一键提供全部内置简体中文文案（含月份 / 星期 / 日期模板、时间上午下午、表单校验与无障碍名称）；新增 `select_month` 文案字段。
- **日期/时间选择器增强**：`DatePicker` / `DateRangePicker` / `DateTimePicker` / `TimePicker` 新增 `.size(ControlSize)`（触发器高度、内边距、圆角、字号随尺寸变化）；`DateRangePicker` / `DateTimePicker` / `TimePicker` 新增 `.on_clear(...)` 与清除按钮。
- **Badge / ListItem 可点击**：`Badge` 新增 `.on_press(...)` / `.on_press_tx(...)`（可聚焦按钮语义与悬停 / 按压反馈）；`ListItem` 新增 `.on_press(...)` / `.on_press_tx(...)` / `.interactive(bool)`。
- **Progress / Spinner / Skeleton**：`Spinner` 与 `Button` 等组件的加载图标改为持续旋转（`LoopSpec::rotation(0.85)`，Reduce Motion 下保持旋转）；不确定态 `Progress` 改为 36% 宽的亮色滑块在轨道内往复滑动（`LoopSpec::slide(1.35)`，裁切在圆角轨道内）；`Skeleton` / `SkeletonGroup` 增加 42% 宽的柔光扫过动效（`LoopSpec::slide(1.5)`），`SkeletonGroup` 文本行复用 `Skeleton` 组件。
- **Slider**：悬停或拖动时在滑块上方显示当前数值气泡（`Live` 0.1s ease-out 淡入），拖动过程中跨重建保持显示；禁用时不显示。
- **TimelineEditor**：标尺支持点击或拖动 seek（`on_seek` 接收秒数，实时更新播放头并显示圆点手柄）。
- **MediaViewer**：新增 `.on_reset(...)` 回调，重置按钮与双击视口均可恢复缩放与平移。
- **Checkbox / RadioGroup**：勾选标记与选中圆点使用 `Transition::scale(...).allow_small_scale()` 缩放 + 淡入淡出进出场。
- **Tests**：新增 `spinner_rotates_and_indeterminate_progress_sweeps`、`skeleton_shimmer_sweeps_across_the_placeholder`、`switch_knob_glides_between_ends`、`slider_bubble_appears_on_hover_and_stays_up_while_dragging`、`checkbox_mark_scales_and_fades_in_and_out`、`radio_dot_scales_in_when_selection_moves`、`alert_transitions_out_when_removed`、`carousel_active_dot_width_animates_between_slides`、`sidebar_collapse_animates_its_width`、`timeline_ruler_click_and_drag_seeks`、`media_viewer_reset_restores_zoom_and_pan` 等 11 项单测。
- **Web 预览示例**：新增 `examples/web-preview`（`rune-web-preview`，`cdylib` + `#[wasm_bindgen(start)]` 入口，同一视图支持桌面窗口与浏览器）与 `scripts/web-preview.mjs`（`cargo build --target wasm32-unknown-unknown` → `wasm-bindgen --target web` → 本地静态预览，支持 `--release` / `--port` / `--build-only` / `--serve-only`）；README 与 AGENTS.md 补充 Web 预览说明。
- **官网重写（`rune-website`）**：`website/` 改为用 `rune-components` 自身构建的 Rune 应用（`AppSpec` + 主题 + 浮层宿主），参考 Ant Design 官方文档布局提供首页、组件总览（10 分类 / 128 项，搜索过滤）、组件详情（40 个实时交互示例 + API 签名 + 同分类导航与相邻组件）、上手指南、设计 Token 页；支持明暗主题（localStorage 偏好）、URL 路由（刷新直达 / 前进后退）、顶栏 CommandPalette 搜索与 `--scene` 无头场景；新增 `scripts/website.mjs`（wasm32 构建 + 4173 本地预览 + SPA fallback）与 `cargo test -p rune-website`（目录完整性、README / CHANGELOG 一致性、路由、指南章节、示例映射）。

### Added

- **Table / DataGrid**：Table 与 DataGrid 补齐 `grid / row / columnheader / gridcell` 语义、`focus_group` 方向键与 Home/End 导航以及行选中状态；Table 列 `filterable` 可回显状态筛选，外部筛选/搜索文本变化会自动回到第一页。DataGrid 新增多列排序（`sorts` / `toggle_sort_multi` / `set_sorts`）、列顺序与 `.reorderable(true)`（`DataGridColumnAction::MoveColumn` / `move_column` / `set_column_order`）、左右冻结列（`.pin_left()` / `.pin_right()` / `ColumnPin`）、TSV/CSV 导出（`.export_tsv()` / `.export_csv()`）、服务端分页（`.server_rows(total)`）、`.default_column_width()` 与双击进入单元格编辑。
- **日期时间**：`CalendarState` 新增 `CalendarView` 日 / 月 / 年三视图（点击标题切换，`prev_view` / `next_view` / `pick_view`）；`DatePicker` / `DateRangePicker` / `DateTimePicker` 支持 `.disabled_dates(...)`；`TimePicker` 12 小时制改为 1–12 + 分钟 + AM/PM 三列，`TimeValue::label_with` 支持本地化。`Labels` 新增默认组件名、月份 / 星期数组与模板、AM/PM、上传与富文本动作等字段及 `month` / `month_short` / `weekday_min` / `weekday_short` 辅助方法；`rune_tokens::readable_ink` 公开用于任意背景上的高对比文字。
- **输入增强**：`TagsInput` 支持粘贴或输入逗号 / 换行批量拆分标签、默认去重与 `.allow_duplicates(true)`；`Upload` 新增 `.max_files()` / `.max_file_size()` 与 `UploadFile::bytes()`，超出限制时显示行内与汇总错误；`ShortcutRecorder` 新增 `.reserved()` / `.conflicts()` / `.on_conflict()` 冲突校验；`FindBar` 支持 Esc 关闭、Enter 下一个、Shift+Enter 上一个；`Select` / `MultiSelect` / `Combobox` 新增 `.row_height()` 虚拟行高；`HoverCard` 新增 `.open_delay()` / `.close_delay()` 与卡片悬停桥接；`Sheet` 新增 `.snap_points()` / `.drag_to_close()` / `.on_height_change()` 拖拽档位。
- **展示与重组件**：`Carousel` 支持左右 / Home / End 键盘切换与 `CarouselAutoplay` 计时助手；`Watermark` 新增 `.tiles(cols, rows)`；`VirtualList` 新增 `.item_key()` / `.variable_height()`，`VirtualGrid` 新增 `.item_key()` / `.height()`；`CodeBlock` 与 `CodeEditor` 行号随代码同步滚动；`CodeEditor` 新增真实代码折叠（`.folding(bool)`，基于 `TextEdit::set_concealed`）；`RichTextEditor` 工具栏新增插入表格 / 图片 / 嵌入块动作；`DiffView` 新增 `.split(true)` 并排视图；`AnsiLog` 新增 `.filter()` / `.search()`；`Gantt` 新增 `.dependencies([...])` 依赖连线。
- **无障碍**：Collapse / Accordion 关闭时把内容移出无障碍树并禁止聚焦；Alert 按语气使用 `alert` / `status` 与 live region；Image 错误态改为 `group` 以允许重试按钮；FormItem 自动把控件 `labelled_by / described_by / invalid / required` 关联到标签、帮助与错误；Kbd 不再 `a11y_hidden`；List 支持上下 / Home / End；Tree / TreeTable / TreeSelect / Cascader 补齐树 / 树表格 / 选项组语义、层级与焦点组；EventCalendar 去掉日期按钮内嵌套的事件按钮；NotificationRegion 新增 `.label()` / `.build_with(&Theme)`。

### Changed

- **Tabs 重构**：按 Naive UI Tabs 重做为多形态标签条 —— 新增 `TabVariant`（`Line` 默认下划线 / `Bar` 粗指示条 / `Card` 卡片 / `Segment` 分段器）、`TabPlacement`（`Top / Bottom / Left / Right`）、`TabTrigger`（`Click / Hover`）、`TabJustify` 与 `.size(ControlSize)` / `.closable(bool)` / `.addable(bool)` / `.on_add(...)`；纵向位置使用纵向方向键并与纵向拖拽重排配合，关闭与新增按钮纳入独立 Tab 焦点顺序；`SegmentedControl` 设置 key 后子项键带前缀。原 `on_select` / `on_close` / `on_reorder` / `stretch` / `reorderable` / `scrollable` 用法兼容。
- **默认主题配色**：内置 Aurora Light / Dark 更新为更现代的 Iris 鸢尾靛蓝方案（Light 主色 `#4f5bf0`、Dark 主色 `#5662ee`），表面层级改为带冷调的近白与深墨底色，正文 / 弱文本 / 强调文字 / 实心按钮文字对比度均达阈值；补充内置主题对比度单测。
- **悬停反馈提速**：`hover_motion` / `hover_motion_within` 的进入改为即时（`Anim::INSTANT`），移出淡出从 100ms 缩短到 50ms；列表、表格、菜单、选择器等连续划过多个选项时选中/悬停样式立即出现，不再拖尾。
- **Dialog 视口适配**：面板宽高受窗口约束（`.max_w_full()` / `.max_h_full()`），内容超出时仅滚动 body（`{key}-body` 滚动区与滚动条），标题栏与底部操作区始终留在窗口内；内容较短时仍按内容高度自适应。
- **Combobox 非阻塞外部点击**：弹层移除默认全屏遮罩，改用 `on_any_press_handler` 判定面板外点击并关闭；点击输入框保持展开并聚焦，面板外点击事件仍穿透到下层控件。
- **组件状态**：`Image`、`QRCode`、`Markdown` 能力补齐后由部分完善转为稳定，官网目录与 README 同步更新。
- **状态过渡与悬停反馈**：新增共享 `hover_motion` / `hover_motion_within`（0.12s ease-out 进入 / 0.10s ease-out 退出）；`OverlayHost` 根节点统一继承 hover 曲线，Button / IconButton / CopyButton、输入框与选择器 / 日期触发器、Select / Menu / Cascader 选项与搜索结果、Tabs / Accordion / List / Table / Tree / Badge / ToggleGroup / CommandPalette、Calendar 日期格、日期清除按钮与 Tag 移除按钮等接入；Checkbox / Radio / Switch 增加 `hover_group` 描边高亮；Calendar 日期格与月 / 年网格、TimePicker 选项补充 hover / press 填充。
- **Gallery**：选择器页新增尺寸 / 加载状态示例并让单选 Select 启用清除按钮；`selects` 交互脚本覆盖清除后返回空状态；`inputs-extra` 的 Cascader 启用搜索过滤；页头版本徽标更新为 `v0.3.0`。
- **工程结构**：将 14 个超过 800 行的源文件拆分为模块目录，当前全部 Rust 源码文件 ≤ 800 行；`lib.rs` 重导出改为一行一个并按名称排序；新增 `Loader` / `Keybind` / `TabStrip` / `Sidenav` / `Affix` 别名导出与 `CarouselAutoplay`；workspace 版本统一为 `0.3.0`；`cargo clippy --workspace --all-targets` 清零（回调类型集中为擦除闭包，允许 `clippy::type_complexity`）。
- **Token 化**：组件内剩余英文文案迁移到 `Labels`（含日期月份 / 星期、默认组件名、上传状态、富文本动作与无障碍模板），QRCode / Avatar / Select 勾选图标 / Switch 滑块改用主题 token 或 `readable_ink`。
- **API 说明**：`DataGridColumnAction` 新增 `MoveColumn(String, i32)` 变体；`TableState` / `DataGridState` 内部改用 `Cell` / `RefCell` 跟踪分页与列顺序，公开方法保持兼容；`NotificationRegion::build_with(&Theme)` 为推荐入口，`build()` 使用默认 `Labels`。

- **Switch**：滑块改为轨道内弹性位移（`animated_width` + `motion.control` 弹簧），不再在两端间跳变。
- **Sidebar**：折叠 / 展开以 `motion.disclosure` 弹簧动画宽度，并裁切横向溢出。
- **Carousel**：当前指示点宽度在 8pt 与 18pt 间平滑过渡；左右切换箭头补充按压填充反馈。
- **Alert**：出现 / 移除时带 8pt 纵向偏移过渡（`Transition::offset(0, -8)`）。
- **Steps**：可点击步骤标题增加圆角悬停反馈。
- **List / Table / Tree / TreeTable / Accordion / Tabs / Transfer**：可交互行、折叠头、标签、关闭按钮与 Transfer 列表项补充按压填充反馈；Kanban 泳道左右移动箭头补充按压反馈。
- **Gallery**：`advanced` 页接入 `TimelineEditor::on_seek` 与 `MediaViewer::on_reset`。
- **输入类组件聚焦样式**：TextInput / TextArea / PasswordInput / SearchInput / NumberInput / MaskedInput / TagsInput / Select 搜索框 / DataGrid 与 Table 搜索、筛选及内联编辑 / CodeEditor / RichTextEditor / ShortcutRecorder / FindBar 聚焦时直接让输入框自身 1px 边框变色（`focus_within_ring(1.0, -1.0, …)`），不再在边框外多画一圈焦点环。
- **Popover**：默认改为非模态，新增 `.modal(bool)` / `.focus_return(bool)` 可切换焦点圈闭与归还；ConfirmDialog / Popconfirm / Tour / Drawer 的关闭与禁用语义同步收紧。
- **Form**：`ValidateOn` 生效（Change 即时校验、Submit 首次提交前静默）；`FormState::submitting` 驱动提交按钮 loading / 禁用；`FormList` 新增 `.min_rows(n)`；`FormItem` 默认值改为空文本；新增 `FormState::revalidate_field_in`。
- **Rating / SplitView / Labels**：Rating 支持键盘调整；SplitView 分隔条可聚焦并用方向键 / Home / End 调整；`Labels` 新增 `resize_panes`。
- **文档**：README 与官网上手指南改为公开仓库的 Git 依赖接入方式，补全最小可运行应用、三种组件形态、主题 / 图标 / 表单用法、本地克隆与 Gallery / 官网运行说明，并在官网页脚补充 GitHub 入口。
- **许可证**：项目许可证由 MIT 改为 Apache-2.0，新增根目录 `LICENSE` 文件（Apache License 2.0 全文），并同步 `Cargo.toml` 的 `license` 字段与 README 标注。
- **质量门禁与文档**：`scripts/check.sh` 第 6 步由 `node website/check.mjs` 改为 `cargo test -p rune-website` + 官网无头场景冒烟；README / AGENTS.md / 维护计划的官网命令、组件清单同步点（`website/src/catalog/`）与官网维护流程同步为新站口径。

### Fixed

- **Gallery Inputs+ 页面横向溢出**：`columns` 布局助手术改为可换行，Month & year pickers 改为整行布局、Calendar 与 Date & time pickers 并排、Cascader / Tree select / Mentions 改为三列自动换行，窄窗口下面板不再超出窗口被裁切。
- **Select 下拉滚动条遮挡**：Select / MultiSelect / Combobox 选项列表右侧预留滚动条槽位，overlay 滚动条不再覆盖选中行高亮与勾选标记。
- **Select 清除按钮常显**：仅在有值且触发器悬停或键盘聚焦时显示清除按钮（替换箭头），空闲状态只显示箭头。
- **表格文字可选复制**：`Table` 的表头、文本单元格与页脚聚合文字接入 Rune 文本选择；网格根节点为同一 `selection_group`，拖拽可跨单元格、跨行选择，`Ctrl/Cmd+C` 按单元格制表符、行换行复制。`Badge` / `Tag` 的只读标签文字同样可选，因此表格里 `TableCell::el` 传入的徽章也能复制。
- **ScatterChart 宽度塌陷**：根容器补上 `.w_full()`，修复默认列布局下散点图绘制宽度退化。
- **Combobox 交互**：修复点击输入框被遮罩拦截 / 关闭并吞掉外部点击的问题。
- **重复 key 与过时状态**：移除 `Button` / `IconButton` / `Link` 根节点固定的 `surface` key 与 `Kbd` 固定的 `kbd` key，未显式指定 key 的相邻按钮 / 键帽不再触发重复 key 警告；`LoadingOverlay` 的 `delay_ms` 延迟显示已在实现中存在，README 边界说明同步修正、组件说明移除 partial 标注；MultiSelect 不再硬编码英文摘要。
- **文本输入内快捷键**：Combobox / CommandPalette / Mentions / FindBar / Cascader 搜索框的键盘处理由冒泡阶段 `on_key_handler` 改为捕获阶段 `on_key_preview_handler`，文本输入框聚焦时方向键 / Home / End / Enter 仍可触发选项高亮、选择与查找操作。
- **DatePicker / DateRangePicker / DateTimePicker 清除**：`on_clear` 现在会同步清空绑定的 `CalendarState`（选中日期与区间两端），再执行应用回调；清除按钮 key 统一为 `{key}-clear`（不再使用裸 `clear`）。
- **MonthPicker**：上一年 / 下一年按钮的无障碍名称改用 `labels.prev_year` / `labels.next_year`（此前误用月份文案）。
- **Gallery / 文档**：`inputs-extra` 页新增 `MonthField` story 与 `month-field.json` 交互脚本；组件目录增至 128 项、脚本 16 条；README 补充 `Labels::zh_cn()` 与 wasm32 release 构建提示。
- **交互与无障碍缺陷**：HoverCard 补全关闭延迟与悬停桥接；DataGrid 搜索变化重置分页并修复隐藏列导出判定；Table 筛选提示、EventCalendar 事件日期 key 与 `+N more` 本地化；List / Tree / TreeTable 选中与键盘焦点状态；Calendar 不可用日期保留语义；Select / Combobox 无结果与激活项无障碍描述；QRCode 补齐字节流终止符与字节对齐（修复静区/容量边界）；Switch / Avatar / QRCode 对比度；CodeEditor 折叠后行号隐藏；TagsInput 粘贴拆分与重复校验；Sheet 拖拽释放后按档位回调。

- **图标**：`rune-icons` 的 `ALL` 补全缺失的 35 个图标（共 101 个），`by_name` / `IconRegistry` 现可查找全部图标。
- **Theme**：`Theme::from_kit` 使用 `bg_accent` 映射强调色（此前误用 `bg_contrast`），并派生 `text_on_accent`。
- **TextArea / Mentions**：内部编辑器撑满整块输入区域，TextArea 外层补 `role="textbox"`，点击任意行或留白均可聚焦并定位光标。
- **OTPInput**：补上 `.with_edits(self.edits)`，修复输入、`on_change` 与 `on_complete` 全部失效；`numeric()` 与 `on_edit()` 调用顺序不再影响行为。
- **NumberInput**：禁用 / 只读时 scrub 不再改值；步进按钮禁用态标记 `disabled`；`on_value` 可先于 `on_edit` 注册。
- **DatePicker**：选择日期后自动关闭弹层；`Date::label` 防御非法月份。
- **TagsInput**：`read_only` 不再降级为禁用；达到 `max` 后阻止继续提交；标签与移除按钮 key 按内容稳定且支持重复项。
- **Transfer**：勾选与全选也触发 `on_change`；禁用项始终留在左栏。
- **Upload**：未绑定 `on_retry` / `on_remove` 时不再渲染空按钮，禁用态禁用重试 / 删除；拖拽区角色改为 `group`。
- **ColorPicker**：SV 区、色相 / 透明度滑条与预设色块支持方向键、Home / End、Enter / Space；Hex 输入触发 `on_change`。
- **MonthPicker / YearPicker**：仅绑定 `on_state` 时单元格也可点击；不可用日期 / 年份保留在 a11y 树中并标记禁用。
- **Form**：`set_error(s)` 写入的异步 / 服务端错误立即可见；`Rule::same_as` 目标缺失时判定失败；loading 时取消按钮禁用。
- **Rating**：支持方向键 / Home / End / Enter / Space 调整；半星与禁用 / 只读态保留 a11y，读屏名称采用 `value_text`。
- **Slider / RangeSlider**：步长小数位精确格式化（0.25、0.05 等）；刻度不越过范围；区间滑块按 clamp 后的值绘制手柄与填充。
- **SplitView**：`min_ratio > max_ratio` 不再 panic；分隔条支持键盘调整。
- **Breadcrumb**：`icon()` 作用于随后添加的项；省略折叠后分隔符完整；内部 key 加组件前缀。
- **key_slug**：保留非 ASCII 字符并为纯符号生成稳定哈希，中文 / 符号 ID 不再产生空 key。
- **Markdown**：修复 `#hashtag`、孤立 `|` 行或关闭 headings / tables 选项时的死循环；多个表格 key 唯一。
- **QRCode**：格式信息在数据位放置前写入并预留，修复数据模块被覆盖导致无法扫码；静区改为标准 4 模块；错误态跟随主题。
- **TreeTable**：修复 `on_select` 处理器被丢弃、行选择永不触发的问题。
- **Table**：列聚合自动显示页脚；分组前按分组列稳定排序，组计数使用过滤后全集。
- **DataGrid**：初始隐藏列可在设置面板恢复；混合文本 / 数值列使用统一比较；未提供 `row_key` 时使用行索引兜底；内联编辑 Esc / Enter / Tab 归还焦点，边界 Tab 不再丢焦点。
- **Card**：仅设置 `description` 时也渲染头部描述。
- **ConfirmDialog / Popconfirm / Tour / LoadingOverlay / Drawer**：未设 `on_confirm` 时确认按钮走关闭回退；loading 时 Esc 不关闭；无 handler 的按钮禁用；Tour 合并双层遮罩并支持 Esc；`LoadingOverlay::delay_ms` 通过入场延迟生效；Drawer 正文可滚动。
- **CodeEditor / RichTextEditor / DiffView / Gantt / EventCalendar / Kanban / AnsiLog**：`indent()` 与 `on_edit()` 顺序无关；行数按换行计；未绑定 `on_edit` 时工具栏禁用；Diff 文件头仅在 hunk 外识别且行号正确重置；Gantt 负起始日裁剪；事件日历月份越界不再 panic 且日期 / 事件 key 唯一；Kanban 按钮 key 加看板前缀；ANSI SGR 支持多参数并忽略非 `m` CSI。
- **Charts**：常量数据居中显示；LineChart 校验非法 `y_range`；BarChart 支持负值与缺失标签对齐；空 Pie / Donut 不再画成方块；Heatmap 全等 / 负值 / NaN 不再产生 NaN 且单元格文字按对比度选色；Radar 轴标签补齐；Sparkline 新增 `.key()` 且缺失点保留横坐标。
- **CodeEditor**：修复 `on_edit` 中闭包移动 `lens` 后再克隆导致的编译错误。

### Removed

- **仓库整理**：移除根目录默认 `rune-demo`（`rune-kit` 任务管理示例工程及其脚本与独立构建配置）；组件库 workspace 由 `rune-components/` 子目录提升至仓库根目录，CI、文档、维护计划与官网路径同步更新。
- **旧静态官网**：移除旧版零依赖静态站（`index.html` / `components.html` / `guide.html` / `maintenance.html`、`styles.css`、`site.js`、`data/components.js`、`assets/` 快照与 `serve.mjs` / `check.mjs` / `sync-assets.mjs`）；维护摘要不再上站，内容保留在 `docs/maintenance-plan.md`。

## [0.3.0] - 2026-12-29

路线图 v0.3「后续增强」收口：滚动条交互与动效打磨、DataGrid 列宽拖拽 / 列设置 / 内联编辑、CodeEditor 自动缩进与括号配对、RichTextEditor 所见即所得、Charts 悬停十字线与 tooltip、Upload 系统文件选择器、BackTop 滚动观察，并接入 GitHub Actions CI。

### Added

- **滚动条**：`ScrollArea` 与全部内置滚动视口（`AppShell`、`Sidebar`、`Tabs`、`VirtualList / VirtualGrid`、`CodeBlock`、`CodeEditor`、`DiffView`、`AnsiLog`、`Gantt`、`TimelineEditor`、`NodeGraph`，以及 `Select / MultiSelect / Combobox / Cascader / TreeSelect / Mentions` 下拉、`Transfer`、`TimePicker`、`CommandPalette`）新增自研 overlay 滚动条：内容溢出时显示 4pt 圆角滑块并随滚动 / 尺寸变化同帧跟随（`Live` + `on_scroll_offset`），悬停或按住时以 0.14s ease-out 加宽为 8pt 高亮胶囊并提亮；支持拖动滑块、点击轨道居中跳转、滚轮在滚动条上仍滚动所属视口；纵向、横向与双轴各自独立。
- `ScrollArea::key(...)`：设置滚动视口 key（默认 `scroll-area`），外壳与滚动条按 `{key}-area`、`{key}-scrollbar`、`{key}-scrollbar-x` 派生。
- `ScrollArea::on_scroll(|s, pos, tx| ...)`：首次布局、滚动与尺寸变化时回调（可读取 `ScrollPos` 并提交状态或调用 `Tx::live_only()`），与滚动条观察共存。
- **BackTop**：新增 `scroll_to(key)`，按下通过 `Tx::scroll_to` 平滑回到所属滚动视口顶部；Gallery 用 `ScrollArea::on_scroll` 在滚动超过 280pt 时显示、回顶后隐藏。
- **DataGrid**：列宽拖拽（`.resizable(true)` + `.on_column_resize(...)`：悬停显示分隔线、拖动实时显示强调色指示线、松手提交、双击复位）；列设置面板（`.on_column_settings(...)` 与 `DataGridColumnAction::{ToggleVisible, SetMenuOpen}`，`Collapse` 高度弹簧展开 / 收起，复选框隐藏列并保证至少保留一列）；内联编辑（`DataGridColumn::editable(true)` + `.editing(lens, on_commit)`：点击或 Enter 进入并全选原值，Enter / 失焦提交、Esc 取消、Tab / Shift+Tab 提交并移动到同页相邻可编辑单元格）。`DataGridState` 新增 `column_width / set_column_width / reset_column_width / reset_column_widths`、`columns_open / set_columns_open / toggle_columns_open`、`editing / is_editing / begin_edit / cancel_edit / edit / edit_mut`。
- **CodeEditor**：自动缩进与编辑增强——Enter 继承当前行缩进（在 `{}` / `()` / `[]` 之间展开为三行缩进块）、Tab 插入缩进或缩进选中行、Shift+Tab 反缩进、`(` `[` `{` `"` 自动配对（有选区时包裹选区），输入闭合符号时跳过已配对字符；新增 `.indent(spaces)`（默认 4，限制 1–8）。
- **RichTextEditor**：改为基于 Rune 富文本 `TextEdit` 模型（marks / blocks）的所见即所得编辑器——粗体 / 斜体 / 下划线 / 行内代码 / 标题 / 引用 / 无序列表 / 有序列表直接作用于选区与段落，不再在文本中插入 Markdown 标记；工具栏高亮光标处已激活的格式；`RichStyle` 随主题着色（行内代码、代码块、链接、引用条）。
- **Charts**：`LineChart / AreaChart` 悬停显示最近类别的垂直十字线、各系列带描边圆点与浮层 tooltip（类目名 + 各系列数值）；`BarChart` 悬停高亮所在类别带并显示 tooltip；全部通过 `Live` 同帧更新，不重建视图。
- **Upload**：新增 `.pick()`，浏览按钮直接打开系统文件对话框（`Tx::open_files` / `open_file`，按 `multiple` 与 `accept` 过滤），所选路径与拖拽共用 `on_drop`；`on_browse` 仍可接管自定义逻辑。
- **Labels**：新增 `columns` 与 `pick_files` 文案。
- **CI**：新增 `.github/workflows/ci.yml`，在 Windows 上运行 `scripts/check.sh` 全量门禁（push / pull request 触发）。
- **Gallery**：新增 `data-grid.json` 交互脚本（列设置开关与隐藏列、Enter / Tab / Esc 内联编辑、拖拽调宽 + 双击复位 + 再次拖拽）；DataGrid 演示改为可编辑数据；RichTextEditor 演示使用 `TextEdit::from_html` 富文本内容；Upload 演示使用 `.pick()`；页面滚动超过阈值显示 BackTop。
- **测试**：`ScrollArea` 悬停高亮 / 拖动 / `on_scroll` 阈值；CodeEditor 缩进与配对；RichTextEditor marks / blocks 与 HTML 往返；Charts 悬停；DataGrid 列设置 / 列宽拖拽 / 内联编辑；Upload 系统选择器回调；Gallery 滚动条测试覆盖 BackTop 回顶。

### Fixed

- 滚动视口方向：垂直滚动容器改为纵向布局（`ScrollArea`、`AppShell`、`Sidebar`、`VirtualList / VirtualGrid`、`CodeBlock`、`CodeEditor`、`DiffView`、`AnsiLog`、`NodeGraph`），修复 Flex Row 拉伸唯一子项导致内容高度被限制在视口内、Gallery 各页面无法滚动的问题；横向滚动容器（`Tabs`、`Gantt`、`TimelineEditor`）改为显式行布局。
- `VirtualList` / `VirtualGrid` 的虚拟行容器由 `el()`（横向 Row）改为 `col()`，行按纵向排列并按视口高度挂载可见窗口；新增 `virtual_list_stacks_rows_vertically_and_scrolls` 回归测试。
- Gallery 新增滚轮滚动回归测试（`gallery_pages_scroll_with_the_wheel`）与滚动条联动测试（`gallery_scroll_bar_follows_wheel_and_drag`），并将 `navigation.json` 的滚轮方向修正为覆盖「滚动到表格行 → 回到标签栏」的完整路径；`ScrollArea` 新增纵向 / 横向拖动与轨道跳转单测。
- DataGrid 表头 / 行 / 页脚单元格统一加 key，隐藏列时不再触发未加 key 兄弟节点位移告警。
- 移除 RichTextEditor 旧的 Markdown 标记插入与 `markdown_inline_spans` 预览路径。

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
