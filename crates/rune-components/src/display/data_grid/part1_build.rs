use super::*;

impl<'a, T: 'static> DataGrid<'a, T> {
    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let state = self.state;
        let query = self.search.map(|e| e.text.trim().to_lowercase()).unwrap_or_default();
        let column_hidden = |col: &DataGridColumn<T>| {
            // `.hidden(true)` sets the resting state; toggling through `DataGridState` flips it
            // so an initially hidden column can be shown again from the settings panel.
            if col.hidden { !state.is_column_hidden(&col.key) } else { state.is_column_hidden(&col.key) }
        };
        let defined_keys: Vec<String> = self.columns.iter().map(|col| col.key.clone()).collect();
        let ordered = state.ordered_columns(&defined_keys);
        let mut ordered_visible: Vec<(usize, &DataGridColumn<T>)> = ordered
            .iter()
            .filter_map(|key| self.columns.iter().position(|col| &col.key == key).map(|i| (i, &self.columns[i])))
            .filter(|(_, col)| !column_hidden(col))
            .collect();
        let (left_pinned, middle, right_pinned): (Vec<_>, Vec<_>, Vec<_>) = {
            let mut left = Vec::new();
            let mut middle = Vec::new();
            let mut right = Vec::new();
            for item in ordered_visible.drain(..) {
                match item.1.pin {
                    Some(ColumnPin::Left) => left.push(item),
                    Some(ColumnPin::Right) => right.push(item),
                    None => middle.push(item),
                }
            }
            (left, middle, right)
        };
        let mut visible: Vec<(usize, &DataGridColumn<T>)> = Vec::with_capacity(left_pinned.len() + middle.len() + right_pinned.len());
        visible.extend(left_pinned);
        visible.extend(middle);
        visible.extend(right_pinned);
        let mut pin_offsets: HashMap<String, (ColumnPin, f32)> = HashMap::new();
        let mut offset = 0.0;
        for (_, col) in &visible {
            if col.pin == Some(ColumnPin::Left) {
                pin_offsets.insert(col.key.clone(), (ColumnPin::Left, offset));
                offset += state.column_width(&col.key).or(col.width).unwrap_or(self.default_column_width) + 12.0;
            }
        }
        offset = 0.0;
        for (_, col) in visible.iter().rev() {
            if col.pin == Some(ColumnPin::Right) {
                pin_offsets.insert(col.key.clone(), (ColumnPin::Right, offset));
                offset += state.column_width(&col.key).or(col.width).unwrap_or(self.default_column_width) + 12.0;
            }
        }
        let row_keys: Vec<String> = self
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| self.row_key.as_ref().map(|f| f(row)).unwrap_or_else(|| format!("row-{index}")))
            .collect();

        state.sync_query(&query);
        let server_page = self.server_rows.is_some();
        // ---- pipeline: filter ----
        let mut indices: Vec<usize> = if server_page {
            (0..self.rows.len()).collect()
        } else {
            (0..self.rows.len())
                .filter(|i| {
                    if query.is_empty() {
                        return true;
                    }
                    visible.iter().any(|(_, col)| (col.value)(&self.rows[*i]).to_lowercase().contains(&query))
                })
                .collect()
        };
        // ---- sort (multi-column, priority order) ----
        if !server_page {
            let sort_specs: Vec<(&DataGridColumn<T>, bool, SortDirection)> = state
                .sorts()
                .iter()
                .filter_map(|sort| {
                    visible.iter().find(|(_, c)| c.key == sort.column).map(|(_, col)| {
                        let numeric = !indices.is_empty()
                            && indices.iter().all(|&i| {
                                (col.value)(&self.rows[i]).trim().parse::<f64>().ok().is_some_and(|value| value.is_finite())
                            });
                        (*col, numeric, sort.direction)
                    })
                })
                .collect();
            if !sort_specs.is_empty() {
                indices.sort_by(|a, b| {
                    for (col, numeric, direction) in &sort_specs {
                        let va = (col.value)(&self.rows[*a]);
                        let vb = (col.value)(&self.rows[*b]);
                        let ord = if *numeric {
                            match (va.trim().parse::<f64>(), vb.trim().parse::<f64>()) {
                                (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                                _ => std::cmp::Ordering::Equal,
                            }
                        } else {
                            va.to_lowercase().cmp(&vb.to_lowercase())
                        };
                        let ord = if *direction == SortDirection::Descending { ord.reverse() } else { ord };
                        if ord != std::cmp::Ordering::Equal {
                            return ord;
                        }
                    }
                    std::cmp::Ordering::Equal
                });
            }
        }
        let filtered_total = self.server_rows.unwrap_or(indices.len());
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
        let page_indices: Vec<usize> = if server_page || page_size == 0 {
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
            let toggleable: Vec<&DataGridColumn<T>> = ordered
                .iter()
                .filter_map(|key| self.columns.iter().find(|col| &col.key == key))
                .collect();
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
                if self.reorderable {
                    let mut entry = row().key(format!("{}-column-entry-{}", self.key, key_slug(&col.key))).gap(4.0).items_center();
                    let mut left_acts = Acts::new();
                    let mut right_acts = Acts::new();
                    if let Some(cb) = &self.on_column_settings {
                        cb(DataGridColumnAction::MoveColumn(col.key.clone(), -1), &mut left_acts);
                        cb(DataGridColumnAction::MoveColumn(col.key.clone(), 1), &mut right_acts);
                    }
                    let move_left = IconButton::new(&rune_icons::CHEVRON_LEFT)
                        .label(fill_template(&t.labels.move_item_left, &[("{title}", &col.title)]))
                        .variant(IconButtonVariant::Ghost)
                        .size(ControlSize::Mini)
                        .with_acts(left_acts)
                        .build(t)
                        .key(format!("{}-column-left-{}", self.key, key_slug(&col.key)));
                    let move_right = IconButton::new(&rune_icons::CHEVRON_RIGHT)
                        .label(fill_template(&t.labels.move_item_right, &[("{title}", &col.title)]))
                        .variant(IconButtonVariant::Ghost)
                        .size(ControlSize::Mini)
                        .with_acts(right_acts)
                        .build(t)
                        .key(format!("{}-column-right-{}", self.key, key_slug(&col.key)));
                    entry = entry.child(move_left).child(toggle).child(move_right);
                    panel = panel.child(entry);
                } else {
                    panel = panel.child(t.focus(toggle));
                }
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
            .role("row")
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
            let indicator = state.sort_indicator(&column.key);
            let mut cell = el().role("columnheader").items_center().h_full();
            if column.sortable {
                cell = cell.sorted(indicator.map(|d| d == SortDirection::Ascending));
            }
            cell = match width {
                Some(w) => cell.w(w),
                None => cell.grow(1.0).min_w(0.0),
            };
            let label_row = row().gap(4.0).items_center().w_full().child(
                text(column.title.clone()).font(t.typography.small_strong).color(c.text_muted).truncate(),
            );
            if column.sortable {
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
                    .label(fill_template(&t.labels.sort_by, &[("{title}", &column.title)]))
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
                cell = cell.child(resize_handle(self.key, &column.key, width.unwrap_or(self.default_column_width), factory, t));
            }
            let cell = pin_cell(cell, pin_offsets.get(&column.key), c.surface_sunken);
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
        let mut body = col().key("body").role("rowgroup").w_full();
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
                .role("row")
                .a11y_selected(selectable && selected)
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
                        .label(fill_template(&t.labels.select_row, &[("{key}", &rkey)]))
                        .hide_label()
                        .with_acts(acts)
                        .build(t)
                        .key(format!("{}-select-{}", self.key, rkey)),
                );
            }
            for (_, column) in &visible {
                let width = state.column_width(&column.key).or(column.width);
                let pin = pin_offsets.get(&column.key);
                let pinned_bg = if selected { c.accent_soft } else { c.surface };
                let mut cell = el().role("gridcell").focusable(true).items_center();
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
                        .label_opt(Some(fill_template(&t.labels.edit_cell, &[("{title}", &column.title)])))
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
                        .label(fill_template(&t.labels.edit_cell_row, &[("{title}", &column.title), ("{key}", &rkey)]))
                        .build()
                        .key(format!("{}-edit-{}-{}", self.key, rkey, key_slug(&column.key)))
                        .w_full()
                        .radius(t.radius.xs)
                        .py(4.0)
                        .hover_fill(c.surface_hover)
                        .press_fill(c.surface_active);
                    if let Some(begin) = &self.begin_edit {
                        let click = begin(&rkey, &column.key, &initial);
                        let double = begin(&rkey, &column.key, &initial);
                        button = t.focus(button.chain_on_press(click).on_double_press(double));
                    }
                    cell = cell.child(button);
                } else {
                    cell = match &column.cell {
                        Some(build) => cell.child(build(data)),
                        None => cell.child(text((column.value)(data)).font(t.typography.ui).color(c.text).truncate()),
                    };
                }
                if let Some(plain) = column.cell.is_none().then(|| (column.value)(data)) {
                    cell = cell.label(plain);
                }
                let cell = pin_cell(cell, pin, pinned_bg);
                row_el = row_el.child(align_cell(cell.key(format!("{}-cell-{}-{}", self.key, rkey, key_slug(&column.key))), column.align));
            }
            body = body.child(row_el);
        }

        let mut grid = col()
            .key(format!("{}-grid", self.key))
            .role("grid")
            .focus_group()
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
                .role("row")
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
                let mut cell = el().role("gridcell").items_center();
                cell = match state.column_width(&column.key).or(column.width) {
                    Some(w) => cell.w(w),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if let Some(Some(value)) = footer_values.get(slot) {
                    cell = cell.child(text(value.clone()).font(t.typography.small_strong).color(c.text_muted).truncate());
                }
                let cell = pin_cell(cell, pin_offsets.get(&column.key), c.surface_sunken);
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
