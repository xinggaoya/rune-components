
use super::*;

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
            default_column_width: 160.0,
            reorderable: false,
            server_rows: None,
        }
    }

    /// Fallback width used when dragging a resize handle on an auto-width column (default 160).
    pub fn default_column_width(mut self, width: f32) -> Self {
        self.default_column_width = width.clamp(RESIZE_MIN, RESIZE_MAX);
        self
    }

    /// Enables column reordering controls in the column-settings panel.
    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// Treats `rows` as the current server page and uses `total_rows` for pagination.
    /// Combine with [`DataGrid::on_sort`], [`DataGrid::on_page`] and [`DataGrid::search`] to
    /// request new pages from the server; client-side filtering/sorting/paging is skipped.
    pub fn server_rows(mut self, total_rows: usize) -> Self {
        self.server_rows = Some(total_rows);
        self
    }

    /// Exports every row and visible column as tab-separated values.
    pub fn export_tsv(&self) -> String {
        self.export_delimited('\t')
    }

    /// Exports every row and visible column as comma-separated values with CSV quoting.
    pub fn export_csv(&self) -> String {
        self.export_delimited(',')
    }

    fn export_delimited(&self, delimiter: char) -> String {
        let escape = |value: &str| -> String {
            let clean = value.replace(['\r', '\n'], " ");
            if clean.contains(delimiter) || clean.contains('"') {
                format!("\"{}\"", clean.replace('"', "\"\""))
            } else {
                clean
            }
        };
        let keys: Vec<String> = self.columns.iter().map(|c| c.key.clone()).collect();
        let order = self.state.ordered_columns(&keys);
        let visible: Vec<&DataGridColumn<T>> = order
            .iter()
            .filter_map(|key| self.columns.iter().find(|c| &c.key == key))
            .filter(|c| {
                if c.hidden {
                    self.state.is_column_hidden(&c.key)
                } else {
                    !self.state.is_column_hidden(&c.key)
                }
            })
            .collect();
        let mut out = String::new();
        out.push_str(&visible.iter().map(|c| escape(&c.title)).collect::<Vec<_>>().join(&delimiter.to_string()));
        out.push('\n');
        for row in self.rows {
            let line: Vec<String> = visible.iter().map(|c| escape(&(c.value)(row))).collect();
            out.push_str(&line.join(&delimiter.to_string()));
            out.push('\n');
        }
        out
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
}
