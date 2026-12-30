
use super::*;

/// Combined date and time picker: a [`Calendar`] above hour/minute columns in one popover.
pub struct DateTimePicker<'a> {
    pub(super) key: String,
    pub(super) state: &'a CalendarState,
    pub(super) time: Option<TimeValue>,
    pub(super) today: Date,
    pub(super) open: bool,
    pub(super) use_24h: bool,
    pub(super) minute_step: u32,
    pub(super) label: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    pub(super) disabled_dates: Option<Rc<dyn Fn(Date) -> bool>>,
    pub(super) actions: Option<CalendarActions>,
    pub(super) on_toggle: Option<ActionFn>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) on_select: Option<DateFactory>,
    pub(super) on_time: Option<TimeFactory>,
    pub(super) on_clear: Option<CloseFactory>,
}

impl<'a> DateTimePicker<'a> {
    pub fn new(key: impl Into<String>, state: &'a CalendarState, today: Date) -> Self {
        Self {
            key: key.into(),
            state,
            time: None,
            today,
            open: false,
            use_24h: true,
            minute_step: 5,
            label: None,
            width: None,
            disabled: false,
            size: ControlSize::Regular,
            disabled_dates: None,
            actions: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
            on_time: None,
            on_clear: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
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

    pub fn time(mut self, time: Option<TimeValue>) -> Self {
        self.time = time;
        self
    }

    pub fn twelve_hour(mut self) -> Self {
        self.use_24h = false;
        self
    }

    pub fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step.clamp(1, 30);
        self
    }

    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut CalendarState + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState> = Rc::new(f);
        let calendar_key = format!("{}-cal", self.key);
        self.actions = Some(CalendarActions::from_lens(lens, CalendarMode::Single, &calendar_key));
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

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, Date, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |date: Date| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, date, tx))
        }));
        self
    }

    pub fn on_time<S: 'static>(mut self, f: impl Fn(&mut S, TimeValue, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_time = Some(Rc::new(move |value: TimeValue| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value, tx))
        }));
        self
    }

    /// Shows a clear button (`{key}-clear`) while a date or time is selected. Pressing it clears
    /// the bound [`CalendarState`] first, then calls this callback (clear your own time value here).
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
        let label_text = match (self.state.selected(), self.time) {
            (Some(date), Some(time)) => format!("{} {}", date.label_with(&t.labels), time.label_with(&t.labels, self.use_24h)),
            (Some(date), None) => date.label_with(&t.labels),
            (None, Some(time)) => time.label_with(&t.labels, self.use_24h),
            (None, None) => "—".to_owned(),
        };
        let empty = self.state.selected().is_none() && self.time.is_none();
        let mut visual = trigger_box(t, "trigger-box", self.disabled, self.size);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual
            .child(
                text(label_text)
                    .key("value")
                    .font(trigger_font(t, self.size))
                    .color(if empty { c.text_subtle } else { c.text })
                    .grow(1.0)
                    .truncate(),
            );
        if !empty && self.on_clear.is_some() && !self.disabled {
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
            let x = crate::style::hover_motion(x);
            let mut clear_btn = x.focusable(true).press_on_return();
            if let Some(actions) = &self.actions {
                clear_btn = clear_btn.chain_on_press(actions.clear.clone());
            }
            if let Some(clear) = &self.on_clear {
                clear_btn = clear_btn.chain_on_press(clear());
            }
            visual = visual.child(clear_btn);
        }
        visual = visual.child(glyph(&rune_icons::CALENDAR, 14.0, c.text_subtle));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| t.labels.date_and_time.clone()))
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
            .placement(Placement::BottomStart)
            .gap(4.0)
            .wrap_trigger(false)
            .label(self.label.clone().unwrap_or_else(|| t.labels.choose_date_time.clone()))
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
                self.disabled_dates.as_ref(),
                self.actions.as_ref(),
                self.on_select.as_ref(),
                None,
                252.0,
            );
            let current = self.time.unwrap_or(TimeValue::new(12, 0));
            let time = time_columns(t, &format!("{}-time", self.key), current, self.use_24h, self.minute_step, self.on_time.as_ref());
            let mut panel = col().key("panel").padding(10.0).gap(8.0).fill(c.overlay).border(1.0, c.border).radius(t.radius.lg);
            panel = t
                .elevate(panel, ElevationLevel::Floating)
                .child(calendar)
                .child(el().key("rule").w_full().h(1.0).fill(c.border_subtle))
                .child(row().key("time-row").gap(6.0).items_center().child(glyph(&rune_icons::CLOCK, 13.0, c.text_subtle)).child(time));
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

    struct DateTimeState {
        cal: CalendarState,
        time: Option<TimeValue>,
        cleared: usize,
    }

    fn datetime_view(s: &DateTimeState, _: &mut Cx<DateTimeState>) -> El {
        let t = Theme::dark();
        let mut layer = Vec::new();
        let picker = DateTimePicker::new("dt", &s.cal, Date { year: 2026, month: 12, day: 28 })
            .size(ControlSize::Small)
            .label("Starts at")
            .time(s.time)
            .on_state(|s: &mut DateTimeState| &mut s.cal)
            .on_clear(|s: &mut DateTimeState| {
                s.time = None;
                s.cleared += 1;
            })
            .build(&t, &mut layer);
        let root = col().key("root").w_full().h_full().padding(20.0).child(picker);
        OverlayHost::new(root).overlays(layer).build()
    }

    #[test]
    fn datetime_clear_clears_calendar_state_and_time_callback() {
        let today = Date { year: 2026, month: 12, day: 28 };
        let mut cal = CalendarState::new(today);
        cal.select(today);
        let mut rt = Runtime::new(
            DateTimeState { cal, time: Some(TimeValue::new(9, 0)), cleared: 0 },
            datetime_view,
            (360.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let trigger = rt.presented("dt-trigger").expect("datetime trigger");
        assert!((trigger.0[3] - Theme::dark().field_height(ControlSize::Small)).abs() < 0.6, "trigger height follows size: {trigger:?}");
        rt.click("dt-clear");
        rt.frame(2.0 / 60.0);
        assert!(rt.state.cal.selected().is_none(), "date selection is cleared");
        assert!(rt.state.time.is_none(), "app on_clear clears time");
        assert_eq!(rt.state.cleared, 1);
    }
}
