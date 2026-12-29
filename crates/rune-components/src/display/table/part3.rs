
use super::*;

pub(super) enum BodyItem {
    Group(String, usize, bool),
    Row(TableRow),
}

pub(super) fn filter_field(t: &Theme, filter: &TableFilter<'_>, edits: Option<&FilterLensFactory>, column_key: &str) -> El {
    let c = &t.colors;
    let placeholder = filter.placeholder.clone().unwrap_or_else(|| t.labels.filter_placeholder.clone());
    let raw = text_input(filter.edit, t.typography.small)
        .key("input")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .color(c.text)
        .placeholder(placeholder.clone(), c.text_subtle)
        .caret(c.text, c.selection);
    let mut field = TextField::wrap(raw)
        .single_line()
        .label_opt(Some(fill_template(&t.labels.filter_by, &[("{title}", column_key)])))
        .placeholder_text(placeholder);
    if let Some(factory) = edits {
        field = field.with_edits(factory(column_key));
    }
    let field = field.build();
    row()
        .key(format!("filter-{column_key}"))
        .w_full()
        .h(t.field_height(ControlSize::Small))
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(t.radius.sm)
        .fill(c.surface)
        .border(1.0, c.border)
        .focus_within_ring(1.0, -1.0, c.border_focus)
        .hover_border(c.border_strong)
        .child(glyph(&rune_icons::FILTER, 12.0, c.text_subtle))
        .child(field)
}

pub(super) fn align_cell(el: El, align: TableAlign) -> El {
    match align {
        TableAlign::Start => el,
        TableAlign::Center => el.justify_center(),
        TableAlign::End => el.justify_end(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_cycles_through_ascending_descending_and_none() {
        let mut state = TableState::new();
        assert_eq!(state.sort_indicator("name"), None);
        state.toggle_sort("name");
        assert_eq!(state.sort_indicator("name"), Some(SortDirection::Ascending));
        state.toggle_sort("name");
        assert_eq!(state.sort_indicator("name"), Some(SortDirection::Descending));
        state.toggle_sort("name");
        assert_eq!(state.sort_indicator("name"), None);
        assert!(state.sort().is_none());

        // Sorting another column replaces the previous one.
        state.toggle_sort("name");
        state.toggle_sort("commits");
        assert_eq!(state.sort_indicator("name"), None);
        assert_eq!(state.sort_indicator("commits"), Some(SortDirection::Ascending));
    }

    #[test]
    fn selection_tracks_rows_and_select_all() {
        let mut state = TableState::new();
        state.toggle_row("maya");
        assert!(state.is_selected("maya"));
        assert_eq!(state.selected_count(), 1);
        state.toggle_row("maya");
        assert!(!state.is_selected("maya"));

        let keys: Vec<String> = ["maya", "tomas", "lena"].iter().map(|s| (*s).to_owned()).collect();
        state.select_all(&keys, true);
        assert_eq!(state.selected_count(), 3);
        assert_eq!(state.selected_keys().count(), 3);
        state.set_row("tomas", false);
        assert!(!state.is_selected("tomas"));
        state.clear_selection();
        assert_eq!(state.selected_count(), 0);
    }

    #[test]
    fn direction_reverses() {
        assert_eq!(SortDirection::Ascending.reversed(), SortDirection::Descending);
        assert_eq!(SortDirection::Descending.reversed(), SortDirection::Ascending);
    }

    #[test]
    fn filters_page_and_groups() {
        let mut state = TableState::new();
        state.set_filter("name", "ma");
        assert_eq!(state.filter("name"), Some("ma"));
        assert!(state.has_filters());
        state.set_filter("name", "   ");
        assert_eq!(state.filter("name"), None);
        assert!(!state.has_filters());

        state.set_page(3);
        assert_eq!(state.page(), 3);
        state.set_page_size(25);
        assert_eq!(state.page_size(), 25);
        assert_eq!(state.page(), 0);

        assert!(state.toggle_group("Design"));
        assert!(state.is_group_collapsed("Design"));
        assert!(!state.toggle_group("Design"));
        assert!(!state.is_group_collapsed("Design"));
    }

    #[test]
    fn aggregates_compute_over_text_values() {
        let values = ["12", "8", "40", ""];
        assert_eq!(TableAggregate::Count.compute(&values).as_deref(), Some("3"));
        assert_eq!(TableAggregate::Sum.compute(&values).as_deref(), Some("Σ 60"));
        assert_eq!(TableAggregate::Avg.compute(&values).as_deref(), Some("avg 20"));
        assert_eq!(TableAggregate::Min.compute(&values).as_deref(), Some("min 8"));
        assert_eq!(TableAggregate::Max.compute(&values).as_deref(), Some("max 40"));
        assert_eq!(TableAggregate::Sum.compute(&["n/a"]).as_deref(), Some("–"));
    }
}
