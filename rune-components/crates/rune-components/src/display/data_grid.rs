//! Data grid: typed columns with a client-side filter → sort → aggregate → paginate pipeline.

use std::collections::HashSet;
use std::rc::Rc;

use rune::{Color, El, TextEdit, Tx, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::choice::Checkbox;
use crate::display::empty::Empty;
use crate::display::table::{SortDirection, TableAggregate, TableAlign, TableSort};
use crate::style::{glyph, key_slug};

/// Typed column of a [`DataGrid`].
pub struct DataGridColumn<T> {
    key: String,
    title: String,
    width: Option<f32>,
    align: TableAlign,
    sortable: bool,
    hidden: bool,
    value: Rc<dyn Fn(&T) -> String>,
    cell: Option<Rc<dyn Fn(&T) -> El>>,
    aggregate: TableAggregate,
}

impl<T: 'static> DataGridColumn<T> {
    /// `value` extracts the plain-text value used for filtering, sorting and aggregates.
    pub fn new(key: impl Into<String>, title: impl Into<String>, value: impl Fn(&T) -> String + 'static) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: None,
            align: TableAlign::Start,
            sortable: true,
            hidden: false,
            value: Rc::new(value),
            cell: None,
            aggregate: TableAggregate::None,
        }
    }

    /// Fixed column width in points; unset columns share the remaining width equally.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Starts hidden (the app can still toggle it through [`DataGridState::toggle_column`]).
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Custom cell renderer (defaults to the plain `value` text).
    pub fn cell(mut self, f: impl Fn(&T) -> El + 'static) -> Self {
        self.cell = Some(Rc::new(f));
        self
    }

    /// Aggregation shown in the footer row over the filtered rows.
    pub fn footer(mut self, aggregate: TableAggregate) -> Self {
        self.aggregate = aggregate;
        self
    }

    pub fn column_key(&self) -> &str {
        &self.key
    }
}

/// Row selection mode of a [`DataGrid`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataGridSelection {
    #[default]
    None,
    Multi,
}

/// Application-owned state of a [`DataGrid`]: sort, page, selection and hidden columns.
#[derive(Clone, Debug)]
pub struct DataGridState {
    sort: Option<TableSort>,
    page: usize,
    page_size: usize,
    selected: HashSet<String>,
    hidden_columns: HashSet<String>,
}

impl Default for DataGridState {
    fn default() -> Self {
        Self { sort: None, page: 0, page_size: 8, selected: HashSet::new(), hidden_columns: HashSet::new() }
    }
}

impl DataGridState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sort(&self) -> Option<&TableSort> {
        self.sort.as_ref()
    }

    pub fn sort_indicator(&self, column: &str) -> Option<SortDirection> {
        self.sort.as_ref().filter(|s| s.column == column).map(|s| s.direction)
    }

    /// Cycles `None → Ascending → Descending → None` for `column`.
    pub fn toggle_sort(&mut self, column: &str) -> Option<TableSort> {
        let next = match &self.sort {
            Some(sort) if sort.column == column => match sort.direction {
                SortDirection::Ascending => Some(TableSort { column: column.to_owned(), direction: SortDirection::Descending }),
                SortDirection::Descending => None,
            },
            _ => Some(TableSort { column: column.to_owned(), direction: SortDirection::Ascending }),
        };
        self.sort = next.clone();
        self.page = 0;
        next
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn set_page(&mut self, page: usize) {
        self.page = page;
    }

    /// Rows per page (default 8; `0` shows every row on one page).
    pub fn page_size(&self) -> usize {
        self.page_size
    }

    pub fn set_page_size(&mut self, size: usize) {
        self.page_size = size;
        self.page = 0;
    }

    pub fn is_selected(&self, key: &str) -> bool {
        self.selected.contains(key)
    }

    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    pub fn toggle_row(&mut self, key: &str) {
        if !self.selected.remove(key) {
            self.selected.insert(key.to_owned());
        }
    }

    pub fn set_row(&mut self, key: &str, selected: bool) {
        if selected {
            self.selected.insert(key.to_owned());
        } else {
            self.selected.remove(key);
        }
    }

    pub fn select_all(&mut self, keys: &[String], selected: bool) {
        for key in keys {
            self.set_row(key, selected);
        }
    }

    pub fn toggle_column(&mut self, column: &str) {
        if !self.hidden_columns.remove(column) {
            self.hidden_columns.insert(column.to_owned());
        }
    }

    pub fn is_column_hidden(&self, column: &str) -> bool {
        self.hidden_columns.contains(column)
    }
}

type SortFn = Rc<dyn Fn(&str, Option<SortDirection>) -> rune::TxHandler>;
type RowFn = Rc<dyn Fn(&str, bool, &mut Acts)>;
type AllFn = Rc<dyn Fn(bool, &mut Acts)>;
type PageFn = Rc<dyn Fn(usize, &mut Acts)>;

/// Typed data table with quick search, sortable columns, footer aggregates, pagination and
/// multi-row selection, all computed client-side from the rows passed to [`DataGrid::new`].
///
/// ```ignore
/// DataGrid::new("tasks", &s.grid, &s.tasks)
///     .columns([
///         DataGridColumn::new("title", "Title", |t: &Task| t.title.clone()).width(260.0),
///         DataGridColumn::new("hours", "Hours", |t: &Task| t.hours.to_string()).align(TableAlign::End).footer(TableAggregate::Sum),
///     ])
///     .row_key(|t: &Task| t.id.clone())
///     .search(&s.grid_search)
///     .selection(DataGridSelection::Multi)
///     .on_state(|s: &mut App| &mut s.grid)
///     .on_search_edit(|s: &mut App| &mut s.grid_search)
///     .build(&theme)
/// ```
pub struct DataGrid<'a, T: 'static> {
    key: &'a str,
    state: &'a DataGridState,
    rows: &'a [T],
    columns: Vec<DataGridColumn<T>>,
    row_key: Option<Rc<dyn Fn(&T) -> String>>,
    search: Option<&'a TextEdit>,
    search_edits: Option<Rc<dyn Fn() -> EditActs>>,
    selection: DataGridSelection,
    density: f32,
    empty: Option<El>,
    on_sort: Option<SortFn>,
    on_select: Option<RowFn>,
    on_select_all: Option<AllFn>,
    on_page: Option<PageFn>,
}

impl<'a, T: 'static> DataGrid<'a, T> {
    pub fn new(key: &'a str, state: &'a DataGridState, rows: &'a [T]) -> Self {
        Self {
            key,
            state,
            rows,
            columns: Vec::new(),
            row_key: None,
            search: None,
            search_edits: None,
            selection: DataGridSelection::None,
            density: 44.0,
            empty: None,
            on_sort: None,
            on_select: None,
            on_select_all: None,
            on_page: None,
        }
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = DataGridColumn<T>>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    pub fn column(mut self, column: DataGridColumn<T>) -> Self {
        self.columns.push(column);
        self
    }

    /// Stable row id used for selection keys and test keys.
    pub fn row_key(mut self, f: impl Fn(&T) -> String + 'static) -> Self {
        self.row_key = Some(Rc::new(f));
        self
    }

    /// Binds a quick-search editor shown above the grid; every visible column is matched.
    pub fn search(mut self, edit: &'a TextEdit) -> Self {
        self.search = Some(edit);
        self
    }

    /// Binds the quick-search editor to `TextEdit` state (so typing updates it).
    pub fn on_search_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        self.search_edits = Some(Rc::new(move || {
            let mut acts = EditActs::new();
            let lens = lens.clone();
            acts.edit(move |s: &mut S| lens(s));
            acts
        }));
        self
    }

    pub fn selection(mut self, selection: DataGridSelection) -> Self {
        self.selection = selection;
        self
    }

    /// Row height in points (default 44).
    pub fn density(mut self, height: f32) -> Self {
        self.density = height.clamp(28.0, 72.0);
        self
    }

    pub fn empty(mut self, empty: El) -> Self {
        self.empty = Some(empty);
        self
    }

    /// Called with the column key and the next sort direction when a header is pressed
    /// (wire `state.toggle_sort(column)`).
    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, &str, Option<SortDirection>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_sort = Some(Rc::new(move |column: &str, next: Option<SortDirection>| {
            let f = f.clone();
            let column = column.to_owned();
            rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &column, next, tx))
        }));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |key: &str, selected: bool, acts: &mut Acts| {
            let f = f.clone();
            let key = key.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &key, selected, tx));
        }));
        self
    }

    pub fn on_select_all<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select_all = Some(Rc::new(move |selected: bool, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, selected, tx));
        }));
        self
    }

    pub fn on_page<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_page = Some(Rc::new(move |page: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, page, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let state = self.state;
        let query = self.search.map(|e| e.text.trim().to_lowercase()).unwrap_or_default();
        let visible: Vec<(usize, &DataGridColumn<T>)> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, col)| !col.hidden && !state.is_column_hidden(&col.key))
            .collect();
        let key_of = |row: &T| self.row_key.as_ref().map(|f| f(row)).unwrap_or_default();

        // ---- pipeline: filter ----
        let mut indices: Vec<usize> = (0..self.rows.len())
            .filter(|i| {
                if query.is_empty() {
                    return true;
                }
                visible.iter().any(|(_, col)| (col.value)(&self.rows[*i]).to_lowercase().contains(&query))
            })
            .collect();
        // ---- sort ----
        if let Some(sort) = &state.sort {
            if let Some((_, col)) = visible.iter().find(|(_, c)| c.key == sort.column) {
                indices.sort_by(|a, b| {
                    let va = (col.value)(&self.rows[*a]);
                    let vb = (col.value)(&self.rows[*b]);
                    let ord = match (va.trim().parse::<f64>(), vb.trim().parse::<f64>()) {
                        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                        _ => va.to_lowercase().cmp(&vb.to_lowercase()),
                    };
                    if sort.direction == SortDirection::Descending { ord.reverse() } else { ord }
                });
            }
        }
        let filtered_total = indices.len();
        // ---- aggregates over filtered rows ----
        let mut footer_values: Vec<Option<String>> = vec![None; visible.len()];
        for (slot, (_, col)) in visible.iter().enumerate() {
            if col.aggregate == TableAggregate::None {
                continue;
            }
            let values: Vec<String> = indices.iter().map(|i| (col.value)(&self.rows[*i])).collect();
            let refs: Vec<&str> = values.iter().map(String::as_str).collect();
            footer_values[slot] = aggregate_value(col.aggregate, &refs);
        }
        let show_footer = footer_values.iter().any(Option::is_some);
        // ---- paginate ----
        let page_size = state.page_size();
        let page_count = if page_size == 0 { 1 } else { filtered_total.div_ceil(page_size).max(1) };
        let page = state.page().min(page_count.saturating_sub(1));
        let page_indices: Vec<usize> = if page_size == 0 {
            indices.clone()
        } else {
            indices.iter().skip(page * page_size).take(page_size).cloned().collect()
        };

        // ---- search bar ----
        let mut root = col().key(self.key).w_full().gap(10.0);
        if let (Some(edit), ) = (self.search,) {
            let placeholder = t.labels.search_placeholder.clone();
            let raw = text_input(edit, t.typography.small)
                .key("input")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .color(c.text)
                .placeholder(placeholder.clone(), c.text_subtle)
                .caret(c.text, c.selection);
            let mut field = TextField::wrap(raw)
                .single_line()
                .label_opt(Some(t.labels.search.clone()))
                .placeholder_text(placeholder);
            if let Some(factory) = &self.search_edits {
                field = field.with_edits(factory());
            }
            let search_row = row()
                .key(format!("{}-search", self.key))
                .w_full()
                .max_w(320.0)
                .h(t.field_height(ControlSize::Small))
                .px(8.0)
                .gap(6.0)
                .items_center()
                .radius(t.radius.sm)
                .fill(c.surface)
                .border(1.0, c.border)
                .focus_within_ring(t.metrics.focus_ring_width, 1.0, c.border_focus)
                .hover_border(c.border_strong)
                .child(glyph(&rune_icons::SEARCH, 13.0, c.text_subtle))
                .child(field.build());
            root = root.child(search_row);
        }

        // ---- header ----
        let mut header = row()
            .key("head")
            .w_full()
            .h(40.0)
            .px(12.0)
            .gap(12.0)
            .items_center()
            .fill(c.surface_sunken)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        let selectable = self.selection == DataGridSelection::Multi;
        let page_keys: Vec<String> = page_indices.iter().map(|i| key_of(&self.rows[*i])).collect();
        let selected_on_page = page_keys.iter().filter(|k| state.is_selected(k)).count();
        let all_selected = !page_keys.is_empty() && selected_on_page == page_keys.len();
        let partial = selected_on_page > 0 && selected_on_page < page_keys.len();
        if selectable {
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
        }
        for (_, column) in &visible {
            let mut cell = el().items_center();
            cell = match column.width {
                Some(w) => cell.w(w),
                None => cell.grow(1.0).min_w(0.0),
            };
            let label_row = row().gap(4.0).items_center().w_full().child(
                text(column.title.clone()).font(t.typography.small_strong).color(c.text_muted).truncate(),
            );
            if column.sortable {
                let indicator = state.sort_indicator(&column.key);
                let (icon_static, tint) = match indicator {
                    Some(SortDirection::Ascending) => (&rune_icons::SORT_ASC, c.text_accent),
                    Some(SortDirection::Descending) => (&rune_icons::SORT_DESC, c.text_accent),
                    None => (&rune_icons::SORT, c.text_subtle),
                };
                let next = match indicator {
                    None => Some(SortDirection::Ascending),
                    Some(SortDirection::Ascending) => Some(SortDirection::Descending),
                    Some(SortDirection::Descending) => None,
                };
                let mut button = HeadlessButton::new(label_row.child(glyph(icon_static, 13.0, tint)))
                    .label(format!("Sort by {}", column.title))
                    .build()
                    .key(format!("{}-sort-{}", self.key, column.key));
                if let Some(sort) = &self.on_sort {
                    button = button.chain_on_press(sort(&column.key, next));
                }
                cell = cell.child(t.focus(button));
            } else {
                cell = cell.child(label_row);
            }
            header = header.child(align_cell(cell, column.align));
        }

        // ---- body ----
        let mut body = col().key("body").w_full();
        if page_indices.is_empty() {
            let empty = self.empty.unwrap_or_else(|| Empty::new().compact(true).build(t));
            body = body.child(empty);
        }
        let total_cells = page_indices.len();
        for (row_pos, index) in page_indices.iter().enumerate() {
            let data = &self.rows[*index];
            let rkey = key_of(data);
            let selected = state.is_selected(&rkey);
            let mut row_el = row()
                .key(format!("{}-row-{}", self.key, rkey))
                .w_full()
                .min_h(self.density)
                .px(12.0)
                .gap(12.0)
                .items_center()
                .fill(if selected { c.accent_soft } else { Color::TRANSPARENT });
            if row_pos + 1 < total_cells {
                row_el = row_el.border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
            }
            if !selected {
                row_el = row_el.hover_fill(c.surface_hover);
            }
            if selectable {
                let mut acts = Acts::new();
                if let Some(select) = &self.on_select {
                    select(&rkey, !selected, &mut acts);
                }
                row_el = row_el.child(
                    Checkbox::new(selected)
                        .label(format!("Select row {rkey}"))
                        .hide_label()
                        .with_acts(acts)
                        .build(t)
                        .key(format!("{}-select-{}", self.key, rkey)),
                );
            }
            for (_, column) in &visible {
                let mut cell = el().items_center();
                cell = match column.width {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                cell = match &column.cell {
                    Some(build) => cell.child(build(data)),
                    None => cell.child(text((column.value)(data)).font(t.typography.ui).color(c.text).truncate()),
                };
                row_el = row_el.child(align_cell(cell, column.align));
            }
            body = body.child(row_el);
        }

        let mut grid = col()
            .key(format!("{}-grid", self.key))
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
            .child(header)
            .child(body);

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
            if selectable {
                foot = foot.child(el().size(18.0, 18.0));
            }
            for (slot, (_, column)) in visible.iter().enumerate() {
                let mut cell = el().items_center();
                cell = match column.width {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if let Some(Some(value)) = footer_values.get(slot) {
                    cell = cell.child(text(value.clone()).font(t.typography.small_strong).color(c.text_muted).truncate());
                }
                foot = foot.child(align_cell(cell, column.align));
            }
            grid = grid.child(foot);
        }

        // ---- pager ----
        if page_size > 0 && page_count > 1 {
            let start = page * page_size + 1;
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
                        .key(format!("{}-range", self.key))
                        .font(t.typography.small)
                        .color(c.text_muted),
                )
                .child(el().grow(1.0));
            let mut prev_acts = Acts::new();
            if let Some(on_page) = &self.on_page {
                on_page(page.saturating_sub(1), &mut prev_acts);
            }
            let prev = IconButton::new(&rune_icons::CHEVRON_LEFT)
                .label(t.labels.previous.clone())
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(page == 0)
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
                .disabled(page + 1 >= page_count)
                .with_acts(next_acts)
                .build(t)
                .key(format!("{}-page-next", self.key));
            pager = pager
                .child(prev)
                .child(
                    text(format!("{} {} {} {}", t.labels.page, page + 1, t.labels.of, page_count))
                        .key(format!("{}-page-of", self.key))
                        .font(t.typography.small)
                        .color(c.text_muted),
                )
                .child(next);
            grid = grid.child(pager);
        }
        root = root.child(grid);
        let _ = key_slug("");
        root
    }
}

fn aggregate_value(aggregate: TableAggregate, values: &[&str]) -> Option<String> {
    match aggregate {
        TableAggregate::None => None,
        TableAggregate::Count => Some(values.iter().filter(|v| !v.trim().is_empty()).count().to_string()),
        _ => {
            let nums: Vec<f64> = values.iter().filter_map(|v| v.trim().parse::<f64>().ok()).collect();
            if nums.is_empty() {
                return Some("–".to_owned());
            }
            let value = match aggregate {
                TableAggregate::Sum => nums.iter().sum(),
                TableAggregate::Avg => nums.iter().sum::<f64>() / nums.len() as f64,
                TableAggregate::Min => nums.iter().cloned().fold(f64::INFINITY, f64::min),
                TableAggregate::Max => nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                _ => 0.0,
            };
            let text = if (value - value.round()).abs() < 1e-9 { format!("{}", value.round() as i64) } else { format!("{value:.2}") };
            Some(format!("{} {text}", aggregate.prefix()))
        }
    }
}

fn align_cell(el: El, align: TableAlign) -> El {
    match align {
        TableAlign::Start => el,
        TableAlign::Center => el.justify_center(),
        TableAlign::End => el.justify_end(),
    }
}
