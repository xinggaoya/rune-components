//! Declarative table: sortable columns, filter row, grouping, pagination, aggregates and row selection.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{El, TextEdit, Tx, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::choice::Checkbox;
use crate::display::Empty;
use crate::style::{glyph, key_slug};

/// Sort direction of a table column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    /// The opposite direction.
    pub fn reversed(self) -> SortDirection {
        match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        }
    }
}

/// Active sort of a [`TableState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: String,
    pub direction: SortDirection,
}

/// Aggregation shown in a column footer over the filtered rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableAggregate {
    #[default]
    None,
    /// Number of non-empty cells.
    Count,
    /// Sum of the numeric cells.
    Sum,
    /// Mean of the numeric cells.
    Avg,
    /// Smallest numeric cell.
    Min,
    /// Largest numeric cell.
    Max,
}

impl TableAggregate {
    /// Prefix shown before the aggregated value.
    pub fn prefix(self) -> &'static str {
        match self {
            TableAggregate::None => "",
            TableAggregate::Count => "count",
            TableAggregate::Sum => "Σ",
            TableAggregate::Avg => "avg",
            TableAggregate::Min => "min",
            TableAggregate::Max => "max",
        }
    }

    fn compute(self, values: &[&str]) -> Option<String> {
        match self {
            TableAggregate::None => None,
            TableAggregate::Count => Some(values.iter().filter(|v| !v.trim().is_empty()).count().to_string()),
            TableAggregate::Sum | TableAggregate::Avg | TableAggregate::Min | TableAggregate::Max => {
                let numbers: Vec<f64> = values.iter().filter_map(|v| v.trim().parse::<f64>().ok()).collect();
                if numbers.is_empty() {
                    return Some("–".to_owned());
                }
                let value = match self {
                    TableAggregate::Sum => numbers.iter().sum(),
                    TableAggregate::Avg => numbers.iter().sum::<f64>() / numbers.len() as f64,
                    TableAggregate::Min => numbers.iter().cloned().fold(f64::INFINITY, f64::min),
                    TableAggregate::Max => numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                    _ => 0.0,
                };
                let text = if (value - value.round()).abs() < 1e-9 { format!("{}", value.round() as i64) } else { format!("{value:.2}") };
                Some(format!("{} {text}", self.prefix()))
            }
        }
    }
}

/// Row density of a [`Table`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableDensity {
    /// 36 pt rows.
    Compact,
    /// 44 pt rows.
    #[default]
    Default,
    /// 56 pt rows.
    Comfortable,
}

impl TableDensity {
    fn row_height(self) -> f32 {
        match self {
            TableDensity::Compact => 36.0,
            TableDensity::Default => 44.0,
            TableDensity::Comfortable => 56.0,
        }
    }
}

/// Reusable table state: sort column / direction, selected row keys, filters, pagination and
/// collapsed groups.
#[derive(Clone, Debug)]
pub struct TableState {
    sort: Option<TableSort>,
    selected: HashSet<String>,
    filters: HashMap<String, String>,
    page: usize,
    page_size: usize,
    collapsed_groups: HashSet<String>,
}

impl Default for TableState {
    fn default() -> Self {
        Self {
            sort: None,
            selected: HashSet::new(),
            filters: HashMap::new(),
            page: 0,
            page_size: 10,
            collapsed_groups: HashSet::new(),
        }
    }
}

impl TableState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Active sort, if any.
    pub fn sort(&self) -> Option<&TableSort> {
        self.sort.as_ref()
    }

    /// Sort direction currently applied to `column`.
    pub fn sort_indicator(&self, column: &str) -> Option<SortDirection> {
        self.sort.as_ref().filter(|s| s.column == column).map(|s| s.direction)
    }

    /// Cycles `None → Ascending → Descending → None` for `column` and returns the new sort.
    pub fn toggle_sort(&mut self, column: &str) -> Option<TableSort> {
        let next = match &self.sort {
            Some(sort) if sort.column == column => match sort.direction {
                SortDirection::Ascending => Some(TableSort { column: column.to_owned(), direction: SortDirection::Descending }),
                SortDirection::Descending => None,
            },
            _ => Some(TableSort { column: column.to_owned(), direction: SortDirection::Ascending }),
        };
        self.sort = next.clone();
        next
    }

    /// Sets an explicit sort (or clears it with `None`).
    pub fn set_sort(&mut self, sort: Option<TableSort>) {
        self.sort = sort;
    }

    pub fn is_selected(&self, key: &str) -> bool {
        self.selected.contains(key)
    }

    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    pub fn selected_keys(&self) -> impl Iterator<Item = &str> {
        self.selected.iter().map(String::as_str)
    }

    pub fn set_row(&mut self, key: &str, selected: bool) {
        if selected {
            self.selected.insert(key.to_owned());
        } else {
            self.selected.remove(key);
        }
    }

    pub fn toggle_row(&mut self, key: &str) {
        if !self.selected.remove(key) {
            self.selected.insert(key.to_owned());
        }
    }

    /// Selects or deselects every key in `keys`.
    pub fn select_all(&mut self, keys: &[String], selected: bool) {
        for key in keys {
            self.set_row(key, selected);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    /// Stored filter text of `column` (when no filter editor is bound).
    pub fn filter(&self, column: &str) -> Option<&str> {
        self.filters.get(column).map(String::as_str)
    }

    /// Stores a filter text for `column`; an empty value removes it and resets to the first page.
    pub fn set_filter(&mut self, column: &str, value: impl Into<String>) {
        let value = value.into();
        if value.trim().is_empty() {
            self.filters.remove(column);
        } else {
            self.filters.insert(column.to_owned(), value);
        }
        self.page = 0;
    }

    pub fn clear_filters(&mut self) {
        self.filters.clear();
        self.page = 0;
    }

    pub fn has_filters(&self) -> bool {
        !self.filters.is_empty()
    }

    /// Current 0-based page.
    pub fn page(&self) -> usize {
        self.page
    }

    /// Sets the 0-based page.
    pub fn set_page(&mut self, page: usize) {
        self.page = page;
    }

    /// Rows per page (default 10).
    pub fn page_size(&self) -> usize {
        self.page_size.max(1)
    }

    pub fn set_page_size(&mut self, size: usize) {
        self.page_size = size.max(1);
        self.page = 0;
    }

    /// Collapses or expands a group header; returns `true` when the group is now collapsed.
    pub fn toggle_group(&mut self, group: &str) -> bool {
        if !self.collapsed_groups.remove(group) {
            self.collapsed_groups.insert(group.to_owned());
            true
        } else {
            false
        }
    }

    pub fn is_group_collapsed(&self, group: &str) -> bool {
        self.collapsed_groups.contains(group)
    }
}

/// Column definition of a [`Table`].
#[derive(Clone, Debug)]
pub struct TableColumn {
    key: String,
    title: String,
    width: Option<f32>,
    align: TableAlign,
    sortable: bool,
    filterable: bool,
    aggregate: TableAggregate,
}

/// Horizontal alignment of a column's header and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableAlign {
    #[default]
    Start,
    Center,
    End,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: None,
            align: TableAlign::Start,
            sortable: false,
            filterable: false,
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

    /// Enables the sort button in the header; wire [`Table::on_sort`].
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Marks the column as filterable (pair with [`Table::filters`] or [`TableState::set_filter`]).
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Aggregation rendered in the footer row ([`Table::footer`] is implied).
    pub fn footer(mut self, aggregate: TableAggregate) -> Self {
        self.aggregate = aggregate;
        self
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Content of one cell: plain text or a custom element.
pub enum TableCell {
    Text(String),
    El(El),
}

impl TableCell {
    pub fn text(s: impl Into<String>) -> Self {
        TableCell::Text(s.into())
    }

    /// Custom cell content (badges, buttons, checkboxes…).
    pub fn el(el: El) -> Self {
        TableCell::El(el)
    }

    /// Plain text of the cell (used by filtering, grouping and aggregates).
    pub fn as_text(&self) -> Option<&str> {
        match self {
            TableCell::Text(s) => Some(s),
            TableCell::El(_) => None,
        }
    }
}

impl From<&str> for TableCell {
    fn from(s: &str) -> Self {
        TableCell::Text(s.to_owned())
    }
}

impl From<String> for TableCell {
    fn from(s: String) -> Self {
        TableCell::Text(s)
    }
}

impl From<El> for TableCell {
    fn from(el: El) -> Self {
        TableCell::El(el)
    }
}

/// One row of a [`Table`].
pub struct TableRow {
    key: String,
    cells: Vec<TableCell>,
}

impl TableRow {
    /// `key` must be stable across renders; `cells` are in column order.
    pub fn new(key: impl Into<String>, cells: impl IntoIterator<Item = impl Into<TableCell>>) -> Self {
        Self { key: key.into(), cells: cells.into_iter().map(Into::into).collect() }
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

/// A filter editor bound to `TextEdit` state in the application, shown in the table's filter row
/// under `column`'s header.
pub struct TableFilter<'a> {
    column: &'a str,
    edit: &'a TextEdit,
    placeholder: Option<String>,
}

impl<'a> TableFilter<'a> {
    pub fn new(column: &'a str, edit: &'a TextEdit) -> Self {
        Self { column, edit, placeholder: None }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

type SortFn = Rc<dyn Fn(&str, Option<SortDirection>, &mut Acts)>;
type RowFn = Rc<dyn Fn(&str, bool, &mut Acts)>;
type AllFn = Rc<dyn Fn(bool, &mut Acts)>;
type PageFn = Rc<dyn Fn(usize, &mut Acts)>;
type GroupFn = Rc<dyn Fn(&str, &mut Acts)>;
type FilterLensFactory = Rc<dyn Fn(&str) -> EditActs>;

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
    key: &'a str,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    state: Option<&'a TableState>,
    selectable: bool,
    select_all: bool,
    empty: Option<El>,
    filters: Vec<TableFilter<'a>>,
    filter_edits: Option<FilterLensFactory>,
    pagination: bool,
    group_by: Option<String>,
    footer: bool,
    density: TableDensity,
    on_sort: Option<SortFn>,
    on_select: Option<RowFn>,
    on_select_all: Option<AllFn>,
    on_page: Option<PageFn>,
    on_group_toggle: Option<GroupFn>,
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
            let mut cell = el().items_center();
            cell = match column.width {
                Some(w) => cell.w(w),
                None => cell.grow(1.0).min_w(0.0),
            };
            let mut label_row = row().gap(4.0).items_center().w_full();
            label_row = label_row.child(
                text(column.title.clone())
                    .font(t.typography.small_strong)
                    .color(c.text_muted)
                    .truncate(),
            );
            if column.sortable {
                let indicator = state.and_then(|s| s.sort_indicator(&column.key));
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
                    .label(format!("Sort by {}", column.title))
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
        let filter_row = if self.filters.is_empty() {
            None
        } else {
            let mut fr = row()
                .key("filters")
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
                let mut cell = el().items_center();
                cell = match column.width {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if let Some(filter) = self.filters.iter().find(|f| f.column == column.key) {
                    cell = cell.child(filter_field(t, filter, self.filter_edits.as_ref(), &column.key));
                }
                fr = fr.child(align_cell(cell, column.align));
            }
            Some(fr)
        };

        // ---- body ----
        let mut body = col().key("body").w_full();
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
                            head.role("button").label(format!("Toggle group {label}")).focusable(true).press_on_return(),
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
                    if self.selectable {
                        let mut acts = Acts::new();
                        if let Some(select) = &self.on_select {
                            select(&table_row.key, !is_selected, &mut acts);
                        }
                        row_el = row_el.child(
                            Checkbox::new(is_selected)
                                .label(format!("Select row {}", table_row.key))
                                .hide_label()
                                .with_acts(acts)
                                .build(t)
                                .key(format!("select-{}", table_row.key)),
                        );
                    }
                    for (column, cell_content) in self.columns.iter().zip(table_row.cells.into_iter()) {
                        let mut cell = el().items_center();
                        cell = match column.width {
                            Some(w) => cell.w(w),
                            None => cell.grow(1.0).min_w(0.0),
                        };
                        cell = match cell_content {
                            TableCell::Text(value) => cell.child(text(value).font(t.typography.ui).color(c.text).truncate()),
                            TableCell::El(content) => cell.child(content),
                        };
                        row_el = row_el.child(align_cell(cell, column.align));
                    }
                    body = body.child(row_el);
                }
            }
        }

        // ---- footer ----
        let mut table_col = col()
            .key(self.key)
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
            .child(header);
        if let Some(fr) = filter_row {
            table_col = table_col.child(fr);
        }
        table_col = table_col.child(body);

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
                    cell = cell.child(text(value.clone()).font(t.typography.small_strong).color(c.text_muted).truncate());
                }
                foot = foot.child(align_cell(cell, column.align));
            }
            table_col = table_col.child(foot);
        }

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

enum BodyItem {
    Group(String, usize, bool),
    Row(TableRow),
}

fn filter_field(t: &Theme, filter: &TableFilter<'_>, edits: Option<&FilterLensFactory>, column_key: &str) -> El {
    let c = &t.colors;
    let placeholder = filter.placeholder.clone().unwrap_or_else(|| "Filter…".to_owned());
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
        .label_opt(Some(format!("Filter {column_key}")))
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

fn align_cell(el: El, align: TableAlign) -> El {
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
