
use super::*;

/// Width of the grid header row and the column-resize guide, in points.
pub(super) const HEADER_H: f32 = 40.0;
/// Narrowest and widest column width a resize drag may set, in points.
pub(super) const RESIZE_MIN: f32 = 64.0;
pub(super) const RESIZE_MAX: f32 = 520.0;

/// Freezes a column to the inline start or end edge while the grid scrolls horizontally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnPin {
    Left,
    Right,
}

/// Typed column of a [`DataGrid`].
pub struct DataGridColumn<T> {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) width: Option<f32>,
    pub(super) align: TableAlign,
    pub(super) sortable: bool,
    pub(super) hidden: bool,
    pub(super) editable: bool,
    pub(super) pin: Option<ColumnPin>,
    pub(super) value: Rc<dyn Fn(&T) -> String>,
    pub(super) cell: Option<Rc<dyn Fn(&T) -> El>>,
    pub(super) aggregate: TableAggregate,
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
            editable: false,
            pin: None,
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

    /// Lets cells of this column be edited inline when the grid has
    /// [`DataGrid::editing`] wired: pressing a cell opens a text editor seeded with its
    /// [`value`](DataGridColumn::new); Enter or Tab (or moving focus away) commits, Escape cancels.
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Freezes this column to the left edge while the grid scrolls horizontally.
    pub fn pin_left(mut self) -> Self {
        self.pin = Some(ColumnPin::Left);
        self
    }

    /// Freezes this column to the right edge while the grid scrolls horizontally.
    pub fn pin_right(mut self) -> Self {
        self.pin = Some(ColumnPin::Right);
        self
    }

    /// Pin side of this column, if frozen.
    pub fn pinned(&self) -> Option<ColumnPin> {
        self.pin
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

/// Application-owned state of a [`DataGrid`]: sort, page, selection, hidden columns, column
/// widths, the column-settings panel and the active inline cell edit.
#[derive(Clone, Debug)]
pub struct DataGridState {
    pub(super) sort: Option<TableSort>,
    pub(super) sorts: Vec<TableSort>,
    pub(super) page: Cell<usize>,
    pub(super) page_size: usize,
    pub(super) selected: HashSet<String>,
    pub(super) hidden_columns: HashSet<String>,
    pub(super) widths: HashMap<String, f32>,
    pub(super) order: RefCell<Vec<String>>,
    pub(super) columns_open: bool,
    pub(super) editing: Option<CellEdit>,
    pub(super) edit: TextEdit,
    pub(super) last_query: RefCell<String>,
}

#[derive(Clone, Debug)]
pub(super) struct CellEdit {
    pub(super) row: String,
    pub(super) column: String,
}

impl Default for DataGridState {
    fn default() -> Self {
        Self {
            sort: None,
            sorts: Vec::new(),
            page: Cell::new(0),
            page_size: 8,
            selected: HashSet::new(),
            hidden_columns: HashSet::new(),
            widths: HashMap::new(),
            order: RefCell::new(Vec::new()),
            columns_open: false,
            editing: None,
            edit: TextEdit::new(""),
            last_query: RefCell::new(String::new()),
        }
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
        self.sorts
            .iter()
            .find(|s| s.column == column)
            .or_else(|| self.sort.as_ref().filter(|s| s.column == column))
            .map(|s| s.direction)
    }

    /// All active sort keys in priority order.
    pub fn sorts(&self) -> Vec<TableSort> {
        if self.sorts.is_empty() {
            self.sort.clone().into_iter().collect()
        } else {
            self.sorts.clone()
        }
    }

    /// Cycles `None → Ascending → Descending → None` for `column` (single-column sort).
    pub fn toggle_sort(&mut self, column: &str) -> Option<TableSort> {
        let next = match &self.sort {
            Some(sort) if sort.column == column => match sort.direction {
                SortDirection::Ascending => Some(TableSort { column: column.to_owned(), direction: SortDirection::Descending }),
                SortDirection::Descending => None,
            },
            _ => Some(TableSort { column: column.to_owned(), direction: SortDirection::Ascending }),
        };
        self.sort = next.clone();
        self.sorts = next.clone().into_iter().collect();
        self.page.set(0);
        next
    }

    /// Cycles `column` inside a multi-column sort list: absent → ascending → descending → absent.
    pub fn toggle_sort_multi(&mut self, column: &str) -> Vec<TableSort> {
        let pos = self.sorts.iter().position(|s| s.column == column);
        match pos {
            Some(i) if self.sorts[i].direction == SortDirection::Ascending => {
                self.sorts[i].direction = SortDirection::Descending;
            }
            Some(i) => {
                self.sorts.remove(i);
            }
            None => self.sorts.push(TableSort { column: column.to_owned(), direction: SortDirection::Ascending }),
        }
        self.sort = self.sorts.first().cloned();
        self.page.set(0);
        self.sorts.clone()
    }

    /// Replaces the active sort list.
    pub fn set_sorts(&mut self, sorts: impl IntoIterator<Item = TableSort>) {
        self.sorts = sorts.into_iter().collect();
        self.sort = self.sorts.first().cloned();
        self.page.set(0);
    }

    pub fn page(&self) -> usize {
        self.page.get()
    }

    pub fn set_page(&mut self, page: usize) {
        self.page.set(page);
    }

    /// Current column order (seeded from the declared columns during the first render).
    pub fn column_order(&self) -> Vec<String> {
        self.order.borrow().clone()
    }

    /// Replaces the column order.
    pub fn set_column_order(&mut self, order: impl IntoIterator<Item = impl Into<String>>) {
        self.order = RefCell::new(order.into_iter().map(Into::into).collect());
    }

    /// Moves `column` by `delta` slots in the current order.
    pub fn move_column(&mut self, column: &str, delta: i32) {
        let mut order = self.order.borrow_mut();
        let Some(from) = order.iter().position(|key| key == column) else { return };
        let to = (from as i32 + delta).clamp(0, order.len().saturating_sub(1) as i32) as usize;
        if to != from {
            let key = order.remove(from);
            order.insert(to, key);
        }
    }

    /// Returns `defined` columns in the stored order, appending newly declared columns.
    pub(super) fn ordered_columns(&self, defined: &[String]) -> Vec<String> {
        let mut order = self.order.borrow_mut();
        order.retain(|key| defined.contains(key));
        for key in defined {
            if !order.contains(key) {
                order.push(key.clone());
            }
        }
        order.clone()
    }

    /// Resets the page when the search text changed since the previous render.
    pub(super) fn sync_query(&self, query: &str) {
        let mut last = self.last_query.borrow_mut();
        if last.as_str() != query {
            *last = query.to_owned();
            if !query.is_empty() {
                self.page.set(0);
            }
        }
    }

    /// Rows per page (default 8; `0` shows every row on one page).
    pub fn page_size(&self) -> usize {
        self.page_size
    }

    pub fn set_page_size(&mut self, size: usize) {
        self.page_size = size;
        self.page.set(0);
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

    /// Width set by dragging a column's resize handle, overriding the column's declared width.
    pub fn column_width(&self, column: &str) -> Option<f32> {
        self.widths.get(column).copied()
    }

    /// Stores a resized column width (clamped to 64–520 pt).
    pub fn set_column_width(&mut self, column: &str, width: f32) {
        if width.is_finite() {
            self.widths.insert(column.to_owned(), width.clamp(64.0, 520.0));
        }
    }

    /// Drops the resized width of `column` (double-clicking its resize handle does this through
    /// [`DataGrid::on_column_resize`] with `None`).
    pub fn reset_column_width(&mut self, column: &str) {
        self.widths.remove(column);
    }

    pub fn reset_column_widths(&mut self) {
        self.widths.clear();
    }

    /// Whether the inline column-settings panel is expanded.
    pub fn columns_open(&self) -> bool {
        self.columns_open
    }

    pub fn set_columns_open(&mut self, open: bool) {
        self.columns_open = open;
    }

    pub fn toggle_columns_open(&mut self) {
        self.columns_open = !self.columns_open;
    }

    /// The cell currently being edited inline as `(row_key, column_key)`.
    pub fn editing(&self) -> Option<(&str, &str)> {
        self.editing.as_ref().map(|e| (e.row.as_str(), e.column.as_str()))
    }

    pub fn is_editing(&self, row: &str, column: &str) -> bool {
        self.editing.as_ref().is_some_and(|e| e.row == row && e.column == column)
    }

    /// Opens the inline editor on a cell, seeded with `initial` and with its text selected so
    /// typing replaces it.
    pub fn begin_edit(&mut self, row: &str, column: &str, initial: &str) {
        self.editing = Some(CellEdit { row: row.to_owned(), column: column.to_owned() });
        let mut edit = TextEdit::new(initial);
        let end = edit.text.len();
        edit.set_selection(0, end);
        self.edit = edit;
    }

    pub fn cancel_edit(&mut self) {
        self.editing = None;
    }

    /// The draft text of the active inline edit.
    pub fn edit(&self) -> &TextEdit {
        &self.edit
    }

    pub fn edit_mut(&mut self) -> &mut TextEdit {
        &mut self.edit
    }

    /// Ends the active edit when it belongs to `(row, column)`, returning the draft text.
    pub(super) fn take_edit(&mut self, row: &str, column: &str) -> Option<String> {
        if !self.is_editing(row, column) {
            return None;
        }
        self.editing = None;
        Some(self.edit.text.clone())
    }
}

pub(super) type SortFn = Rc<dyn Fn(&str, Option<SortDirection>) -> rune::TxHandler>;
pub(super) type RowFn = Rc<dyn Fn(&str, bool, &mut Acts)>;
pub(super) type AllFn = Rc<dyn Fn(bool, &mut Acts)>;
pub(super) type PageFn = Rc<dyn Fn(usize, &mut Acts)>;
pub(super) type ResizeFn = Rc<dyn Fn(&str, Option<f32>) -> TxHandler>;
pub(super) type ColumnSettingsFn = Rc<dyn Fn(DataGridColumnAction, &mut Acts)>;
pub(super) type EditActsFactory = Rc<dyn Fn(&str, &str) -> EditActs>;
pub(super) type BeginEditFn = Rc<dyn Fn(&str, &str, &str) -> TxHandler>;

/// A request from the DataGrid column-settings panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataGridColumnAction {
    /// Show or hide the column with this key.
    ToggleVisible(String),
    /// Move the column with this key by the given number of slots (negative moves earlier).
    MoveColumn(String, i32),
    /// Expand or collapse the inline column-settings panel.
    SetMenuOpen(bool),
}

#[derive(Clone, Debug)]
pub(super) struct EditNeighbor {
    pub(super) row: String,
    pub(super) column: String,
    pub(super) value: String,
}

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
    pub(super) key: &'a str,
    pub(super) state: &'a DataGridState,
    pub(super) rows: &'a [T],
    pub(super) columns: Vec<DataGridColumn<T>>,
    pub(super) row_key: Option<Rc<dyn Fn(&T) -> String>>,
    pub(super) search: Option<&'a TextEdit>,
    pub(super) search_edits: Option<Rc<dyn Fn() -> EditActs>>,
    pub(super) selection: DataGridSelection,
    pub(super) density: f32,
    pub(super) empty: Option<El>,
    pub(super) on_sort: Option<SortFn>,
    pub(super) on_select: Option<RowFn>,
    pub(super) on_select_all: Option<AllFn>,
    pub(super) on_page: Option<PageFn>,
    pub(super) resizable: bool,
    pub(super) on_column_resize: Option<ResizeFn>,
    pub(super) on_column_settings: Option<ColumnSettingsFn>,
    pub(super) begin_edit: Option<BeginEditFn>,
    pub(super) edit_acts: Option<EditActsFactory>,
    pub(super) edit_neighbors: Option<Rc<RefCell<(Option<EditNeighbor>, Option<EditNeighbor>)>>>,
    pub(super) default_column_width: f32,
    pub(super) reorderable: bool,
    pub(super) server_rows: Option<usize>,
}

#[cfg(test)]
mod state_tests {
    use super::*;

    #[test]
    fn state_supports_multi_sort_column_order_and_query_reset() {
        let mut state = DataGridState::new();
        state.set_page(3);
        state.toggle_sort_multi("name");
        state.toggle_sort_multi("team");
        assert_eq!(state.sorts().len(), 2);
        assert_eq!(state.sort_indicator("team"), Some(SortDirection::Ascending));
        state.toggle_sort_multi("team");
        assert_eq!(state.sort_indicator("team"), Some(SortDirection::Descending));
        state.toggle_sort_multi("team");
        assert_eq!(state.sorts().len(), 1);

        state.set_column_order(["a", "b", "c"]);
        state.move_column("c", -1);
        assert_eq!(state.column_order(), vec!["a", "c", "b"]);
        assert_eq!(state.ordered_columns(&["a".into(), "b".into(), "c".into(), "d".into()]), vec!["a", "c", "b", "d"]);

        state.set_page(2);
        state.sync_query("ada");
        assert_eq!(state.page(), 0);
        state.set_page(2);
        state.sync_query("ada");
        assert_eq!(state.page(), 2);
    }
}
