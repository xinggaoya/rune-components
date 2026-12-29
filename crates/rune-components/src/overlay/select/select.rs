//! Single-select dropdown.

use super::*;

/// Single-select dropdown with optional search, disabled options and keyboard support.
///
/// ```ignore
/// let trigger = Select::new("priority", ["Low", "Medium", "High"])
///     .label("Priority")
///     .selected(Some(s.priority.as_str()))
///     .open(s.priority_open)
///     .on_toggle(|s: &mut App| s.priority_open = !s.priority_open)
///     .on_close(|s: &mut App| s.priority_open = false)
///     .on_choose(|s: &mut App, value, _: &mut Tx| { s.priority = value.to_owned(); s.priority_open = false; })
///     .build(&theme, &mut layer);
/// ```
pub struct Select<'a> {
    key: String,
    options: Vec<SelectOption>,
    selected: Option<String>,
    placeholder: Option<String>,
    label: Option<String>,
    open: bool,
    disabled: bool,
    width: Option<f32>,
    placement: Placement,
    popup_width: Option<f32>,
    max_height: f32,
    row_height: f32,
    search_edit: Option<&'a TextEdit>,
    edits: EditActs,
    on_toggle: Option<Rc<dyn Fn(&mut Acts)>>,
    on_close: Option<CloseFactory>,
    on_choose: Option<SelectFn>,
}

impl<'a> Select<'a> {
    pub fn new(key: impl Into<String>, options: impl IntoIterator<Item = impl Into<SelectOption>>) -> Self {
        Self {
            key: key.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected: None,
            placeholder: None,
            label: None,
            open: false,
            disabled: false,
            width: None,
            placement: Placement::BottomStart,
            popup_width: None,
            max_height: 260.0,
            row_height: 36.0,
            search_edit: None,
            edits: EditActs::new(),
            on_toggle: None,
            on_close: None,
            on_choose: None,
        }
    }

    /// Value of the selected option.
    pub fn selected(mut self, value: Option<impl Into<String>>) -> Self {
        self.selected = value.map(Into::into);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Accessible name of the combobox trigger.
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

    /// Trigger width in points; unset fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Popup width in points (defaults to 240).
    pub fn popup_width(mut self, width: f32) -> Self {
        self.popup_width = Some(width);
        self
    }

    /// Maximum popup list height before scrolling (default 260).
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

    /// Shows a search field inside the popup bound to `edit`; pair with [`Select::on_search_edit`].
    pub fn searchable(mut self, edit: &'a TextEdit) -> Self {
        self.search_edit = Some(edit);
        self
    }

    /// Binds the popup search field's [`TextEdit`] in application state.
    pub fn on_search_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called when the trigger is activated (toggle `open`).
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(toggle_act(f));
        self
    }

    /// Called on Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_act(f));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(close_tx_act(f));
        self
    }

    /// Called with the chosen option's value (the popup's close handler runs afterwards).
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_choose = Some(select_act(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let selected_label = self
            .selected
            .as_deref()
            .and_then(|value| self.options.iter().find(|o| o.value == value))
            .map(|o| o.label.clone());
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_placeholder.clone());
        let (label_text, label_ink) = match (&selected_label, self.disabled) {
            (Some(label), false) => (label.clone(), c.text),
            (Some(label), true) => (label.clone(), c.text_disabled),
            (None, true) => (placeholder, c.text_disabled),
            (None, false) => (placeholder, c.text_subtle),
        };

        let trigger_label = self.label.clone().unwrap_or_else(|| label_text.clone());
        let mut trigger_visual = focus_box(t, self.disabled);
        if !self.disabled {
            trigger_visual = trigger_visual.hover_border(c.border_strong);
        }
        trigger_visual = trigger_visual
            .child(el().grow(1.0).min_w(0.0).child(text(label_text).font(t.typography.ui).color(label_ink).truncate()))
            .child(chevron(t, self.open, self.disabled));

        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(trigger_visual)
            .label(trigger_label)
            .disabled(self.disabled)
            .with_acts(toggle_acts)
            .build()
            .role("combobox");
        trigger = match self.width {
            Some(w) => trigger.w(w),
            None => trigger.w_full(),
        };
        trigger = t.focus(trigger);
        let trigger = trigger.key(format!("{}-trigger", self.key));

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
            let query = self.search_edit.map(|e| e.text.clone()).unwrap_or_default();
            let mut content = panel(t, self.popup_width.or(Some(240.0))).padding(6.0).gap(6.0);
            if let Some(edit) = self.search_edit {
                content = content.child(search_field(t, &self.key, edit, self.edits));
            }
            let selected_now = self.selected.clone();
            content = content.child(options_panel(
                t,
                &self.key,
                &self.options,
                &query,
                Rc::new(move |value: &str| selected_now.as_deref() == Some(value)),
                OptionKind::Single,
                self.on_choose.as_ref(),
                close.as_ref(),
                self.max_height,
                None,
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

