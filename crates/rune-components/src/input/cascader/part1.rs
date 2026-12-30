
use super::*;

/// Application-owned state of a [`TreeSelect`]: expanded nodes and the chosen node id.
#[derive(Clone, Debug, Default)]
pub struct TreeSelectState {
    pub(super) expanded: HashSet<String>,
    pub(super) selected: Option<String>,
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

pub(super) struct TreeSelectActions {
    pub(super) toggle: Rc<dyn Fn(String, &mut Acts)>,
    pub(super) select: Rc<dyn Fn(String, &mut Acts)>,
    pub(super) clear: Rc<dyn Fn(&mut Acts)>,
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
    pub(super) key: String,
    pub(super) nodes: &'a [TreeNode],
    pub(super) state: &'a TreeSelectState,
    pub(super) open: bool,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) disabled: bool,
    pub(super) placement: Placement,
    pub(super) actions: Option<TreeSelectActions>,
    pub(super) on_toggle: Option<ActionFn>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) on_select: Option<Rc<dyn Fn(String) -> TxHandler>>,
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
        visual = crate::style::hover_motion(visual);
        visual = visual.child(text(summary).font(t.typography.ui).color(ink).grow(1.0).truncate());
        if self.state.selected().is_some() && !self.disabled
            && let Some(actions) = &self.actions {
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.select_from_tree.clone()))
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.options.clone()))
            .trigger(trigger);
        if self.open {
            let mut list = col().key("options").role("tree").focus_group().w_full().gap(1.0).padding(6.0).min_w(240.0);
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
                        .label(if expanded { t.labels.collapse.clone() } else { t.labels.expand.clone() })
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
                        .color(if node.is_disabled() { c.text_disabled } else if selected { c.text_accent } else { c.text })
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
                    .level((depth + 1) as u32)
                    .focus_selected(selected);
                if has_children {
                    button = button.expanded(expanded);
                }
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

pub(super) fn flatten_visible<'a>(nodes: &'a [TreeNode], depth: usize, state: &TreeSelectState, out: &mut Vec<(&'a TreeNode, usize, bool)>) {
    for node in nodes {
        let has_children = !node.child_nodes().is_empty();
        out.push((node, depth, has_children));
        if has_children && state.is_expanded(node.id()) {
            flatten_visible(node.child_nodes(), depth + 1, state, out);
        }
    }
}

pub(super) fn find_label<'a>(nodes: &'a [TreeNode], id: &str) -> Option<&'a str> {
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
