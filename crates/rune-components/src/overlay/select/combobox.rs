//! Editable combobox.

use super::*;

/// Editable combobox: a text field with a filtered suggestion list.
///
/// ```ignore
/// Combobox::new("city", &s.city_edit, ["Berlin", "London", "Lisbon", "Tokyo"])
///     .label("City")
///     .open(s.city_open)
///     .selected(Some(s.city.as_str()))
///     .on_toggle(|s: &mut App| s.city_open = !s.city_open)
///     .on_close(|s: &mut App| s.city_open = false)
///     .on_edit(|s: &mut App| &mut s.city_edit)
///     .on_choose(|s: &mut App, value, _: &mut Tx| { s.city = value.to_owned(); s.city_open = false; })
///     .build(&theme, &mut layer);
/// ```
pub struct Combobox<'a> {
    key: String,
    edit: &'a TextEdit,
    options: Vec<SelectOption>,
    selected: Option<String>,
    label: Option<String>,
    placeholder: Option<String>,
    open: bool,
    disabled: bool,
    width: Option<f32>,
    placement: Placement,
    max_height: f32,
    row_height: f32,
    edits: EditActs,
    active: Option<String>,
    on_toggle: Option<Rc<dyn Fn(&mut Acts)>>,
    on_close: Option<CloseFactory>,
    on_choose: Option<SelectFn>,
    choose_handler: Option<Rc<dyn Fn(String) -> TxHandler>>,
    on_active: Option<Rc<dyn Fn(Option<String>) -> TxHandler>>,
}

impl<'a> Combobox<'a> {
    pub fn new(
        key: impl Into<String>,
        edit: &'a TextEdit,
        options: impl IntoIterator<Item = impl Into<SelectOption>>,
    ) -> Self {
        Self {
            key: key.into(),
            edit,
            options: options.into_iter().map(Into::into).collect(),
            selected: None,
            label: None,
            placeholder: None,
            open: false,
            disabled: false,
            width: None,
            placement: Placement::BottomStart,
            max_height: 240.0,
            row_height: 36.0,
            edits: EditActs::new(),
            active: None,
            on_toggle: None,
            on_close: None,
            on_choose: None,
            choose_handler: None,
            on_active: None,
        }
    }

    /// Value of the option highlighted by the keyboard cursor (drawn with a hover fill).
    pub fn active(mut self, value: Option<impl Into<String>>) -> Self {
        self.active = value.map(Into::into);
        self
    }

    /// Called when the arrow keys, Home or End move the highlight; `None` clears it.
    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_active = Some(Rc::new(move |value: Option<String>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value.as_deref(), tx))
        }));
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

    /// Value of the chosen option (shows a check mark in the list).
    pub fn selected(mut self, value: Option<impl Into<String>>) -> Self {
        self.selected = value.map(Into::into);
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

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height.max(80.0);
        self
    }

    /// Estimated row height for virtualized option lists (default 36).
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.clamp(24.0, 64.0);
        self
    }

    /// Binds the editor to a `TextEdit` in application state.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(toggle_act(f));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_act(f));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(close_tx_act(f));
        self
    }

    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let erased = f.clone();
        self.on_choose = Some(Rc::new(move |value: &str, acts: &mut Acts| {
            let erased = erased.clone();
            let value = value.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| erased(s, &value, tx));
        }));
        self.choose_handler = Some(Rc::new(move |value: String| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &value, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let height = t.field_height(ControlSize::Regular);
        let style = t.typography.ui;
        let ink = if self.disabled { c.text_disabled } else { c.text };
        let hint = c.text_subtle;
        let placeholder = self.placeholder.clone().unwrap_or_default();
        let raw = text_input(self.edit, style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(ink)
            .placeholder(placeholder.clone(), hint)
            .caret(ink, c.selection);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(placeholder)
            .disabled(self.disabled)
            .with_edits(self.edits)
            .build();

        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let toggle_button = row()
            .key("chevron")
            .role("button")
            .label(if self.open { t.labels.collapse.clone() } else { t.labels.expand.clone() })
            .size(22.0, 22.0)
            .center()
            .radius(t.radius.sm)
            .child(chevron(t, self.open, self.disabled));
        let toggle_button = if self.disabled { toggle_button } else { toggle_button.hover_fill(c.surface_hover) };
        let toggle_button = toggle_acts.apply(toggle_button.focusable(!self.disabled).press_on_return(), !self.disabled);

        let mut box_el = row()
            .key(format!("{}-trigger", self.key))
            .h(height)
            .pr(4.0)
            .gap(2.0)
            .items_center()
            .radius(t.control_radius(ControlSize::Regular))
            .fill(c.surface)
            .border(1.0, if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, c.border_focus);
        if !self.disabled {
            box_el = box_el.hover_border(c.border_strong);
        }
        box_el = box_el.child(el().pl(t.field_padding_x(ControlSize::Regular)).grow(1.0).min_w(0.0).child(field)).child(t.focus(toggle_button));
        box_el = box_el.role("combobox").has_popup(HasPopup::Listbox).expanded(self.open).label(self.label.clone().unwrap_or_else(|| t.labels.combobox.clone()));
        if self.open {
            // Keyboard navigation over the filtered, enabled options: arrows / Home / End move the
            // highlight (through `on_active`), Enter chooses the highlighted option.
            let navigable: Vec<String> = visible_options(&self.options, &self.edit.text)
                .into_iter()
                .filter(|o| !o.heading && !o.disabled)
                .map(|o| o.value)
                .collect();
            let current = self.active.clone().filter(|v| navigable.iter().any(|x| x == v));
            let nav = Rc::new(navigable);
            let on_active = self.on_active.clone();
            let choose_handler = self.choose_handler.clone();
            let close_factory = self.on_close.clone();
            let nav_key = nav.clone();
            let key_handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
                let len = nav_key.len();
                if len == 0 {
                    return false;
                }
                let cur = current.as_deref().and_then(|v| nav_key.iter().position(|x| x == v));
                let next = match &ev.key {
                    Key::Down => Some(cur.map_or(0, |i| (i + 1).min(len - 1))),
                    Key::Up => Some(cur.map_or(len - 1, |i| i.saturating_sub(1))),
                    Key::Home => Some(0),
                    Key::End => Some(len - 1),
                    Key::Enter => {
                        let Some(i) = cur else { return false };
                        let value = nav_key[i].clone();
                        if let Some(choose) = &choose_handler {
                            choose(value).call(state.reborrow(), tx);
                        }
                        if let Some(close) = &close_factory {
                            close().call(state, tx);
                        }
                        return true;
                    }
                    _ => return false,
                };
                let Some(i) = next else { return false };
                if cur == Some(i) {
                    return true;
                }
                let value = nav_key[i].clone();
                if let Some(factory) = &on_active {
                    factory(Some(value.clone())).call(state, tx);
                }
                tx.scroll_into_view(format!("option-{}", key_slug(&value)));
                true
            });
            box_el = box_el.on_key_handler(key_handler);
        }
        let trigger = match self.width {
            Some(w) => box_el.w(w),
            None => box_el.w_full(),
        };

        let close = self.on_close.as_ref().map(|f| f());
        let mut pop = HeadlessPopover::new(&self.key)
            .role("group")
            .has_popup(Some(HasPopup::Listbox))
            .modal(false)
            .focus_return(false)
            .open(self.open)
            .placement(self.placement)
            .gap(4.0)
            .wrap_trigger(false)
            .label(self.label.clone().unwrap_or_else(|| t.labels.suggestions.clone()))
            .trigger(trigger);

        if self.open {
            let query = self.edit.text.clone();
            let selected_now = self.selected.clone();
            let content = panel(t, Some(240.0)).padding(6.0).child(options_panel(
                t,
                &self.key,
                &self.options,
                &query,
                Rc::new(move |value: &str| selected_now.as_deref() == Some(value)),
                OptionKind::Single,
                self.on_choose.as_ref(),
                close.as_ref(),
                self.max_height,
                self.active.as_deref(),
                self.row_height,
            ));
            pop = pop.content(content);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(Transition::scale(0.97)).build(layer)
    }
}
