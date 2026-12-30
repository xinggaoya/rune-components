//! Tree and tree-table: hierarchical lists with expand/collapse, selection and tri-state checks.

use std::collections::HashSet;
use std::rc::Rc;

use rune::{Color, El, Icon, Key, KeyEvent, KeyHandler, StateAccess, Tx, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::Theme;

use crate::choice::Checkbox;
use crate::display::table::{TableAlign, TableCell};
use crate::style::{fill_template, glyph, hover_motion, key_slug};

/// A node of a [`Tree`].
#[derive(Clone, Debug)]
pub struct TreeNode {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
    disabled: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, disabled: false, children: Vec::new() }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn child(mut self, node: TreeNode) -> Self {
        self.children.push(node);
        self
    }

    pub fn children(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children.extend(nodes);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Child nodes.
    pub fn child_nodes(&self) -> &[TreeNode] {
        &self.children
    }
}

/// Application-owned state of a [`Tree`]: expanded ids, selection and checked ids.
#[derive(Clone, Debug, Default)]
pub struct TreeState {
    expanded: HashSet<String>,
    selected: Option<String>,
    checked: HashSet<String>,
}

impl TreeState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Expands every id in `ids`.
    pub fn expand_all(&mut self, ids: impl IntoIterator<Item = impl Into<String>>) {
        self.expanded.extend(ids.into_iter().map(Into::into));
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded.contains(id)
    }

    pub fn set_expanded(&mut self, id: &str, expanded: bool) {
        if expanded {
            self.expanded.insert(id.to_owned());
        } else {
            self.expanded.remove(id);
        }
    }

    /// Toggles expansion; returns whether the node is now expanded.
    pub fn toggle_expanded(&mut self, id: &str) -> bool {
        let now = !self.expanded.remove(id);
        if now {
            self.expanded.insert(id.to_owned());
        }
        now
    }

    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
    }

    pub fn is_checked(&self, id: &str) -> bool {
        self.checked.contains(id)
    }

    pub fn set_checked(&mut self, id: &str, checked: bool) {
        if checked {
            self.checked.insert(id.to_owned());
        } else {
            self.checked.remove(id);
        }
    }

    pub fn checked_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.checked.iter().cloned().collect();
        ids.sort();
        ids
    }
}

type ToggleFn = Rc<dyn Fn(&str) -> rune::TxHandler>;
type SelectFn = Rc<dyn Fn(&str, &mut Acts)>;
type CheckFn = Rc<dyn Fn(&str, bool) -> rune::TxHandler>;

/// Hierarchical tree view with expand/collapse, selection and optional tri-state checkboxes.
///
/// ```ignore
/// Tree::new("files", &s.files, &s.tree)
///     .checkable(true)
///     .on_toggle(|s: &mut App, id, _: &mut Tx| { s.tree.toggle_expanded(id); })
///     .on_select(|s: &mut App, id, _: &mut Tx| s.tree.select(id))
///     .on_check(|s: &mut App, id, checked, _: &mut Tx| s.tree.set_checked(id, checked))
///     .build(&theme)
/// ```
pub struct Tree<'a> {
    key: String,
    nodes: &'a [TreeNode],
    state: &'a TreeState,
    checkable: bool,
    selectable: bool,
    indent: f32,
    on_toggle: Option<ToggleFn>,
    on_select: Option<SelectFn>,
    on_check: Option<CheckFn>,
}

impl<'a> Tree<'a> {
    pub fn new(key: impl Into<String>, nodes: &'a [TreeNode], state: &'a TreeState) -> Self {
        Self {
            key: key.into(),
            nodes,
            state,
            checkable: false,
            selectable: true,
            indent: 16.0,
            on_toggle: None,
            on_select: None,
            on_check: None,
        }
    }

    pub fn checkable(mut self, checkable: bool) -> Self {
        self.checkable = checkable;
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Indentation per depth level in points (default 16).
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(8.0);
        self
    }

    /// Called with the node id when its expander is pressed or toggled by the keyboard.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    /// Called with the node id when a row is activated.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    /// Called with the node id and the requested checked state.
    pub fn on_check<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_check = Some(Rc::new(move |id: &str, checked: bool| {
            let f = f.clone();
            let id = id.to_owned();
            rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, checked, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut list = col().key(self.key.clone()).role("tree").focus_group().w_full().gap(1.0);
        let mut rows = Vec::new();
        flatten(self.nodes, 0, self.state, &mut rows);
        let mut meta: Vec<(String, Option<usize>, bool, bool, usize, String)> = Vec::with_capacity(rows.len());
        let mut stack: Vec<usize> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            while stack.last().is_some_and(|&p| rows[p].depth >= row.depth) {
                stack.pop();
            }
            let parent = stack.last().copied();
            meta.push((
                format!("{}-node-{}", self.key, key_slug(&row.node.id)),
                parent,
                row.has_children,
                row.expanded,
                row.depth,
                row.node.id.clone(),
            ));
            stack.push(i);
        }
        if let Some(toggle) = self.on_toggle.clone() {
            let handler = KeyHandler::from_erased(move |state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
                let Some(focused) = tx.focused() else {
                    return false;
                };
                let Some(index) = meta.iter().position(|m| m.0 == focused) else {
                    return false;
                };
                let (_, parent, has_children, expanded, depth, id) = &meta[index];
                match ev.key {
                    Key::Right => {
                        if !*has_children {
                            return false;
                        }
                        if !*expanded {
                            toggle(id).call(state, tx);
                            return true;
                        }
                        if let Some(next) = meta.get(index + 1)
                            && next.4 > *depth
                        {
                            tx.focus(next.0.clone(), tx.by_keys());
                            return true;
                        }
                        false
                    }
                    Key::Left => {
                        if *has_children && *expanded {
                            toggle(id).call(state, tx);
                            return true;
                        }
                        if let Some(parent) = *parent {
                            tx.focus(meta[parent].0.clone(), tx.by_keys());
                            return true;
                        }
                        false
                    }
                    _ => false,
                }
            });
            list = list.on_key_handler(handler);
        }
        for row in rows {
            list = list.child(tree_row(
                t,
                &self.key,
                &row,
                self.state,
                self.checkable,
                self.selectable,
                self.indent,
                self.on_toggle.as_ref(),
                self.on_select.as_ref(),
                self.on_check.as_ref(),
            ));
        }
        list
    }
}

struct FlatRow<'a> {
    node: &'a TreeNode,
    depth: usize,
    has_children: bool,
    expanded: bool,
    descendants: Vec<&'a str>,
}

fn flatten<'a>(nodes: &'a [TreeNode], depth: usize, state: &TreeState, out: &mut Vec<FlatRow<'a>>) {
    for node in nodes {
        let has_children = !node.children.is_empty();
        let expanded = state.is_expanded(&node.id);
        let mut descendants = Vec::new();
        collect_ids(&node.children, &mut descendants);
        out.push(FlatRow { node, depth, has_children, expanded, descendants });
        if has_children && expanded {
            flatten(&node.children, depth + 1, state, out);
        }
    }
}

fn collect_ids<'a>(nodes: &'a [TreeNode], out: &mut Vec<&'a str>) {
    for node in nodes {
        out.push(node.id.as_str());
        collect_ids(&node.children, out);
    }
}

#[allow(clippy::too_many_arguments)]
fn tree_row(
    t: &Theme,
    root_key: &str,
    row_data: &FlatRow<'_>,
    state: &TreeState,
    checkable: bool,
    selectable: bool,
    indent: f32,
    on_toggle: Option<&ToggleFn>,
    on_select: Option<&SelectFn>,
    on_check: Option<&CheckFn>,
) -> El {
    let c = &t.colors;
    let node = row_data.node;
    let selected = state.selected() == Some(node.id.as_str());
    let expanded = row_data.expanded;
    let row_key = format!("{root_key}-node-{}", key_slug(&node.id));
    let mut visual = row()
        .key("row")
        .w_full()
        .min_h(32.0)
        .pl(6.0 + row_data.depth as f32 * indent)
        .pr(8.0)
        .gap(6.0)
        .items_center()
        .radius(t.radius.sm)
        .fill(if selected { c.accent_soft } else { Color::TRANSPARENT });
    if !node.disabled && selectable {
        visual = visual
            .hover_fill(if selected { c.accent_soft_hover } else { c.surface_hover })
            .press_fill(if selected { c.accent_soft } else { c.surface_active });
    }
    let mut visual = hover_motion(visual);
    // Expander (or spacer).
    if row_data.has_children {
        let chevron_icon: &'static Icon = if expanded { &rune_icons::CHEVRON_DOWN } else { &rune_icons::CHEVRON_RIGHT };
        let mut acts = Acts::new();
        if let Some(toggle) = on_toggle
            && !node.disabled {
                acts.press_handler(toggle(&node.id));
            }
        let button = row()
            .key(format!("{row_key}-toggle"))
            .role("button")
            .label(if expanded { fill_template(&t.labels.collapse_item, &[("{label}", &node.label)]) } else { fill_template(&t.labels.expand_item, &[("{label}", &node.label)]) })
            .expanded(expanded)
            .size(20.0, 20.0)
            .center()
            .radius(t.radius.xs)
            .hover_fill(c.surface_hover)
            .press_fill(c.surface_active)
            .child(glyph(chevron_icon, 12.0, if node.disabled { c.text_disabled } else { c.text_muted }));
        let button = hover_motion(button);
        visual = visual.child(acts.apply(button.focusable(!node.disabled).press_on_return(), !node.disabled));
    } else {
        visual = visual.child(el().size(20.0, 20.0));
    }
    if checkable {
        let descendants = &row_data.descendants;
        let checked_children = descendants.iter().filter(|id| state.is_checked(id)).count();
        let checked = state.is_checked(&node.id) || (!descendants.is_empty() && checked_children == descendants.len());
        let partial = !checked && checked_children > 0;
        let mut checkbox = Checkbox::new(checked)
            .indeterminate(partial)
            .label(fill_template(&t.labels.select_item, &[("{label}", &node.label)]))
            .hide_label()
            .disabled(node.disabled || on_check.is_none())
            .build(t)
            .key(format!("{row_key}-check"));
        if let Some(check) = on_check
            && !node.disabled {
                checkbox = checkbox.chain_on_press(check(&node.id, !checked));
                for id in descendants {
                    checkbox = checkbox.chain_on_press(check(id, !checked));
                }
            }
        visual = visual.child(checkbox);
    }
    if let Some(icon) = node.icon {
        visual = visual.child(glyph(icon, 14.0, if node.disabled { c.text_disabled } else if selected { c.text_accent } else { c.text_muted }));
    }
    visual = visual.child(
        text(node.label.clone())
            .grow(1.0)
            .truncate()
            .font(t.typography.ui)
            .color(if node.disabled { c.text_disabled } else if selected { c.text_accent } else { c.text }),
    );
    let mut acts = Acts::new();
    if let Some(select) = on_select
        && !node.disabled && selectable {
            select(&node.id, &mut acts);
        }
    let mut row_el = HeadlessButton::new(visual)
        .label(node.label.clone())
        .disabled(node.disabled || !selectable)
        .with_acts(acts)
        .build()
        .role("treeitem")
        .a11y_selected(selected)
        .level((row_data.depth + 1) as u32)
        .focus_selected(selected);
    if row_data.has_children {
        row_el = row_el.expanded(expanded);
    }
    if node.disabled {
        row_el = row_el.disabled(true);
    }
    row_el = t.focus(row_el).key(row_key);
    row_el
}

// ============================================================================================
// TreeTable
// ============================================================================================

/// A row of a [`TreeTable`]: id plus cell contents in column order.
pub struct TreeTableRow {
    id: String,
    cells: Vec<TableCell>,
    children: Vec<TreeTableRow>,
}

impl TreeTableRow {
    pub fn new(id: impl Into<String>, cells: impl IntoIterator<Item = impl Into<TableCell>>) -> Self {
        Self { id: id.into(), cells: cells.into_iter().map(Into::into).collect(), children: Vec::new() }
    }

    pub fn child(mut self, row: TreeTableRow) -> Self {
        self.children.push(row);
        self
    }

    pub fn children(mut self, rows: impl IntoIterator<Item = TreeTableRow>) -> Self {
        self.children.extend(rows);
        self
    }
}

/// Column of a [`TreeTable`].
pub struct TreeTableColumn {
    title: String,
    width: Option<f32>,
    align: TableAlign,
}

impl TreeTableColumn {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), width: None, align: TableAlign::Start }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }
}

/// Table whose first column is a collapsible tree.
pub struct TreeTable<'a> {
    key: String,
    columns: Vec<TreeTableColumn>,
    rows: &'a [TreeTableRow],
    state: &'a TreeState,
    on_toggle: Option<ToggleFn>,
    on_select: Option<SelectFn>,
}

impl<'a> TreeTable<'a> {
    pub fn new(key: impl Into<String>, columns: impl IntoIterator<Item = TreeTableColumn>, rows: &'a [TreeTableRow], state: &'a TreeState) -> Self {
        Self { key: key.into(), columns: columns.into_iter().collect(), rows, state, on_toggle: None, on_select: None }
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            rune::TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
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
        for (index, column) in self.columns.iter().enumerate() {
            let mut cell = el().items_center();
            cell = match column.width {
                Some(w) => cell.w(w),
                None if index == 0 => cell.grow(2.0).min_w(0.0),
                None => cell.grow(1.0).min_w(0.0),
            };
            cell = cell.role("columnheader").child(text(column.title.clone()).font(t.typography.small_strong).color(c.text_muted).truncate());
            header = header.child(align_tree_cell(cell, column.align));
        }
        let mut body = col().key("body").role("rowgroup").w_full();
        let mut flat: Vec<(&TreeTableRow, usize, bool, bool)> = Vec::new();
        flatten_tree_table(self.rows, 0, self.state, &mut flat);
        let total = flat.len();
        for (index, (node, depth, has_children, expanded)) in flat.into_iter().enumerate() {
            let selected = self.state.selected() == Some(node.id.as_str());
            let row_key = format!("{}-row-{}", self.key, key_slug(&node.id));
            let mut row_el = row()
                .role("row")
                .a11y_selected(selected)
                .level((depth + 1) as u32)
                .w_full()
                .min_h(40.0)
                .px(12.0)
                .gap(12.0)
                .items_center()
                .fill(if selected { c.accent_soft } else { Color::TRANSPARENT });
            if index + 1 < total {
                row_el = row_el.border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
            }
            if !selected {
                row_el = row_el.hover_fill(c.surface_hover).press_fill(c.surface_active);
            }
            for (ci, (column, content)) in self.columns.iter().zip(node.cells.iter()).enumerate() {
                let mut cell = el().role("gridcell").focusable(true).items_center();
                cell = match column.width {
                    Some(w) => cell.w(w),
                    None if ci == 0 => cell.grow(2.0).min_w(0.0),
                    None => cell.grow(1.0).min_w(0.0),
                };
                if ci == 0 {
                    let mut tree_cell = row().gap(6.0).items_center().w_full();
                    tree_cell = tree_cell.child(el().w(depth as f32 * 16.0));
                    if has_children {
                        let chevron_icon: &'static Icon = if expanded { &rune_icons::CHEVRON_DOWN } else { &rune_icons::CHEVRON_RIGHT };
                        let mut acts = Acts::new();
                        if let Some(toggle) = &self.on_toggle {
                            acts.press_handler(toggle(&node.id));
                        }
                        let button = row()
                            .role("button")
                            .label(if expanded { t.labels.collapse.clone() } else { t.labels.expand.clone() })
                            .size(20.0, 20.0)
                            .center()
                            .radius(t.radius.xs)
                            .hover_fill(c.surface_hover)
                            .press_fill(c.surface_active)
                            .child(glyph(chevron_icon, 12.0, c.text_muted));
                        tree_cell = tree_cell.child(acts.apply(button.focusable(true).press_on_return(), true));
                    } else {
                        tree_cell = tree_cell.child(el().size(20.0, 20.0));
                    }
                    tree_cell = tree_cell.child(match content {
                        TableCell::Text(value) => text(value.clone()).font(t.typography.ui).color(c.text).truncate(),
                        TableCell::El(content) => content.clone(),
                    });
                    cell = cell.child(tree_cell);
                } else {
                    cell = match content {
                        TableCell::Text(value) => cell.child(text(value.clone()).font(t.typography.ui).color(c.text).truncate()),
                        TableCell::El(content) => cell.child(content.clone()),
                    };
                }
                row_el = row_el.child(align_tree_cell(cell, column.align));
            }
            if let Some(select) = &self.on_select {
                let mut acts = Acts::new();
                select(&node.id, &mut acts);
                let button = HeadlessButton::new(row_el).label(node.id.clone()).with_acts(acts).build();
                body = body.child(t.focus(button).key(row_key));
            } else {
                body = body.child(row_el.key(row_key));
            }
        }
        col()
            .key(self.key.clone())
            .role("treegrid")
            .focus_group()
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
            .child(header)
            .child(body)
    }
}

fn flatten_tree_table<'a>(rows: &'a [TreeTableRow], depth: usize, state: &TreeState, out: &mut Vec<(&'a TreeTableRow, usize, bool, bool)>) {
    for row in rows {
        let has_children = !row.children.is_empty();
        let expanded = state.is_expanded(&row.id);
        out.push((row, depth, has_children, expanded));
        if has_children && expanded {
            flatten_tree_table(&row.children, depth + 1, state, out);
        }
    }
}

fn align_tree_cell(el: El, align: TableAlign) -> El {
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
    fn tree_state_expands_selects_and_checks() {
        let mut state = TreeState::new();
        assert!(!state.is_expanded("a"));
        assert!(state.toggle_expanded("a"));
        assert!(state.is_expanded("a"));
        assert!(!state.toggle_expanded("a"));
        state.select("b");
        assert_eq!(state.selected(), Some("b"));
        state.set_checked("c", true);
        assert!(state.is_checked("c"));
        assert_eq!(state.checked_ids(), vec!["c".to_owned()]);
        state.expand_all(["x", "y"]);
        assert!(state.is_expanded("x") && state.is_expanded("y"));
    }

    #[test]
    fn tree_keyboard_right_expands_and_left_returns_to_parent() {
        use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

        struct TreeApp {
            tree: TreeState,
        }

        fn nodes() -> Vec<TreeNode> {
            vec![
                TreeNode::new("src", "src").child(TreeNode::new("components", "components")),
                TreeNode::new("readme", "README.md"),
            ]
        }

        fn tree_view(s: &TreeApp, _: &mut Cx<TreeApp>) -> El {
            let t = Theme::dark();
            let nodes = nodes();
            col().key("root").size(260.0, 260.0).padding(8.0).child(
                Tree::new("files", &nodes, &s.tree)
                    .on_toggle(|s: &mut TreeApp, id, _| {
                        s.tree.toggle_expanded(id);
                    })
                    .on_select(|s: &mut TreeApp, id, _| s.tree.select(id))
                    .build(&t),
            )
        }

        fn press(rt: &mut Runtime<TreeApp>, time: &mut f64, key: Key, mods: Mods) {
            rt.key(KeyEvent { key, mods });
            for _ in 0..2 {
                *time += 1.0 / 60.0;
                rt.frame(*time);
            }
        }

        let mut rt = Runtime::new(TreeApp { tree: TreeState::new() }, tree_view, (280.0, 280.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let mut time = 2.0 / 60.0;
        press(&mut rt, &mut time, Key::Tab, Mods::NONE);
        press(&mut rt, &mut time, Key::Right, Mods::NONE);
        assert!(rt.state.tree.is_expanded("src"), "Right expands a collapsed parent");
        press(&mut rt, &mut time, Key::Right, Mods::NONE);
        press(&mut rt, &mut time, Key::Enter, Mods::NONE);
        assert_eq!(rt.state.tree.selected(), Some("components"), "Right on an expanded parent moves to its first child");
        press(&mut rt, &mut time, Key::Left, Mods::NONE);
        press(&mut rt, &mut time, Key::Enter, Mods::NONE);
        assert_eq!(rt.state.tree.selected(), Some("src"), "Left on a collapsed child returns to its parent");
        press(&mut rt, &mut time, Key::Left, Mods::NONE);
        assert!(!rt.state.tree.is_expanded("src"), "Left collapses an expanded parent");
    }
}
