
use super::*;

/// Application-owned state of a [`YearPicker`]: first year of the displayed 12-year page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YearPickerState {
    pub start: i32,
}

impl YearPickerState {
    /// `start` is aligned down to a multiple of 12.
    pub fn new(year: i32) -> Self {
        Self { start: year.div_euclid(12) * 12 }
    }

    pub fn prev_page(&mut self) {
        self.start -= 12;
    }

    pub fn next_page(&mut self) {
        self.start += 12;
    }
}

/// 12-year grid with previous/next page navigation.
pub struct YearPicker<'a> {
    pub(super) key: String,
    pub(super) state: &'a YearPickerState,
    pub(super) selected: Option<i32>,
    pub(super) min_year: Option<i32>,
    pub(super) max_year: Option<i32>,
    pub(super) actions: Option<(YearAction, YearAction, YearPick)>,
    pub(super) on_select: Option<Rc<dyn Fn(i32) -> TxHandler>>,
}

impl<'a> YearPicker<'a> {
    pub fn new(key: impl Into<String>, state: &'a YearPickerState, selected: Option<i32>) -> Self {
        Self { key: key.into(), state, selected, min_year: None, max_year: None, actions: None, on_select: None }
    }

    pub fn range(mut self, min_year: i32, max_year: i32) -> Self {
        self.min_year = Some(min_year);
        self.max_year = Some(max_year);
        self
    }

    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut YearPickerState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut YearPickerState> = Rc::new(f);
        let p = f.clone();
        let prev = Rc::new(move |acts: &mut Acts| {
            let p = p.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                p(s).prev_page();
                tx.instant();
            });
        });
        let n = f.clone();
        let next = Rc::new(move |acts: &mut Acts| {
            let n = n.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                n(s).next_page();
                tx.instant();
            });
        });
        let k = f.clone();
        let pick = Rc::new(move |year: i32, _month: u32, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                k(s).start = year.div_euclid(12) * 12;
                tx.instant();
            });
        });
        self.actions = Some((prev, next, pick));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, i32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |year: i32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, year, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let nav = |icon: &'static Icon, label: String, action: Option<&YearAction>, suffix: &str| -> El {
            let mut acts = Acts::new();
            if let Some(action) = action {
                action(&mut acts);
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
        let end = self.state.start + 11;
        let header = row()
            .w_full()
            .items_center()
            .gap(4.0)
            .child(nav(&rune_icons::CHEVRON_LEFT, t.labels.prev_month.clone(), self.actions.as_ref().map(|a| &a.0), "prev"))
            .child(
                text(format!("{} – {}", self.state.start, end))
                    .key(format!("{}-title", self.key))
                    .font(t.typography.ui_strong)
                    .color(c.text)
                    .grow(1.0)
                    .justify_center(),
            )
            .child(nav(&rune_icons::CHEVRON_RIGHT, t.labels.next_month.clone(), self.actions.as_ref().map(|a| &a.1), "next"));
        let mut grid = el().w_full().gap(6.0).equal_columns(3);
        for i in 0..12 {
            let year = self.state.start + i;
            let selected = self.selected == Some(year);
            let unavailable = self.min_year.is_some_and(|min| year < min) || self.max_year.is_some_and(|max| year > max);
            let mut cell = el()
                .key(format!("{}-year-{year}", self.key))
                .h(40.0)
                .center()
                .radius(t.radius.md)
                .fill(if selected { c.accent } else { Color::TRANSPARENT })
                .child(
                    text(year.to_string())
                        .font(if selected { t.typography.ui_strong } else { t.typography.ui })
                        .color(if unavailable { c.text_disabled } else if selected { c.text_on_accent } else { c.text }),
                );
            if !selected && !unavailable {
                cell = cell.hover_fill(c.surface_hover);
            }
            if unavailable {
                cell = cell.opacity(0.5);
            }
            if let Some(actions) = &self.actions
                && !unavailable {
                    let mut acts = Acts::new();
                    (actions.2)(year, 0, &mut acts);
                    let mut button =
                        rune_headless::Button::new(cell).label(year.to_string()).with_acts(acts).build().a11y_selected(selected).focus_selected(selected);
                    if let Some(on_select) = &self.on_select {
                        button = button.chain_on_press(on_select(year));
                    }
                    grid = grid.child(t.focus(button));
                    continue;
                }
            grid = grid.child(if unavailable { cell.disabled(true) } else { cell });
        }
        col().key(format!("{}-year-picker", self.key)).w(268.0).gap(8.0).child(header).child(grid)
    }
}

// ============================================================================================
// ShortcutRecorder
// ============================================================================================
