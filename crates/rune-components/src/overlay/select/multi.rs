//! Multi-select dropdown.

use super::*;

/// Multi-select dropdown with checkable options and optional search / clear.
///
/// ```ignore
/// MultiSelect::new("frameworks", ["Rune", "Egui", "Iced"], &s.frameworks)
///     .label("Frameworks")
///     .open(s.frameworks_open)
///     .on_toggle(|s: &mut App| s.frameworks_open = !s.frameworks_open)
///     .on_close(|s: &mut App| s.frameworks_open = false)
///     .on_change(|s: &mut App, value, selected, _: &mut Tx| { ... })
///     .clearable()
///     .on_clear(|s: &mut App| s.frameworks.clear())
///     .build(&theme, &mut layer);
/// ```
pub struct MultiSelect<'a> {
    key: String,
    options: Vec<SelectOption>,
    values: Vec<String>,
    placeholder: Option<String>,
    label: Option<String>,
    open: bool,
    disabled: bool,
    size: ControlSize,
    loading: bool,
    width: Option<f32>,
    placement: Placement,
    popup_width: Option<f32>,
    max_height: f32,
    row_height: f32,
    clearable: bool,
    clear_label: Option<String>,
    search_edit: Option<&'a TextEdit>,
    edits: EditActs,
    on_toggle: Option<Rc<dyn Fn(&mut Acts)>>,
    on_close: Option<CloseFactory>,
    on_change: Option<Rc<dyn Fn(&str, bool, &mut Acts)>>,
    on_clear: Option<Rc<dyn Fn(&mut Acts)>>,
}

impl<'a> MultiSelect<'a> {
    pub fn new(
        key: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<SelectOption>>,
        values: &[String],
    ) -> Self {
        Self {
            key: key.into(),
            options: options.into_iter().map(Into::into).collect(),
            values: values.to_vec(),
            placeholder: None,
            label: None,
            open: false,
            disabled: false,
            size: ControlSize::Regular,
            loading: false,
            width: None,
            placement: Placement::BottomStart,
            popup_width: None,
            max_height: 260.0,
            row_height: 36.0,
            clearable: false,
            clear_label: None,
            search_edit: None,
            edits: EditActs::new(),
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_clear: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Accessible name of the trigger.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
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

    /// Shows a spinner in place of the chevron and suppresses toggling while true.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn popup_width(mut self, width: f32) -> Self {
        self.popup_width = Some(width);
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

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Shows a "Clear" button in the popup footer (needs [`MultiSelect::on_clear`]).
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    pub fn clear_label(mut self, label: impl Into<String>) -> Self {
        self.clear_label = Some(label.into());
        self
    }

    /// Shows a search field inside the popup bound to `edit`; pair with [`MultiSelect::on_search_edit`].
    pub fn searchable(mut self, edit: &'a TextEdit) -> Self {
        self.search_edit = Some(edit);
        self
    }

    pub fn on_search_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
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

    /// Called when an option is toggled: `(state, value, now_selected, tx)`.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |value: &str, selected: bool, acts: &mut Acts| {
            let f = f.clone();
            let value = value.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &value, selected, tx));
        }));
        self
    }

    /// Called when the footer "Clear" button is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_clear = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let selected_labels: Vec<String> = self
            .options
            .iter()
            .filter(|o| self.values.contains(&o.value))
            .map(|o| o.label.clone())
            .collect();
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.multi_placeholder.clone());
        let (summary, ink) = if selected_labels.is_empty() {
            (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle })
        } else if selected_labels.len() == 1 {
            (selected_labels[0].clone(), if self.disabled { c.text_disabled } else { c.text })
        } else {
            (
                fill_template(
                    &t.labels.multi_selected_summary,
                    &[
                        ("{first}", &selected_labels[0]),
                        ("{count}", &selected_labels.len().to_string()),
                    ],
                ),
                if self.disabled { c.text_disabled } else { c.text },
            )
        };

        let blocked = self.disabled || self.loading;
        let icon_side = t.icon_size(self.size).clamp(12.0, 16.0);
        let mut trigger_visual = focus_box(t, self.disabled, self.size);
        if !blocked {
            trigger_visual = trigger_visual.hover_border(c.border_strong);
        }
        trigger_visual = trigger_visual.child(el().grow(1.0).min_w(0.0).child(
            text(summary).font(trigger_font(t, self.size)).color(ink).truncate(),
        ));
        if self.loading {
            trigger_visual = trigger_visual.child(crate::style::spinner(icon_side, c.text_subtle));
        } else {
            trigger_visual = trigger_visual.child(chevron(t, self.open, self.disabled, self.size));
        }

        let mut toggle_acts = Acts::new();
        if !self.loading
            && let Some(toggle) = &self.on_toggle
        {
            toggle(&mut toggle_acts);
        }
        let trigger_label = self.label.clone().unwrap_or_else(|| t.labels.select_options.clone());
        let mut trigger = HeadlessButton::new(trigger_visual)
            .label(trigger_label)
            .disabled(blocked)
            .with_acts(toggle_acts)
            .build()
            .role("combobox")
            .busy(self.loading);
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

        if self.open && !blocked {
            let query = self.search_edit.map(|e| e.text.clone()).unwrap_or_default();
            let mut content = panel(t, self.popup_width.or(Some(240.0))).padding(6.0).gap(6.0);
            if let Some(edit) = self.search_edit {
                content = content.child(search_field(t, &self.key, edit, self.edits));
            }
            let selected_now = self.values.clone();
            let change = self.on_change.clone();
            let select_fn: SelectFn = Rc::new(move |value: &str, acts: &mut Acts| {
                if let Some(change) = &change {
                    let on = selected_now.iter().any(|v| v == value);
                    change(value, !on, acts);
                }
            });
            let values_now = self.values.clone();
            content = content.child(options_panel(
                t,
                &self.key,
                &self.options,
                &query,
                Rc::new(move |value: &str| values_now.iter().any(|v| v == value)),
                OptionKind::Multiple,
                Some(&select_fn),
                None,
                self.max_height,
                None,
                self.row_height,
            ));
            if self.clearable {
                let mut acts = Acts::new();
                if let Some(on_clear) = &self.on_clear {
                    on_clear(&mut acts);
                }
                let enabled = !self.values.is_empty() && !self.disabled;
                let label = self.clear_label.clone().unwrap_or_else(|| t.labels.clear_all.clone());
                let button = row()
                    .key(format!("{}-clear", self.key))
                    .role("button")
                    .label(label.clone())
                    .h(28.0)
                    .px(8.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(c.surface)
                    .border(1.0, c.border_subtle)
                    .child(text(label).font(t.typography.small).color(if enabled { c.text_muted } else { c.text_disabled }));
                let button = if enabled {
                    hover_motion(button.hover_fill(c.surface_hover).press_fill(c.surface_active))
                } else {
                    button
                };
                let button = acts.apply(button.focusable(enabled).press_on_return(), enabled);
                content = content.child(row().key("footer").w_full().padding(2.0).child(t.focus(button)));
            }
            pop = pop.content(content);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(Transition::scale(0.97)).build(layer)
    }
}

