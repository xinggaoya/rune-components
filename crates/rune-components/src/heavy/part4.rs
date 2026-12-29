
use super::*;

/// One event shown in an [`EventCalendar`] month grid.
#[derive(Clone, Debug)]
pub struct CalendarEvent {
    pub(super) id: String,
    pub(super) date: Date,
    pub(super) title: String,
    pub(super) time: Option<String>,
    pub(super) tone: Tone,
}

impl CalendarEvent {
    pub fn new(id: impl Into<String>, date: Date, title: impl Into<String>) -> Self {
        Self { id: id.into(), date, title: title.into(), time: None, tone: Tone::Accent }
    }

    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

pub(super) type EventFn = Rc<dyn Fn(&str) -> TxHandler>;
pub(super) type DayFn = Rc<dyn Fn(Date) -> TxHandler>;
pub(super) type MonthAction = Rc<dyn Fn(&mut Acts)>;

/// Month calendar with events: clicking an event chip selects it, clicking a day picks the date.
///
/// ```ignore
/// EventCalendar::new("schedule", &s.cal, today, &s.events)
///     .on_state(|s: &mut App| &mut s.cal)
///     .on_event(|s: &mut App, id, _: &mut Tx| s.open_event(id))
///     .on_day(|s: &mut App, date, _: &mut Tx| s.new_event(date))
///     .build(&theme)
/// ```
pub struct EventCalendar<'a> {
    pub(super) key: String,
    pub(super) state: &'a CalendarState,
    pub(super) today: Date,
    pub(super) events: &'a [CalendarEvent],
    pub(super) max_per_day: usize,
    pub(super) actions: Option<(MonthAction, MonthAction, DayFn)>,
    pub(super) on_event: Option<EventFn>,
}

impl<'a> EventCalendar<'a> {
    pub fn new(key: impl Into<String>, state: &'a CalendarState, today: Date, events: &'a [CalendarEvent]) -> Self {
        Self { key: key.into(), state, today, events, max_per_day: 2, actions: None, on_event: None }
    }

    /// Maximum event chips shown per day before `+N` (default 2).
    pub fn max_per_day(mut self, max: usize) -> Self {
        self.max_per_day = max.max(1);
        self
    }

    /// Binds [`CalendarState`] in app state so month navigation and day picks update it.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut CalendarState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState> = Rc::new(f);
        let p = f.clone();
        let prev = Rc::new(move |acts: &mut Acts| {
            let p = p.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                p(s).prev_month();
                tx.instant();
            });
        });
        let n = f.clone();
        let next = Rc::new(move |acts: &mut Acts| {
            let n = n.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                n(s).next_month();
                tx.instant();
            });
        });
        let k = f.clone();
        let pick = Rc::new(move |date: Date| {
            let k = k.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                k(s).select(date);
                tx.instant();
            })
        });
        self.actions = Some((prev, next, pick));
        self
    }

    /// Called with the event id when a chip is pressed.
    pub fn on_event<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_event = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let view_month = self.state.view_month.clamp(1, 12);
        let title = fill_template(&t.labels.month_year, &[("{month}", t.labels.month(view_month)), ("{year}", &self.state.view_year.to_string())]);
        let nav = |icon: &'static Icon, label: String, act: Option<&MonthAction>, suffix: &str| -> El {
            let mut acts = Acts::new();
            if let Some(act) = act {
                act(&mut acts);
            }
            let button = row()
                .key(format!("{}-{suffix}", self.key))
                .role("button")
                .label(label)
                .size(28.0, 28.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .press_fill(c.surface_active)
                .child(glyph(icon, 14.0, c.text_muted));
            t.focus(acts.apply(button.focusable(true).press_on_return(), true))
        };
        let header = row()
            .w_full()
            .items_center()
            .gap(4.0)
            .child(nav(&rune_icons::CHEVRON_LEFT, t.labels.prev_month.clone(), self.actions.as_ref().map(|a| &a.0), "prev"))
            .child(text(title).key(format!("{}-title", self.key)).font(t.typography.ui_strong).color(c.text).grow(1.0).justify_center())
            .child(nav(&rune_icons::CHEVRON_RIGHT, t.labels.next_month.clone(), self.actions.as_ref().map(|a| &a.1), "next"));

        let mut weekdays = row().gap(4.0).w_full();
        for index in 0..7 {
            weekdays = weekdays.child(el().grow(1.0).h(22.0).center().child(text(t.labels.weekday_short(index)).font(t.typography.caption).color(c.text_subtle)));
        }
        let first = Date { year: self.state.view_year, month: self.state.view_month, day: 1 };
        let grid_start = first.add_days(-(first.weekday() as i64));
        let mut grid = col().gap(4.0).w_full();
        for week in 0..6 {
            let mut week_row = row().key(format!("week-{week}")).role("row").gap(4.0).w_full();
            for day in 0..7 {
                let date = grid_start.add_days(week * 7 + day);
                let outside = date.month != view_month;
                let is_today = date == self.today;
                let selected = self.state.selected() == Some(date);
                let day_events: Vec<&CalendarEvent> = self.events.iter().filter(|e| e.date == date).collect();
                let date_ink = if selected { c.text_accent } else if outside { c.text_subtle } else { c.text_muted };
                let date_text = text(date.day.to_string()).font(t.typography.caption).color(date_ink);
                let date_control = if let Some(actions) = &self.actions {
                    let mut acts = Acts::new();
                    acts.press_handler((actions.2)(date));
                    let button = rune_headless::Button::new(date_text)
                        .label(date.label_with(&t.labels))
                        .with_acts(acts)
                        .build()
                        .role("gridcell")
                        .a11y_selected(selected)
                        .focus_selected(selected);
                    t.focus(button)
                } else {
                    date_text.role("gridcell")
                };
                let mut cell = col()
                    .key(format!("{}-daycell-{}", self.key, date.iso()))
                    .role("gridcell")
                    .a11y_selected(selected)
                    .grow(1.0)
                    .min_w(0.0)
                    .min_h(96.0)
                    .gap(3.0)
                    .padding(5.0)
                    .radius(t.radius.sm)
                    .fill(if selected { c.accent_soft } else if outside { c.surface_sunken } else { c.surface })
                    .border(1.0, if is_today { c.accent } else { c.border_subtle })
                    .child(date_control);
                for event in day_events.iter().take(self.max_per_day) {
                    let tone = tone_color(t, event.tone);
                    let label = match &event.time {
                        Some(time) => format!("{time} {}", event.title),
                        None => event.title.clone(),
                    };
                    let event_key = format!("event-{}-{}", key_slug(&event.id), date.iso());
                    let chip = row()
                        .key(format!("chip-{event_key}"))
                        .w_full()
                        .h(18.0)
                        .px(5.0)
                        .gap(4.0)
                        .items_center()
                        .radius(t.radius.xs)
                        .fill(tone.alpha(0.16))
                        .child(el().size(5.0, 5.0).radius(2.5).fill(tone).a11y_hidden())
                        .child(text(label).font(t.typography.caption).color(tone.mix(c.text, 0.35)).truncate());
                    if let Some(on_event) = &self.on_event {
                        let button = rune_headless::Button::new(chip).label(event.title.clone()).build();
                        cell = cell.child(t.focus(button.chain_on_press(on_event(&event.id))).key(event_key));
                    } else {
                        cell = cell.child(chip);
                    }
                }
                if day_events.len() > self.max_per_day {
                    cell = cell.child(
                        text(fill_template(&t.labels.more_events, &[("{n}", &(day_events.len() - self.max_per_day).to_string())]))
                            .font(t.typography.caption)
                            .color(c.text_subtle),
                    );
                }
                week_row = week_row.child(cell.key(format!("{}-day-{}", self.key, date.iso())));
            }
            grid = grid.child(week_row);
        }
        col().key(self.key.clone()).role("grid").w_full().gap(8.0).child(header).child(weekdays).child(grid)
    }
}

// ============================================================================================
// Gantt
// ============================================================================================
