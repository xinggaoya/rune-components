
use super::*;

pub(super) type ActionFn = Rc<dyn Fn(&mut Acts)>;
pub(super) type CloseFactory = Rc<dyn Fn() -> TxHandler>;

// ============================================================================================
// Cascader
// ============================================================================================

/// One node of a [`Cascader`]; nodes with children expand into the next column.
#[derive(Clone, Debug)]
pub struct CascaderOption {
    pub(super) value: String,
    pub(super) label: String,
    pub(super) disabled: bool,
    pub(super) children: Vec<CascaderOption>,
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

pub(super) struct CascaderActions {
    pub(super) pick: Rc<dyn Fn(Vec<String>, &mut Acts)>,
    pub(super) clear: Rc<dyn Fn(&mut Acts)>,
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
    pub(super) key: String,
    pub(super) options: &'a [CascaderOption],
    pub(super) state: &'a CascaderState,
    pub(super) open: bool,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) disabled: bool,
    pub(super) clearable: bool,
    pub(super) placement: Placement,
    pub(super) actions: Option<CascaderActions>,
    pub(super) on_toggle: Option<ActionFn>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) on_change: Option<Rc<dyn Fn(Vec<String>) -> TxHandler>>,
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
        if self.clearable && !labels.is_empty() && !self.disabled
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.cascader.clone()))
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.options.clone()))
            .trigger(trigger);
        if self.open {
            let mut columns = row().key("columns").gap(2.0).padding(6.0);
            let mut level: &[CascaderOption] = self.options;
            let mut path: Vec<String> = Vec::new();
            loop {
                let expanded = self.state.path.get(path.len()).cloned();
                let mut column = col().key(format!("{}-col-{}", self.key, path.len())).role("listbox").focus_group().w(168.0).gap(2.0).padding(2.0);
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
                    if let Some(actions) = &self.actions
                        && !option.disabled {
                            let mut next = path.clone();
                            next.push(option.value.clone());
                            (actions.pick)(next.clone(), &mut acts);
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
