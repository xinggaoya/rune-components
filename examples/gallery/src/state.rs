//! Gallery state: active page, theme and the interactive state of every demo.

use rune::{Icon, TextEdit};
use rune_components::{FormState, TableState, ValidateOn};
use rune_icons as ic;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Overview,
    Actions,
    Inputs,
    Selects,
    Forms,
    Display,
    Navigation,
    Overlays,
    Primitives,
    InputsExtra,
    DisplayExtra,
    Feedback,
    Layout,
    Advanced,
}

impl Page {
    pub const ALL: [Page; 14] = [
        Page::Overview,
        Page::Actions,
        Page::Inputs,
        Page::Selects,
        Page::Forms,
        Page::Display,
        Page::Navigation,
        Page::Overlays,
        Page::Primitives,
        Page::InputsExtra,
        Page::DisplayExtra,
        Page::Feedback,
        Page::Layout,
        Page::Advanced,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Actions => "Actions",
            Page::Inputs => "Inputs",
            Page::Selects => "Selects",
            Page::Forms => "Forms",
            Page::Display => "Display",
            Page::Navigation => "Navigation",
            Page::Overlays => "Overlays",
            Page::Primitives => "Primitives",
            Page::InputsExtra => "Inputs+",
            Page::DisplayExtra => "Display+",
            Page::Feedback => "Feedback",
            Page::Layout => "Layout",
            Page::Advanced => "Advanced",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Page::Overview => "overview",
            Page::Actions => "actions",
            Page::Inputs => "inputs",
            Page::Selects => "selects",
            Page::Forms => "forms",
            Page::Display => "display",
            Page::Navigation => "navigation",
            Page::Overlays => "overlays",
            Page::Primitives => "primitives",
            Page::InputsExtra => "inputs-extra",
            Page::DisplayExtra => "display-extra",
            Page::Feedback => "feedback",
            Page::Layout => "layout",
            Page::Advanced => "advanced",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Page::Overview => &ic::LAYOUT_GRID,
            Page::Actions => &ic::SPARKLES,
            Page::Inputs => &ic::PENCIL,
            Page::Selects => &ic::CHEVRONS_UP_DOWN,
            Page::Forms => &ic::CHECK_CIRCLE,
            Page::Display => &ic::LIST,
            Page::Navigation => &ic::PANEL_LEFT,
            Page::Overlays => &ic::BELL,
            Page::Primitives => &ic::SQUARE,
            Page::InputsExtra => &ic::SLIDERS,
            Page::DisplayExtra => &ic::LAYOUT_GRID,
            Page::Feedback => &ic::INFO,
            Page::Layout => &ic::TABLE,
            Page::Advanced => &ic::BAR_CHART,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Warning,
    Danger,
    Undo,
}

/// One demo member row for the table.
#[derive(Clone, Copy, Debug)]
pub struct MemberRow {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub team: &'static str,
    pub status: &'static str,
    pub commits: u32,
}

/// Owned member row used by the editable DataGrid demo.
#[derive(Clone, Debug)]
pub struct GridMember {
    pub id: String,
    pub name: String,
    pub role: String,
    pub team: String,
    pub status: String,
    pub commits: u32,
}

impl GridMember {
    pub fn seeded() -> Vec<GridMember> {
        MEMBERS
            .iter()
            .map(|m| GridMember {
                id: m.id.to_owned(),
                name: m.name.to_owned(),
                role: m.role.to_owned(),
                team: m.team.to_owned(),
                status: m.status.to_owned(),
                commits: m.commits,
            })
            .collect()
    }
}

pub const MEMBERS: [MemberRow; 6] = [
    MemberRow { id: "maya", name: "Maya Chen", role: "Staff engineer", team: "Platform", status: "Active", commits: 128 },
    MemberRow { id: "tomas", name: "Tomas Rivera", role: "Designer", team: "Design", status: "Active", commits: 64 },
    MemberRow { id: "lena", name: "Lena Fischer", role: "Product manager", team: "Product", status: "Away", commits: 21 },
    MemberRow { id: "arjun", name: "Arjun Patel", role: "Engineer", team: "Platform", status: "Active", commits: 93 },
    MemberRow { id: "sofia", name: "Sofia Rossi", role: "Engineer", team: "Growth", status: "Offline", commits: 12 },
    MemberRow { id: "noah", name: "Noah Williams", role: "Engineering manager", team: "Platform", status: "Active", commits: 47 },
];

pub struct State {
    pub dark: bool,
    pub page: Page,
    pub clicks: u32,
    pub link_clicks: u32,
    pub segment: usize,
    pub toggles: Vec<bool>,
    pub search: TextEdit,
    pub email: TextEdit,
    pub bio: TextEdit,
    pub disabled_text: TextEdit,
    pub readonly_text: TextEdit,
    pub remember: bool,
    pub teams: Vec<bool>,
    pub plan: String,
    pub billing: String,
    pub notify: bool,
    pub volume: f32,
    pub budget_low: f32,
    pub budget_high: f32,
    pub tags: Vec<String>,
    pub alert_visible: bool,
    pub list_selected: Option<String>,
    pub task_collapsed: bool,
    pub presence_on: bool,

    // Forms page
    pub form: FormState,
    pub form_name: TextEdit,
    pub form_email: TextEdit,
    pub form_password: TextEdit,
    pub form_role: String,
    pub form_role_open: bool,
    pub form_done: bool,
    pub invites: Vec<TextEdit>,
    pub quantity: TextEdit,
    pub price: TextEdit,
    pub role: String,
    pub role_open: bool,
    pub select_search: TextEdit,
    pub tags_selected: Vec<String>,
    pub tags_open: bool,
    pub multi_search: TextEdit,
    pub city: String,
    pub city_edit: TextEdit,
    pub city_open: bool,

    // Navigation page
    pub tab: String,
    pub tabs: Vec<(String, String)>,
    pub tab_variant: usize,
    pub tab_placement: usize,
    pub tab_seq: usize,
    pub open_sections: Vec<String>,
    pub table: TableState,
    pub table_empty: bool,

    // Overlays page
    pub back_top: bool,
    pub dialog_open: bool,
    pub dialog_name: TextEdit,
    pub popover_open: bool,
    pub dropdown_open: bool,
    pub context_at: Option<(f32, f32)>,
    pub toast: Option<ToastKind>,
    pub toast_count: u32,
    pub last_action: String,

    // Extended pages (inputs+, display+, feedback, layout, advanced)
    pub extra: crate::extra::ExtraState,
}

impl Default for State {
    fn default() -> Self {
        Self {
            dark: true,
            page: Page::Overview,
            clicks: 0,
            link_clicks: 0,
            segment: 0,
            toggles: vec![true, false, false],
            search: TextEdit::new(""),
            email: TextEdit::new(""),
            bio: TextEdit::new(""),
            disabled_text: TextEdit::new("Locked value"),
            readonly_text: TextEdit::new("read-only@example.com"),
            remember: true,
            teams: vec![true, false, true],
            plan: "pro".to_owned(),
            billing: "yearly".to_owned(),
            notify: true,
            volume: 60.0,
            budget_low: 200.0,
            budget_high: 700.0,
            tags: vec!["Design".to_owned(), "Rust".to_owned(), "Open source".to_owned()],
            alert_visible: true,
            list_selected: Some("design".to_owned()),
            task_collapsed: true,
            presence_on: false,
            form: FormState::new().validate_on(ValidateOn::Blur),
            form_name: TextEdit::new(""),
            form_email: TextEdit::new(""),
            form_password: TextEdit::new(""),
            form_role: "design".to_owned(),
            form_role_open: false,
            form_done: false,
            invites: vec![TextEdit::new("")],
            quantity: TextEdit::new("2"),
            price: TextEdit::new("12.50"),
            role: "design".to_owned(),
            role_open: false,
            select_search: TextEdit::new(""),
            tags_selected: vec!["rust".to_owned()],
            tags_open: false,
            multi_search: TextEdit::new(""),
            city: "lisbon".to_owned(),
            city_edit: TextEdit::new("Lisbon"),
            city_open: false,
            tab: "overview".to_owned(),
            tabs: vec![
                ("overview".to_owned(), "Overview".to_owned()),
                ("members".to_owned(), "Members".to_owned()),
                ("settings".to_owned(), "Settings".to_owned()),
            ],
            tab_variant: 0,
            tab_placement: 0,
            tab_seq: 0,
            open_sections: vec!["shipping".to_owned()],
            table: TableState::new(),
            table_empty: false,
            back_top: false,
            dialog_open: false,
            dialog_name: TextEdit::new(""),
            popover_open: false,
            dropdown_open: false,
            context_at: None,
            toast: None,
            toast_count: 0,
            last_action: "None".to_owned(),
            extra: crate::extra::ExtraState::default(),
        }
    }
}
