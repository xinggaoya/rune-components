
use super::*;

pub(super) type CloseFactory = Rc<dyn Fn() -> TxHandler>;

pub(super) fn trigger_box(t: &Theme, key: &str, disabled: bool, size: ControlSize) -> El {
    row()
        .key(key)
        .w_full()
        .h(t.field_height(size))
        .px(t.field_padding_x(size))
        .gap(8.0)
        .items_center()
        .radius(t.control_radius(size))
        .fill(t.colors.surface)
        .border(1.0, if disabled { t.colors.border_disabled } else { t.colors.border })
}

pub(super) fn trigger_font(t: &Theme, size: ControlSize) -> rune::TextStyle {
    match size {
        ControlSize::Mini | ControlSize::Small => t.typography.small,
        ControlSize::Regular => t.typography.ui,
        ControlSize::Large | ControlSize::ExtraLarge => t.typography.body,
    }
}

/// Popup date picker built on [`Calendar`].
///
/// ```ignore
/// DatePicker::new("due", &s.due_cal, today)
///     .label("Due date")
///     .open(s.due_open)
///     .on_state(|s: &mut App| &mut s.due_cal)
///     .on_toggle(|s: &mut App| s.due_open = !s.due_open)
///     .on_close(|s: &mut App| s.due_open = false)
///     .on_select(|s: &mut App, date, _: &mut Tx| s.due = Some(date))
///     .build(&theme, &mut layer);
/// ```
pub struct DatePicker<'a> {
    pub(super) key: String,
    pub(super) state: &'a CalendarState,
    pub(super) today: Date,
    pub(super) open: bool,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) placement: Placement,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    pub(super) disabled_dates: Option<Rc<dyn Fn(Date) -> bool>>,
    pub(super) actions: Option<CalendarActions>,
    pub(super) on_toggle: Option<ActionFn>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) on_select: Option<DateFactory>,
    pub(super) on_clear: Option<CloseFactory>,
}

impl<'a> DatePicker<'a> {
    pub fn new(key: impl Into<String>, state: &'a CalendarState, today: Date) -> Self {
        Self {
            key: key.into(),
            state,
            today,
            open: false,
            label: None,
            placeholder: None,
            width: None,
            placement: Placement::BottomStart,
            disabled: false,
            size: ControlSize::Regular,
            disabled_dates: None,
            actions: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
            on_clear: None,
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

    /// Trigger height, padding and corner radius (default [`ControlSize::Regular`]).
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Marks individual dates as unavailable.
    pub fn disabled_dates(mut self, f: impl Fn(Date) -> bool + 'static) -> Self {
        self.disabled_dates = Some(Rc::new(f));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the [`CalendarState`] in app state so day and month presses mutate it.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut CalendarState + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState> = Rc::new(f);
        self.actions = Some(CalendarActions::from_lens(lens, CalendarMode::Single));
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

    /// Called on Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Called with the picked date (the popover's close handler runs afterwards).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, Date, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |date: Date| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, date, tx))
        }));
        self
    }

    /// Shows a clear button (`{key}-clear`) in the trigger while a date is selected. Pressing it
    /// clears the bound [`CalendarState`] first, then calls this callback.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_clear = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let selected = self.state.selected();
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_date.clone());
        let (label_text, ink) = match selected {
            Some(date) => (date.label_with(&t.labels), if self.disabled { c.text_disabled } else { c.text }),
            None => (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle }),
        };
        let mut visual = trigger_box(t, "trigger-box", self.disabled, self.size);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual
            .child(text(label_text).key("value").font(trigger_font(t, self.size)).color(ink).grow(1.0).truncate());
        if selected.is_some() && self.on_clear.is_some() && !self.disabled {
            let x = row()
                .key(format!("{}-clear", self.key))
                .role("button")
                .label(t.labels.clear.clone())
                .size(20.0, 20.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .child(glyph(&rune_icons::X, 11.0, c.text_muted));
            let mut clear_btn = x.focusable(true).press_on_return();
            if let Some(actions) = &self.actions {
                clear_btn = clear_btn.chain_on_press(actions.clear.clone());
            }
            if let Some(clear) = &self.on_clear {
                clear_btn = clear_btn.chain_on_press(clear());
            }
            visual = visual.child(clear_btn);
        }
        visual = visual.child(glyph(&rune_icons::CALENDAR, 14.0, if self.disabled { c.text_disabled } else { c.text_subtle }));

        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| t.labels.date.clone()))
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
            .role("dialog")
            .has_popup(Some(HasPopup::Dialog))
            .open(self.open)
            .placement(self.placement)
            .gap(4.0)
            .wrap_trigger(false)
            .label(self.label.clone().unwrap_or_else(|| t.labels.choose_date.clone()))
            .trigger(trigger);
        if self.open {
            let calendar = calendar_view(
                t,
                &format!("{}-cal", self.key),
                self.state,
                self.today,
                CalendarMode::Single,
                true,
                true,
                self.disabled_dates.as_deref(),
                self.actions.as_ref(),
                self.on_select.as_ref(),
                self.on_close.as_ref(),
                252.0,
            );
            let mut panel = col().key("panel").padding(10.0).gap(6.0).fill(c.overlay).border(1.0, c.border).radius(t.radius.lg);
            panel = t.elevate(panel, ElevationLevel::Floating).child(calendar);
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
    use rune::{Cx, Env, Runtime};
    use crate::primitives::OverlayHost;

    struct PickerState {
        cal: CalendarState,
        open: bool,
        cleared: usize,
    }

    fn picker_view(s: &PickerState, _: &mut Cx<PickerState>) -> El {
        let t = Theme::dark();
        let mut layer = Vec::new();
        let picker = DatePicker::new("due", &s.cal, Date { year: 2026, month: 12, day: 28 })
            .size(ControlSize::Small)
            .label("Due date")
            .open(s.open)
            .on_state(|s: &mut PickerState| &mut s.cal)
            .on_toggle(|s: &mut PickerState| s.open = !s.open)
            .on_close(|s: &mut PickerState| s.open = false)
            .on_clear(|s: &mut PickerState| s.cleared += 1)
            .build(&t, &mut layer);
        let root = col().key("root").w_full().h_full().padding(20.0).child(picker);
        OverlayHost::new(root).overlays(layer).build()
    }

    #[test]
    fn date_picker_clear_clears_calendar_state_and_uses_requested_size() {
        let today = Date { year: 2026, month: 12, day: 28 };
        let mut cal = CalendarState::new(today);
        cal.select(today);
        let mut rt = Runtime::new(PickerState { cal, open: false, cleared: 0 }, picker_view, (360.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let trigger = rt.presented("due-trigger").expect("date trigger");
        assert!((trigger.0[3] - Theme::dark().field_height(ControlSize::Small)).abs() < 0.6, "trigger height follows size: {trigger:?}");
        rt.click("due-clear");
        rt.frame(2.0 / 60.0);
        assert!(rt.state.cal.selected().is_none(), "clear button also clears CalendarState");
        assert_eq!(rt.state.cleared, 1, "app on_clear callback still runs");
    }
}
