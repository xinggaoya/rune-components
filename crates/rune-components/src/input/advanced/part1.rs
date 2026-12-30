
use super::*;

/// Application-owned state of a [`MonthPicker`]: the displayed year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonthPickerState {
    pub year: i32,
}

impl MonthPickerState {
    pub fn new(year: i32) -> Self {
        Self { year }
    }

    pub fn prev_year(&mut self) {
        self.year -= 1;
    }

    pub fn next_year(&mut self) {
        self.year += 1;
    }
}

pub(super) type YearAction = Rc<dyn Fn(&mut Acts)>;
pub(super) type MonthPick = Rc<dyn Fn(i32, u32, &mut Acts)>;
pub(super) type YearPick = Rc<dyn Fn(i32, u32, &mut Acts)>;
pub(super) type MonthSelectFactory = Rc<dyn Fn(i32, u32) -> TxHandler>;
pub(super) type MonthCloseFactory = Rc<dyn Fn() -> TxHandler>;
pub(super) type MonthToggleFactory = Rc<dyn Fn() -> TxHandler>;
pub(super) type MonthSetYear = Rc<dyn Fn(i32) -> TxHandler>;

pub(super) struct MonthPickerActions {
    pub(super) prev: YearAction,
    pub(super) next: YearAction,
    pub(super) pick: MonthPick,
    pub(super) set_year: MonthSetYear,
}

impl MonthPickerActions {
    pub(super) fn from_lens<S: 'static>(f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState>) -> Self {
        let p = f.clone();
        let prev = Rc::new(move |acts: &mut Acts| {
            let p = p.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                p(s).prev_year();
                tx.instant();
            });
        });
        let n = f.clone();
        let next = Rc::new(move |acts: &mut Acts| {
            let n = n.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                n(s).next_year();
                tx.instant();
            });
        });
        let k = f.clone();
        let pick = Rc::new(move |year: i32, month: u32, acts: &mut Acts| {
            let k = k.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                k(s).year = year;
                let _ = month;
                tx.instant();
            });
        });
        let y = f;
        let set_year = Rc::new(move |year: i32| {
            let y = y.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                y(s).year = year;
                tx.instant();
            })
        });
        MonthPickerActions { prev, next, pick, set_year }
    }
}

/// 12-month grid with previous/next year navigation.
///
/// This is the bare grid. For a form-ready trigger + popover control use [`MonthField`].
pub struct MonthPicker<'a> {
    pub(super) key: String,
    pub(super) state: &'a MonthPickerState,
    pub(super) selected: Option<(i32, u32)>,
    pub(super) disabled: Option<Rc<dyn Fn(i32, u32) -> bool>>,
    pub(super) actions: Option<MonthPickerActions>,
    pub(super) on_select: Option<MonthSelectFactory>,
    pub(super) pick_close: Option<MonthCloseFactory>,
}

impl<'a> MonthPicker<'a> {
    pub fn new(key: impl Into<String>, state: &'a MonthPickerState, selected: Option<(i32, u32)>) -> Self {
        Self { key: key.into(), state, selected, disabled: None, actions: None, on_select: None, pick_close: None }
    }

    pub fn disabled(mut self, f: impl Fn(i32, u32) -> bool + 'static) -> Self {
        self.disabled = Some(Rc::new(f));
        self
    }

    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState> = Rc::new(f);
        self.actions = Some(MonthPickerActions::from_lens(f));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, i32, u32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |year: i32, month: u32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, year, month, tx))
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
        let header = row()
            .w_full()
            .items_center()
            .gap(4.0)
            .child(nav(&rune_icons::CHEVRON_LEFT, t.labels.prev_year.clone(), self.actions.as_ref().map(|a| &a.prev), "prev"))
            .child(text(self.state.year.to_string()).key(format!("{}-title", self.key)).font(t.typography.ui_strong).color(c.text).grow(1.0).justify_center())
            .child(nav(&rune_icons::CHEVRON_RIGHT, t.labels.next_year.clone(), self.actions.as_ref().map(|a| &a.next), "next"));
        let mut grid = el().w_full().gap(6.0).equal_columns(3);
        for month in 1..=12u32 {
            let selected = self.selected == Some((self.state.year, month));
            let unavailable = self.disabled.as_ref().is_some_and(|f| f(self.state.year, month));
            let mut cell = el()
                .key(format!("{}-month-{month}", self.key))
                .h(40.0)
                .center()
                .radius(t.radius.md)
                .fill(if selected { c.accent } else { Color::TRANSPARENT })
                .child(
                    text(t.labels.month_short(month))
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
                    (actions.pick)(self.state.year, month, &mut acts);
                    let mut button = rune_headless::Button::new(cell)
                        .label(fill_template(&t.labels.month_year, &[("{month}", t.labels.month_short(month)), ("{year}", &self.state.year.to_string())]))
                        .with_acts(acts)
                        .build()
                        .a11y_selected(selected)
                        .focus_selected(selected);
                    if let Some(on_select) = &self.on_select {
                        button = button.chain_on_press(on_select(self.state.year, month));
                    }
                    if let Some(close) = &self.pick_close {
                        button = button.chain_on_press(close());
                    }
                    grid = grid.child(t.focus(button));
                    continue;
                }
            grid = grid.child(if unavailable { cell.disabled(true) } else { cell });
        }
        col().key(format!("{}-month-picker", self.key)).w(268.0).gap(8.0).child(header).child(grid)
    }
}
