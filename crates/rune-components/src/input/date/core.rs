
use super::*;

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

    /// `"Dec 28, 2026"` using the default labels.
    pub fn label(self) -> String {
        self.label_with(&rune_tokens::Labels::default())
    }

    /// Formats the date with `labels` (localized month names and year placement).
    pub fn label_with(self, labels: &rune_tokens::Labels) -> String {
        fill_template(
            &labels.date_label,
            &[("{month}", labels.month_short(self.month)), ("{day}", &self.day.to_string()), ("{year}", &self.year.to_string())],
        )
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

/// Which grid a [`Calendar`] currently shows: days, months or years.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarView {
    #[default]
    Day,
    Month,
    Year,
}

/// Application-owned state of calendars and date pickers.
#[derive(Clone, Debug)]
pub struct CalendarState {
    pub view_year: i32,
    pub view_month: u32,
    pub view: CalendarView,
    pub selected: Option<Date>,
    pub(super) range_start: Option<Date>,
    pub(super) range_end: Option<Date>,
    pub(super) anchor: Option<Date>,
    /// Keyboard focus cursor inside the day grid; independent of the selected date.
    pub(super) focused: Option<Date>,
}

impl CalendarState {
    /// Opens on `today`'s month with nothing selected.
    pub fn new(today: Date) -> Self {
        Self {
            view_year: today.year,
            view_month: today.month,
            view: CalendarView::Day,
            selected: None,
            range_start: None,
            range_end: None,
            anchor: None,
            focused: Some(today),
        }
    }

    /// Opens on a specific month.
    pub fn at(year: i32, month: u32) -> Self {
        let view_month = month.clamp(1, 12);
        Self {
            view_year: year,
            view_month,
            view: CalendarView::Day,
            selected: None,
            range_start: None,
            range_end: None,
            anchor: None,
            focused: Some(Date { year, month: view_month, day: 1 }),
        }
    }

    /// Moves the visible month, keeping the keyboard cursor on the same day-of-month
    /// (clamped to the new month's length).
    pub fn show_month(&mut self, year: i32, month: u32) {
        self.view_year = year;
        self.view_month = month.clamp(1, 12);
        self.view = CalendarView::Day;
        self.sync_focus_to_view();
    }

    /// Date that owns the day grid's single Tab stop (the keyboard cursor).
    pub fn focused(&self) -> Option<Date> {
        self.focused
    }

    /// Moves keyboard focus to `date`, switching the visible month when needed.
    pub fn focus(&mut self, date: Date) {
        self.focused = Some(date);
        if self.view == CalendarView::Day && (self.view_year != date.year || self.view_month != date.month) {
            self.view_year = date.year;
            self.view_month = date.month;
        }
    }

    fn sync_focus_to_view(&mut self) {
        let day = self.focused.map(|d| d.day).unwrap_or(1);
        let day = day.clamp(1, days_in_month(self.view_year, self.view_month).max(1));
        self.focused = Some(Date { year: self.view_year, month: self.view_month, day });
    }

    /// Switches the calendar between day, month and year grids.
    pub fn set_view(&mut self, view: CalendarView) {
        self.view = view;
    }

    /// Cycles day → month → year → day.
    pub fn toggle_view(&mut self) {
        self.view = match self.view {
            CalendarView::Day => CalendarView::Month,
            CalendarView::Month => CalendarView::Year,
            CalendarView::Year => CalendarView::Day,
        };
    }

    /// Moves back one step in the active view: month, year or 12-year page.
    pub fn prev_view(&mut self) {
        match self.view {
            CalendarView::Day => self.prev_month(),
            CalendarView::Month => self.view_year -= 1,
            CalendarView::Year => self.view_year -= 12,
        }
    }

    /// Moves forward one step in the active view: month, year or 12-year page.
    pub fn next_view(&mut self) {
        match self.view {
            CalendarView::Day => self.next_month(),
            CalendarView::Month => self.view_year += 1,
            CalendarView::Year => self.view_year += 12,
        }
    }

    /// Applies a value picked in the month grid (`1..=12`) or year grid (year number).
    pub fn pick_view(&mut self, value: i32) {
        match self.view {
            CalendarView::Month => {
                self.view_month = value.clamp(1, 12) as u32;
                self.view = CalendarView::Day;
                self.sync_focus_to_view();
            }
            CalendarView::Year => {
                self.view_year = value;
                self.view = CalendarView::Month;
            }
            CalendarView::Day => {}
        }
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
        self.focused = Some(date);
        self.show_month(date.year, date.month);
    }

    /// Opens the month grid for the current year.
    pub fn show_month_grid(&mut self) {
        self.view = CalendarView::Month;
    }

    /// Opens the year grid for the current year.
    pub fn show_year_grid(&mut self) {
        self.view = CalendarView::Year;
    }

    /// Picks a date in range mode; returns the completed range once both ends are chosen.
    pub fn pick_range(&mut self, date: Date) -> Option<DateRange> {
        self.focused = Some(date);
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

pub(super) type ActionFn = Rc<dyn Fn(&mut Acts)>;
pub(super) type DateActionFn = Rc<dyn Fn(Date, &mut Acts)>;
pub(super) type ViewPickFn = Rc<dyn Fn(i32, &mut Acts)>;
pub(super) type DateFactory = Rc<dyn Fn(Date) -> TxHandler>;

pub(super) struct CalendarActions {
    pub(super) prev: ActionFn,
    pub(super) next: ActionFn,
    pub(super) pick: DateActionFn,
    pub(super) toggle_view: ActionFn,
    pub(super) pick_view: ViewPickFn,
    pub(super) clear: TxHandler,
    /// Moves the keyboard cursor and requests focus on the matching day cell.
    pub(super) move_focus: Rc<dyn Fn(Date) -> TxHandler>,
}

impl CalendarActions {
    pub(super) fn from_lens<S: 'static>(
        lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState>,
        mode: CalendarMode,
        calendar_key: &str,
    ) -> CalendarActions {
        let p = lens.clone();
        let prev = Rc::new(move |acts: &mut Acts| {
            let p = p.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                p(s).prev_view();
                tx.instant();
            });
        });
        let n = lens.clone();
        let next = Rc::new(move |acts: &mut Acts| {
            let n = n.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                n(s).next_view();
                tx.instant();
            });
        });
        let k = lens.clone();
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
        let t = lens.clone();
        let toggle_view = Rc::new(move |acts: &mut Acts| {
            let t = t.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                t(s).toggle_view();
                tx.instant();
            });
        });
        let v = lens.clone();
        let pick_view = Rc::new(move |value: i32, acts: &mut Acts| {
            let v = v.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                v(s).pick_view(value);
                tx.instant();
            });
        });
        let m = lens.clone();
        let cal_key = calendar_key.to_owned();
        let move_focus: Rc<dyn Fn(Date) -> TxHandler> = Rc::new(move |date: Date| {
            let m = m.clone();
            let target = format!("{cal_key}-day-{}", date.iso());
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                m(s).focus(date);
                tx.focus(target.clone(), true);
                tx.instant();
            })
        });
        let c = lens;
        let clear = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            c(s).clear();
            tx.instant();
        });
        CalendarActions { prev, next, pick, toggle_view, pick_view, clear, move_focus }
    }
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
    pub(super) key: String,
    pub(super) state: &'a CalendarState,
    pub(super) today: Date,
    pub(super) mode: CalendarMode,
    pub(super) show_outside_days: bool,
    pub(super) disabled: Option<Rc<dyn Fn(Date) -> bool>>,
    pub(super) week_starts_monday: bool,
    pub(super) actions: Option<CalendarActions>,
    pub(super) on_select: Option<DateFactory>,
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
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut CalendarState> = Rc::new(f);
        let mode = self.mode;
        let calendar_key = self.key.clone();
        self.actions = Some(CalendarActions::from_lens(lens, mode, &calendar_key));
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
            self.disabled.as_ref(),
            self.actions.as_ref(),
            self.on_select.as_ref(),
            None,
            252.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_view_cycles_and_picks_month_and_year() {
        let mut state = CalendarState::at(2026, 6);
        assert_eq!(state.view, CalendarView::Day);
        state.toggle_view();
        assert_eq!(state.view, CalendarView::Month);
        state.prev_view();
        assert_eq!(state.view_year, 2025);
        state.pick_view(11);
        assert_eq!((state.view, state.view_year, state.view_month), (CalendarView::Day, 2025, 11));
        state.show_year_grid();
        state.next_view();
        assert_eq!(state.view_year, 2037);
        state.pick_view(2030);
        assert_eq!((state.view, state.view_year), (CalendarView::Month, 2030));
        state.pick_view(2);
        assert_eq!((state.view, state.view_month), (CalendarView::Day, 2));
    }

    #[test]
    fn calendar_select_returns_to_day_view() {
        let mut state = CalendarState::new(Date { year: 2026, month: 1, day: 15 });
        state.show_month_grid();
        state.select(Date { year: 2026, month: 4, day: 2 });
        assert_eq!(state.view, CalendarView::Day);
        assert_eq!(state.view_month, 4);
    }

    #[test]
    fn calendar_cursor_moves_months_and_clamps_day() {
        let mut state = CalendarState::new(Date { year: 2026, month: 1, day: 31 });
        assert_eq!(state.focused(), Some(Date { year: 2026, month: 1, day: 31 }));
        state.next_month();
        assert_eq!(state.focused(), Some(Date { year: 2026, month: 2, day: 28 }));
        state.focus(Date { year: 2026, month: 12, day: 15 });
        assert_eq!((state.view_year, state.view_month), (2026, 12));
        state.select(Date { year: 2027, month: 3, day: 4 });
        assert_eq!(state.focused(), Some(Date { year: 2027, month: 3, day: 4 }));
        state.toggle_view();
        state.pick_view(11);
        assert_eq!(state.focused(), Some(Date { year: 2027, month: 11, day: 4 }));
        state.clear();
        assert_eq!(state.selected(), None);
        assert_eq!(state.focused(), Some(Date { year: 2027, month: 11, day: 4 }), "clear keeps the keyboard cursor");
    }
}
