
use super::*;

/// Wall-clock time of day (24-hour fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeValue {
    pub hour: u32,
    pub minute: u32,
}

impl TimeValue {
    pub fn new(hour: u32, minute: u32) -> Self {
        Self { hour: hour.min(23), minute: minute.min(59) }
    }

    /// `"14:05"` in 24-hour form, `"2:05 PM"` in 12-hour form.
    pub fn label(self, use_24h: bool) -> String {
        self.label_with(&Labels::default(), use_24h)
    }

    /// Localized label using `labels.am` / `labels.pm` for 12-hour times.
    pub fn label_with(self, labels: &Labels, use_24h: bool) -> String {
        if use_24h {
            format!("{:02}:{:02}", self.hour, self.minute)
        } else {
            let (h12, suffix) = match self.hour % 12 {
                0 => (12, &labels.am),
                h => (h, if self.hour < 12 { &labels.am } else { &labels.pm }),
            };
            format!("{h12}:{:02} {suffix}", self.minute)
        }
    }
}

pub(super) type TimeFactory = Rc<dyn Fn(TimeValue) -> TxHandler>;

/// Popup time picker with scrollable hour and minute columns.
pub struct TimePicker {
    pub(super) key: String,
    pub(super) value: Option<TimeValue>,
    pub(super) open: bool,
    pub(super) use_24h: bool,
    pub(super) minute_step: u32,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) width: Option<f32>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    pub(super) placement: Placement,
    pub(super) on_toggle: Option<ActionFn>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) on_select: Option<TimeFactory>,
    pub(super) on_clear: Option<ActionFn>,
}

impl TimePicker {
    pub fn new(key: impl Into<String>, value: Option<TimeValue>) -> Self {
        Self {
            key: key.into(),
            value,
            open: false,
            use_24h: true,
            minute_step: 5,
            label: None,
            placeholder: None,
            width: None,
            disabled: false,
            size: ControlSize::Regular,
            placement: Placement::BottomStart,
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

    /// 12-hour display (`2:05 PM`) instead of 24-hour.
    pub fn twelve_hour(mut self) -> Self {
        self.use_24h = false;
        self
    }

    /// Minute step in the picker column (default 5; `1` lists every minute).
    pub fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step.clamp(1, 30);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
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

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, TimeValue, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |value: TimeValue| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value, tx))
        }));
        self
    }

    /// Shows a clear button (`{key}-clear`) in the trigger while a time is selected.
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
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_time.clone());
        let (label_text, ink) = match self.value {
            Some(v) => (v.label_with(&t.labels, self.use_24h), if self.disabled { c.text_disabled } else { c.text }),
            None => (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle }),
        };
        let mut visual = trigger_box(t, "trigger-box", self.disabled, self.size);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = crate::style::hover_motion(visual);
        visual = visual
            .child(text(label_text).key("value").font(trigger_font(t, self.size)).color(ink).grow(1.0).truncate());
        if self.value.is_some() && self.on_clear.is_some() && !self.disabled {
            let mut acts = Acts::new();
            if let Some(clear) = &self.on_clear {
                clear(&mut acts);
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
            let x = crate::style::hover_motion(x);
            visual = visual.child(acts.apply(x.focusable(true).press_on_return(), true));
        }
        visual = visual
            .child(glyph(&rune_icons::CLOCK, 14.0, if self.disabled { c.text_disabled } else { c.text_subtle }));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| t.labels.time.clone()))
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
            .label(self.label.clone().unwrap_or_else(|| t.labels.choose_time.clone()))
            .trigger(trigger);
        if self.open {
            let current = self.value.unwrap_or(TimeValue::new(12, 0));
            let panel = col()
                .key("panel")
                .padding(8.0)
                .fill(c.overlay)
                .border(1.0, c.border)
                .radius(t.radius.lg);
            let panel = t.elevate(panel, ElevationLevel::Floating).child(time_columns(
                t,
                &self.key,
                current,
                self.use_24h,
                self.minute_step,
                self.on_select.as_ref(),
            ));
            pop = pop.content(panel);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.transition(rune::Transition::scale(0.97)).build(layer)
    }
}

pub(super) fn time_columns(t: &Theme, key: &str, current: TimeValue, use_24h: bool, minute_step: u32, on_select: Option<&TimeFactory>) -> El {
    let c = &t.colors;
    let column = |name: &str, values: Vec<(u32, String)>, active: u32, next: &dyn Fn(u32) -> TimeValue| -> El {
        let mut list = col()
            .key(format!("{key}-{name}"))
            .role("listbox")
            .focus_group()
            .focus_group_wrap(true)
            .w(72.0)
            .gap(2.0)
            .padding(2.0);
        for (value, label) in values {
            let selected = value == active;
            let mut item = row()
                .key(format!("{key}-{name}-{value}"))
                .w_full()
                .h(30.0)
                .px(8.0)
                .center()
                .radius(t.radius.sm)
                .fill(if selected { c.accent_soft } else { rune::Color::TRANSPARENT })
                .child(text(label).font(t.typography.ui).color(if selected { c.text_accent } else { c.text }));
            if !selected {
                item = item.hover_fill(c.surface_hover).press_fill(c.surface_active);
            }
            let item = crate::style::hover_motion(item);
            if let Some(factory) = on_select {
                let next = next(value);
                let button = HeadlessButton::new(item)
                    .label(next.label_with(&t.labels, use_24h))
                    .build()
                    .role("option")
                    .a11y_selected(selected)
                    .focus_selected(selected);
                let button = t.focus(button.chain_on_press(factory(next)));
                list = list.child(button);
            } else {
                list = list.child(item.role("option").a11y_selected(selected).disabled(true));
            }
        }
        ScrollArea::vertical().key(format!("{key}-{name}-list")).child(list).build(t).max_h(220.0)
    };
    let mut minutes: Vec<(u32, String)> = (0..60u32).step_by(minute_step as usize).map(|m| (m, format!("{m:02}"))).collect();
    if !minutes.iter().any(|(m, _)| *m == current.minute) {
        minutes.push((current.minute, format!("{:02}", current.minute)));
        minutes.sort_by_key(|(m, _)| *m);
    }
    let minute_column = column("minute", minutes, current.minute, &|m| TimeValue::new(current.hour, m));
    let mut columns = row().key(format!("{key}-columns")).role("group").gap(6.0);
    if use_24h {
        let hours: Vec<(u32, String)> = (0..24u32).map(|h| (h, format!("{h:02}"))).collect();
        columns = columns.child(column("hour", hours, current.hour, &|h| TimeValue::new(h, current.minute)));
        columns.child(minute_column)
    } else {
        let selected_hour = current.hour % 12;
        let hours: Vec<(u32, String)> = (0..12u32)
            .map(|i| {
                let display = if i == 0 { 12 } else { i };
                (i, format!("{display:02}"))
            })
            .collect();
        let period = if current.hour >= 12 { 1 } else { 0 };
        let periods = vec![(0u32, t.labels.am.clone()), (1u32, t.labels.pm.clone())];
        columns = columns
            .child(column("hour", hours, selected_hour, &|h12| {
                TimeValue::new((h12 % 12) + if current.hour >= 12 { 12 } else { 0 }, current.minute)
            }))
            .child(minute_column)
            .child(column("period", periods, period, &|p| {
                TimeValue::new((current.hour % 12) + if p == 1 { 12 } else { 0 }, current.minute)
            }));
        columns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_label_uses_12_hour_period_labels() {
        let labels = Labels { am: "上午".to_owned(), pm: "下午".to_owned(), ..Default::default() };
        assert_eq!(TimeValue::new(0, 5).label_with(&labels, false), "12:05 上午");
        assert_eq!(TimeValue::new(13, 30).label_with(&labels, false), "1:30 下午");
        assert_eq!(TimeValue::new(13, 30).label_with(&labels, true), "13:30");
    }

    #[test]
    fn time_picker_clear_button_calls_callback_and_trigger_size_applies() {
        use rune::{Cx, Env, Runtime};
        use crate::primitives::OverlayHost;

        struct TimeState {
            value: Option<TimeValue>,
            open: bool,
            cleared: usize,
        }

        fn time_view(s: &TimeState, _: &mut Cx<TimeState>) -> El {
            let t = Theme::dark();
            let mut layer = Vec::new();
            let picker = TimePicker::new("time", s.value)
                .size(ControlSize::Small)
                .label("Time")
                .open(s.open)
                .on_toggle(|s: &mut TimeState| s.open = !s.open)
                .on_close(|s: &mut TimeState| s.open = false)
                .on_clear(|s: &mut TimeState| {
                    s.value = None;
                    s.cleared += 1;
                })
                .build(&t, &mut layer);
            let root = col().key("root").w_full().h_full().padding(20.0).child(picker);
            OverlayHost::new(root).overlays(layer).build()
        }

        let mut rt = Runtime::new(
            TimeState { value: Some(TimeValue::new(14, 30)), open: false, cleared: 0 },
            time_view,
            (360.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let trigger = rt.presented("time-trigger").expect("time trigger");
        assert!((trigger.0[3] - Theme::dark().field_height(ControlSize::Small)).abs() < 0.6, "trigger height follows size: {trigger:?}");
        rt.click("time-clear");
        rt.frame(2.0 / 60.0);
        assert!(rt.state.value.is_none(), "on_clear callback runs");
        assert_eq!(rt.state.cleared, 1);
    }
}
