//! Date and time pickers: civil date maths, [`Calendar`], [`DatePicker`], [`DateRangePicker`],
//! [`TimePicker`] and [`DateTimePicker`].

use std::rc::Rc;

use rune::{El, HasPopup, Icon, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, Placement, Popover as HeadlessPopover};
use rune_tokens::{ControlSize, ElevationLevel, Theme};

use crate::primitives::ScrollArea;
use crate::style::glyph;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const MONTHS_SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// A civil date in the proleptic Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    /// Validated constructor; returns `None` for impossible dates (e.g. February 30).
    pub fn new(year: i32, month: u32, day: u32) -> Option<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Date { year, month, day })
    }

    pub fn is_leap(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Days since 1970-01-01 (negative before).
    pub fn days_since_epoch(self) -> i64 {
        let y = if self.month <= 2 { self.year as i64 - 1 } else { self.year as i64 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (self.month as i64 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    /// Inverse of [`Date::days_since_epoch`].
    pub fn from_days(days: i64) -> Date {
        let z = days + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = if month <= 2 { y + 1 } else { y } as i32;
        Date { year, month, day }
    }

    /// Monday-based weekday (`0` = Monday … `6` = Sunday).
    pub fn weekday(self) -> u32 {
        (self.days_since_epoch() + 3).rem_euclid(7) as u32
    }

    pub fn add_days(self, days: i64) -> Date {
        Date::from_days(self.days_since_epoch() + days)
    }

    /// Shifts by whole months, clamping the day to the target month's length.
    pub fn add_months(self, months: i32) -> Date {
        let total = self.year * 12 + (self.month as i32 - 1) + months;
        let year = total.div_euclid(12);
        let month = total.rem_euclid(12) as u32 + 1;
        let day = self.day.min(days_in_month(year, month));
        Date { year, month, day }
    }

    /// `YYYY-MM-DD`.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn parse_iso(s: &str) -> Option<Date> {
        let mut parts = s.trim().split('-');
        let year = parts.next()?.parse::<i32>().ok()?;
        let month = parts.next()?.parse::<u32>().ok()?;
        let day = parts.next()?.parse::<u32>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Date::new(year, month, day)
    }

    /// `"Dec 28, 2026"`.
    pub fn label(self) -> String {
        let month = MONTHS_SHORT
            .get((self.month.clamp(1, 12) - 1) as usize)
            .copied()
            .unwrap_or("");
        format!("{month} {}, {}", self.day, self.year)
    }
}

/// Number of days in `month` of `year`.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if Date::is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Inclusive ordered range of dates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    pub start: Date,
    pub end: Date,
}

impl DateRange {
    /// Orders the endpoints.
    pub fn new(a: Date, b: Date) -> Self {
        if a <= b {
            DateRange { start: a, end: b }
        } else {
            DateRange { start: b, end: a }
        }
    }

    pub fn contains(&self, date: Date) -> bool {
        date >= self.start && date <= self.end
    }
}

/// Selection mode of a [`Calendar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarMode {
    #[default]
    Single,
    Range,
}

/// Application-owned state of calendars and date pickers.
#[derive(Clone, Debug)]
pub struct CalendarState {
    pub view_year: i32,
    pub view_month: u32,
    pub selected: Option<Date>,
    range_start: Option<Date>,
    range_end: Option<Date>,
    anchor: Option<Date>,
}

impl CalendarState {
    /// Opens on `today`'s month with nothing selected.
    pub fn new(today: Date) -> Self {
        Self { view_year: today.year, view_month: today.month, selected: None, range_start: None, range_end: None, anchor: None }
    }

    /// Opens on a specific month.
    pub fn at(year: i32, month: u32) -> Self {
        Self { view_year: year, view_month: month.clamp(1, 12), selected: None, range_start: None, range_end: None, anchor: None }
    }

    pub fn show_month(&mut self, year: i32, month: u32) {
        self.view_year = year;
        self.view_month = month.clamp(1, 12);
    }

    pub fn prev_month(&mut self) {
        let d = Date { year: self.view_year, month: self.view_month, day: 1 }.add_months(-1);
        self.show_month(d.year, d.month);
    }

    pub fn next_month(&mut self) {
        let d = Date { year: self.view_year, month: self.view_month, day: 1 }.add_months(1);
        self.show_month(d.year, d.month);
    }

    /// Selects a single date and moves the view to its month.
    pub fn select(&mut self, date: Date) {
        self.selected = Some(date);
        self.show_month(date.year, date.month);
    }

    /// Picks a date in range mode; returns the completed range once both ends are chosen.
    pub fn pick_range(&mut self, date: Date) -> Option<DateRange> {
        match (self.anchor, self.range_end) {
            (None, _) => {
                self.anchor = Some(date);
                self.range_start = Some(date);
                self.range_end = None;
                None
            }
            (Some(start), None) => {
                let range = DateRange::new(start, date);
                self.anchor = None;
                self.range_start = Some(range.start);
                self.range_end = Some(range.end);
                self.selected = Some(date);
                Some(range)
            }
            (Some(_), Some(_)) => {
                self.anchor = Some(date);
                self.range_start = Some(date);
                self.range_end = None;
                None
            }
        }
    }

    pub fn selected(&self) -> Option<Date> {
        self.selected
    }

    /// Current range (complete or partially picked).
    pub fn range(&self) -> Option<DateRange> {
        match (self.range_start, self.range_end) {
            (Some(s), Some(e)) => Some(DateRange::new(s, e)),
            _ => None,
        }
    }

    pub fn range_start(&self) -> Option<Date> {
        self.range_start
    }

    pub fn range_end(&self) -> Option<Date> {
        self.range_end
    }

    pub fn range_anchor(&self) -> Option<Date> {
        self.anchor
    }

    pub fn clear(&mut self) {
        self.selected = None;
        self.range_start = None;
        self.range_end = None;
        self.anchor = None;
    }
}

type ActionFn = Rc<dyn Fn(&mut Acts)>;
type DateActionFn = Rc<dyn Fn(Date, &mut Acts)>;
type DateFactory = Rc<dyn Fn(Date) -> TxHandler>;

struct CalendarActions {
    prev: ActionFn,
    next: ActionFn,
    pick: DateActionFn,
}

/// Month calendar for picking a single date or a date range.
///
/// ```ignore
/// Calendar::new("booking", &s.calendar, today)
///     .mode(CalendarMode::Range)
///     .on_state(|s: &mut App| &mut s.calendar)
///     .on_select(|s: &mut App, date, _: &mut Tx| s.picked(date))
///     .build(&theme)
/// ```
pub struct Calendar<'a> {
    key: String,
    state: &'a CalendarState,
    today: Date,
    mode: CalendarMode,
    show_outside_days: bool,
    disabled: Option<Rc<dyn Fn(Date) -> bool>>,
    week_starts_monday: bool,
    actions: Option<CalendarActions>,
    on_select: Option<DateFactory>,
}

impl<'a> Calendar<'a> {
    pub fn new(key: impl Into<String>, state: &'a CalendarState, today: Date) -> Self {
        Self {
            key: key.into(),
            state,
            today,
            mode: CalendarMode::Single,
            show_outside_days: true,
            disabled: None,
            week_starts_monday: true,
            actions: None,
            on_select: None,
        }
    }

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = mode;
        self
    }

    /// Shows the trailing days of the previous and leading days of the next month (default `true`).
    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.show_outside_days = show;
        self
    }

    /// Marks dates as unavailable.
    pub fn disabled(mut self, f: impl Fn(Date) -> bool + 'static) -> Self {
        self.disabled = Some(Rc::new(f));
        self
    }

    /// Starts weeks on Sunday instead of Monday.
    pub fn week_starts_sunday(mut self) -> Self {
        self.week_starts_monday = false;
        self
    }

    /// Binds the [`CalendarState`] in app state so day and navigation presses mutate it.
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
        let mode = self.mode;
        let pick = Rc::new(move |date: Date, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                let state = k(s);
                match mode {
                    CalendarMode::Single => state.select(date),
                    CalendarMode::Range => {
                        state.pick_range(date);
                    }
                }
                tx.instant();
            });
        });
        self.actions = Some(CalendarActions { prev, next, pick });
        self
    }

    /// Called with the pressed date (after the state was updated).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, Date, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |date: Date| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, date, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        calendar_view(
            t,
            &self.key,
            self.state,
            self.today,
            self.mode,
            self.show_outside_days,
            self.week_starts_monday,
            self.disabled.as_deref(),
            self.actions.as_ref(),
            self.on_select.as_ref(),
            None,
            252.0,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn calendar_view(
    t: &Theme,
    key: &str,
    state: &CalendarState,
    today: Date,
    mode: CalendarMode,
    show_outside_days: bool,
    monday_first: bool,
    disabled: Option<&dyn Fn(Date) -> bool>,
    actions: Option<&CalendarActions>,
    on_select: Option<&DateFactory>,
    pick_close: Option<&CloseFactory>,
    width: f32,
) -> El {
    let c = &t.colors;
    let _ = mode;
    // ---- header ----
    let title = format!("{} {}", MONTHS[(state.view_month - 1) as usize], state.view_year);
    let nav = |icon: &'static Icon, label: String, key_suffix: &str, act: Option<&ActionFn>| -> El {
        let mut acts = Acts::new();
        if let Some(act) = act {
            act(&mut acts);
        }
        let button = row()
            .key(format!("{key}-{key_suffix}"))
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
        .key(format!("{key}-header"))
        .w_full()
        .items_center()
        .gap(4.0)
        .child(nav(&rune_icons::CHEVRON_LEFT, t.labels.prev_month.clone(), "prev", actions.map(|a| &a.prev)))
        .child(text(title.clone()).key(format!("{key}-title")).font(t.typography.ui_strong).color(c.text).grow(1.0).justify_center())
        .child(nav(&rune_icons::CHEVRON_RIGHT, t.labels.next_month.clone(), "next", actions.map(|a| &a.next)));

    // ---- weekday row ----
    let order: Vec<usize> = if monday_first { vec![0, 1, 2, 3, 4, 5, 6] } else { vec![6, 0, 1, 2, 3, 4, 5] };
    let mut weekdays = row().key(format!("{key}-weekdays")).w_full().gap(2.0);
    for i in order {
        weekdays = weekdays.child(
            el()
                .grow(1.0)
                .h(24.0)
                .center()
                .child(text(WEEKDAYS[i]).font(t.typography.caption).color(c.text_subtle)),
        );
    }

    // ---- day grid ----
    let first = Date { year: state.view_year, month: state.view_month, day: 1 };
    let offset = if monday_first { first.weekday() } else { (first.weekday() + 1) % 7 } as i64;
    let grid_start = first.add_days(-offset);
    let range = state.range();
    let anchor = state.range_anchor();
    let mut grid = col().key(format!("{key}-grid")).w_full().gap(2.0);
    for week in 0..6 {
        let mut week_row = row().key(format!("{key}-week-{week}")).w_full().gap(2.0);
        for day in 0..7 {
            let date = grid_start.add_days(week * 7 + day);
            let outside = date.month != state.view_month;
            let is_today = date == today;
            let is_selected = state.selected == Some(date) || range.is_some_and(|r| r.start == date || r.end == date);
            let in_range = match (range, anchor) {
                (Some(r), _) => r.contains(date) && !is_selected,
                (None, Some(a)) => date == a,
                _ => false,
            };
            let unavailable = disabled.is_some_and(|f| f(date));
            let shown = !outside || show_outside_days;
            let mut cell = row()
                .key(format!("{key}-day-{}", date.iso()))
                .grow(1.0)
                .h(32.0)
                .center()
                .radius(t.radius.sm)
                .fill(if is_selected {
                    c.accent
                } else if in_range {
                    c.accent_soft
                } else if outside {
                    rune::Color::TRANSPARENT
                } else {
                    c.surface
                });
            if is_today && !is_selected {
                cell = cell.border(1.0, c.accent);
            }
            if !shown || unavailable {
                cell = cell.hidden(!shown).opacity(if unavailable { 0.38 } else { 1.0 });
            }
            let ink = if unavailable {
                c.text_disabled
            } else if is_selected {
                c.text_on_accent
            } else if outside {
                c.text_subtle
            } else if in_range {
                c.text_accent
            } else {
                c.text
            };
            cell = cell.child(text(date.day.to_string()).font(t.typography.small_strong).color(ink));
            if shown && !unavailable && actions.is_some() {
                let mut acts = Acts::new();
                if let Some(actions) = actions {
                    (actions.pick)(date, &mut acts);
                }
                let mut button = HeadlessButton::new(cell)
                    .label(date.label())
                    .with_acts(acts)
                    .build()
                    .role("gridcell")
                    .a11y_selected(is_selected)
                    .focus_selected(is_selected);
                if let Some(factory) = on_select {
                    button = button.chain_on_press(factory(date));
                }
                if let Some(close) = pick_close {
                    button = button.chain_on_press(close());
                }
                cell = t.focus(button);
            } else {
                cell = cell.a11y_hidden();
            }
            week_row = week_row.child(cell);
        }
        grid = grid.child(week_row);
    }

    col()
        .key(format!("{key}-calendar"))
        .w(width)
        .gap(6.0)
        .padding(2.0)
        .child(header)
        .child(weekdays)
        .child(grid)
        .role("grid")
        .label(format!("Calendar, {title}"))
}

// ============================================================================================
// Date picker
// ============================================================================================

type CloseFactory = Rc<dyn Fn() -> TxHandler>;

fn trigger_box(t: &Theme, key: &str, disabled: bool) -> El {
    row()
        .key(key)
        .w_full()
        .h(t.field_height(ControlSize::Regular))
        .px(t.field_padding_x(ControlSize::Regular))
        .gap(8.0)
        .items_center()
        .radius(t.control_radius(ControlSize::Regular))
        .fill(t.colors.surface)
        .border(1.0, if disabled { t.colors.border_disabled } else { t.colors.border })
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
    key: String,
    state: &'a CalendarState,
    today: Date,
    open: bool,
    label: Option<String>,
    placeholder: Option<String>,
    width: Option<f32>,
    placement: Placement,
    disabled: bool,
    actions: Option<CalendarActions>,
    on_toggle: Option<ActionFn>,
    on_close: Option<CloseFactory>,
    on_select: Option<DateFactory>,
    on_clear: Option<ActionFn>,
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

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the [`CalendarState`] in app state so day and month presses mutate it.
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
        let pick = Rc::new(move |date: Date, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                k(s).select(date);
                tx.instant();
            });
        });
        self.actions = Some(CalendarActions { prev, next, pick });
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

    /// Shows a clear button in the trigger while a date is selected.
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
        let selected = self.state.selected();
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_date.clone());
        let (label_text, ink) = match selected {
            Some(date) => (date.label(), if self.disabled { c.text_disabled } else { c.text }),
            None => (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle }),
        };
        let mut visual = trigger_box(t, "trigger-box", self.disabled);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual
            .child(text(label_text).key("value").font(t.typography.ui).color(ink).grow(1.0).truncate());
        if selected.is_some() && self.on_clear.is_some() && !self.disabled {
            let mut acts = Acts::new();
            if let Some(clear) = &self.on_clear {
                clear(&mut acts);
            }
            let x = row()
                .key("clear")
                .role("button")
                .label(t.labels.clear.clone())
                .size(20.0, 20.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .child(glyph(&rune_icons::X, 11.0, c.text_muted));
            visual = visual.child(acts.apply(x.focusable(true).press_on_return(), true));
        }
        visual = visual.child(glyph(&rune_icons::CALENDAR, 14.0, if self.disabled { c.text_disabled } else { c.text_subtle }));

        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| "Date".to_owned()))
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
            .label(self.label.clone().unwrap_or_else(|| "Choose date".to_owned()))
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
                None,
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

/// Popup date-range picker: pick the start date, then the end date.
pub struct DateRangePicker<'a> {
    key: String,
    state: &'a CalendarState,
    today: Date,
    open: bool,
    label: Option<String>,
    placeholder: Option<String>,
    width: Option<f32>,
    placement: Placement,
    disabled: bool,
    actions: Option<CalendarActions>,
    on_toggle: Option<ActionFn>,
    on_close: Option<CloseFactory>,
    on_select: Option<DateFactory>,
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

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Binds the [`CalendarState`] in app state (range mode).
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
        let pick = Rc::new(move |date: Date, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                k(s).pick_range(date);
                tx.instant();
            });
        });
        self.actions = Some(CalendarActions { prev, next, pick });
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
            (Some(s), Some(e)) => format!("{} – {}", s.label(), e.label()),
            (Some(s), None) => format!("{} – …", s.label()),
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
            .label(self.label.clone().unwrap_or_else(|| "Date range".to_owned()))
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
            .label(self.label.clone().unwrap_or_else(|| "Choose date range".to_owned()))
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
                None,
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
        if use_24h {
            format!("{:02}:{:02}", self.hour, self.minute)
        } else {
            let (h12, suffix) = match self.hour % 12 {
                0 => (12, "AM"),
                h => (h, if self.hour < 12 { "AM" } else { "PM" }),
            };
            format!("{h12}:{:02} {suffix}", self.minute)
        }
    }
}

type TimeFactory = Rc<dyn Fn(TimeValue) -> TxHandler>;

/// Popup time picker with scrollable hour and minute columns.
pub struct TimePicker {
    key: String,
    value: Option<TimeValue>,
    open: bool,
    use_24h: bool,
    minute_step: u32,
    label: Option<String>,
    placeholder: Option<String>,
    width: Option<f32>,
    disabled: bool,
    placement: Placement,
    on_toggle: Option<ActionFn>,
    on_close: Option<CloseFactory>,
    on_select: Option<TimeFactory>,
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
            placement: Placement::BottomStart,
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

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.select_time.clone());
        let (label_text, ink) = match self.value {
            Some(v) => (v.label(self.use_24h), if self.disabled { c.text_disabled } else { c.text }),
            None => (placeholder, if self.disabled { c.text_disabled } else { c.text_subtle }),
        };
        let mut visual = trigger_box(t, "trigger-box", self.disabled);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual
            .child(text(label_text).key("value").font(t.typography.ui).color(ink).grow(1.0).truncate())
            .child(glyph(&rune_icons::CLOCK, 14.0, if self.disabled { c.text_disabled } else { c.text_subtle }));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| "Time".to_owned()))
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
            .label(self.label.clone().unwrap_or_else(|| "Choose time".to_owned()))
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

fn time_columns(t: &Theme, key: &str, current: TimeValue, use_24h: bool, minute_step: u32, on_select: Option<&TimeFactory>) -> El {
    let c = &t.colors;
    let column = |name: &str, values: Vec<(u32, String)>, active: u32, is_hour: bool| -> El {
        let mut list = col().key(format!("{key}-{name}")).w(72.0).gap(2.0).padding(2.0);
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
                item = item.hover_fill(c.surface_hover);
            }
            if let Some(factory) = on_select {
                let next = if is_hour {
                    TimeValue::new(value, current.minute)
                } else {
                    TimeValue::new(current.hour, value)
                };
                let button = HeadlessButton::new(item)
                    .label(next.label(use_24h))
                    .build()
                    .role("option")
                    .a11y_selected(selected)
                    .focus_selected(selected);
                let button = t.focus(button.chain_on_press(factory(next)));
                list = list.child(button);
            } else {
                list = list.child(item);
            }
        }
        ScrollArea::vertical().key(format!("{key}-{name}-list")).child(list).build(t).max_h(220.0)
    };
    let hours: Vec<(u32, String)> = (0..24u32).map(|h| (h, format!("{h:02}"))).collect();
    let mut minutes: Vec<(u32, String)> = (0..60u32).step_by(minute_step as usize).map(|m| (m, format!("{m:02}"))).collect();
    if !minutes.iter().any(|(m, _)| *m == current.minute) {
        minutes.push((current.minute, format!("{:02}", current.minute)));
        minutes.sort_by_key(|(m, _)| *m);
    }
    row()
        .key(format!("{key}-columns"))
        .gap(6.0)
        .child(column("hour", hours, current.hour, true))
        .child(column("minute", minutes, current.minute, false))
        .role("listbox")
}

/// Combined date and time picker: a [`Calendar`] above hour/minute columns in one popover.
pub struct DateTimePicker<'a> {
    key: String,
    state: &'a CalendarState,
    time: Option<TimeValue>,
    today: Date,
    open: bool,
    use_24h: bool,
    minute_step: u32,
    label: Option<String>,
    width: Option<f32>,
    disabled: bool,
    actions: Option<CalendarActions>,
    on_toggle: Option<ActionFn>,
    on_close: Option<CloseFactory>,
    on_select: Option<DateFactory>,
    on_time: Option<TimeFactory>,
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
            actions: None,
            on_toggle: None,
            on_close: None,
            on_select: None,
            on_time: None,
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
        let pick = Rc::new(move |date: Date, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                k(s).select(date);
                tx.instant();
            });
        });
        self.actions = Some(CalendarActions { prev, next, pick });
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

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let label_text = match (self.state.selected(), self.time) {
            (Some(date), Some(time)) => format!("{} {}", date.label(), time.label(self.use_24h)),
            (Some(date), None) => date.label(),
            (None, Some(time)) => time.label(self.use_24h),
            (None, None) => "—".to_owned(),
        };
        let empty = self.state.selected().is_none() && self.time.is_none();
        let mut visual = trigger_box(t, "trigger-box", self.disabled);
        if !self.disabled {
            visual = visual.hover_border(c.border_strong);
        }
        visual = visual
            .child(text(label_text).key("value").font(t.typography.ui).color(if empty { c.text_subtle } else { c.text }).grow(1.0).truncate())
            .child(glyph(&rune_icons::CALENDAR, 14.0, c.text_subtle));
        let mut toggle_acts = Acts::new();
        if let Some(toggle) = &self.on_toggle {
            toggle(&mut toggle_acts);
        }
        let mut trigger = HeadlessButton::new(visual)
            .label(self.label.clone().unwrap_or_else(|| "Date and time".to_owned()))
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
            .label(self.label.clone().unwrap_or_else(|| "Choose date and time".to_owned()))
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
                None,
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

