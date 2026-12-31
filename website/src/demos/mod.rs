//! Interactive component demos shown on the component detail pages and the home page.
//! Each demo reads from &SiteState and mutates s.demo through its event handlers.

pub mod actions;
pub mod data;
pub mod display;
pub mod inputs;
pub mod navigation;
pub mod overlays;
pub mod selects;

use rune::{El, TextEdit};
use rune_components::{CalendarState, Date, TableState, Theme};

use crate::state::SiteState;

/// One interactive demo attached to a catalog component.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DemoId {
    Icon,
    Button,
    SegmentedControl,
    ToggleGroup,
    CopyButton,
    TextInput,
    NumberInput,
    PasswordInput,
    TagsInput,
    Checkbox,
    RadioGroup,
    Switch,
    Slider,
    Rating,
    Select,
    MultiSelect,
    Combobox,
    DatePicker,
    Badge,
    Alert,
    Accordion,
    Progress,
    Table,
    Statistic,
    CodeBlock,
    Tabs,
    Breadcrumb,
    Pagination,
    Steps,
    Dropdown,
    Dialog,
    Drawer,
    Toast,
    Tooltip,
    Popover,
    Toolbar,
    LineChart,
    BarChart,
    PieChart,
    AnsiLog,
}

impl DemoId {
    pub const ALL: [DemoId; 40] = [
        DemoId::Icon,
        DemoId::Button,
        DemoId::SegmentedControl,
        DemoId::ToggleGroup,
        DemoId::CopyButton,
        DemoId::TextInput,
        DemoId::NumberInput,
        DemoId::PasswordInput,
        DemoId::TagsInput,
        DemoId::Checkbox,
        DemoId::RadioGroup,
        DemoId::Switch,
        DemoId::Slider,
        DemoId::Rating,
        DemoId::Select,
        DemoId::MultiSelect,
        DemoId::Combobox,
        DemoId::DatePicker,
        DemoId::Badge,
        DemoId::Alert,
        DemoId::Accordion,
        DemoId::Progress,
        DemoId::Table,
        DemoId::Statistic,
        DemoId::CodeBlock,
        DemoId::Tabs,
        DemoId::Breadcrumb,
        DemoId::Pagination,
        DemoId::Steps,
        DemoId::Dropdown,
        DemoId::Dialog,
        DemoId::Drawer,
        DemoId::Toast,
        DemoId::Tooltip,
        DemoId::Popover,
        DemoId::Toolbar,
        DemoId::LineChart,
        DemoId::BarChart,
        DemoId::PieChart,
        DemoId::AnsiLog,
    ];

    /// Catalog id of the component this demo belongs to.
    pub fn key(self) -> &'static str {
        match self {
            DemoId::Icon => "icon",
            DemoId::Button => "button",
            DemoId::SegmentedControl => "segmented-control",
            DemoId::ToggleGroup => "toggle-group",
            DemoId::CopyButton => "copy-button",
            DemoId::TextInput => "text-input",
            DemoId::NumberInput => "number-input",
            DemoId::PasswordInput => "password-input",
            DemoId::TagsInput => "tags-input",
            DemoId::Checkbox => "checkbox",
            DemoId::RadioGroup => "radio-group",
            DemoId::Switch => "switch",
            DemoId::Slider => "slider",
            DemoId::Rating => "rating",
            DemoId::Select => "select",
            DemoId::MultiSelect => "multi-select",
            DemoId::Combobox => "combobox",
            DemoId::DatePicker => "date-picker",
            DemoId::Badge => "badge",
            DemoId::Alert => "alert",
            DemoId::Accordion => "accordion",
            DemoId::Progress => "progress",
            DemoId::Table => "table",
            DemoId::Statistic => "statistic",
            DemoId::CodeBlock => "code-block",
            DemoId::Tabs => "tabs",
            DemoId::Breadcrumb => "breadcrumb",
            DemoId::Pagination => "pagination",
            DemoId::Steps => "steps",
            DemoId::Dropdown => "dropdown",
            DemoId::Dialog => "dialog",
            DemoId::Drawer => "drawer",
            DemoId::Toast => "toast",
            DemoId::Tooltip => "tooltip",
            DemoId::Popover => "popover",
            DemoId::Toolbar => "toolbar",
            DemoId::LineChart => "line-chart",
            DemoId::BarChart => "bar-chart",
            DemoId::PieChart => "pie-chart",
            DemoId::AnsiLog => "ansi-log",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Warning,
    Danger,
}

/// State of every interactive demo (mutated by handlers on SiteState::demo).
pub struct DemoState {
    pub clicks: u32,
    pub segment: usize,
    pub toggles: Vec<bool>,
    pub copy_count: u32,
    pub search: TextEdit,
    pub email: TextEdit,
    pub number: TextEdit,
    pub password: TextEdit,
    pub password_visible: bool,
    pub tags_draft: TextEdit,
    pub tags_list: Vec<String>,
    pub remember: bool,
    pub teams: Vec<bool>,
    pub plan: String,
    pub billing: String,
    pub notify: bool,
    pub volume: f32,
    pub rating: f32,
    pub role: String,
    pub role_open: bool,
    pub select_search: TextEdit,
    pub langs: Vec<String>,
    pub langs_open: bool,
    pub multi_search: TextEdit,
    pub city: String,
    pub city_edit: TextEdit,
    pub city_open: bool,
    pub date_cal: CalendarState,
    pub date_open: bool,
    pub alert_visible: bool,
    pub open_sections: Vec<String>,
    pub progress: f32,
    pub table: TableState,
    pub table_empty: bool,
    pub tab: String,
    pub tab_variant: usize,
    pub page: usize,
    pub step: usize,
    pub dialog_open: bool,
    pub dialog_name: TextEdit,
    pub drawer_open: bool,
    pub dropdown_open: bool,
    pub popover_open: bool,
    pub toast: Option<ToastKind>,
    pub toast_count: u32,
    pub last_action: String,
    pub toolbar_bold: bool,
    pub toolbar_italic: bool,
}

pub const TODAY: Date = Date {
    year: 2026,
    month: 12,
    day: 30,
};

impl Default for DemoState {
    fn default() -> Self {
        Self {
            clicks: 0,
            segment: 0,
            toggles: vec![true, false, false],
            copy_count: 0,
            search: TextEdit::new(""),
            email: TextEdit::new(""),
            number: TextEdit::new("42"),
            password: TextEdit::new("correct-horse-42!"),
            password_visible: false,
            tags_draft: TextEdit::new(""),
            tags_list: vec!["Rust".to_owned(), "Design".to_owned()],
            remember: true,
            teams: vec![true, false, true],
            plan: "pro".to_owned(),
            billing: "yearly".to_owned(),
            notify: true,
            volume: 64.0,
            rating: 3.5,
            role: "design".to_owned(),
            role_open: false,
            select_search: TextEdit::new(""),
            langs: vec!["rust".to_owned()],
            langs_open: false,
            multi_search: TextEdit::new(""),
            city: String::new(),
            city_edit: TextEdit::new(""),
            city_open: false,
            date_cal: CalendarState::new(TODAY),
            date_open: false,
            alert_visible: true,
            open_sections: vec!["shipping".to_owned()],
            progress: 0.64,
            table: TableState::default(),
            table_empty: false,
            tab: "overview".to_owned(),
            tab_variant: 0,
            page: 1,
            step: 1,
            dialog_open: false,
            dialog_name: TextEdit::new(""),
            drawer_open: false,
            dropdown_open: false,
            popover_open: false,
            toast: None,
            toast_count: 0,
            last_action: "尚无操作".to_owned(),
            toolbar_bold: true,
            toolbar_italic: false,
        }
    }
}

/// Builds the demo cards for id. Overlay demos push their popup layers into layer.
pub fn view(id: DemoId, s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    debug_assert!(DemoId::ALL.contains(&id));
    debug_assert!(!id.key().is_empty());
    match id {
        DemoId::Icon => display::icon_grid(t),
        DemoId::Button => actions::button(s, t),
        DemoId::SegmentedControl => actions::segmented_control(s, t),
        DemoId::ToggleGroup => actions::toggle_group(s, t),
        DemoId::CopyButton => actions::copy_button(s, t),
        DemoId::TextInput => inputs::text_input(s, t),
        DemoId::NumberInput => inputs::number_input(s, t),
        DemoId::PasswordInput => inputs::password_input(s, t),
        DemoId::TagsInput => inputs::tags_input(s, t),
        DemoId::Checkbox => inputs::checkbox(s, t),
        DemoId::RadioGroup => inputs::radio_group(s, t),
        DemoId::Switch => inputs::switch(s, t),
        DemoId::Slider => inputs::slider(s, t),
        DemoId::Rating => inputs::rating(s, t),
        DemoId::Select => selects::select(s, t, layer),
        DemoId::MultiSelect => selects::multi_select(s, t, layer),
        DemoId::Combobox => selects::combobox(s, t, layer),
        DemoId::DatePicker => selects::date_picker(s, t, layer),
        DemoId::Badge => display::badge(t),
        DemoId::Alert => display::alert(s, t),
        DemoId::Accordion => display::accordion(s, t),
        DemoId::Progress => display::progress(s, t),
        DemoId::Table => display::table(s, t),
        DemoId::Statistic => display::statistic(t),
        DemoId::CodeBlock => display::code_block(t),
        DemoId::Tabs => navigation::tabs(s, t),
        DemoId::Breadcrumb => navigation::breadcrumb(s, t),
        DemoId::Pagination => navigation::pagination(s, t),
        DemoId::Steps => navigation::steps(s, t),
        DemoId::Dropdown => navigation::dropdown(s, t, layer),
        DemoId::Dialog => overlays::dialog(s, t, layer),
        DemoId::Drawer => overlays::drawer(s, t, layer),
        DemoId::Toast => overlays::toast(s, t, layer),
        DemoId::Tooltip => overlays::tooltip(t),
        DemoId::Popover => overlays::popover(s, t, layer),
        DemoId::Toolbar => data::toolbar(s, t),
        DemoId::LineChart => data::line_chart(t),
        DemoId::BarChart => data::bar_chart(t),
        DemoId::PieChart => data::pie_chart(t),
        DemoId::AnsiLog => data::ansi_log(t),
    }
}

#[cfg(test)]
mod tests {
    use crate::catalog;

    use super::*;
    use std::collections::HashSet;

    #[test]
    fn demo_ids_have_unique_keys() {
        let mut keys = HashSet::new();
        for id in DemoId::ALL {
            assert!(keys.insert(id.key()), "duplicate demo key {}", id.key());
        }
        assert_eq!(keys.len(), 40);
    }

    #[test]
    fn every_catalog_demo_points_at_the_matching_id() {
        let mut attached = 0;
        for cat in catalog::categories() {
            for meta in cat.items {
                if let Some(demo) = meta.demo {
                    assert_eq!(
                        demo.key(),
                        meta.id,
                        "demo for {} has key {}",
                        meta.name,
                        demo.key()
                    );
                    attached += 1;
                }
            }
        }
        assert_eq!(attached, 40);
    }
}
