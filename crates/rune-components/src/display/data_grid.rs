//! Data grid: typed columns with a client-side filter → sort → aggregate → paginate pipeline.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{Color, Drag, DragHandler, EditLens, El, Key, KeyEvent, Live, Phase, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::choice::Checkbox;
use crate::display::empty::Empty;
use crate::display::table::{SortDirection, TableAggregate, TableAlign, TableSort};
use crate::primitives::Collapse;
use crate::style::{glyph, key_slug};

/// Width of the grid header row and the column-resize guide, in points.
const HEADER_H: f32 = 40.0;
/// Narrowest and widest column width a resize drag may set, in points.
const RESIZE_MIN: f32 = 64.0;
const RESIZE_MAX: f32 = 520.0;

/// Typed column of a [`DataGrid`].
pub struct DataGridColumn<T> {
    key: String,
    title: String,
    width: Option<f32>,
    align: TableAlign,
    sortable: bool,
    hidden: bool,
    editable: bool,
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
            editable: false,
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
    sort: Option<TableSort>,
    page: usize,
    page_size: usize,
    selected: HashSet<String>,
    hidden_columns: HashSet<String>,
    widths: HashMap<String, f32>,
    columns_open: bool,
    editing: Option<CellEdit>,
    edit: TextEdit,
}

#[derive(Clone, Debug)]
struct CellEdit {
    row: String,
    column: String,
}

impl Default for DataGridState {
    fn default() -> Self {
        Self {
            sort: None,
            page: 0,
            page_size: 8,
            selected: HashSet::new(),
            hidden_columns: HashSet::new(),
            widths: HashMap::new(),
            columns_open: false,
            editing: None,
            edit: TextEdit::new(""),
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
    fn take_edit(&mut self, row: &str, column: &str) -> Option<String> {
        if !self.is_editing(row, column) {
            return None;
        }
        self.editing = None;
        Some(self.edit.text.clone())
    }
}

type SortFn = Rc<dyn Fn(&str, Option<SortDirection>) -> rune::TxHandler>;
type RowFn = Rc<dyn Fn(&str, bool, &mut Acts)>;
type AllFn = Rc<dyn Fn(bool, &mut Acts)>;
type PageFn = Rc<dyn Fn(usize, &mut Acts)>;
type ResizeFn = Rc<dyn Fn(&str, Option<f32>) -> TxHandler>;
type ColumnSettingsFn = Rc<dyn Fn(DataGridColumnAction, &mut Acts)>;
type EditActsFactory = Rc<dyn Fn(&str, &str) -> EditActs>;
type BeginEditFn = Rc<dyn Fn(&str, &str, &str) -> TxHandler>;

/// A request from the DataGrid column-settings panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataGridColumnAction {
    /// Show or hide the column with this key.
    ToggleVisible(String),
    /// Expand or collapse the inline column-settings panel.
    SetMenuOpen(bool),
}

#[derive(Clone, Debug)]
struct EditNeighbor {
    row: String,
    column: String,
    value: String,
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
    resizable: bool,
    on_column_resize: Option<ResizeFn>,
    on_column_settings: Option<ColumnSettingsFn>,
    begin_edit: Option<BeginEditFn>,
    edit_acts: Option<EditActsFactory>,
    edit_neighbors: Option<Rc<RefCell<(Option<EditNeighbor>, Option<EditNeighbor>)>>>,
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
            resizable: false,
            on_column_resize: None,
            on_column_settings: None,
            begin_edit: None,
            edit_acts: None,
            edit_neighbors: None,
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

    /// Enables column resize handles on the right edge of every visible header cell. Pair with
    /// [`DataGrid::on_column_resize`] to persist the dragged width into [`DataGridState`]; a
    /// hairline appears on hover, a live guide follows the pointer while dragging, and
    /// double-clicking a handle resets the column (`None`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Called when a column resize handle is dragged to a new width (`Some(width)`), or
    /// double-clicked to reset the column to its declared width (`None`).
    pub fn on_column_resize<S: 'static>(mut self, f: impl Fn(&mut S, &str, Option<f32>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_column_resize = Some(Rc::new(move |column: &str, width: Option<f32>| {
            let f = f.clone();
            let column = column.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &column, width, tx))
        }));
        self
    }

    /// Shows the column-settings button beside the search field and an animated inline panel of
    /// column visibility checkboxes. The callback applies each [`DataGridColumnAction`] to
    /// [`DataGridState`] (`toggle_column` for `ToggleVisible`, `set_columns_open` for
    /// `SetMenuOpen`).
    pub fn on_column_settings<S: 'static>(mut self, f: impl Fn(&mut S, DataGridColumnAction, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_column_settings = Some(Rc::new(move |action: DataGridColumnAction, acts: &mut Acts| {
            let f = f.clone();
            let action = action.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, action.clone(), tx));
        }));
        self
    }

    /// Enables inline cell editing for [`DataGridColumn::editable`] columns. `lens` points at the
    /// grid's state in app state and `on_commit` receives `(row_key, column_key, new_value)` to
    /// persist the value into the row data.
    ///
    /// Pressing an editable cell (or activating it with Enter) opens a single-line editor seeded
    /// with the cell's value, selected so typing replaces it. Enter or moving focus away commits,
    /// Tab / Shift+Tab commits and moves to the next / previous editable cell on the page, and
    /// Escape cancels.
    pub fn editing<S: 'static>(
        mut self,
        lens: impl for<'b> Fn(&'b mut S) -> &'b mut DataGridState + 'static,
        on_commit: impl Fn(&mut S, &str, &str, &str, &mut Tx) + 'static,
    ) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut DataGridState> = Rc::new(lens);
        let commit: Rc<dyn Fn(&mut S, &str, &str, &str, &mut Tx)> = Rc::new(on_commit);
        let grid_key = self.key.to_owned();
        let neighbors: Rc<RefCell<(Option<EditNeighbor>, Option<EditNeighbor>)>> = Rc::new(RefCell::new((None, None)));
        self.edit_neighbors = Some(neighbors.clone());
        let edit_acts: EditActsFactory = {
            let lens = lens.clone();
            let commit = commit.clone();
            let neighbors = neighbors.clone();
            let grid_key = grid_key.clone();
            Rc::new(move |row_key: &str, col_key: &str| {
                let mut acts = EditActs::new();
                let lens_edit = lens.clone();
                acts.edit_lens(EditLens::from_erased(move |sa| {
                    let state: &mut DataGridState = lens_edit(sa.downcast::<S>());
                    state.edit_mut()
                }));
                let lens_key = lens.clone();
                let commit_key = commit.clone();
                let neighbors_key = neighbors.clone();
                let focus_key = format!("{grid_key}-cell-edit");
                let back_key = format!("{grid_key}-edit-{row_key}-{}", key_slug(col_key));
                let (row_own, col_own) = (row_key.to_owned(), col_key.to_owned());
                acts.key(move |s: &mut S, key: &KeyEvent, tx: &mut Tx| -> bool {
                    match &key.key {
                        Key::Escape => {
                            lens_key(s).cancel_edit();
                            tx.focus(back_key.clone(), tx.by_keys());
                            true
                        }
                        Key::Enter if !key.mods.shift && !key.mods.cmd && !key.mods.alt => {
                            let taken = lens_key(s).take_edit(&row_own, &col_own);
                            if let Some(value) = taken {
                                commit_key(s, &row_own, &col_own, &value, tx);
                            }
                            tx.focus(back_key.clone(), tx.by_keys());
                            true
                        }
                        Key::Tab => {
                            let neighbor = {
                                let pair = neighbors_key.borrow();
                                if key.mods.shift { pair.1.clone() } else { pair.0.clone() }
                            };
                            let taken = lens_key(s).take_edit(&row_own, &col_own);
                            if let Some(value) = taken {
                                commit_key(s, &row_own, &col_own, &value, tx);
                            }
                            if let Some(next) = neighbor {
                                lens_key(s).begin_edit(&next.row, &next.column, &next.value);
                                tx.focus(focus_key.clone(), tx.by_keys());
                            } else {
                                tx.focus(back_key.clone(), tx.by_keys());
                            }
                            true
                        }
                        _ => false,
                    }
                });
                let lens_blur = lens.clone();
                let commit_blur = commit.clone();
                let (row_blur, col_blur) = (row_key.to_owned(), col_key.to_owned());
                acts.blur(move |s: &mut S, tx: &mut Tx| {
                    let taken = lens_blur(s).take_edit(&row_blur, &col_blur);
                    if let Some(value) = taken {
                        commit_blur(s, &row_blur, &col_blur, &value, tx);
                    }
                });
                acts
            })
        };
        self.edit_acts = Some(edit_acts);
        let begin_edit: BeginEditFn = {
            let lens = lens.clone();
            let focus_key = format!("{grid_key}-cell-edit");
            Rc::new(move |row_key: &str, col_key: &str, initial: &str| {
                let lens = lens.clone();
                let focus_key = focus_key.clone();
                let (row, col, initial) = (row_key.to_owned(), col_key.to_owned(), initial.to_owned());
                TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    lens(s).begin_edit(&row, &col, &initial);
                    tx.focus(focus_key.clone(), tx.by_keys());
                })
            })
        };
        self.begin_edit = Some(begin_edit);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let state = self.state;
        let query = self.search.map(|e| e.text.trim().to_lowercase()).unwrap_or_default();
        let column_hidden = |col: &DataGridColumn<T>| {
            // `.hidden(true)` sets the resting state; toggling through `DataGridState` flips it
            // so an initially hidden column can be shown again from the settings panel.
            if col.hidden { !state.is_column_hidden(&col.key) } else { state.is_column_hidden(&col.key) }
        };
        let visible: Vec<(usize, &DataGridColumn<T>)> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, col)| !column_hidden(col))
            .collect();
        let row_keys: Vec<String> = self
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| self.row_key.as_ref().map(|f| f(row)).unwrap_or_else(|| format!("row-{index}")))
            .collect();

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
                let numeric = !indices.is_empty()
                    && indices.iter().all(|&i| {
                        (col.value)(&self.rows[i]).trim().parse::<f64>().ok().is_some_and(|value| value.is_finite())
                    });
                indices.sort_by(|a, b| {
                    let va = (col.value)(&self.rows[*a]);
                    let vb = (col.value)(&self.rows[*b]);
                    let ord = if numeric {
                        match (va.trim().parse::<f64>(), vb.trim().parse::<f64>()) {
                            (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                            _ => std::cmp::Ordering::Equal,
                        }
                    } else {
                        va.to_lowercase().cmp(&vb.to_lowercase())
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

        // ---- toolbar: quick search + column settings ----
        let mut root = col().key(self.key).w_full();
        let mut toolbar: Vec<El> = Vec::new();
        if let Some(edit) = self.search {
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
                .grow(1.0)
                .min_w(0.0)
                .max_w(320.0)
                .h(t.field_height(ControlSize::Small))
                .px(8.0)
                .gap(6.0)
                .items_center()
                .radius(t.radius.sm)
                .fill(c.surface)
                .border(1.0, c.border)
                .focus_within_ring(1.0, -1.0, c.border_focus)
                .hover_border(c.border_strong)
                .child(glyph(&rune_icons::SEARCH, 13.0, c.text_subtle))
                .child(field.build());
            toolbar.push(search_row);
        }
        let settings_enabled = self.on_column_settings.is_some();
        if settings_enabled {
            toolbar.push(el().grow(1.0));
            let open = state.columns_open();
            let mut acts = Acts::new();
            if let Some(cb) = &self.on_column_settings {
                cb(DataGridColumnAction::SetMenuOpen(!open), &mut acts);
            }
            let button = IconButton::new(&rune_icons::SLIDERS)
                .label(t.labels.columns.clone())
                .variant(if open { IconButtonVariant::Secondary } else { IconButtonVariant::Ghost })
                .size(ControlSize::Small)
                .with_acts(acts)
                .build(t)
                .key(format!("{}-columns-toggle", self.key));
            toolbar.push(button);
        }
        if !toolbar.is_empty() {
            let mut bar = row().key(format!("{}-toolbar", self.key)).w_full().pb(10.0).gap(8.0).items_center();
            for item in toolbar {
                bar = bar.child(item);
            }
            root = root.child(bar);
        }
        if settings_enabled {
            let toggleable: Vec<&DataGridColumn<T>> = self.columns.iter().collect();
            let visible_count = visible.len();
            let mut panel = row()
                .key(format!("{}-columns-panel", self.key))
                .w_full()
                .flex_wrap()
                .gap(14.0)
                .px(12.0)
                .py(8.0)
                .items_center()
                .radius(t.radius.md)
                .fill(c.surface_sunken)
                .border(1.0, c.border_subtle);
            for col in toggleable {
                let checked = !column_hidden(col);
                let last_visible = checked && visible_count <= 1;
                let mut acts = Acts::new();
                if let Some(cb) = &self.on_column_settings {
                    cb(DataGridColumnAction::ToggleVisible(col.key.clone()), &mut acts);
                }
                let toggle = Checkbox::new(checked)
                    .label(col.title.clone())
                    .disabled(last_visible)
                    .with_acts(acts)
                    .build(t)
                    .key(format!("{}-column-{}", self.key, key_slug(&col.key)));
                panel = panel.child(t.focus(toggle));
            }
            let host = Collapse::new(state.columns_open())
                .child(el().w_full().pb(10.0).child(panel))
                .build(t)
                .key(format!("{}-columns-panel-host", self.key));
            root = root.child(host);
        }

        // ---- header ----
        let mut header = row()
            .key("head")
            .w_full()
            .h(HEADER_H)
            .px(12.0)
            .gap(12.0)
            .items_center()
            .fill(c.surface_sunken)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        let selectable = self.selection == DataGridSelection::Multi;
        let page_keys: Vec<String> = page_indices.iter().map(|i| row_keys[*i].clone()).collect();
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
            let width = state.column_width(&column.key).or(column.width);
            let mut cell = el().items_center().h_full();
            cell = match width {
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
            if self.resizable && let Some(factory) = &self.on_column_resize {
                cell = cell.child(resize_handle(self.key, &column.key, width.unwrap_or(160.0), factory, t));
            }
            header = header.child(align_cell(cell.key(format!("{}-head-{}", self.key, key_slug(&column.key))), column.align));
        }

        // ---- inline edit navigation (Tab / Shift+Tab across the page's editable cells) ----
        if let Some(neighbors) = &self.edit_neighbors {
            if let Some((erow, ecol)) = state.editing() {
                let mut cells: Vec<EditNeighbor> = Vec::new();
                for index in &page_indices {
                    let data = &self.rows[*index];
                    let rkey = row_keys[*index].clone();
                    for (_, col) in &visible {
                        if col.editable {
                            cells.push(EditNeighbor { row: rkey.clone(), column: col.key.clone(), value: (col.value)(data) });
                        }
                    }
                }
                let pos = cells.iter().position(|c| c.row == erow && c.column == ecol);
                let (next, prev) = match pos {
                    Some(i) => (cells.get(i + 1).cloned(), i.checked_sub(1).and_then(|p| cells.get(p).cloned())),
                    None => (None, None),
                };
                *neighbors.borrow_mut() = (next, prev);
            } else {
                *neighbors.borrow_mut() = (None, None);
            }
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
            let rkey = row_keys[*index].clone();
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
                let width = state.column_width(&column.key).or(column.width);
                let mut cell = el().items_center();
                cell = match width {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if state.is_editing(&rkey, &column.key) && self.begin_edit.is_some() && let Some(factory) = &self.edit_acts {
                    let raw = text_input(state.edit(), t.typography.small)
                        .key(format!("{}-cell-edit", self.key))
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .color(c.text)
                        .placeholder(column.title.clone(), c.text_subtle)
                        .caret(c.text, c.selection);
                    let field = TextField::wrap(raw)
                        .single_line()
                        .label_opt(Some(format!("Edit {}", column.title)))
                        .placeholder_text(column.title.clone())
                        .with_edits(factory(&rkey, &column.key));
                    let editor = row()
                        .w_full()
                        .h((self.density - 8.0).max(28.0))
                        .px(6.0)
                        .items_center()
                        .radius(t.radius.sm)
                        .fill(c.surface)
                        .border(1.5, c.border_focus)
                        .child(field.build());
                    cell = cell.child(editor);
                } else if column.editable && self.begin_edit.is_some() {
                    let initial = (column.value)(data);
                    let inner = match &column.cell {
                        Some(build) => el().w_full().items_center().child(build(data)),
                        None => el().w_full().min_w(0.0).child(text(initial.clone()).font(t.typography.ui).color(c.text).truncate()),
                    };
                    let inner = align_cell(inner, column.align);
                    let mut button = HeadlessButton::new(inner)
                        .label(format!("Edit {} {}", column.title, rkey))
                        .build()
                        .key(format!("{}-edit-{}-{}", self.key, rkey, key_slug(&column.key)))
                        .w_full()
                        .radius(t.radius.xs)
                        .py(4.0)
                        .hover_fill(c.surface_hover)
                        .press_fill(c.surface_active);
                    if let Some(begin) = &self.begin_edit {
                        button = t.focus(button.chain_on_press(begin(&rkey, &column.key, &initial)));
                    }
                    cell = cell.child(button);
                } else {
                    cell = match &column.cell {
                        Some(build) => cell.child(build(data)),
                        None => cell.child(text((column.value)(data)).font(t.typography.ui).color(c.text).truncate()),
                    };
                }
                row_el = row_el.child(align_cell(cell.key(format!("{}-cell-{}-{}", self.key, rkey, key_slug(&column.key))), column.align));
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
                cell = match state.column_width(&column.key).or(column.width) {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if let Some(Some(value)) = footer_values.get(slot) {
                    cell = cell.child(text(value.clone()).font(t.typography.small_strong).color(c.text_muted).truncate());
                }
                foot = foot.child(align_cell(cell.key(format!("{}-foot-{}", self.key, key_slug(&column.key))), column.align));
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
        root
    }
}

/// Drag handle on the right edge of a column header: a hairline fades in on hover, dragging
/// moves a live accent guide and commits the new width on release, double-clicking resets it.
fn resize_handle(key: &str, column: &str, start_width: f32, factory: &ResizeFn, t: &Theme) -> El {
    let c = &t.colors;
    let slug = key_slug(column);
    let hovered = Rc::new(Cell::new(false));
    let dragging = Rc::new(Cell::new(false));
    let line_op: Live<f32> = Live::new(0.0);
    let guide: Live<[f32; 4]> = Live::new([4.0, 0.0, 2.0, HEADER_H]);
    let guide_op: Live<f32> = Live::new(0.0);

    let hover_line = line_op.clone();
    let hover_drag = dragging.clone();
    let hover_flag = hovered.clone();
    let on_hover = move |inside: bool, tx: &mut Tx| {
        tx.live_only();
        hover_flag.set(inside);
        hover_line.set(if hover_drag.get() { 1.0 } else if inside { 0.55 } else { 0.0 });
    };

    let drag_hovered = hovered.clone();
    let drag_line = line_op.clone();
    let drag_dragging = dragging.clone();
    let drag_guide = guide.clone();
    let drag_guide_op = guide_op.clone();
    let factory = factory.clone();
    let col_key = column.to_owned();
    let handler = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
        match d.phase {
            Phase::Down => {
                if d.clicks >= 2 {
                    d.data_rect[0] = -1.0;
                    factory(&col_key, None).call(state, tx);
                    return;
                }
                d.data_rect[0] = start_width;
                drag_dragging.set(true);
                drag_line.set(1.0);
                drag_guide.set([4.0, 0.0, 2.0, HEADER_H]);
                drag_guide_op.set(1.0);
                tx.live_only();
            }
            Phase::Move => {
                if d.data_rect[0] < 0.0 {
                    return;
                }
                let w = (start_width + d.dx).clamp(RESIZE_MIN, RESIZE_MAX);
                drag_guide.set([w - start_width + 4.0, 0.0, 2.0, HEADER_H]);
                tx.live_only();
            }
            Phase::Up => {
                let reset = d.data_rect[0] < 0.0;
                d.data_rect[0] = 0.0;
                drag_dragging.set(false);
                drag_line.set(if drag_hovered.get() { 0.55 } else { 0.0 });
                drag_guide_op.set(0.0);
                if !reset && d.dx.abs() >= 1.0 {
                    let w = (start_width + d.dx).clamp(RESIZE_MIN, RESIZE_MAX);
                    factory(&col_key, Some(w)).call(state, tx);
                } else {
                    tx.live_only();
                }
            }
        }
    });

    el().key(format!("{key}-resize-{slug}"))
        .pin(None, Some(0.0), Some(-5.0), Some(0.0))
        .w(10.0)
        .claims_drag_axis(true)
        .on_hover_change_any(on_hover)
        .on_drag_handler(handler)
        .child(
            el().key(format!("{key}-resize-line-{slug}"))
                .pin(Some(4.5), Some(10.0), None, Some(10.0))
                .w(1.0)
                .fill(c.border_strong)
                .live_opacity(&line_op)
                .a11y_hidden(),
        )
        .child(
            el().key(format!("{key}-resize-guide-{slug}"))
                .absolute(0.0, 0.0)
                .live_rect(&guide)
                .live_opacity(&guide_op)
                .fill(c.accent)
                .a11y_hidden(),
        )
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::table::TableAggregate;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    #[derive(Clone)]
    struct Row {
        id: String,
        name: String,
        role: String,
        team: String,
    }

    struct GridApp {
        grid: DataGridState,
        rows: Vec<Row>,
    }

    fn grid_view(s: &GridApp, _: &mut Cx<GridApp>) -> El {
        DataGrid::new("grid", &s.grid, &s.rows)
            .columns([
                DataGridColumn::new("name", "Name", |r: &Row| r.name.clone()).width(120.0).editable(true).footer(TableAggregate::Count),
                DataGridColumn::new("role", "Role", |r: &Row| r.role.clone()).width(120.0).editable(true),
                DataGridColumn::new("team", "Team", |r: &Row| r.team.clone()).editable(true),
            ])
            .row_key(|r: &Row| r.id.clone())
            .resizable(true)
            .on_column_resize(|s: &mut GridApp, column, width, _| match width {
                Some(w) => s.grid.set_column_width(column, w),
                None => s.grid.reset_column_width(column),
            })
            .on_column_settings(|s: &mut GridApp, action, _| match action {
                DataGridColumnAction::ToggleVisible(column) => s.grid.toggle_column(&column),
                DataGridColumnAction::SetMenuOpen(open) => s.grid.set_columns_open(open),
            })
            .editing(
                |s: &mut GridApp| &mut s.grid,
                |s, row, column, value, _tx| {
                    if let Some(r) = s.rows.iter_mut().find(|r| r.id == row) {
                        match column {
                            "name" => r.name = value.to_owned(),
                            "role" => r.role = value.to_owned(),
                            "team" => r.team = value.to_owned(),
                            _ => {}
                        }
                    }
                },
            )
            .build(&Theme::dark())
    }

    fn app() -> GridApp {
        GridApp {
            grid: DataGridState::new(),
            rows: vec![
                Row { id: "a".into(), name: "Ada".into(), role: "Engineer".into(), team: "Core".into() },
                Row { id: "b".into(), name: "Ben".into(), role: "Designer".into(), team: "Design".into() },
            ],
        }
    }

    fn frames(rt: &mut Runtime<GridApp>, t: &mut f64, n: usize) {
        for _ in 0..n {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    #[test]
    fn column_settings_opens_toggles_visibility_and_collapses() {
        let mut rt = Runtime::new(app(), grid_view, (700.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);
        assert!(rt.presented("grid-columns-panel-host").expect("panel host").0[3] < 1.0, "panel starts collapsed");

        rt.click("grid-columns-toggle");
        frames(&mut rt, &mut t, 50);
        assert!(rt.state.grid.columns_open(), "the columns button expands the panel");
        let height = rt.presented("grid-columns-panel-host").expect("panel host").0[3];
        assert!(height > 20.0, "the panel animates to its content height: {height}");

        rt.click("grid-column-role");
        frames(&mut rt, &mut t, 3);
        assert!(rt.state.grid.is_column_hidden("role"), "the checkbox hides the column");
        assert!(rt.presented("grid-sort-role").is_none(), "the hidden column leaves the header");

        rt.click("grid-columns-toggle");
        frames(&mut rt, &mut t, 60);
        assert!(!rt.state.grid.columns_open(), "the columns button collapses the panel");
        assert!(rt.presented("grid-columns-panel-host").expect("panel host").0[3] < 1.0, "the panel collapses back to zero height");
    }

    #[test]
    fn column_resize_drag_shows_a_guide_and_commits_the_width() {
        let mut rt = Runtime::new(app(), grid_view, (700.0, 300.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);
        let handle = rt.presented("grid-resize-name").expect("name resize handle").0;
        let (hx, hy) = (handle[0] + handle[2] * 0.5, handle[1] + handle[3] * 0.5);
        let role_before = rt.presented("grid-edit-a-role").expect("role cell").0;
        rt.pointer_move(hx, hy);
        frames(&mut rt, &mut t, 2);
        rt.pointer_down(hx, hy);
        rt.pointer_move(hx + 30.0, hy);
        frames(&mut rt, &mut t, 2);
        let (_, guide_op) = rt.presented("grid-resize-guide-name").expect("resize guide");
        assert!(guide_op > 0.9, "the live guide shows while dragging: {guide_op}");
        rt.pointer_move(hx + 60.0, hy);
        frames(&mut rt, &mut t, 2);
        rt.pointer_up(hx + 60.0, hy);
        frames(&mut rt, &mut t, 3);
        assert_eq!(rt.state.grid.column_width("name"), Some(180.0), "the drag commits 120 + 60 pt");
        assert!(rt.presented("grid-resize-guide-name").expect("resize guide").1 < 0.05, "the guide hides on release");
        let role_after = rt.presented("grid-edit-a-role").expect("role cell").0;
        assert!((role_after[0] - role_before[0] - 60.0).abs() < 1.0, "the following column shifts by the dragged width: {role_before:?} -> {role_after:?}");
    }

    #[test]
    fn inline_editing_commits_cancels_and_tabs_between_cells() {
        let mut rt = Runtime::new(app(), grid_view, (700.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        frames(&mut rt, &mut t, 2);

        rt.click("grid-edit-a-name");
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.grid.editing(), Some(("a", "name")));
        assert_eq!(rt.presented_focus_key().as_deref(), Some("grid-cell-edit"), "the editor takes focus");
        assert_eq!(rt.state.grid.edit().selected(), "Ada", "the seeded value is selected");
        for ch in "Grace".chars() {
            rt.key(KeyEvent { key: Key::Text(ch.to_string()), mods: Mods::NONE });
            frames(&mut rt, &mut t, 1);
        }
        assert_eq!(rt.state.grid.edit().text, "Grace", "typing replaces the selected value");
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::NONE });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.rows[0].name, "Grace", "Enter commits the draft");
        assert_eq!(rt.state.grid.editing(), None);
        assert!(rt.presented("grid-edit-a-name").is_some(), "the cell returns to its display button");

        rt.click("grid-edit-a-role");
        frames(&mut rt, &mut t, 2);
        rt.key(KeyEvent { key: Key::Text("X".to_string()), mods: Mods::NONE });
        frames(&mut rt, &mut t, 1);
        rt.key(KeyEvent { key: Key::Escape, mods: Mods::NONE });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.rows[0].role, "Engineer", "Escape discards the draft");
        assert_eq!(rt.state.grid.editing(), None);

        rt.click("grid-edit-a-role");
        frames(&mut rt, &mut t, 2);
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::NONE });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.grid.editing(), Some(("a", "team")), "Tab commits and moves to the next editable cell");
        assert_eq!(rt.presented_focus_key().as_deref(), Some("grid-cell-edit"), "the next editor takes focus");
        assert_eq!(rt.state.grid.edit().selected(), "Core");
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::SHIFT });
        frames(&mut rt, &mut t, 2);
        assert_eq!(rt.state.grid.editing(), Some(("a", "role")), "Shift+Tab moves back to the previous editable cell");
        assert_eq!(rt.state.grid.edit().selected(), "Engineer");
    }
}
