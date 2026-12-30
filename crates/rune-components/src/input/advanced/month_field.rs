use super::*;

fn month_trigger_font(t: &Theme, size: ControlSize) -> rune::TextStyle {
    match size {
        ControlSize::Mini | ControlSize::Small => t.typography.small,
        ControlSize::Regular => t.typography.ui,
        ControlSize::Large | ControlSize::ExtraLarge => t.typography.body,
    }
}

/// Form-ready month picker: a field trigger with a popover containing [`MonthPicker`].
///
/// ```ignore
/// MonthField::new("enroll-month", &s.month_state, s.month_selected)
///     .label("Enrollment month")
///     .open(s.month_open)
///     .on_state(|s: &mut App| &mut s.month_state)
///     .on_toggle(|s: &mut App| s.month_open = !s.month_open)
///     .on_close(|s: &mut App| s.month_open = false)
///     .on_select(|s: &mut App, year, month, _: &mut Tx| s.month_selected = Some((year, month)))
///     .build(&theme, &mut layer);
/// ```
///
/// Opening the popover syncs `MonthPickerState.year` to the selected value's year. Selecting a
/// month closes the popover by default when [`MonthField::on_close`] is wired.
pub struct MonthField<'a> {
    key: String,
    state: &'a MonthPickerState,
    selected: Option<(i32, u32)>,
    open: bool,
    label: Option<String>,
    placeholder: Option<String>,
    width: Option<f32>,
    placement: Placement,
    disabled: bool,
    size: ControlSize,
    close_on_select: bool,
    actions: Option<MonthPickerActions>,
    on_toggle: Option<MonthToggleFactory>,
    on_close: Option<MonthCloseFactory>,
    on_select: Option<MonthSelectFactory>,
    on_clear: Option<YearAction>,
}

impl<'a> MonthField<'a> {
    pub fn new(
        key: impl Into<String>,
        state: &'a MonthPickerState,
        selected: Option<(i32, u32)>,
    ) -> Self {
        Self {
            key: key.into(),
            state,
            selected,
            open: false,
            label: None,
            placeholder: None,
            width: None,
            placement: Placement::BottomStart,
            disabled: false,
            size: ControlSize::Regular,
            close_on_select: true,
            actions: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
            on_clear: None,
        }
    }

    /// Accessible name of the trigger and popover (pair with `FormItem` for a visible label).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Fixed trigger width in points; `None` fills the parent.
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

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Closes the popover via [`MonthField::on_close`] after a month is picked (default `true`).
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.close_on_select = close;
        self
    }

    /// Binds the [`MonthPickerState`] in app state so year navigation mutates it and the view
    /// follows the selected value when the trigger opens.
    pub fn on_state<S: 'static>(
        mut self,
        f: impl for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState + 'static,
    ) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState> = Rc::new(f);
        self.actions = Some(MonthPickerActions::from_lens(f));
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Called on Escape, an outside press, or after picking when [`MonthField::close_on_select`] is on.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Called with the picked year and month (`1..=12`) after the state year was updated.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, i32, u32, &mut Tx) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |year: i32, month: u32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, year, month, tx))
        }));
        self
    }

    /// Shows a clear button (`{key}-clear`) while a month is selected.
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
        let selected = self.selected;
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| t.labels.select_month.clone());
        let (label_text, ink) = match selected {
            Some((year, month)) => (
                fill_template(
                    &t.labels.month_year,
                    &[
                        ("{month}", t.labels.month(month)),
                        ("{year}", &year.to_string()),
                    ],
                ),
                if self.disabled {
                    c.text_disabled
                } else {
                    c.text
                },
            ),
            None => (
                placeholder,
                if self.disabled {
                    c.text_disabled
                } else {
                    c.text_subtle
                },
            ),
        };

        let px = t.field_padding_x(self.size);
        let mut visual = row()
            .key("trigger-box")
            .w_full()
            .h(t.field_height(self.size))
            .px(px)
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(self.size))
            .fill(c.surface)
            .border(
                1.0,
                if self.disabled {
                    c.border_disabled
                } else {
                    c.border
                },
            );
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = crate::style::hover_motion(visual);
        visual = visual.child(
            text(label_text)
                .key("value")
                .font(month_trigger_font(t, self.size))
                .color(ink)
                .grow(1.0)
                .truncate(),
        );
        if selected.is_some() && self.on_clear.is_some() && !self.disabled {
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
                .child(glyph(&rune_icons::X, 11.0, c.text_muted));
            visual = visual.child(acts.apply(x.focusable(true).press_on_return(), true));
        }
        visual = visual.child(glyph(
            &rune_icons::CALENDAR,
            14.0,
            if self.disabled {
                c.text_disabled
            } else {
                c.text_subtle
            },
        ));

        let mut trigger = HeadlessButton::new(visual)
            .label(
                self.label
                    .clone()
                    .unwrap_or_else(|| t.labels.select_month.clone()),
            )
            .disabled(self.disabled)
            .build()
            .role("combobox");
        if let (Some(year), Some(actions)) = (selected.map(|(y, _)| y), &self.actions) {
            trigger = trigger.chain_on_press((actions.set_year)(year));
        }
        if let Some(toggle) = &self.on_toggle {
            trigger = trigger.chain_on_press(toggle());
        }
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
            .label(
                self.label
                    .clone()
                    .unwrap_or_else(|| t.labels.select_month.clone()),
            )
            .trigger(trigger);
        if self.open {
            let mut picker = MonthPicker::new(format!("{}-cal", self.key), self.state, selected);
            picker.actions = self.actions;
            picker.on_select = self.on_select;
            if self.close_on_select {
                picker.pick_close = self.on_close;
            }
            let mut panel = col()
                .key("panel")
                .padding(10.0)
                .gap(6.0)
                .fill(c.overlay)
                .border(1.0, c.border)
                .radius(t.radius.lg);
            panel = t
                .elevate(panel, ElevationLevel::Floating)
                .child(picker.build(t));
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
    use crate::primitives::OverlayHost;
    use rune::{Cx, Env, Runtime};

    struct MonthState {
        picker: MonthPickerState,
        selected: Option<(i32, u32)>,
        open: bool,
        cleared: bool,
    }

    fn month_view(s: &MonthState, _: &mut Cx<MonthState>) -> El {
        let t = Theme::dark();
        let mut layer = Vec::new();
        let field = MonthField::new("month", &s.picker, s.selected)
            .size(ControlSize::Small)
            .label("Month")
            .open(s.open)
            .on_state(|s: &mut MonthState| &mut s.picker)
            .on_toggle(|s: &mut MonthState| s.open = !s.open)
            .on_close(|s: &mut MonthState| s.open = false)
            .on_select(|s: &mut MonthState, year, month, _: &mut Tx| {
                s.selected = Some((year, month))
            })
            .on_clear(|s: &mut MonthState| {
                s.selected = None;
                s.cleared = true;
            })
            .build(&t, &mut layer);
        let root = col()
            .key("root")
            .w_full()
            .h_full()
            .padding(20.0)
            .child(field);
        OverlayHost::new(root).overlays(layer).build()
    }

    #[test]
    fn month_field_opens_syncs_year_picks_month_and_clears() {
        let mut rt = Runtime::new(
            MonthState {
                picker: MonthPickerState::new(2024),
                selected: Some((2026, 12)),
                open: false,
                cleared: false,
            },
            month_view,
            (360.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let trigger = rt.presented("month-trigger").expect("month trigger");
        assert!(
            (trigger.0[3] - Theme::dark().field_height(ControlSize::Small)).abs() < 0.6,
            "trigger height follows size: {trigger:?}"
        );

        rt.click("month-trigger");
        rt.frame(2.0 / 60.0);
        assert!(rt.state.open, "trigger opens the popover");
        assert_eq!(
            rt.state.picker.year, 2026,
            "opening syncs the displayed year to the selected month"
        );

        rt.click("month-cal-month-3");
        rt.frame(3.0 / 60.0);
        assert_eq!(
            rt.state.selected,
            Some((2026, 3)),
            "picking a month reports year and month"
        );
        assert!(!rt.state.open, "picking a month closes the popover");

        rt.click("month-clear");
        rt.frame(4.0 / 60.0);
        assert!(
            rt.state.selected.is_none(),
            "clear callback clears the selected value"
        );
        assert!(rt.state.cleared);
    }
}
