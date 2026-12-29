//! Cascading and tree selectors plus the @-mention field.

use std::collections::HashSet;
use std::rc::Rc;

use rune::{El, HasPopup, Icon, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, Placement, Popover as HeadlessPopover, TextField};
use rune_tokens::{ControlSize, ElevationLevel, Theme};

use crate::{TreeNode, TreeState};
use crate::primitives::ScrollArea;
use crate::style::{glyph, key_slug};

type ActionFn = Rc<dyn Fn(&mut Acts)>;
type CloseFactory = Rc<dyn Fn() -> TxHandler>;

// ============================================================================================
// Cascader
// ============================================================================================

/// One node of a [`Cascader`]; nodes with children expand into the next column.
#[derive(Clone, Debug)]
pub struct CascaderOption {
    value: String,
    label: String,
    disabled: bool,
    children: Vec<CascaderOption>,
}

impl CascaderOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), disabled: false, children: Vec::new() }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn child(mut self, child: CascaderOption) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = CascaderOption>) -> Self {
        self.children.extend(children);
        self
    }
}

/// Path selected in a [`Cascader`] (one value per level).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CascaderState {
    pub path: Vec<String>,
}

impl CascaderState {
    pub fn new(path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { path: path.into_iter().map(Into::into).collect() }
    }

    pub fn clear(&mut self) {
        self.path.clear();
    }

    /// Labels along the selected path.
    pub fn labels(&self, options: &[CascaderOption]) -> Vec<String> {
        let mut out = Vec::new();
        let mut level = options;
        for value in &self.path {
            let Some(found) = level.iter().find(|o| &o.value == value) else { break };
            out.push(found.label.clone());
            level = &found.children;
        }
        out
    }
}

struct CascaderActions {
    pick: Rc<dyn Fn(Vec<String>, &mut Acts)>,
    clear: Rc<dyn Fn(&mut Acts)>,
}

/// Multi-column cascading selector.
///
/// ```ignore
/// Cascader::new("region", &s.regions, &s.region_state)
///     .label("Region")
///     .open(s.region_open)
///     .on_state(|s: &mut App| &mut s.region_state)
///     .on_toggle(|s: &mut App| s.region_open = !s.region_open)
///     .on_close(|s: &mut App| s.region_open = false)
///     .on_change(|s: &mut App, path, _: &mut Tx| s.region_path = path)
///     .build(&theme, &mut layer);
/// ```
pub struct Cascader<'a> {
    key: String,
    options: &'a [CascaderOption],
    state: &'a CascaderState,
    open: bool,
    label: Option<String>,
    placeholder: Option<String>,
    width: Option<f32>,
    disabled: bool,
    clearable: bool,
    placement: Placement,
    actions: Option<CascaderActions>,
    on_toggle: Option<ActionFn>,
    on_close: Option<CloseFactory>,
    on_change: Option<Rc<dyn Fn(Vec<String>) -> TxHandler>>,
}

impl<'a> Cascader<'a> {
    pub fn new(key: impl Into<String>, options: &'a [CascaderOption], state: &'a CascaderState) -> Self {
        Self {
            key: key.into(),
            options,
            state,
            open: false,
            label: None,
            placeholder: None,
            width: None,
            disabled: false,
            clearable: true,
            placement: Placement::BottomStart,
            actions: None,
            on_toggle: None,
            on_close: None,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the [`CascaderState`] in app state so option presses update the path.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut CascaderState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CascaderState> = Rc::new(f);
        let p = f.clone();
        let pick = Rc::new(move |path: Vec<String>, acts: &mut Acts| {
            let p = p.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                p(s).path = path.clone();
                tx.instant();
            });
        });
        let c = f.clone();
        let clear = Rc::new(move |acts: &mut Acts| {
            let c = c.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                c(s).clear();
                tx.instant();
            });
        });
        self.actions = Some(CascaderActions { pick, clear });
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Called with the full path when a leaf option is chosen.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |path: Vec<String>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, path.clone(), tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let labels = self.state.labels(self.options);
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_placeholder.clone());
        let (summary, ink) = if labels.is_empty() {
            (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle })
        } else {
            (labels.join(" / "), if self.disabled { c.text_disabled } else { c.text })
        };
        let mut visual = row()
            .w_full()
            .h(t.field_height(ControlSize::Regular))
            .px(t.field_padding_x(ControlSize::Regular))
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(ControlSize::Regular))
            .fill(c.surface)
            .border(1.0, if self.disabled { c.border_disabled } else { c.border });
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual.child(text(summary).font(t.typography.ui).color(ink).grow(1.0).truncate());
        if self.clearable && !labels.is_empty() && !self.disabled {
            if let Some(actions) = &self.actions {
                let mut acts = Acts::new();
                (actions.clear)(&mut acts);
                let x = row()
                    .key("clear")
                    .role("button")
                    .label(t.labels.clear.clone())
                    .size(20.0, 20.0)
                    .center()
                    .radius(t.radius.sm)
                    .hover_fill(c.surface_hover)
                    .child(glyph(&rune_icons::X, 11.0, c.text_muted));
                visual = visual.child(acts.apply(x.focusable(true).press_on_return(), true));
            }
        }
        visual = visual.child(glyph(
            if self.open { &rune_icons::CHEVRON_UP } else { &rune_icons::CHEVRON_DOWN },
            14.0,
            if self.disabled { c.text_disabled } else { c.text_subtle },
        ));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| "Cascader".to_owned()))
            .disabled(self.disabled)
            .with_acts(toggle_acts)
            .build()
            .role("combobox");
        trigger = match self.width {
            Some(w) => trigger.w(w),
            None => trigger.w_full(),
        };
        trigger = t.focus(trigger).key(format!("{}-trigger", self.key));

        let close = self.on_close.as_ref().map(|f| f());
        let mut pop = HeadlessPopover::new(&self.key)
            .role("group")
            .has_popup(Some(HasPopup::Listbox))
            .open(self.open)
            .placement(self.placement)
            .gap(4.0)
            .wrap_trigger(false)
            .label(self.label.clone().unwrap_or_else(|| "Options".to_owned()))
            .trigger(trigger);
        if self.open {
            let mut columns = row().key("columns").gap(2.0).padding(6.0);
            let mut level: &[CascaderOption] = self.options;
            let mut path: Vec<String> = Vec::new();
            loop {
                let expanded = self.state.path.get(path.len()).cloned();
                let mut column = col().key(format!("{}-col-{}", self.key, path.len())).w(168.0).gap(2.0).padding(2.0);
                let mut descend: Option<&[CascaderOption]> = None;
                for option in level {
                    let selected = expanded.as_deref() == Some(option.value.as_str());
                    let mut item = row()
                        .key(format!("option-{}", key_slug(&option.value)))
                        .w_full()
                        .min_h(32.0)
                        .px(8.0)
                        .gap(6.0)
                        .items_center()
                        .radius(t.radius.sm)
                        .fill(if selected { c.accent_soft } else { rune::Color::TRANSPARENT })
                        .child(
                            text(option.label.clone())
                                .font(t.typography.ui)
                                .color(if option.disabled {
                                    c.text_disabled
                                } else if selected {
                                    c.text_accent
                                } else {
                                    c.text
                                })
                                .grow(1.0)
                                .truncate(),
                        );
                    if !option.children.is_empty() {
                        item = item.child(glyph(&rune_icons::CHEVRON_RIGHT, 12.0, c.text_subtle));
                    } else if selected {
                        item = item.child(glyph(&rune_icons::CHECK, 13.0, c.text_accent));
                    }
                    if selected && !option.children.is_empty() {
                        descend = Some(&option.children);
                    }
                    let mut acts = Acts::new();
                    if let Some(actions) = &self.actions {
                        if !option.disabled {
                            let mut next = path.clone();
                            next.push(option.value.clone());
                            (actions.pick)(next.clone(), &mut acts);
                        }
                    }
                    let mut button = HeadlessButton::new(if selected { item } else { item.hover_fill(c.surface_hover) })
                        .label(option.label.clone())
                        .disabled(option.disabled)
                        .with_acts(acts)
                        .build()
                        .role("option")
                        .a11y_selected(selected)
                        .focus_selected(selected);
                    if option.children.is_empty() && !option.disabled {
                        let mut next = path.clone();
                        next.push(option.value.clone());
                        if let Some(change) = &self.on_change {
                            button = button.chain_on_press(change(next));
                        }
                        if let Some(close) = &close {
                            button = button.chain_on_press(close.clone());
                        }
                    }
                    column = column.child(t.focus(button));
                }
                columns = columns.child(column);
                match descend {
                    Some(children) => {
                        path.push(expanded.unwrap_or_default());
                        level = children;
                    }
                    None => break,
                }
            }
            let panel = col()
                .key("panel")
                .fill(c.overlay)
                .border(1.0, c.border)
                .radius(t.radius.lg)
                .clip_rounded(t.radius.lg);
            let panel_key = format!("{}-columns", self.key);
            let panel = t.elevate(panel, ElevationLevel::Floating).child(
                ScrollArea::horizontal().key(panel_key).child(columns).build(t).max_w(540.0),
            );
            pop = pop.content(panel);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(rune::Transition::scale(0.97)).build(layer)
    }
}

// ============================================================================================
// TreeSelect
// ============================================================================================

/// Application-owned state of a [`TreeSelect`]: expanded nodes and the chosen node id.
#[derive(Clone, Debug, Default)]
pub struct TreeSelectState {
    expanded: HashSet<String>,
    selected: Option<String>,
}

impl TreeSelectState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
    }

    pub fn clear(&mut self) {
        self.selected = None;
    }

    pub fn toggle_expanded(&mut self, id: &str) {
        if !self.expanded.remove(id) {
            self.expanded.insert(id.to_owned());
        }
    }

    pub fn set_expanded(&mut self, id: &str, expanded: bool) {
        if expanded {
            self.expanded.insert(id.to_owned());
        } else {
            self.expanded.remove(id);
        }
    }

    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded.contains(id)
    }
}

struct TreeSelectActions {
    toggle: Rc<dyn Fn(String, &mut Acts)>,
    select: Rc<dyn Fn(String, &mut Acts)>,
    clear: Rc<dyn Fn(&mut Acts)>,
}

/// Single-select dropdown whose options form an expandable tree.
///
/// ```ignore
/// TreeSelect::new("category", &s.categories, &s.category_state)
///     .label("Category")
///     .open(s.category_open)
///     .on_state(|s: &mut App| &mut s.category_state)
///     .on_toggle(|s: &mut App| s.category_open = !s.category_open)
///     .on_close(|s: &mut App| s.category_open = false)
///     .on_select(|s: &mut App, id, _: &mut Tx| s.category = id.to_owned())
///     .build(&theme, &mut layer);
/// ```
pub struct TreeSelect<'a> {
    key: String,
    nodes: &'a [TreeNode],
    state: &'a TreeSelectState,
    open: bool,
    label: Option<String>,
    placeholder: Option<String>,
    width: Option<f32>,
    disabled: bool,
    placement: Placement,
    actions: Option<TreeSelectActions>,
    on_toggle: Option<ActionFn>,
    on_close: Option<CloseFactory>,
    on_select: Option<Rc<dyn Fn(String) -> TxHandler>>,
}

impl<'a> TreeSelect<'a> {
    pub fn new(key: impl Into<String>, nodes: &'a [TreeNode], state: &'a TreeSelectState) -> Self {
        Self {
            key: key.into(),
            nodes,
            state,
            open: false,
            label: None,
            placeholder: None,
            width: None,
            disabled: false,
            placement: Placement::BottomStart,
            actions: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the [`TreeSelectState`] in app state so expanders and selection mutate it.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TreeSelectState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TreeSelectState> = Rc::new(f);
        let t = f.clone();
        let toggle = Rc::new(move |id: String, acts: &mut Acts| {
            let t = t.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                t(s).toggle_expanded(&id);
                tx.instant();
            });
        });
        let k = f.clone();
        let select = Rc::new(move |id: String, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                k(s).select(&id);
                tx.instant();
            });
        });
        let c = f.clone();
        let clear = Rc::new(move |acts: &mut Acts| {
            let c = c.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                c(s).clear();
                tx.instant();
            });
        });
        self.actions = Some(TreeSelectActions { toggle, select, clear });
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Called with the chosen node id (the popover's close handler runs afterwards).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: String| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let selected_label = self
            .state
            .selected()
            .and_then(|id| find_label(self.nodes, id))
            .map(str::to_owned);
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_placeholder.clone());
        let (summary, ink) = match selected_label {
            Some(label) => (label, if self.disabled { c.text_disabled } else { c.text }),
            None => (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle }),
        };
        let mut visual = row()
            .w_full()
            .h(t.field_height(ControlSize::Regular))
            .px(t.field_padding_x(ControlSize::Regular))
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(ControlSize::Regular))
            .fill(c.surface)
            .border(1.0, if self.disabled { c.border_disabled } else { c.border });
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual.child(text(summary).font(t.typography.ui).color(ink).grow(1.0).truncate());
        if self.state.selected().is_some() && !self.disabled {
            if let Some(actions) = &self.actions {
                let mut acts = Acts::new();
                (actions.clear)(&mut acts);
                let x = row()
                    .key("clear")
                    .role("button")
                    .label(t.labels.clear.clone())
                    .size(20.0, 20.0)
                    .center()
                    .radius(t.radius.sm)
                    .hover_fill(c.surface_hover)
                    .child(glyph(&rune_icons::X, 11.0, c.text_muted));
                visual = visual.child(acts.apply(x.focusable(true).press_on_return(), true));
            }
        }
        visual = visual.child(glyph(
            if self.open { &rune_icons::CHEVRON_UP } else { &rune_icons::CHEVRON_DOWN },
            14.0,
            if self.disabled { c.text_disabled } else { c.text_subtle },
        ));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| "Select from tree".to_owned()))
            .disabled(self.disabled)
            .with_acts(toggle_acts)
            .build()
            .role("combobox");
        trigger = match self.width {
            Some(w) => trigger.w(w),
            None => trigger.w_full(),
        };
        trigger = t.focus(trigger).key(format!("{}-trigger", self.key));

        let close = self.on_close.as_ref().map(|f| f());
        let mut pop = HeadlessPopover::new(&self.key)
            .role("group")
            .has_popup(Some(HasPopup::Tree))
            .open(self.open)
            .placement(self.placement)
            .gap(4.0)
            .wrap_trigger(false)
            .label(self.label.clone().unwrap_or_else(|| "Options".to_owned()))
            .trigger(trigger);
        if self.open {
            let mut list = col().key("options").role("tree").w_full().gap(1.0).padding(6.0).min_w(240.0);
            let mut flat: Vec<(&TreeNode, usize, bool)> = Vec::new();
            flatten_visible(self.nodes, 0, self.state, &mut flat);
            for (node, depth, has_children) in flat {
                let selected = self.state.selected() == Some(node.id());
                let expanded = self.state.is_expanded(node.id());
                let mut item = row()
                    .key(format!("option-{}", key_slug(node.id())))
                    .w_full()
                    .min_h(32.0)
                    .pl(6.0 + depth as f32 * 16.0)
                    .pr(8.0)
                    .gap(4.0)
                    .items_center()
                    .radius(t.radius.sm)
                    .fill(if selected { c.accent_soft } else { rune::Color::TRANSPARENT });
                if has_children {
                    let mut toggle_acts = Acts::new();
                    if let Some(actions) = &self.actions {
                        (actions.toggle)(node.id().to_owned(), &mut toggle_acts);
                    }
                    let icon_static: &'static Icon = if expanded { &rune_icons::CHEVRON_DOWN } else { &rune_icons::CHEVRON_RIGHT };
                    let toggle = row()
                        .key(format!("{}-toggle-{}", self.key, key_slug(node.id())))
                        .role("button")
                        .label(if expanded { "Collapse" } else { "Expand" })
                        .expanded(expanded)
                        .size(20.0, 20.0)
                        .center()
                        .radius(t.radius.xs)
                        .hover_fill(c.surface_hover)
                        .child(glyph(icon_static, 12.0, c.text_muted));
                    item = item.child(t.focus(toggle_acts.apply(toggle.focusable(true).press_on_return(), true)));
                } else {
                    item = item.child(el().size(20.0, 20.0));
                }
                item = item.child(
                    text(node.label().to_owned())
                        .font(t.typography.ui)
                        .color(if selected { c.text_accent } else { c.text })
                        .grow(1.0)
                        .truncate(),
                );
                if selected {
                    item = item.child(glyph(&rune_icons::CHECK, 13.0, c.text_accent));
                }
                let mut acts = Acts::new();
                if let Some(actions) = &self.actions {
                    (actions.select)(node.id().to_owned(), &mut acts);
                }
                let mut button = HeadlessButton::new(item)
                    .label(node.label().to_owned())
                    .disabled(node.is_disabled())
                    .with_acts(acts)
                    .build()
                    .role("treeitem")
                    .a11y_selected(selected)
                    .expanded(expanded)
                    .focus_selected(selected);
                if let Some(select) = &self.on_select {
                    button = button.chain_on_press(select(node.id().to_owned()));
                }
                if let Some(close) = &close {
                    button = button.chain_on_press(close.clone());
                }
                list = list.child(t.focus(button));
            }
            let panel = col().key("panel").fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg);
            let panel = t.elevate(panel, ElevationLevel::Floating).child(
                ScrollArea::vertical().key(format!("{}-tree-list", self.key)).child(list).build(t).w_full().max_h(280.0),
            );
            pop = pop.content(panel);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(rune::Transition::scale(0.97)).build(layer)
    }
}

fn flatten_visible<'a>(nodes: &'a [TreeNode], depth: usize, state: &TreeSelectState, out: &mut Vec<(&'a TreeNode, usize, bool)>) {
    for node in nodes {
        let has_children = !node.child_nodes().is_empty();
        out.push((node, depth, has_children));
        if has_children && state.is_expanded(node.id()) {
            flatten_visible(node.child_nodes(), depth + 1, state, out);
        }
    }
}

fn find_label<'a>(nodes: &'a [TreeNode], id: &str) -> Option<&'a str> {
    for node in nodes {
        if node.id() == id {
            return Some(node.label());
        }
        if let Some(found) = find_label(node.child_nodes(), id) {
            return Some(found);
        }
    }
    None
}

// ============================================================================================
// Mentions
// ============================================================================================

/// One suggestion of a [`Mentions`] list.
#[derive(Clone, Debug)]
pub struct MentionItem {
    id: String,
    label: String,
    description: Option<String>,
}

impl MentionItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), description: None }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Extracts the active `@mention` query from `text`: `Some("ma")` for `"Hello @ma"`, `None`
/// when there is no unfinished mention token at the end of the text.
pub fn mention_query(text: &str) -> Option<&str> {
    let at = text.rfind('@')?;
    let before_ok = at == 0 || text[..at].chars().next_back().is_some_and(|ch| ch.is_whitespace() || ch == '(');
    if !before_ok {
        return None;
    }
    let query = &text[at + 1..];
    if query.chars().any(|ch| ch.is_whitespace()) {
        return None;
    }
    Some(query)
}

type MentionPick = Rc<dyn Fn(usize) -> TxHandler>;
type MentionActive = Rc<dyn Fn(Option<usize>) -> TxHandler>;
type CloseFactory2 = Rc<dyn Fn() -> TxHandler>;

/// Multi-line text field with an anchored suggestion list for `@` mentions.
///
/// ```ignore
/// Mentions::new("comment", &s.comment, &s.people)
///     .open(s.mention_open)
///     .active(s.mention_active)
///     .on_edit(|s: &mut App| &mut s.comment)
///     .on_active(|s: &mut App, index, _: &mut Tx| s.mention_active = index)
///     .on_select(|s: &mut App, index, _: &mut Tx| s.insert_mention(index))
///     .on_close(|s: &mut App| s.mention_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct Mentions<'a> {
    key: String,
    edit: &'a TextEdit,
    items: &'a [MentionItem],
    open: bool,
    active: Option<usize>,
    label: Option<String>,
    placeholder: Option<String>,
    rows: usize,
    edits: EditActs,
    on_select: Option<MentionPick>,
    on_active: Option<MentionActive>,
    on_close: Option<CloseFactory2>,
}

impl<'a> Mentions<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, items: &'a [MentionItem]) -> Self {
        Self {
            key: key.into(),
            edit,
            items,
            open: false,
            active: None,
            label: None,
            placeholder: None,
            rows: 3,
            edits: EditActs::new(),
            on_select: None,
            on_active: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Index of the highlighted suggestion.
    pub fn active(mut self, active: Option<usize>) -> Self {
        self.active = active;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Visible line count (default 3).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called after every edit (use it to update `open` from [`mention_query`]).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, Option<usize>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_active = Some(Rc::new(move |index: Option<usize>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, index, tx))
        }));
        self
    }

    /// Called with the chosen suggestion index when a row is pressed or Enter confirms.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |index: usize| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, index, tx))
        }));
        self
    }

    /// Called on Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let style: TextStyle = t.typography.body;
        let line_h = style.line_px();
        let placeholder = self.placeholder.clone().unwrap_or_default();
        let raw = text_input(self.edit, style)
            .key("input")
            .w_full()
            .min_h(self.rows as f32 * line_h)
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection)
            .wrap();
        let field = TextField::wrap(raw)
            .multiline(true)
            .return_inserts_newline(true)
            .label_opt(self.label.clone())
            .placeholder_text(placeholder)
            .with_edits(self.edits)
            .build();
        let mut area = col()
            .key(format!("{}-field", self.key))
            .w_full()
            .px(12.0)
            .py(8.0)
            .min_h(self.rows as f32 * line_h + 16.0)
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border)
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .hover_border(c.border_strong)
            .child(field)
            .role("combobox")
            .has_popup(HasPopup::Listbox)
            .expanded(self.open)
            .label(self.label.clone().unwrap_or_else(|| "Mentions".to_owned()));

        let close = self.on_close.as_ref().map(|f| f());
        let count = self.items.len();
        if self.open && count > 0 {
            let current = self.active.filter(|i| *i < count);
            let on_active = self.on_active.clone();
            let on_select = self.on_select.clone();
            let close_key = self.on_close.clone();
            let key_handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| match &ev.key {
                Key::Down => {
                    let next = current.map_or(0, |i| (i + 1).min(count - 1));
                    if current != Some(next) {
                        if let Some(factory) = &on_active {
                            factory(Some(next)).call(state, tx);
                        }
                    }
                    true
                }
                Key::Up => {
                    let next = current.map_or(count - 1, |i| i.saturating_sub(1));
                    if current != Some(next) {
                        if let Some(factory) = &on_active {
                            factory(Some(next)).call(state, tx);
                        }
                    }
                    true
                }
                Key::Enter => {
                    let Some(index) = current else { return false };
                    if let Some(select) = &on_select {
                        select(index).call(state.reborrow(), tx);
                    }
                    if let Some(close) = &close_key {
                        close().call(state, tx);
                    }
                    true
                }
                Key::Escape => {
                    if let Some(close) = &close_key {
                        close().call(state, tx);
                        return true;
                    }
                    false
                }
                _ => false,
            });
            area = area.on_key_handler(key_handler);
        }
        let trigger = area.key(format!("{}-trigger", self.key));
        let mut pop = HeadlessPopover::new(&format!("{}-mentions", self.key))
            .role("listbox")
            .open(self.open && count > 0)
            .placement(Placement::BottomStart)
            .gap(4.0)
            .wrap_trigger(false)
            .label("Mentions".to_owned())
            .trigger(trigger);
        if self.open && count > 0 {
            let mut list = col().key("options").w_full().gap(2.0).padding(6.0).min_w(220.0);
            for (index, item) in self.items.iter().enumerate() {
                let selected = self.active == Some(index);
                let mut visual = row()
                    .key(format!("option-{}", key_slug(&item.id)))
                    .w_full()
                    .min_h(32.0)
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .radius(t.radius.sm)
                    .fill(if selected { c.accent_soft } else { rune::Color::TRANSPARENT });
                if !selected {
                    visual = visual.hover_fill(c.surface_hover);
                }
                visual = visual.child(
                    text(format!("@{}", item.label))
                        .font(t.typography.ui)
                        .color(if selected { c.text_accent } else { c.text }),
                );
                if let Some(description) = &item.description {
                    visual = visual.child(text(description.clone()).font(t.typography.caption).color(c.text_muted).truncate());
                }
                let mut button = HeadlessButton::new(visual).label(item.label.clone()).build().role("option").a11y_selected(selected);
                if let Some(select) = &self.on_select {
                    button = button.chain_on_press(select(index));
                }
                if let Some(close) = &close {
                    button = button.chain_on_press(close.clone());
                }
                list = list.child(t.focus(button));
            }
            let panel = col().key("panel").fill(c.overlay).border(1.0, c.border).radius(t.radius.lg);
            let panel = t.elevate(panel, ElevationLevel::Floating).child(
                ScrollArea::vertical().key(format!("{}-mention-list", self.key)).child(list).build(t).w_full().max_h(220.0),
            );
            pop = pop.content(panel);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(rune::Transition::scale(0.97)).build(layer)
    }
}

#[allow(dead_code)]
fn _unused(_: &TreeState) {}
