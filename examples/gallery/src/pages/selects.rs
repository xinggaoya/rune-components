//! Selects page: single select, multi-select and combobox.

use rune::{El, Tx, col, el, row, text};
use rune_components::{Button, ButtonVariant, Combobox, MultiSelect, Popselect, Select, SelectOption, Theme};
use rune_tokens::ControlSize;

use crate::state::State;
use crate::ui::{columns, page, panel};

const ROLES: [(&str, &str); 8] = [
    ("design", "Design"),
    ("engineering", "Engineering"),
    ("product", "Product"),
    ("marketing", "Marketing"),
    ("sales", "Sales"),
    ("support", "Support"),
    ("finance", "Finance"),
    ("legal", "Legal"),
];

const LANGS: [(&str, &str); 6] = [
    ("rust", "Rust"),
    ("ts", "TypeScript"),
    ("go", "Go"),
    ("python", "Python"),
    ("elixir", "Elixir"),
    ("zig", "Zig"),
];

const CITIES: [(&str, &str); 6] = [
    ("berlin", "Berlin"),
    ("lisbon", "Lisbon"),
    ("london", "London"),
    ("tokyo", "Tokyo"),
    ("toronto", "Toronto"),
    ("new-york", "New York"),
];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    page(
        t,
        "Selects",
        "Searchable single select, multi-select with clear, and an editable combobox.",
        vec![
            columns(select_demo(s, t, layer), multi_select_demo(s, t, layer)),
            columns(state_demo(t, layer), combobox_demo(s, t, layer)),
            panel(t, "Popselect", vec![popselect_demo(s, t, layer)]),
        ],
    )
}

fn popselect_demo(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let x = &s.extra;
    let options = [("newest", "Newest first"), ("oldest", "Oldest first"), ("popular", "Most popular")];
    let current = options
        .iter()
        .find(|(value, _)| *value == x.popselect_value.as_str())
        .map(|(_, label)| *label)
        .unwrap_or("Newest first");
    let trigger = Button::new(current)
        .variant(ButtonVariant::Secondary)
        .on_press(|s: &mut State| s.extra.popselect_open = !s.extra.popselect_open)
        .build(t)
        .key("popselect-trigger");
    let trigger = Popselect::new("sort-popselect", options.iter().map(|(value, label)| SelectOption::new(*value, *label)))
        .selected(x.popselect_value.as_str())
        .trigger(trigger)
        .open(x.popselect_open)
        .width(220.0)
        .on_select(|s: &mut State, value, _| {
            s.extra.popselect_value = value.to_owned();
            s.extra.popselect_open = false;
        })
        .on_close(|s: &mut State| s.extra.popselect_open = false)
        .build(t, layer);
    col()
        .w_full()
        .gap(8.0)
        .items_start()
        .child(trigger)
        .child(
            text(format!("Sort: {}", x.popselect_value))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("popselect-value"),
        )
}

fn select_demo(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let select = Select::new(
        "role-select",
        ROLES.iter().map(|(value, label)| SelectOption::new(*value, *label).description(format!("{label} team"))),
    )
    .label("Role")
    .placeholder("Choose a role")
    .selected(Some(s.role.as_str()))
    .open(s.role_open)
    .searchable(&s.select_search)
    .popup_width(260.0)
    .on_search_edit(|s: &mut State| &mut s.select_search)
    .on_toggle(|s: &mut State| s.role_open = !s.role_open)
    .on_close(|s: &mut State| s.role_open = false)
    .clearable(true)
    .on_clear(|s: &mut State| {
        s.role.clear();
        s.role_open = false;
        s.select_search.clear();
    })
    .on_choose(|s: &mut State, value, _: &mut Tx| {
        s.role = value.to_owned();
        s.role_open = false;
        s.select_search.clear();
    })
    .build(t, layer);

    let selected_label = ROLES.iter().find(|(v, _)| *v == s.role).map(|(_, l)| *l).unwrap_or("—");
    col().grow(1.0).child(panel(
        t,
        "Select",
        vec![
            select,
            text(format!("Selected: {selected_label}"))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("role-value"),
        ],
    ))
}

fn multi_select_demo(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let select = MultiSelect::new(
        "lang-select",
        LANGS.iter().map(|(value, label)| SelectOption::new(*value, *label)),
        &s.tags_selected,
    )
    .label("Languages")
    .placeholder("Pick languages")
    .open(s.tags_open)
    .searchable(&s.multi_search)
    .clearable()
    .popup_width(260.0)
    .on_search_edit(|s: &mut State| &mut s.multi_search)
    .on_toggle(|s: &mut State| s.tags_open = !s.tags_open)
    .on_close(|s: &mut State| s.tags_open = false)
    .on_change(|s: &mut State, value, selected, _: &mut Tx| {
        if selected {
            if !s.tags_selected.iter().any(|v| v == value) {
                s.tags_selected.push(value.to_owned());
            }
        } else {
            s.tags_selected.retain(|v| v != value);
        }
    })
    .on_clear(|s: &mut State| s.tags_selected.clear())
    .build(t, layer);

    col().grow(1.0).child(panel(
        t,
        "MultiSelect",
        vec![
            select,
            text(format!(
                "Selected: {}",
                if s.tags_selected.is_empty() {
                    "none".to_owned()
                } else {
                    s.tags_selected
                        .iter()
                        .map(|v| LANGS.iter().find(|(value, _)| value == v).map(|(_, label)| *label).unwrap_or(v.as_str()))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            ))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("langs-value"),
        ],
    ))
}

fn state_demo(t: &Theme, layer: &mut Vec<El>) -> El {
    let options = || ROLES.iter().map(|(value, label)| SelectOption::new(*value, *label));
    let small = Select::new("size-small", options())
        .label("Small")
        .size(ControlSize::Small)
        .selected(Some("design"))
        .build(t, layer);
    let large = Select::new("size-large", options())
        .label("Large")
        .size(ControlSize::Large)
        .selected(Some("engineering"))
        .build(t, layer);
    let loading = Select::new("loading-select", options())
        .label("Loading")
        .loading(true)
        .selected(Some("product"))
        .build(t, layer);
    col().grow(1.0).child(panel(
        t,
        "Sizes & states",
        vec![
            row()
                .key("size-row")
                .w_full()
                .gap(8.0)
                .items_end()
                .child(el().grow(1.0).min_w(0.0).child(small))
                .child(el().grow(1.0).min_w(0.0).child(large)),
            loading,
        ],
    ))
}

fn combobox_demo(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let combo = Combobox::new(
        "city-combo",
        &s.city_edit,
        CITIES.iter().map(|(value, label)| SelectOption::new(*value, *label)),
    )
    .label("City")
    .placeholder("Type to filter cities…")
    .selected(Some(s.city.as_str()))
    .open(s.city_open)
    .on_edit(|s: &mut State| &mut s.city_edit)
    .on_change(|s: &mut State, _: &mut Tx| s.city_open = true)
    .on_toggle(|s: &mut State| s.city_open = !s.city_open)
    .on_close(|s: &mut State| s.city_open = false)
    .on_choose(|s: &mut State, value, _: &mut Tx| {
        s.city = value.to_owned();
        let label = CITIES.iter().find(|(v, _)| *v == value).map(|(_, l)| *l).unwrap_or(value);
        s.city_edit.replace_text(label);
        s.city_open = false;
    })
    .build(t, layer);

    let city_label = CITIES.iter().find(|(v, _)| *v == s.city).map(|(_, l)| *l).unwrap_or("—");
    col().grow(1.0).child(panel(
        t,
        "Combobox",
        vec![
            combo,
            text(format!("Chosen city: {city_label}"))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("city-value"),
        ],
    ))
}


