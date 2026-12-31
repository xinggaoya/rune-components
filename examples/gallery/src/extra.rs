//! State for the extended gallery pages (inputs+, display+, feedback, layout, advanced).

use rune::{Color, TextEdit};
use rune_components::{
    CalendarState, CascaderState, ColorPickerState, CountdownState, DataGridState, Date, GraphNode, KanbanCard,
    KanbanColumn, MonthPickerState, TableState, TimeValue, TransferState, TreeSelectState, TreeState, YearPickerState,
};

fn date(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).unwrap_or(Date { year, month, day })
}

/// State of the extended demo pages.
pub struct ExtraState {
    // Inputs+
    pub transfer: TransferState,
    pub rating: f32,
    pub picker: ColorPickerState,
    pub tag_list: Vec<String>,
    pub tag_draft: TextEdit,
    pub pw: TextEdit,
    pub pw_visible: bool,
    pub search_edit: TextEdit,
    pub masked: TextEdit,
    pub otp: TextEdit,
    pub otp_verified: bool,
    pub month_state: MonthPickerState,
    pub month_picked: Option<(i32, u32)>,
    pub month_field_state: MonthPickerState,
    pub month_field_open: bool,
    pub month_field_picked: Option<(i32, u32)>,
    pub year_state: YearPickerState,
    pub year_picked: Option<i32>,
    pub shortcut: Option<String>,
    pub shortcut_recording: bool,
    pub find_edit: TextEdit,
    pub find_total: usize,
    pub find_current: usize,
    pub cascader: CascaderState,
    pub cascader_open: bool,
    pub cascader_search: TextEdit,
    pub tree_select: TreeSelectState,
    pub tree_select_open: bool,
    pub tree_select_label: String,
    pub mention_edit: TextEdit,
    pub mention_open: bool,
    pub mention_active: Option<usize>,
    pub date_cal: CalendarState,
    pub date_open: bool,
    pub range_cal: CalendarState,
    pub range_open: bool,
    pub time: Option<TimeValue>,
    pub time_open: bool,
    pub dt_cal: CalendarState,
    pub dt_time: Option<TimeValue>,
    pub dt_open: bool,
    // Display+
    pub tree: TreeState,
    pub carousel: usize,
    pub grid: DataGridState,
    pub grid_rows: Vec<crate::state::GridMember>,
    pub grid_search: TextEdit,
    // Feedback
    pub confirm_open: bool,
    pub drawer_open: bool,
    pub sheet_open: bool,
    pub pop_open: bool,
    pub hover_open: bool,
    pub notify_on: bool,
    pub tour_open: bool,
    pub tour_step: usize,
    pub loading: bool,
    pub loading_bar: bool,
    pub number_value: f64,
    pub popselect_open: bool,
    pub popselect_value: String,
    pub now: f64,
    pub countdown: CountdownState,
    pub countdown_armed: bool,
    pub feed_count: usize,
    pub palette_open: bool,
    pub palette_query: TextEdit,
    pub palette_active: Option<String>,
    pub palette_last: String,
    // Layout
    pub page: usize,
    pub split_ratio: f32,
    pub menubar_open: Option<String>,
    pub anchor_active: Option<String>,
    pub drag_tabs: Vec<String>,
    pub drag_tab: String,
    pub adv_table: TableState,
    pub filter_name: TextEdit,
    // Advanced
    pub code: TextEdit,
    pub rich: TextEdit,
    pub kanban: Vec<KanbanColumn>,
    pub event_cal: CalendarState,
    pub graph_nodes: Vec<GraphNode>,
    pub graph_selected: Option<String>,
    pub timeline_playhead: f32,
    pub zoom: f32,
    pub pan: [f32; 2],
}

impl Default for ExtraState {
    fn default() -> Self {
        Self {
            transfer: TransferState::new(["lena"]),
            rating: 3.5,
            picker: ColorPickerState::new(Color::srgb(0x5b53e8)),
            tag_list: vec!["Rust".to_owned(), "Design".to_owned()],
            tag_draft: TextEdit::new(""),
            pw: TextEdit::new("correct-horse-42!"),
            pw_visible: false,
            search_edit: TextEdit::new(""),
            masked: TextEdit::new(""),
            otp: TextEdit::new(""),
            otp_verified: false,
            month_state: MonthPickerState::new(2026),
            month_picked: Some((2026, 12)),
            month_field_state: MonthPickerState::new(2026),
            month_field_open: false,
            month_field_picked: Some((2026, 12)),
            year_state: YearPickerState::new(2026),
            year_picked: Some(2026),
            shortcut: Some("cmd+k".to_owned()),
            shortcut_recording: false,
            find_edit: TextEdit::new("button"),
            find_total: 12,
            find_current: 3,
            cascader: CascaderState::new(["eu", "de"]),
            cascader_open: false,
            cascader_search: TextEdit::new(""),
            tree_select: TreeSelectState::new(),
            tree_select_open: false,
            tree_select_label: "Design".to_owned(),
            mention_edit: TextEdit::new("Thanks @ma"),
            mention_open: false,
            mention_active: Some(0),
            date_cal: CalendarState::new(date(2026, 12, 28)),
            date_open: false,
            range_cal: CalendarState::new(date(2026, 12, 28)),
            range_open: false,
            time: Some(TimeValue::new(14, 30)),
            time_open: false,
            dt_cal: CalendarState::new(date(2026, 12, 28)),
            dt_time: Some(TimeValue::new(9, 0)),
            dt_open: false,
            tree: {
                let mut state = TreeState::new();
                state.set_expanded("src", true);
                state.set_expanded("components", true);
                state.select("button");
                state
            },
            carousel: 0,
            grid: DataGridState::new(),
            grid_rows: crate::state::GridMember::seeded(),
            grid_search: TextEdit::new(""),
            confirm_open: false,
            drawer_open: false,
            sheet_open: false,
            pop_open: false,
            hover_open: false,
            notify_on: true,
            tour_open: false,
            tour_step: 0,
            loading: false,
            loading_bar: true,
            number_value: 12450.0,
            popselect_open: false,
            popselect_value: "newest".to_owned(),
            now: 0.0,
            countdown: CountdownState::new(),
            countdown_armed: false,
            feed_count: 30,
            palette_open: false,
            palette_query: TextEdit::new(""),
            palette_active: None,
            palette_last: "None".to_owned(),
            page: 3,
            split_ratio: 0.4,
            menubar_open: None,
            anchor_active: Some("overview".to_owned()),
            drag_tabs: vec!["overview".to_owned(), "members".to_owned(), "settings".to_owned(), "billing".to_owned(), "logs".to_owned()],
            drag_tab: "overview".to_owned(),
            adv_table: {
                let mut table = TableState::new();
                table.set_page_size(4);
                table
            },
            filter_name: TextEdit::new(""),
            code: TextEdit::new("fn main() {\n    let total: u32 = 41 + 1;\n    println!(\"total = {total}\");\n}\n"),
            rich: TextEdit::from_html(
                "<h2>Release notes</h2><p><b>Bold</b> statement with <code>inline code</code></p><ul><li><i>Italic</i> note and a <a href=\"https://example.com\">link</a></li></ul>",
            ),
            kanban: vec![
                KanbanColumn::new("todo", "To do")
                    .card(KanbanCard::new("c1", "Design tokens audit").description("Check contrast of muted text").tag("design"))
                    .card(KanbanCard::new("c2", "Docs refresh").tag("docs")),
                KanbanColumn::new("doing", "In progress").limit(2).card(
                    KanbanCard::new("c3", "Table filters").description("Filter row + pagination").tone(rune_tokens::Tone::Accent).tag("data"),
                ),
                KanbanColumn::new("done", "Done").card(KanbanCard::new("c4", "Charts").tone(rune_tokens::Tone::Success)),
            ],
            event_cal: CalendarState::new(date(2026, 12, 28)),
            graph_nodes: vec![
                GraphNode::new("in", "Request", 16.0, 28.0).subtitle("HTTP"),
                GraphNode::new("auth", "Auth", 210.0, 10.0).subtitle("Middlewares"),
                GraphNode::new("cache", "Cache", 210.0, 92.0).subtitle("Redis"),
                GraphNode::new("db", "Database", 404.0, 52.0).tone(rune_tokens::Tone::Accent).subtitle("Postgres"),
            ],
            graph_selected: Some("auth".to_owned()),
            timeline_playhead: 6.5,
            zoom: 1.0,
            pan: [0.0, 0.0],
        }
    }
}

impl ExtraState {
    /// Palette sample commands (id, label, group, shortcut).
    pub fn palette_commands() -> Vec<(&'static str, &'static str, &'static str, Option<&'static str>)> {
        vec![
            ("new-file", "New file", "File", Some("cmd+n")),
            ("open", "Open…", "File", Some("cmd+o")),
            ("save", "Save", "File", Some("cmd+s")),
            ("undo", "Undo", "Edit", Some("cmd+z")),
            ("redo", "Redo", "Edit", Some("cmd+shift+z")),
            ("toggle-theme", "Toggle theme", "View", None),
            ("zoom-in", "Zoom in", "View", Some("cmd+=")),
        ]
    }
}

