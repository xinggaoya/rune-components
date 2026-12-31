//! Built-in copy. Components never hard-code user-facing strings; override any field on
//! `theme.labels` to translate or re-word the library.

/// Built-in strings used by component chrome, accessibility names and validation messages.
#[derive(Clone, Debug, PartialEq)]
pub struct Labels {
    pub close: String,
    pub clear: String,
    pub cancel: String,
    pub confirm: String,
    pub ok: String,
    pub apply: String,
    pub reset: String,
    pub required: String,
    pub optional: String,
    pub loading: String,
    pub no_results: String,
    pub no_data: String,
    pub search: String,
    pub select_all: String,
    pub clear_all: String,
    pub previous: String,
    pub next: String,
    pub skip: String,
    pub done: String,
    pub page: String,
    pub of: String,
    pub more: String,
    pub copy: String,
    pub copied: String,
    pub expand: String,
    pub collapse: String,
    pub remove: String,
    pub add: String,
    pub retry: String,
    pub open_menu: String,
    pub show_password: String,
    pub hide_password: String,
    pub increase: String,
    pub decrease: String,
    pub select_placeholder: String,
    pub multi_placeholder: String,
    /// Summary of a multi-select trigger with several values; `{first}` is the first label and
    /// `{count}` is the number of selected values.
    pub multi_selected_summary: String,
    pub sort_ascending: String,
    pub sort_descending: String,
    pub sort_none: String,
    pub empty_title: String,
    pub empty_description: String,
    pub error_required: String,
    pub error_min_len: String,
    pub error_max_len: String,
    pub error_email: String,
    pub error_url: String,
    pub error_min: String,
    pub error_max: String,
    pub error_pattern: String,
    pub error_same_as: String,
    /// Template for the form error summary; `{n}` is replaced with the error count.
    pub form_error_summary: String,
    pub search_placeholder: String,
    pub filter_placeholder: String,
    pub today: String,
    pub yesterday: String,
    pub tomorrow: String,
    /// Template for past relative dates; `{n}` is replaced with the day count.
    pub days_ago: String,
    /// Template for future relative dates; `{n}` is replaced with the day count.
    pub in_days: String,
    pub back_to_top: String,
    /// Accessible name of a split-view divider.
    pub resize_panes: String,
    pub drop_files: String,
    pub browse: String,
    pub upload: String,
    pub remove_file: String,
    pub no_matches: String,
    pub command_placeholder: String,
    pub toggle_sidebar: String,
    /// Template for multi-step headers; `{n}` is the 1-based step, `{m}` the step count.
    pub step_of: String,
    pub drag_to_reorder: String,
    pub clear_selection: String,
    pub select_date: String,
    pub select_month: String,
    pub select_time: String,
    pub prev_month: String,
    pub next_month: String,
    pub prev_year: String,
    pub next_year: String,
    /// Accessible name of the calendar title button that switches between day, month and year views.
    pub change_calendar_view: String,
    pub am: String,
    pub pm: String,
    pub zoom_in: String,
    pub zoom_out: String,
    pub play: String,
    pub pause: String,
    pub strength_weak: String,
    pub strength_fair: String,
    pub strength_good: String,
    pub strength_strong: String,
    /// Template shown when a tag list is full; `{n}` is the maximum count.
    pub max_items: String,
    pub columns: String,
    pub pick_files: String,
    // Default names and accessible labels for components whose caller did not provide one.
    pub button: String,
    pub gauge: String,
    pub code_editor: String,
    pub rich_text_editor: String,
    pub preview: String,
    pub drawer: String,
    pub sheet: String,
    pub popover: String,
    pub menu: String,
    pub combobox: String,
    pub suggestions: String,
    pub options: String,
    pub select_options: String,
    pub command_palette: String,
    pub command_navigate: String,
    pub command_run: String,
    pub command_escape: String,
    pub notifications: String,
    pub breadcrumb: String,
    pub pagination: String,
    pub table_of_contents: String,
    pub navigation_stack: String,
    pub cascader: String,
    pub select_from_tree: String,
    pub mentions: String,
    pub date: String,
    pub choose_date: String,
    pub date_range: String,
    pub choose_date_range: String,
    pub time: String,
    pub choose_time: String,
    pub date_and_time: String,
    pub choose_date_time: String,
    pub calendar: String,
    pub available: String,
    pub assigned: String,
    pub move_selected_to: String,
    pub uploaded: String,
    pub queued: String,
    pub drop_files_title: String,
    pub record_shortcut: String,
    pub press_keys: String,
    pub not_set: String,
    pub shortcut_in_use: String,
    pub write_something: String,
    pub task: String,
    pub tracks: String,
    pub reset_view: String,
    pub image_load_failed: String,
    pub qr_too_long: String,
    pub star: String,
    pub stars: String,
    pub slide: String,
    pub preset_colour: String,
    pub saturation_brightness: String,
    pub hue: String,
    pub opacity: String,
    pub password_strength: String,
    pub more_events: String,
    pub more_count: String,
    pub sort_by: String,
    pub toggle_group: String,
    pub select_row: String,
    pub edit_cell: String,
    pub edit_cell_row: String,
    pub select_item: String,
    pub collapse_item: String,
    pub expand_item: String,
    pub move_item_left: String,
    pub move_item_right: String,
    pub close_tab: String,
    /// Accessible name of a column filter field; `{title}` is the column title.
    pub filter_by: String,
    /// Template shown when Upload exceeds its file count limit; `{n}` is the limit.
    pub upload_too_many: String,
    /// Template shown when a file exceeds the size limit; `{size}` is the formatted limit.
    pub upload_too_large: String,
    pub calendar_with: String,
    /// Template for the month heading in calendar headers; `{month}` and `{year}` are replaced.
    pub month_year: String,
    /// Template for short calendar dates; `{month}`, `{day}` and `{year}` are replaced.
    pub date_label: String,
    /// Accessible summary of a Gantt task bar; `{label}`, `{start}`, `{end}` and `{percent}` are replaced.
    pub gantt_task_summary: String,
    pub qr_code: String,
    pub months: [String; 12],
    pub months_short: [String; 12],
    pub weekdays_min: [String; 7],
    pub weekdays_short: [String; 7],
    pub key_ctrl: String,
    pub key_alt: String,
    pub key_shift: String,
    pub key_cmd: String,
    pub key_ctrl_symbol: String,
    pub key_alt_symbol: String,
    pub key_shift_symbol: String,
    pub key_escape: String,
    pub key_space: String,
    pub action_bold: String,
    pub action_italic: String,
    pub action_underline: String,
    pub action_code: String,
    pub action_heading: String,
    pub action_quote: String,
    pub action_bullet_list: String,
    pub action_numbered_list: String,
    pub action_table: String,
    pub action_image: String,
    pub action_embed: String,
}

impl Labels {
    /// Full month name (`1..=12`), clamped to the nearest valid month.
    pub fn month(&self, month: u32) -> &str {
        &self.months[(month.clamp(1, 12) - 1) as usize]
    }

    /// Short month name (`1..=12`), clamped to the nearest valid month.
    pub fn month_short(&self, month: u32) -> &str {
        &self.months_short[(month.clamp(1, 12) - 1) as usize]
    }

    /// Two-letter weekday name (`0` = Monday).
    pub fn weekday_min(&self, index: usize) -> &str {
        &self.weekdays_min[index.min(6)]
    }

    /// Three-letter weekday name (`0` = Monday).
    pub fn weekday_short(&self, index: usize) -> &str {
        &self.weekdays_short[index.min(6)]
    }

    /// Simplified Chinese copy covering every built-in label (including months, weekdays and
    /// date/time templates). Apply with `theme.labels = Labels::zh_cn();`.
    pub fn zh_cn() -> Self {
        let mut l = Self::default();
        let s = |v: &str| v.to_owned();
        l.close = s("关闭");
        l.clear = s("清除");
        l.cancel = s("取消");
        l.confirm = s("确定");
        l.ok = s("好的");
        l.apply = s("应用");
        l.reset = s("重置");
        l.required = s("必填");
        l.optional = s("选填");
        l.loading = s("加载中");
        l.no_results = s("没有匹配结果");
        l.no_data = s("暂无数据");
        l.search = s("搜索");
        l.select_all = s("全选");
        l.clear_all = s("清空");
        l.previous = s("上一项");
        l.next = s("下一项");
        l.skip = s("跳过");
        l.done = s("完成");
        l.page = s("页");
        l.of = s("/");
        l.more = s("更多");
        l.copy = s("复制");
        l.copied = s("已复制");
        l.expand = s("展开");
        l.collapse = s("收起");
        l.remove = s("移除");
        l.add = s("添加");
        l.retry = s("重试");
        l.open_menu = s("打开菜单");
        l.show_password = s("显示密码");
        l.hide_password = s("隐藏密码");
        l.increase = s("增加");
        l.decrease = s("减少");
        l.select_placeholder = s("请选择");
        l.multi_placeholder = s("请选择多项");
        l.multi_selected_summary = s("{first} · 已选 {count} 项");
        l.sort_ascending = s("升序");
        l.sort_descending = s("降序");
        l.sort_none = s("未排序");
        l.empty_title = s("暂无内容");
        l.empty_description = s("这里还没有可展示的数据。");
        l.error_required = s("此项为必填项。");
        l.error_min_len = s("至少输入 {n} 个字符。");
        l.error_max_len = s("最多输入 {n} 个字符。");
        l.error_email = s("请输入有效的邮箱地址。");
        l.error_url = s("请输入有效的网址。");
        l.error_min = s("不能小于 {n}。");
        l.error_max = s("不能大于 {n}。");
        l.error_pattern = s("格式不正确。");
        l.error_same_as = s("必须与 {n} 一致。");
        l.form_error_summary = s("有 {n} 个字段需要检查。");
        l.search_placeholder = s("搜索…");
        l.filter_placeholder = s("筛选…");
        l.today = s("今天");
        l.yesterday = s("昨天");
        l.tomorrow = s("明天");
        l.days_ago = s("{n} 天前");
        l.in_days = s("{n} 天后");
        l.back_to_top = s("回到顶部");
        l.resize_panes = s("调整分栏宽度");
        l.drop_files = s("将文件拖到此处");
        l.browse = s("浏览");
        l.upload = s("上传");
        l.remove_file = s("移除文件");
        l.no_matches = s("没有匹配项");
        l.command_placeholder = s("输入命令…");
        l.toggle_sidebar = s("切换侧栏");
        l.step_of = s("第 {n} 步，共 {m} 步");
        l.drag_to_reorder = s("拖动以重新排序");
        l.clear_selection = s("清除选择");
        l.select_date = s("选择日期");
        l.select_month = s("选择月份");
        l.select_time = s("选择时间");
        l.prev_month = s("上个月");
        l.next_month = s("下个月");
        l.prev_year = s("上一年");
        l.next_year = s("下一年");
        l.change_calendar_view = s("切换日历视图");
        l.am = s("上午");
        l.pm = s("下午");
        l.zoom_in = s("放大");
        l.zoom_out = s("缩小");
        l.play = s("播放");
        l.pause = s("暂停");
        l.strength_weak = s("弱");
        l.strength_fair = s("一般");
        l.strength_good = s("良好");
        l.strength_strong = s("强");
        l.max_items = s("最多选择 {n} 项。");
        l.columns = s("列设置");
        l.pick_files = s("选择文件");
        l.button = s("按钮");
        l.gauge = s("仪表盘");
        l.code_editor = s("代码编辑器");
        l.rich_text_editor = s("富文本编辑器");
        l.preview = s("预览");
        l.drawer = s("抽屉");
        l.sheet = s("面板");
        l.popover = s("浮层");
        l.menu = s("菜单");
        l.combobox = s("组合框");
        l.suggestions = s("建议");
        l.options = s("选项");
        l.select_options = s("选择选项");
        l.command_palette = s("命令面板");
        l.command_navigate = s("导航");
        l.command_run = s("运行");
        l.command_escape = s("退出");
        l.notifications = s("通知");
        l.breadcrumb = s("面包屑");
        l.pagination = s("分页");
        l.table_of_contents = s("目录");
        l.navigation_stack = s("导航栈");
        l.cascader = s("级联选择");
        l.select_from_tree = s("从树中选择");
        l.mentions = s("提及");
        l.date = s("日期");
        l.choose_date = s("选择日期");
        l.date_range = s("日期范围");
        l.choose_date_range = s("选择日期范围");
        l.time = s("时间");
        l.choose_time = s("选择时间");
        l.date_and_time = s("日期时间");
        l.choose_date_time = s("选择日期时间");
        l.calendar = s("日历");
        l.available = s("待分配");
        l.assigned = s("已分配");
        l.move_selected_to = s("将所选项移至 {title}");
        l.uploaded = s("已上传");
        l.queued = s("排队中");
        l.drop_files_title = s("拖拽文件");
        l.record_shortcut = s("录制快捷键");
        l.press_keys = s("请按下按键…");
        l.not_set = s("未设置");
        l.shortcut_in_use = s("快捷键已被占用。");
        l.write_something = s("写点什么…");
        l.task = s("任务");
        l.tracks = s("轨道");
        l.reset_view = s("重置视图");
        l.image_load_failed = s("图片加载失败");
        l.qr_too_long = s("二维码数据过长");
        l.star = s("星");
        l.stars = s("星");
        l.slide = s("第 {n} 张");
        l.preset_colour = s("预设颜色 {value}");
        l.saturation_brightness = s("饱和度与明度，{name}");
        l.hue = s("色相，{name}");
        l.opacity = s("不透明度，{name}");
        l.password_strength = s("密码强度：{label}");
        l.more_events = s("还有 {n} 项");
        l.more_count = s("另有 {n} 项");
        l.sort_by = s("按 {title} 排序");
        l.toggle_group = s("切换分组 {label}");
        l.select_row = s("选择第 {key} 行");
        l.edit_cell = s("编辑 {title}");
        l.edit_cell_row = s("编辑 {title} 第 {key} 行");
        l.select_item = s("选择 {label}");
        l.collapse_item = s("折叠 {label}");
        l.expand_item = s("展开 {label}");
        l.move_item_left = s("将 {title} 左移");
        l.move_item_right = s("将 {title} 右移");
        l.close_tab = s("关闭 {label}");
        l.filter_by = s("按 {title} 筛选");
        l.upload_too_many = s("最多上传 {n} 个文件。");
        l.upload_too_large = s("文件超过 {size}。");
        l.calendar_with = s("日历：{title}");
        l.month_year = s("{year} 年 {month}");
        l.date_label = s("{year} 年 {month} {day} 日");
        l.gantt_task_summary = s("{label}：第 {start} 天至第 {end} 天，完成 {percent}%");
        l.qr_code = s("二维码：{data}");
        l.months = std::array::from_fn(|i| format!("{} 月", i + 1));
        l.months_short = std::array::from_fn(|i| format!("{} 月", i + 1));
        l.weekdays_min = ["一", "二", "三", "四", "五", "六", "日"].map(str::to_owned);
        l.weekdays_short = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"].map(str::to_owned);
        l.key_ctrl = s("Ctrl");
        l.key_alt = s("Alt");
        l.key_shift = s("Shift");
        l.key_cmd = s("Cmd");
        l.key_ctrl_symbol = s("⌃");
        l.key_alt_symbol = s("⌥");
        l.key_shift_symbol = s("⇧");
        l.key_escape = s("Esc");
        l.key_space = s("空格");
        l.action_bold = s("加粗");
        l.action_italic = s("斜体");
        l.action_underline = s("下划线");
        l.action_code = s("行内代码");
        l.action_heading = s("标题");
        l.action_quote = s("引用");
        l.action_bullet_list = s("无序列表");
        l.action_numbered_list = s("有序列表");
        l.action_table = s("插入表格");
        l.action_image = s("插入图片");
        l.action_embed = s("插入嵌入内容");
        l
    }
}

impl Default for Labels {
    fn default() -> Self {
        let s = |v: &str| v.to_owned();
        Self {
            close: s("Close"),
            clear: s("Clear"),
            cancel: s("Cancel"),
            confirm: s("Confirm"),
            ok: s("OK"),
            apply: s("Apply"),
            reset: s("Reset"),
            required: s("Required"),
            optional: s("Optional"),
            loading: s("Loading"),
            no_results: s("No results"),
            no_data: s("No data"),
            search: s("Search"),
            select_all: s("Select all"),
            clear_all: s("Clear all"),
            previous: s("Previous"),
            next: s("Next"),
            skip: s("Skip"),
            done: s("Done"),
            page: s("Page"),
            of: s("of"),
            more: s("More"),
            copy: s("Copy"),
            copied: s("Copied"),
            expand: s("Expand"),
            collapse: s("Collapse"),
            remove: s("Remove"),
            add: s("Add"),
            retry: s("Retry"),
            open_menu: s("Open menu"),
            show_password: s("Show password"),
            hide_password: s("Hide password"),
            increase: s("Increase"),
            decrease: s("Decrease"),
            select_placeholder: s("Select…"),
            multi_placeholder: s("Select items…"),
            multi_selected_summary: s("{first} · {count} selected"),
            sort_ascending: s("Ascending"),
            sort_descending: s("Descending"),
            sort_none: s("Not sorted"),
            empty_title: s("Nothing here yet"),
            empty_description: s("There is no data to show."),
            error_required: s("This field is required."),
            error_min_len: s("Must be at least {n} characters."),
            error_max_len: s("Must be at most {n} characters."),
            error_email: s("Enter a valid email address."),
            error_url: s("Enter a valid URL."),
            error_min: s("Must be at least {n}."),
            error_max: s("Must be at most {n}."),
            error_pattern: s("Invalid format."),
            error_same_as: s("Must match {n}."),
            form_error_summary: s("{n} fields need attention."),
            search_placeholder: s("Search…"),
            filter_placeholder: s("Filter…"),
            today: s("Today"),
            yesterday: s("Yesterday"),
            tomorrow: s("Tomorrow"),
            days_ago: s("{n} days ago"),
            in_days: s("In {n} days"),
            back_to_top: s("Back to top"),
            resize_panes: s("Resize panes"),
            drop_files: s("Drop files here"),
            browse: s("Browse"),
            upload: s("Upload"),
            remove_file: s("Remove file"),
            no_matches: s("No matches"),
            command_placeholder: s("Type a command…"),
            toggle_sidebar: s("Toggle sidebar"),
            step_of: s("Step {n} of {m}"),
            drag_to_reorder: s("Drag to reorder"),
            clear_selection: s("Clear selection"),
            select_date: s("Select date"),
            select_month: s("Select month"),
            select_time: s("Select time"),
            prev_month: s("Previous month"),
            next_month: s("Next month"),
            prev_year: s("Previous year"),
            next_year: s("Next year"),
            change_calendar_view: s("Change calendar view"),
            am: s("AM"),
            pm: s("PM"),
            zoom_in: s("Zoom in"),
            zoom_out: s("Zoom out"),
            play: s("Play"),
            pause: s("Pause"),
            strength_weak: s("Weak"),
            strength_fair: s("Fair"),
            strength_good: s("Good"),
            strength_strong: s("Strong"),
            max_items: s("Maximum of {n} items reached."),
            columns: s("Columns"),
            pick_files: s("Choose files"),
            button: s("Button"),
            gauge: s("Gauge"),
            code_editor: s("Code editor"),
            rich_text_editor: s("Rich text editor"),
            preview: s("Preview"),
            drawer: s("Drawer"),
            sheet: s("Sheet"),
            popover: s("Popover"),
            menu: s("Menu"),
            combobox: s("Combobox"),
            suggestions: s("Suggestions"),
            options: s("Options"),
            select_options: s("Select options"),
            command_palette: s("Command palette"),
            command_navigate: s("Navigate"),
            command_run: s("Run"),
            command_escape: s("Esc"),
            notifications: s("Notifications"),
            breadcrumb: s("Breadcrumb"),
            pagination: s("Pagination"),
            table_of_contents: s("Table of contents"),
            navigation_stack: s("Navigation stack"),
            cascader: s("Cascader"),
            select_from_tree: s("Select from tree"),
            mentions: s("Mentions"),
            date: s("Date"),
            choose_date: s("Choose date"),
            date_range: s("Date range"),
            choose_date_range: s("Choose date range"),
            time: s("Time"),
            choose_time: s("Choose time"),
            date_and_time: s("Date and time"),
            choose_date_time: s("Choose date and time"),
            calendar: s("Calendar"),
            available: s("Available"),
            assigned: s("Assigned"),
            move_selected_to: s("Move selected to {title}"),
            uploaded: s("Uploaded"),
            queued: s("Queued"),
            drop_files_title: s("Drop files"),
            record_shortcut: s("Record shortcut"),
            press_keys: s("Press keys…"),
            not_set: s("Not set"),
            shortcut_in_use: s("Shortcut already in use."),
            write_something: s("Write something…"),
            task: s("Task"),
            tracks: s("Tracks"),
            reset_view: s("Reset view"),
            image_load_failed: s("Image failed to load"),
            qr_too_long: s("QR data too long"),
            star: s("star"),
            stars: s("stars"),
            slide: s("Slide {n}"),
            preset_colour: s("Preset colour {value}"),
            saturation_brightness: s("Saturation and brightness, {name}"),
            hue: s("Hue, {name}"),
            opacity: s("Opacity, {name}"),
            password_strength: s("Password strength: {label}"),
            more_events: s("+{n} more"),
            more_count: s("{n} more"),
            sort_by: s("Sort by {title}"),
            toggle_group: s("Toggle group {label}"),
            select_row: s("Select row {key}"),
            edit_cell: s("Edit {title}"),
            edit_cell_row: s("Edit {title} {key}"),
            select_item: s("Select {label}"),
            collapse_item: s("Collapse {label}"),
            expand_item: s("Expand {label}"),
            move_item_left: s("Move {title} left"),
            move_item_right: s("Move {title} right"),
            close_tab: s("Close {label}"),
            filter_by: s("Filter {title}"),
            upload_too_many: s("Maximum of {n} files."),
            upload_too_large: s("File exceeds {size}."),
            calendar_with: s("Calendar, {title}"),
            month_year: s("{month} {year}"),
            date_label: s("{month} {day}, {year}"),
            gantt_task_summary: s("{label}: day {start} to {end}, {percent}% done"),
            qr_code: s("QR code: {data}"),
            months: [
                "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
                "November", "December",
            ]
            .map(str::to_owned),
            months_short: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
                .map(str::to_owned),
            weekdays_min: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].map(str::to_owned),
            weekdays_short: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(str::to_owned),
            key_ctrl: s("Ctrl"),
            key_alt: s("Alt"),
            key_shift: s("Shift"),
            key_cmd: s("Cmd"),
            key_ctrl_symbol: s("⌃"),
            key_alt_symbol: s("⌥"),
            key_shift_symbol: s("⇧"),
            key_escape: s("Esc"),
            key_space: s("Space"),
            action_bold: s("Bold"),
            action_italic: s("Italic"),
            action_underline: s("Underline"),
            action_code: s("Inline code"),
            action_heading: s("Heading"),
            action_quote: s("Quote"),
            action_bullet_list: s("Bulleted list"),
            action_numbered_list: s("Numbered list"),
            action_table: s("Insert table"),
            action_image: s("Insert image"),
            action_embed: s("Insert embed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zh_cn_localizes_dates_months_and_weekdays() {
        let labels = Labels::zh_cn();
        assert_eq!(labels.select_date, "选择日期");
        assert_eq!(labels.select_month, "选择月份");
        assert_eq!(labels.prev_month, "上个月");
        assert_eq!(labels.month_year, "{year} 年 {month}");
        assert_eq!(labels.date_label, "{year} 年 {month} {day} 日");
        assert_eq!(labels.month_short(12), "12 月");
        assert_eq!(labels.month(1), "1 月");
        assert_eq!(labels.weekday_short(0), "周一");
        assert_eq!(labels.weekday_min(6), "日");
        assert_eq!(labels.am, "上午");
        assert_eq!(labels.required, "必填");
    }
}
