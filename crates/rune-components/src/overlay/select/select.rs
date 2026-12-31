//! Single-select dropdown.

use std::cell::Cell;
use std::collections::HashMap;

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
#[derive(Default)]
struct ClearVisibility {
    entries: HashMap<String, Rc<ClearState>>,
}

/// Per-select hover / focus flags so the clear button only shows while the trigger is hovered or
/// focused (instead of occupying the trigger permanently).
#[derive(Default)]
struct ClearState {
    hovered: Cell<bool>,
    focused: Cell<bool>,
}

impl ClearState {
    fn visible(&self) -> bool {
        self.hovered.get() || self.focused.get()
    }
}

fn clear_state(key: &str) -> Rc<ClearState> {
    let slot = rune::runtime_slot(ClearVisibility::default, None);
    let mut store = slot.borrow_mut();
    store.entries.entry(key.to_owned()).or_insert_with(|| Rc::new(ClearState::default())).clone()
}

pub struct Select<'a> {
    key: String,
    options: Vec<SelectOption>,
    selected: Option<String>,
    placeholder: Option<String>,
    label: Option<String>,
    open: bool,
    disabled: bool,
    size: ControlSize,
    loading: bool,
    clearable: bool,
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
    clear_act: Option<Rc<dyn Fn(&mut Acts)>>,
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
            size: ControlSize::Regular,
            loading: false,
            clearable: false,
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
            clear_act: None,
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

    /// Shows a clear button in the trigger while a value is selected (pair with [`Select::on_clear`]).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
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

    /// Called when the trigger clear button is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.clear_act = Some(toggle_act(f));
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
        let blocked = self.disabled || self.loading;
        let icon_side = t.icon_size(self.size).clamp(12.0, 16.0);
        let mut trigger_visual = focus_box(t, self.disabled, self.size);
        if !blocked {
            trigger_visual = trigger_visual.hover_border(c.border_strong);
        }
        trigger_visual = trigger_visual
            .child(el().grow(1.0).min_w(0.0).child(text(label_text).font(trigger_font(t, self.size)).color(label_ink).truncate()));
        let can_clear = self.clearable && selected_label.is_some() && !blocked;
        let clear_visible = if can_clear {
            let state = clear_state(&self.key);
            let hover_flag = state.clone();
            let focus_flag = state.clone();
            trigger_visual = trigger_visual
                .on_hover_change_any(move |inside, tx| {
                    if hover_flag.hovered.replace(inside) == inside {
                        tx.live_only();
                    }
                })
                .on_focus_change_any(move |focused, tx| {
                    if focus_flag.focused.replace(focused) == focused {
                        tx.live_only();
                    }
                });
            state.visible()
        } else {
            false
        };
        if self.loading {
            trigger_visual = trigger_visual.child(crate::style::spinner(icon_side, c.text_subtle));
        } else if clear_visible {
            let mut clear_acts = Acts::new();
            if let Some(clear) = &self.clear_act {
                clear(&mut clear_acts);
            }
            let x = row()
                .key(format!("{}-clear", self.key))
                .role("button")
                .label(t.labels.clear.clone())
                .size(20.0, 20.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .press_fill(c.surface_active)
                .child(glyph(&rune_icons::X, 11.0, c.text_muted));
            let x = hover_motion(x);
            trigger_visual = trigger_visual.child(clear_acts.apply(x.focusable(true).press_on_return(), true));
        } else {
            trigger_visual = trigger_visual.child(chevron(t, self.open, self.disabled, self.size));
        }

        let mut toggle_acts = Acts::new();
        if !self.loading
            && let Some(toggle) = &self.on_toggle
        {
            toggle(&mut toggle_acts);
        }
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

        if self.open && !blocked {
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

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};
    use crate::primitives::OverlayHost;

    struct PickState {
        selected: Option<String>,
        cleared: usize,
        open: bool,
        loading: bool,
    }

    fn pick_view(s: &PickState, _: &mut Cx<PickState>) -> El {
        let t = Theme::dark();
        let mut layer = Vec::new();
        let select = Select::new("pick", ["a", "b"])
            .selected(s.selected.clone())
            .clearable(true)
            .loading(s.loading)
            .size(ControlSize::Small)
            .open(s.open)
            .on_toggle(|s: &mut PickState| s.open = !s.open)
            .on_clear(|s: &mut PickState| {
                s.selected = None;
                s.cleared += 1;
            })
            .build(&t, &mut layer);
        OverlayHost::new(col().key("root").size(320.0, 180.0).padding(12.0).child(select)).overlays(layer).build()
    }

    #[test]
    fn select_clear_button_size_and_loading_state() {
        let mut rt = Runtime::new(
            PickState { selected: Some("a".to_owned()), cleared: 0, open: false, loading: false },
            pick_view,
            (340.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let trigger = rt.presented("pick-trigger").expect("select trigger");
        assert!(
            (trigger.0[3] - Theme::dark().field_height(ControlSize::Small)).abs() < 0.6,
            "trigger height follows size: {trigger:?}"
        );
        assert!(
            !rt.elements().into_iter().any(|e| e.key.as_deref() == Some("pick-clear")),
            "clear button stays hidden while the trigger is idle"
        );
        let cx = trigger.0[0] + trigger.0[2] * 0.5;
        let cy = trigger.0[1] + trigger.0[3] * 0.5;
        rt.pointer_move(cx, cy);
        rt.frame(2.0 / 60.0);
        rt.frame(3.0 / 60.0);
        assert!(
            rt.elements().into_iter().any(|e| e.key.as_deref() == Some("pick-clear")),
            "hovering the trigger reveals the clear button"
        );
        rt.click("pick-clear");
        for i in 4..=12 {
            rt.frame(i as f64 / 60.0);
        }
        assert_eq!(rt.state.selected, None);
        assert_eq!(rt.state.cleared, 1);
        assert!(!rt.state.open, "clearing does not toggle the dropdown");
        assert!(
            !rt.elements().into_iter().any(|e| e.key.as_deref() == Some("pick-clear")),
            "clear button hides again once the value is cleared"
        );

        let mut loading = Runtime::new(
            PickState { selected: Some("a".to_owned()), cleared: 0, open: false, loading: true },
            pick_view,
            (340.0, 200.0),
            Env::new(true, 1.0),
        );
        loading.frame(0.0);
        loading.frame(1.0 / 60.0);
        loading.click("pick-trigger");
        loading.frame(2.0 / 60.0);
        assert!(!loading.state.open, "loading select ignores trigger presses");
    }
}