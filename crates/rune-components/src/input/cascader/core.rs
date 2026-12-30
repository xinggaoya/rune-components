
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
    pub(super) pick_handler: Rc<dyn Fn(Vec<String>) -> TxHandler>,
}

/// Leaf paths whose labels or values contain `query` (case-insensitive), in tree order.
pub(crate) fn search_cascader_paths(options: &[CascaderOption], query: &str) -> Vec<(Vec<String>, String)> {
    fn walk(
        options: &[CascaderOption],
        needle: &str,
        values: &mut Vec<String>,
        labels: &mut Vec<String>,
        out: &mut Vec<(Vec<String>, String)>,
    ) {
        for option in options {
            if option.disabled {
                continue;
            }
            values.push(option.value.clone());
            labels.push(option.label.clone());
            if option.children.is_empty() {
                let label_path = labels.join(" / ");
                let value_path = values.join("/");
                if label_path.to_lowercase().contains(needle) || value_path.to_lowercase().contains(needle) {
                    out.push((values.clone(), label_path));
                }
            } else {
                walk(&option.children, needle, values, labels, out);
            }
            values.pop();
            labels.pop();
        }
    }
    let needle = query.trim().to_lowercase();
    let mut out = Vec::new();
    if !needle.is_empty() {
        walk(options, &needle, &mut Vec::new(), &mut Vec::new(), &mut out);
    }
    out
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
    pub(super) size: ControlSize,
    pub(super) clearable: bool,
    pub(super) placement: Placement,
    pub(super) search_edit: Option<&'a TextEdit>,
    pub(super) edits: EditActs,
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
            size: ControlSize::Regular,
            clearable: true,
            placement: Placement::BottomStart,
            search_edit: None,
            edits: EditActs::new(),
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

    /// Trigger height, padding, radius and typography (default [`ControlSize::Regular`]).
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Shows a search field at the top of the popup bound to `edit`, matching leaf paths as you
    /// type; pair with [`Cascader::on_search_edit`].
    pub fn searchable(mut self, edit: &'a TextEdit) -> Self {
        self.search_edit = Some(edit);
        self
    }

    /// Binds the popup search field's [`TextEdit`] in application state.
    pub fn on_search_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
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
        let ph = f.clone();
        let pick_handler: Rc<dyn Fn(Vec<String>) -> TxHandler> = Rc::new(move |path: Vec<String>| {
            let ph = ph.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                ph(s).path = path.clone();
                tx.instant();
            })
        });
        let c = f.clone();
        let clear = Rc::new(move |acts: &mut Acts| {
            let c = c.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                c(s).clear();
                tx.instant();
            });
        });
        self.actions = Some(CascaderActions { pick, clear, pick_handler });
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
        let font = match self.size {
            ControlSize::Mini | ControlSize::Small => t.typography.small,
            ControlSize::Regular => t.typography.ui,
            ControlSize::Large | ControlSize::ExtraLarge => t.typography.body,
        };
        let icon_side = t.icon_size(self.size).clamp(12.0, 16.0);
        let on_change = self.on_change.clone();
        let mut visual = row()
            .w_full()
            .h(t.field_height(self.size))
            .px(t.field_padding_x(self.size))
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(self.size))
            .fill(c.surface)
            .border(1.0, if self.disabled { c.border_disabled } else { c.border });
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = crate::style::hover_motion(visual);
        visual = visual.child(text(summary).font(font).color(ink).grow(1.0).truncate());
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
                    .press_fill(c.surface_active)
                    .child(glyph(&rune_icons::X, 11.0, c.text_muted));
                let x = crate::style::hover_motion(x);
                let mut clear_btn = acts.apply(x.focusable(true).press_on_return(), true);
                if let Some(change) = &on_change {
                    clear_btn = clear_btn.chain_on_press(change(Vec::new()));
                }
                visual = visual.child(clear_btn);
            }
        visual = visual.child(glyph(
            if self.open { &rune_icons::CHEVRON_UP } else { &rune_icons::CHEVRON_DOWN },
            icon_side,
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
        if self.open && !self.disabled {
            let search_query = self.search_edit.map(|e| e.text.trim().to_owned()).unwrap_or_default();
            let search_active = self.search_edit.is_some() && !search_query.is_empty();
            let mut panel = col()
                .key("panel")
                .fill(c.overlay)
                .border(1.0, c.border)
                .radius(t.radius.lg)
                .clip_rounded(t.radius.lg);
            if search_active {
                panel = panel.w(300.0);
            }
            if let Some(edit) = self.search_edit {
                let matches = search_cascader_paths(self.options, &edit.text);
                let first_path = matches.first().map(|(p, _)| p.clone());
                let search_box = super::search::search_box(
                    t,
                    &self.key,
                    edit,
                    self.edits,
                    self.actions.as_ref(),
                    on_change.as_ref(),
                    close.as_ref(),
                    first_path,
                );
                let search_wrap = if search_active {
                    row().key("search-wrap").w_full().padding(6.0).child(search_box)
                } else {
                    row().key("search-wrap").w(300.0).padding(6.0).child(search_box)
                };
                panel = panel.child(search_wrap);
                if search_active {
                    panel = panel.child(super::search::search_results(
                        t,
                        &self.key,
                        self.state,
                        &matches,
                        self.actions.as_ref(),
                        on_change.as_ref(),
                        close.as_ref(),
                    ));
                }
            }
            if !search_active {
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
                        let item = if selected || option.disabled {
                            item
                        } else {
                            item.hover_fill(c.surface_hover).press_fill(c.surface_active)
                        };
                        let item = crate::style::hover_motion(item);
                        let mut button = HeadlessButton::new(item)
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
                            if let Some(change) = &on_change {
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
                let panel_key = format!("{}-columns", self.key);
                panel = panel.child(
                    ScrollArea::horizontal().key(panel_key).child(columns).build(t).max_w(540.0),
                );
            }
            let panel = t.elevate(panel, ElevationLevel::Floating);
            pop = pop.content(panel);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(rune::Transition::scale(0.97)).build(layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};
    use crate::primitives::OverlayHost;

    fn search_options() -> Vec<CascaderOption> {
        vec![
            CascaderOption::new("asia", "Asia")
                .child(CascaderOption::new("jp", "Japan").child(CascaderOption::new("tk", "Tokyo"))),
            CascaderOption::new("eu", "Europe")
                .child(CascaderOption::new("de", "Germany").child(CascaderOption::new("be", "Berlin"))),
        ]
    }

    struct SearchApp {
        state: CascaderState,
        open: bool,
        search: TextEdit,
        chosen: Vec<String>,
        closed: bool,
    }

    fn search_view(s: &SearchApp, _: &mut Cx<SearchApp>) -> El {
        let t = Theme::dark();
        let mut layer = Vec::new();
        let options = search_options();
        let trigger = Cascader::new("region", &options, &s.state)
            .open(s.open)
            .searchable(&s.search)
            .on_search_edit(|s: &mut SearchApp| &mut s.search)
            .on_state(|s: &mut SearchApp| &mut s.state)
            .on_toggle(|s: &mut SearchApp| s.open = !s.open)
            .on_close(|s: &mut SearchApp| {
                s.open = false;
                s.closed = true;
            })
            .on_change(|s: &mut SearchApp, path, _| s.chosen = path)
            .build(&t, &mut layer);
        OverlayHost::new(col().key("root").size(360.0, 260.0).padding(12.0).child(trigger)).overlays(layer).build()
    }

    #[test]
    fn cascader_search_filters_and_selects_the_first_match() {
        let mut rt = Runtime::new(
            SearchApp {
                state: CascaderState::new(["eu", "de"]),
                open: true,
                search: TextEdit::new("ber"),
                chosen: Vec::new(),
                closed: false,
            },
            search_view,
            (400.0, 300.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("region-search-0")), "search result row renders");
        rt.click("input");
        rt.frame(2.0 / 60.0);
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::NONE });
        rt.frame(3.0 / 60.0);
        rt.frame(4.0 / 60.0);
        assert_eq!(rt.state.state.path, vec!["eu".to_owned(), "de".to_owned(), "be".to_owned()]);
        assert_eq!(rt.state.chosen, vec!["eu".to_owned(), "de".to_owned(), "be".to_owned()]);
        assert!(rt.state.closed, "choosing a search result closes the popup");
    }
}


// ============================================================================================
// TreeSelect
// ============================================================================================
