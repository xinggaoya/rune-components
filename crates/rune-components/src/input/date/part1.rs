use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn calendar_view(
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
    let year_page_start = state.view_year.div_euclid(12) * 12;
    let title = match state.view {
        CalendarView::Day => fill_template(
            &t.labels.month_year,
            &[("{month}", t.labels.month(state.view_month)), ("{year}", &state.view_year.to_string())],
        ),
        CalendarView::Month => state.view_year.to_string(),
        CalendarView::Year => format!("{year_page_start} – {}", year_page_start + 11),
    };
    let (prev_label, next_label) = match state.view {
        CalendarView::Day => (t.labels.prev_month.clone(), t.labels.next_month.clone()),
        _ => (t.labels.prev_year.clone(), t.labels.next_year.clone()),
    };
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
    let title_el = if let Some(actions) = actions {
        let mut acts = Acts::new();
        (actions.toggle_view)(&mut acts);
        let button = row()
            .key(format!("{key}-title"))
            .role("button")
            .label(t.labels.change_calendar_view.clone())
            .a11y_value(title.clone())
            .h(28.0)
            .px(8.0)
            .center()
            .radius(t.radius.sm)
            .hover_fill(c.surface_hover)
            .press_fill(c.surface_active)
            .child(text(title.clone()).font(t.typography.ui_strong).color(c.text));
        t.focus(acts.apply(button.focusable(true).press_on_return(), true))
    } else {
        text(title.clone())
            .key(format!("{key}-title"))
            .font(t.typography.ui_strong)
            .color(c.text)
            .h(28.0)
            .px(8.0)
            .center()
    };
    let header = row()
        .key(format!("{key}-header"))
        .w_full()
        .items_center()
        .gap(4.0)
        .child(nav(&rune_icons::CHEVRON_LEFT, prev_label, "prev", actions.map(|a| &a.prev)))
        .child(title_el.grow(1.0))
        .child(nav(&rune_icons::CHEVRON_RIGHT, next_label, "next", actions.map(|a| &a.next)));

    let body = match state.view {
        CalendarView::Day => day_body(
            t,
            key,
            state,
            today,
            show_outside_days,
            monday_first,
            disabled,
            actions,
            on_select,
            pick_close,
        ),
        CalendarView::Month => picker_body(
            t,
            key,
            state,
            (1..=12).map(|m| (m, t.labels.month_short(m).to_owned(), state.view_month == m)),
            actions,
        ),
        CalendarView::Year => {
            let start = year_page_start;
            let selected = state.view_year;
            picker_body(
                t,
                key,
                state,
                (0..12).map(|i| {
                    let year = start + i;
                    (year as u32, year.to_string(), year == selected)
                }),
                actions,
            )
        }
    };

    let label_title = match state.view {
        CalendarView::Day => title.clone(),
        CalendarView::Month => format!("{} {}", t.labels.month(state.view_month), state.view_year),
        CalendarView::Year => format!("{year_page_start} – {}", year_page_start + 11),
    };
    col()
        .key(format!("{key}-calendar"))
        .w(width)
        .gap(6.0)
        .padding(2.0)
        .child(header)
        .child(body)
        .role("grid")
        .label(fill_template(&t.labels.calendar_with, &[("{title}", &label_title)]))
}

/// Month or year picker grid rendered when the calendar is not in day view.
fn picker_body(
    t: &Theme,
    key: &str,
    state: &CalendarState,
    entries: impl Iterator<Item = (u32, String, bool)>,
    actions: Option<&CalendarActions>,
) -> El {
    let c = &t.colors;
    let mut grid = el().key(format!("{key}-picker")).w_full().gap(4.0).equal_columns(3);
    for (value, label, selected) in entries {
        let mut cell = el()
            .key(format!("{key}-pick-{value}"))
            .h(36.0)
            .center()
            .radius(t.radius.md)
            .fill(if selected { c.accent } else { rune::Color::TRANSPARENT })
            .child(
                text(label.clone())
                    .font(if selected { t.typography.ui_strong } else { t.typography.ui })
                    .color(if selected { c.text_on_accent } else { c.text }),
            );
        if !selected {
            cell = cell.hover_fill(c.surface_hover);
        }
        match actions {
            Some(actions) => {
                let mut acts = Acts::new();
                (actions.pick_view)(value as i32, &mut acts);
                let button = HeadlessButton::new(cell)
                    .label(label)
                    .with_acts(acts)
                    .build()
                    .role("gridcell")
                    .a11y_selected(selected)
                    .focus_selected(selected);
                grid = grid.child(t.focus(button));
            }
            None => {
                let selected_in_view = match state.view {
                    CalendarView::Month => state.view_month == value,
                    CalendarView::Year => state.view_year == value as i32,
                    CalendarView::Day => false,
                };
                grid = grid.child(cell.role("gridcell").a11y_selected(selected_in_view).disabled(true));
            }
        }
    }
    grid
}

#[allow(clippy::too_many_arguments)]
fn day_body(
    t: &Theme,
    key: &str,
    state: &CalendarState,
    today: Date,
    show_outside_days: bool,
    monday_first: bool,
    disabled: Option<&dyn Fn(Date) -> bool>,
    actions: Option<&CalendarActions>,
    on_select: Option<&DateFactory>,
    pick_close: Option<&CloseFactory>,
) -> El {
    let c = &t.colors;
    let order: Vec<usize> = if monday_first { vec![0, 1, 2, 3, 4, 5, 6] } else { vec![6, 0, 1, 2, 3, 4, 5] };
    let mut weekdays = row().key(format!("{key}-weekdays")).w_full().gap(2.0);
    for i in order {
        weekdays = weekdays.child(
            el()
                .grow(1.0)
                .h(24.0)
                .center()
                .child(text(t.labels.weekday_min(i)).font(t.typography.caption).color(c.text_subtle)),
        );
    }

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
                    .label(date.label_with(&t.labels))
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
            } else if shown {
                cell = cell.role("gridcell").label(date.label_with(&t.labels)).disabled(true);
            } else {
                cell = cell.a11y_hidden();
            }
            week_row = week_row.child(cell);
        }
        grid = grid.child(week_row);
    }

    col().w_full().gap(6.0).child(weekdays).child(grid)
}
