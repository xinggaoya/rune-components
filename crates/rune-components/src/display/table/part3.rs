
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

    #[test]
    fn table_text_is_selectable_and_copies_as_rows_and_cells() {
        use crate::Badge;
        use rune::{Cx, Env, Runtime};

        struct TableCase;

        fn table_view(_: &TableCase, _: &mut Cx<TableCase>) -> El {
            let t = Theme::dark();
            let columns = vec![
                TableColumn::new("name", "姓名").width(110.0),
                TableColumn::new("id", "身份证号码").width(190.0),
                TableColumn::new("kind", "险种").width(90.0),
            ];
            let rows = vec![
                TableRow::new(
                    "a",
                    vec![
                        TableCell::text("张三"),
                        TableCell::text("45042319961108062X"),
                        TableCell::el(Badge::new("养老").build(&t)),
                    ],
                ),
                TableRow::new(
                    "b",
                    vec![
                        TableCell::text("李四"),
                        TableCell::text("450423199503124418"),
                        TableCell::el(Badge::new("失业").build(&t)),
                    ],
                ),
            ];
            col().key("root").w_full().h_full().padding(16.0).child(Table::new("sel", columns, rows).build(&t))
        }

        let mut rt = Runtime::new(TableCase, table_view, (800.0, 400.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.update(|_, tx| tx.select_all_text("sel-grid"));
        rt.frame(1.0 / 60.0);
        assert_eq!(
            rt.selected_text().as_deref(),
            Some("姓名\t身份证号码\t险种\n张三\t45042319961108062X\t养老\n李四\t450423199503124418\t失业"),
            "表头、文本单元与徽章文字应可整体选中，并按单元格制表符 / 行换行复制"
        );
    }

    #[test]
    fn wide_tables_scroll_horizontally_inside_their_card() {
        use rune::{Cx, Env, Runtime};

        struct TableCase {
            columns: usize,
            width: f32,
            scroll: bool,
        }

        fn table_view(case: &TableCase, _: &mut Cx<TableCase>) -> El {
            let t = Theme::dark();
            let columns: Vec<TableColumn> = (0..case.columns)
                .map(|i| TableColumn::new(format!("c{i}"), format!("Column {i}")).width(case.width))
                .collect();
            let cells: Vec<String> = (0..case.columns).map(|i| format!("r1c{i}")).collect();
            let table = Table::new("wide", columns, [TableRow::new("r1", cells)])
                .horizontal_scroll(case.scroll)
                .build(&t);
            col().key("root").w_full().h_full().padding(16.0).child(table)
        }

        // Wide fixed-column table inside a 600 pt viewport: content keeps its min width and scrolls.
        let mut rt = Runtime::new(TableCase { columns: 10, width: 120.0, scroll: true }, table_view, (600.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let grid = rt.presented("wide-grid").expect("grid content").0;
        let viewport = rt.presented("wide-scroll").expect("scroll viewport").0;
        assert!(grid[2] >= 1300.0, "grid keeps computed min width: {grid:?}");
        assert!(viewport[2] <= 600.0, "viewport stays within the window: {viewport:?}");
        assert!(grid[2] > viewport[2], "content overflows the viewport: {grid:?} vs {viewport:?}");
        let (_, opacity) = rt.presented("wide-scroll-scrollbar-x").expect("horizontal scrollbar track");
        assert!(opacity > 0.9, "horizontal scrollbar shows on overflow: {opacity}");
        assert!(rt.presented("wide-row-r1").is_some(), "rows render inside the scroll wrapper");

        // Narrow fixed-column table fits: the scrollbar stays hidden and the grid fills the
        // viewport instead of collapsing to its min width (roster-style wide windows).
        let mut rt = Runtime::new(TableCase { columns: 2, width: 80.0, scroll: true }, table_view, (600.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let grid = rt.presented("wide-grid").expect("grid content").0;
        let viewport = rt.presented("wide-scroll").expect("scroll viewport").0;
        assert!(
            (grid[2] - viewport[2]).abs() <= 1.0,
            "narrow grid fills the viewport instead of staying at min width: {grid:?} vs {viewport:?}"
        );
        let (_, hidden) = rt.presented("wide-scroll-scrollbar-x").expect("horizontal scrollbar track");
        assert!(hidden < 0.01, "no bar while the table fits: {hidden}");

        // Opting out keeps the legacy clipped table without a scroll viewport.
        let mut rt = Runtime::new(TableCase { columns: 10, width: 120.0, scroll: false }, table_view, (600.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        assert!(rt.presented("wide-scroll").is_none(), "horizontal_scroll(false) renders the plain table");
        assert!(rt.presented("wide-grid").is_some());
    }
}
