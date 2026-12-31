
use super::*;

/// Declarative table with sortable columns, optional filter row, grouping, pagination, footer
/// aggregates, multi-row selection and an empty state.
///
/// ```ignore
/// Table::new("members", columns, rows)
///     .state(&s.table)
///     .selectable(true)
///     .filters([TableFilter::new("name", &s.filter_name)])
///     .on_filter_edit(|s: &mut App, column| s.filter_edit(column))
///     .pagination(true)
///     .on_page(|s: &mut App, page, _: &mut Tx| s.table.set_page(page))
///     .group_by("role")
///     .on_group_toggle(|s: &mut App, group, _: &mut Tx| { s.table.toggle_group(group); })
///     .on_sort(|s: &mut App, col, _, _: &mut Tx| { s.table.toggle_sort(col); })
///     .on_select(|s: &mut App, key, on, _: &mut Tx| s.table.set_row(key, on))
///     .build(&theme)
/// ```
pub struct Table<'a> {
    pub(super) key: &'a str,
    pub(super) columns: Vec<TableColumn>,
    pub(super) rows: Vec<TableRow>,
    pub(super) state: Option<&'a TableState>,
    pub(super) selectable: bool,
    pub(super) select_all: bool,
    pub(super) empty: Option<El>,
    pub(super) filters: Vec<TableFilter<'a>>,
    pub(super) filter_edits: Option<FilterLensFactory>,
    pub(super) pagination: bool,
    pub(super) group_by: Option<String>,
    pub(super) footer: bool,
    pub(super) density: TableDensity,
    pub(super) horizontal_scroll: bool,
    pub(super) min_width: Option<f32>,
    pub(super) on_sort: Option<SortFn>,
    pub(super) on_select: Option<RowFn>,
    pub(super) on_select_all: Option<AllFn>,
    pub(super) on_page: Option<PageFn>,
    pub(super) on_group_toggle: Option<GroupFn>,
}

impl<'a> Table<'a> {
    pub fn new(key: &'a str, columns: impl IntoIterator<Item = TableColumn>, rows: impl IntoIterator<Item = TableRow>) -> Self {
        Self {
            key,
            columns: columns.into_iter().collect(),
            rows: rows.into_iter().collect(),
            state: None,
            selectable: false,
            select_all: true,
            empty: None,
            filters: Vec::new(),
            filter_edits: None,
            pagination: false,
            group_by: None,
            footer: false,
            density: TableDensity::Default,
            horizontal_scroll: true,
            min_width: None,
            on_sort: None,
            on_select: None,
            on_select_all: None,
            on_page: None,
            on_group_toggle: None,
        }
    }

    /// Table state providing sort indicators, selected rows, page and collapsed groups.
    pub fn state(mut self, state: &'a TableState) -> Self {
        self.state = Some(state);
        self
    }

    /// Adds a leading checkbox column.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Shows the header checkbox that selects or clears every row on the page (default `true` when selectable).
    pub fn select_all(mut self, select_all: bool) -> Self {
        self.select_all = select_all;
        self
    }

    /// Shown instead of the rows when there are none.
    pub fn empty(mut self, empty: El) -> Self {
        self.empty = Some(empty);
        self
    }

    /// Binds `TextEdit`s in application state as filter editors rendered in a row under the header.
    /// Rows are filtered case-insensitively by the plain text of the matching column.
    pub fn filters(mut self, filters: impl IntoIterator<Item = TableFilter<'a>>) -> Self {
        self.filters = filters.into_iter().collect();
        self
    }

    /// Binds the filter editors' `TextEdit`s in application state; `f(state, column)` returns the
    /// editor for `column`.
    pub fn on_filter_edit<S: 'static>(mut self, f: impl for<'x, 'y> Fn(&'x mut S, &'y str) -> &'x mut TextEdit + 'static) -> Self {
        let f: Rc<dyn for<'x, 'y> Fn(&'x mut S, &'y str) -> &'x mut TextEdit> = Rc::new(f);
        self.filter_edits = Some(Rc::new(move |column: &str| {
            let mut acts = EditActs::new();
            let f = f.clone();
            let column = column.to_owned();
            acts.edit(move |s: &mut S| f(s, &column));
            acts
        }));
        self
    }

    /// Slices the rows into pages of [`TableState::page_size`] and shows a pager footer.
    pub fn pagination(mut self, pagination: bool) -> Self {
        self.pagination = pagination;
        self
    }

    /// Groups consecutive rows by the plain text of `column` under collapsible headers.
    pub fn group_by(mut self, column: impl Into<String>) -> Self {
        self.group_by = Some(column.into());
        self
    }

    /// Shows the footer row (implied by any [`TableColumn::footer`] aggregate).
    pub fn footer(mut self, footer: bool) -> Self {
        self.footer = footer;
        self
    }

    /// Row density (default [`TableDensity::Default`]).
    pub fn density(mut self, density: TableDensity) -> Self {
        self.density = density;
        self
    }

    /// Enables built-in horizontal scrolling for wide tables (default `true`). When any column has
    /// a fixed [`TableColumn::width`], the table content keeps at least the computed minimum
    /// width and scrolls inside `{key}-scroll`; the scrollbar track is `{key}-scroll-scrollbar-x`.
    pub fn horizontal_scroll(mut self, enabled: bool) -> Self {
        self.horizontal_scroll = enabled;
        self
    }

    /// Explicit minimum content width for horizontal scrolling. Overrides the width derived from
    /// fixed column widths.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width.max(0.0));
        self
    }

    /// Called when a sortable header is activated, with the newly requested direction
    /// (`None` clears sorting). Defaults to mutating nothing — wire [`TableState::toggle_sort`].
    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, &str, Option<SortDirection>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_sort = Some(Rc::new(move |column: &str, current: Option<SortDirection>, acts: &mut Acts| {
            let f = f.clone();
            let column = column.to_owned();
            let next = match current {
                None => Some(SortDirection::Ascending),
                Some(SortDirection::Ascending) => Some(SortDirection::Descending),
                Some(SortDirection::Descending) => None,
            };
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &column, next, tx));
        }));
        self
    }

    /// Called when a row checkbox toggles.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |key: &str, selected: bool, acts: &mut Acts| {
            let f = f.clone();
            let key = key.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &key, selected, tx));
        }));
        self
    }

    /// Called when the header select-all checkbox toggles.
    pub fn on_select_all<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select_all = Some(Rc::new(move |selected: bool, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, selected, tx));
        }));
        self
    }

    /// Called with the requested 0-based page when a pager button is pressed.
    pub fn on_page<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_page = Some(Rc::new(move |page: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, page, tx));
        }));
        self
    }

    /// Called with the group label when its header is pressed; wire [`TableState::toggle_group`].
    pub fn on_group_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_group_toggle = Some(Rc::new(move |group: &str, acts: &mut Acts| {
            let f = f.clone();
            let group = group.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &group, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let state = self.state;
        let row_h = self.density.row_height();
        let scroll_min_width = if self.horizontal_scroll {
            self.min_width.or_else(|| {
                let fixed: f32 = self.columns.iter().filter_map(|col| col.width).sum();
                let fixed_count = self.columns.iter().filter(|col| col.width.is_some()).count();
                if fixed_count == 0 {
                    return None;
                }
                let auto_count = self.columns.len() - fixed_count;
                let columns_total = self.columns.len() + usize::from(self.selectable);
                let gaps = 12.0 * columns_total.saturating_sub(1) as f32;
                let leading = if self.selectable { 18.0 } else { 0.0 };
                Some(fixed + auto_count as f32 * 120.0 + leading + 24.0 + gaps)
            })
        } else {
            None
        };
        let selected = |key: &str| state.is_some_and(|s| s.is_selected(key));

        // ---- filter ----
        let query_for = |column: &str| -> Option<String> {
            let raw = if let Some(f) = self.filters.iter().find(|f| f.column == column) {
                f.edit.text.clone()
            } else {
                state.and_then(|s| s.filter(column)).unwrap_or("").to_owned()
            };
            let trimmed = raw.trim().to_lowercase();
            (!trimmed.is_empty()).then_some(trimmed)
        };
        let mut rows: Vec<TableRow> = self.rows;
        let active_filters: Vec<(usize, String)> = self
            .columns
            .iter()
            .enumerate()
            .filter_map(|(i, col)| query_for(&col.key).map(|q| (i, q)))
            .collect();
        if !active_filters.is_empty() {
            rows.retain(|r| {
                active_filters.iter().all(|(i, q)| {
                    r.cells.get(*i).and_then(|c| c.as_text()).is_some_and(|v| v.to_lowercase().contains(q))
                })
            });
        }
        let filtered_total = rows.len();
        let filter_signature = active_filters
            .iter()
            .map(|(i, q)| format!("{}={q}", self.columns[*i].key))
            .collect::<Vec<_>>()
            .join("&");
        if let Some(s) = state {
            s.sync_filter_signature(&filter_signature);
        }

        let group_index = self.group_by.as_deref().and_then(|key| self.columns.iter().position(|c| c.key == key));
        let group_totals: HashMap<String, usize> = if let Some(gi) = group_index {
            let mut totals: HashMap<String, usize> = HashMap::new();
            for row in &rows {
                let label = row
                    .cells
                    .get(gi)
                    .and_then(|c| c.as_text())
                    .map(str::to_owned)
                    .unwrap_or_else(|| t.labels.no_data.clone());
                *totals.entry(label).or_insert(0) += 1;
            }
            totals
        } else {
            HashMap::new()
        };

        // ---- footer aggregates over filtered rows ----
        let has_aggregate = self.columns.iter().any(|c| c.aggregate != TableAggregate::None);
        let footer_cells: Vec<Option<String>> = if self.footer || has_aggregate {
            self.columns
                .iter()
                .enumerate()
                .map(|(i, col)| {
                    let values: Vec<&str> = rows.iter().filter_map(|r| r.cells.get(i).and_then(|c| c.as_text())).collect();
                    col.aggregate.compute(&values)
                })
                .collect()
        } else {
            Vec::new()
        };
        let show_footer = self.footer || footer_cells.iter().any(Option::is_some);

        // ---- pagination ----
        let page_size = state.map(|s| s.page_size()).unwrap_or(10).max(1);
        let page_count = if self.pagination { filtered_total.div_ceil(page_size).max(1) } else { 1 };
        let page = state.map(|s| s.page()).unwrap_or(0).min(page_count.saturating_sub(1));
        let page_rows: Vec<TableRow> = if self.pagination {
            rows.into_iter().skip(page * page_size).take(page_size).collect()
        } else {
            rows
        };

        let all_keys: Vec<String> = page_rows.iter().map(|r| r.key.clone()).collect();
        let selected_count = all_keys.iter().filter(|k| selected(k)).count();
        let all_selected = !all_keys.is_empty() && selected_count == all_keys.len();
        let partial = selected_count > 0 && selected_count < all_keys.len();

        let mut header = row()
            .key("head")
            .role("row")
            .w_full()
            .h(40.0)
            .px(12.0)
            .gap(12.0)
            .items_center()
            .fill(c.surface_sunken)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        if self.selectable && self.select_all {
            let mut acts = Acts::new();
            if let Some(all) = &self.on_select_all {
                all(!all_selected, &mut acts);
            }
            header = header.child(
                Checkbox::new(all_selected)
                    .indeterminate(partial)
                    .label(t.labels.select_all.clone())
                    .hide_label()
                    .with_acts(acts)
                    .build(t)
                    .key(format!("{}-select-all", self.key)),
            );
        } else if self.selectable {
            header = header.child(el().size(18.0, 18.0));
        }

        for column in &self.columns {
            let mut cell = el().role("columnheader").items_center();
            cell = match column.width {
                Some(w) => cell.w(w),
                None => cell.grow(1.0).min_w(0.0),
            };
            let mut label_row = row().gap(4.0).items_center().w_full();
            label_row = label_row.child(
                text(column.title.clone())
                    .font(t.typography.small_strong)
                    .color(c.text_muted)
                    .truncate()
                    .selectable(true),
            );
            let indicator = state.and_then(|s| s.sort_indicator(&column.key));
            if column.sortable {
                cell = cell.sorted(indicator.map(|d| d == SortDirection::Ascending));
                let (icon_static, tint) = match indicator {
                    Some(SortDirection::Ascending) => (&rune_icons::SORT_ASC, c.text_accent),
                    Some(SortDirection::Descending) => (&rune_icons::SORT_DESC, c.text_accent),
                    None => (&rune_icons::SORT, c.text_subtle),
                };
                label_row = label_row.child(glyph(icon_static, 13.0, tint));
                let mut acts = Acts::new();
                if let Some(sort) = &self.on_sort {
                    sort(&column.key, indicator, &mut acts);
                }
                let button = HeadlessButton::new(label_row)
                    .label(fill_template(&t.labels.sort_by, &[("{title}", &column.title)]))
                    .with_acts(acts)
                    .build()
                    .key(format!("{}-sort-{}", self.key, column.key));
                cell = cell.child(t.focus(button));
            } else {
                cell = cell.child(label_row);
            }
            header = header.child(align_cell(cell, column.align));
        }

        // ---- filter row ----
        let has_state_filter = self
            .columns
            .iter()
            .any(|c| c.filterable && state.and_then(|s| s.filter(&c.key)).is_some());
        let filter_row = if self.filters.is_empty() && !has_state_filter {
            None
        } else {
            let mut fr = row()
                .key("filters")
                .role("row")
                .w_full()
                .px(12.0)
                .py(8.0)
                .gap(12.0)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
            if self.selectable {
                fr = fr.child(el().size(18.0, 18.0));
            }
            for column in &self.columns {
                let mut cell = el().role("gridcell").items_center();
                cell = match column.width {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if let Some(filter) = self.filters.iter().find(|f| f.column == column.key) {
                    cell = cell.child(filter_field(t, filter, self.filter_edits.as_ref(), &column.key));
                } else if column.filterable && let Some(value) = state.and_then(|s| s.filter(&column.key)) {
                    cell = cell.child(
                        row()
                            .key(format!("filter-display-{}", column.key))
                            .w_full()
                            .h(t.field_height(ControlSize::Small))
                            .px(8.0)
                            .gap(6.0)
                            .items_center()
                            .radius(t.radius.sm)
                            .fill(c.surface_sunken)
                            .border(1.0, c.border_subtle)
                            .label(fill_template(&t.labels.filter_by, &[("{title}", &column.title)]))
                            .a11y_value(value.to_owned())
                            .child(glyph(&rune_icons::FILTER, 12.0, c.text_subtle))
                            .child(text(value.to_owned()).font(t.typography.small).color(c.text).grow(1.0).truncate()),
                    );
                }
                fr = fr.child(align_cell(cell, column.align));
            }
            Some(fr)
        };

        // ---- body ----
        let mut body = col().key("body").role("rowgroup").w_full();
        if page_rows.is_empty() {
            let empty = self.empty.unwrap_or_else(|| Empty::new().compact(true).build(t));
            body = body.child(empty);
        }

        let items: Vec<BodyItem> = if let Some(gi) = group_index {
            let mut grouped: Vec<(String, Vec<TableRow>)> = Vec::new();
            for row in page_rows {
                let label = row
                    .cells
                    .get(gi)
                    .and_then(|c| c.as_text())
                    .map(str::to_owned)
                    .unwrap_or_else(|| t.labels.no_data.clone());
                match grouped.last_mut() {
                    Some((current, rows)) if *current == label => rows.push(row),
                    _ => grouped.push((label, vec![row])),
                }
            }
            let mut items = Vec::new();
            for (label, rows) in grouped {
                let collapsed = state.is_some_and(|s| s.is_group_collapsed(&label));
                let count = group_totals.get(&label).copied().unwrap_or(rows.len());
                items.push(BodyItem::Group(label, count, collapsed));
                if !collapsed {
                    items.extend(rows.into_iter().map(BodyItem::Row));
                }
            }
            items
        } else {
            page_rows.into_iter().map(BodyItem::Row).collect()
        };

        let item_count = items.len();
        for (index, item) in items.into_iter().enumerate() {
            match item {
                BodyItem::Group(label, count, collapsed) => {
                    let mut head = row()
                        .key(format!("{}-group-{}", self.key, key_slug(&label)))
                        .w_full()
                        .h(36.0)
                        .px(12.0)
                        .gap(8.0)
                        .items_center()
                        .fill(c.surface_sunken)
                        .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
                    let chevron_icon: &'static rune::Icon = if collapsed { &rune_icons::CHEVRON_RIGHT } else { &rune_icons::CHEVRON_DOWN };
                    head = head
                        .child(glyph(chevron_icon, 13.0, c.text_muted))
                        .child(text(label.clone()).font(t.typography.small_strong).color(c.text))
                        .child(text(count.to_string()).font(t.typography.caption).color(c.text_subtle));
                    if let Some(toggle) = &self.on_group_toggle {
                        let mut acts = Acts::new();
                        toggle(&label, &mut acts);
                        let head_el = acts.apply(
                            head.role("button").label(fill_template(&t.labels.toggle_group, &[("{label}", &label)])).focusable(true).press_on_return(),
                            true,
                        );
                        body = body.child(t.focus(head_el));
                    } else {
                        body = body.child(head);
                    }
                }
                BodyItem::Row(table_row) => {
                    let is_selected = selected(&table_row.key);
                    let mut row_el = row()
                        .key(format!("{}-row-{}", self.key, table_row.key))
                        .role("row")
                        .a11y_selected(self.selectable && is_selected)
                        .w_full()
                        .min_h(row_h)
                        .px(12.0)
                        .gap(12.0)
                        .items_center()
                        .fill(if is_selected && self.selectable { c.accent_soft } else { rune::Color::TRANSPARENT });
                    if index + 1 < item_count {
                        row_el = row_el.border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
                    }
                    if !(is_selected && self.selectable) {
                        row_el = row_el.hover_fill(c.surface_hover).press_fill(c.surface_active);
                    }
                    row_el = hover_motion(row_el);
                    if self.selectable {
                        let mut acts = Acts::new();
                        if let Some(select) = &self.on_select {
                            select(&table_row.key, !is_selected, &mut acts);
                        }
                    row_el = row_el.child(
                        Checkbox::new(is_selected)
                            .label(fill_template(&t.labels.select_row, &[("{key}", &table_row.key)]))
                                .hide_label()
                                .with_acts(acts)
                                .build(t)
                                .key(format!("select-{}", table_row.key)),
                        );
                    }
                    for (column, cell_content) in self.columns.iter().zip(table_row.cells) {
                        let mut cell = el().role("gridcell").focusable(true).items_center();
                        cell = match column.width {
                            Some(w) => cell.w(w),
                            None => cell.grow(1.0).min_w(0.0),
                        };
                        cell = match cell_content {
                            TableCell::Text(value) => cell
                                .label(value.clone())
                                .child(text(value).font(t.typography.ui).color(c.text).truncate().selectable(true)),
                            TableCell::El(content) => cell.child(content),
                        };
                        row_el = row_el.child(align_cell(cell, column.align));
                    }
                    body = body.child(row_el);
                }
            }
        }

        // ---- table grid (header, filter row, body, footer) ----
        // 表格里的可选中文字同属一组：拖拽可跨单元格/跨行选择，复制时按行用制表符、行间用换行拼接。
        let mut grid = col()
            .key(format!("{}-grid", self.key))
            .w_full()
            .selection_group(true)
            .child(header);
        if let Some(fr) = filter_row {
            grid = grid.child(fr);
        }
        grid = grid.child(body);

        if show_footer {
            let mut foot = row()
                .key("footer")
                .w_full()
                .h(36.0)
                .px(12.0)
                .gap(12.0)
                .items_center()
                .fill(c.surface_sunken)
                .border_sides([1.0, 0.0, 0.0, 0.0], c.border_subtle);
            if self.selectable {
                foot = foot.child(el().size(18.0, 18.0));
            }
            for (i, column) in self.columns.iter().enumerate() {
                let mut cell = el().items_center();
                cell = match column.width {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if let Some(Some(value)) = footer_cells.get(i) {
                    cell = cell.child(
                        text(value.clone())
                            .font(t.typography.small_strong)
                            .color(c.text_muted)
                            .truncate()
                            .selectable(true),
                    );
                }
                foot = foot.child(align_cell(cell, column.align));
            }
            grid = grid.child(foot);
        }

        let mut table_col = col()
            .key(self.key)
            .role("grid")
            .focus_group()
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg);
        table_col = match scroll_min_width {
            Some(min_w) => table_col.child(
                crate::primitives::ScrollArea::horizontal()
                    .key(format!("{}-scroll", self.key))
                    .child(col().min_w(min_w).grow(1.0).child(grid))
                    .build(t)
                    .w_full(),
            ),
            None => table_col.child(grid),
        };

        if self.pagination {
            let start = if filtered_total == 0 { 0 } else { page * page_size + 1 };
            let end = ((page + 1) * page_size).min(filtered_total);
            let mut pager = row()
                .key("pagination")
                .w_full()
                .h(44.0)
                .px(12.0)
                .gap(8.0)
                .items_center()
                .border_sides([1.0, 0.0, 0.0, 0.0], c.border_subtle);
            pager = pager
                .child(
                    text(format!("{start}–{end} {} {filtered_total}", t.labels.of))
                        .font(t.typography.small)
                        .color(c.text_muted)
                        .key("range"),
                )
                .child(el().grow(1.0));
            let prev_disabled = page == 0;
            let next_disabled = page + 1 >= page_count;
            let mut prev_acts = Acts::new();
            if let Some(on_page) = &self.on_page {
                on_page(page.saturating_sub(1), &mut prev_acts);
            }
            let prev = IconButton::new(&rune_icons::CHEVRON_LEFT)
                .label(t.labels.previous.clone())
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(prev_disabled)
                .with_acts(prev_acts)
                .build(t)
                .key(format!("{}-page-prev", self.key));
            let mut next_acts = Acts::new();
            if let Some(on_page) = &self.on_page {
                on_page((page + 1).min(page_count - 1), &mut next_acts);
            }
            let next = IconButton::new(&rune_icons::CHEVRON_RIGHT)
                .label(t.labels.next.clone())
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(next_disabled)
                .with_acts(next_acts)
                .build(t)
                .key(format!("{}-page-next", self.key));
            pager = pager
                .child(prev)
                .child(
                    text(format!("{} {} {} {}", t.labels.page, page + 1, t.labels.of, page_count))
                        .key("page-of")
                        .font(t.typography.small)
                        .color(c.text_muted),
                )
                .child(next);
            table_col = table_col.child(pager);
        }

        table_col
    }
}
