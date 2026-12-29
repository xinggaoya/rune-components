
use super::*;

/// Popup date-range picker: pick the start date, then the end date.
pub struct DateRangePicker<'a> {
    pub(super) key: String,
    pub(super) state: &'a CalendarState,
    pub(super) today: Date,
    pub(super) open: bool,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) placement: Placement,
    pub(super) disabled: bool,
    pub(super) disabled_dates: Option<Rc<dyn Fn(Date) -> bool>>,
    pub(super) actions: Option<CalendarActions>,
    pub(super) on_toggle: Option<ActionFn>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) on_select: Option<DateFactory>,
}

impl<'a> DateRangePicker<'a> {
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
            disabled_dates: None,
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

    /// Marks individual dates as unavailable.
    pub fn disabled_dates(mut self, f: impl Fn(Date) -> bool + 'static) -> Self {
        self.disabled_dates = Some(Rc::new(f));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the [`CalendarState`] in app state (range mode).
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut CalendarState + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState> = Rc::new(f);
        self.actions = Some(CalendarActions::from_lens(lens, CalendarMode::Range));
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

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let summary = match (self.state.range_start(), self.state.range_end()) {
            (Some(s), Some(e)) => format!("{} – {}", s.label_with(&t.labels), e.label_with(&t.labels)),
            (Some(s), None) => format!("{} – …", s.label_with(&t.labels)),
            _ => self.placeholder.clone().unwrap_or_else(|| t.labels.select_date.clone()),
        };
        let ink = if self.state.range_start().is_some() && !self.disabled { c.text } else if self.disabled { c.text_disabled } else { c.text_subtle };
        let mut visual = trigger_box(t, "trigger-box", self.disabled);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual
            .child(text(summary).key("value").font(t.typography.ui).color(ink).grow(1.0).truncate())
            .child(glyph(&rune_icons::CALENDAR, 14.0, if self.disabled { c.text_disabled } else { c.text_subtle }));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| t.labels.date_range.clone()))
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.choose_date_range.clone()))
            .trigger(trigger);
        if self.open {
            let calendar = calendar_view(
                t,
                &format!("{}-cal", self.key),
                self.state,
                self.today,
                CalendarMode::Range,
                true,
                true,
                self.disabled_dates.as_deref(),
                self.actions.as_ref(),
                self.on_select.as_ref(),
                None,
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

// ============================================================================================
// Time picker
// ============================================================================================
