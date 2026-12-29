//! Advanced inputs: OTP, month/year pickers, shortcut recorder, find bar and upload.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use rune::{Color, El, Icon, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{ControlSize, Radius, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::display::Progress;
use crate::style::{glyph, key_slug};

type ChangeList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;
type CompleteList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;

/// One-time code input: a single draft editor rendered as `length` character boxes.
///
/// ```ignore
/// OTPInput::new("verify", &s.otp, 6)
///     .label("Verification code")
///     .on_edit(|s: &mut App| &mut s.otp)
///     .on_complete(|s: &mut App, code, _: &mut Tx| s.verify(code))
///     .build(&theme)
/// ```
pub struct OTPInput<'a> {
    key: String,
    edit: &'a TextEdit,
    length: usize,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    numeric: Rc<Cell<bool>>,
    masked: bool,
    size: f32,
    disabled: bool,
    invalid: bool,
    edits: EditActs,
    change_list: Option<Rc<dyn Any>>,
    complete_list: Option<Rc<dyn Any>>,
}

impl<'a> OTPInput<'a> {
    /// `length` boxes (clamped to 2..=10).
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, length: usize) -> Self {
        Self {
            key: key.into(),
            edit,
            length: length.clamp(2, 10),
            label: None,
            description: None,
            error: None,
            numeric: Rc::new(Cell::new(true)),
            masked: false,
            size: 44.0,
            disabled: false,
            invalid: false,
            edits: EditActs::new(),
            change_list: None,
            complete_list: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        if !error.is_empty() {
            self.invalid = true;
        }
        self.error = Some(error);
        self
    }

    /// Accept digits only (default `true`); `false` accepts letters and digits.
    pub fn numeric(self, numeric: bool) -> Self {
        self.numeric.set(numeric);
        self
    }

    /// Masks entered characters as dots.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Box edge length in points (default 44).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(28.0, 72.0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Binds and sanitizes the draft editor (invalid characters are dropped, extra characters
    /// truncated to `length`).
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let format: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = format.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let numeric = self.numeric.clone();
        let length = self.length;
        let changes: ChangeList<S> = Rc::new(RefCell::new(Vec::new()));
        let completes: CompleteList<S> = Rc::new(RefCell::new(Vec::new()));
        self.change_list = Some(changes.clone());
        self.complete_list = Some(completes.clone());
        self.edits.change(move |s: &mut S, tx: &mut Tx| {
            let raw = format(s).text.clone();
            let cleaned: String = raw
                .chars()
                .filter(|ch| if numeric.get() { ch.is_ascii_digit() } else { ch.is_ascii_alphanumeric() })
                .take(length)
                .collect();
            if cleaned != raw {
                format(s).replace_text(cleaned.clone());
                tx.instant();
            }
            for listener in changes.borrow().clone() {
                listener(s, &cleaned, tx);
            }
            if cleaned.chars().count() == length {
                for listener in completes.borrow().clone() {
                    listener(s, &cleaned, tx);
                }
            }
        });
        self
    }

    /// Called after every edit with the sanitized code.
    pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        if let Some(slot) = &self.change_list {
            if let Some(list) = slot.downcast_ref::<ChangeList<S>>() {
                list.borrow_mut().push(Rc::new(f));
            }
        }
        self
    }

    /// Called once the code reaches `length` characters. Call after [`OTPInput::on_edit`].
    pub fn on_complete<S: 'static>(self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        if let Some(slot) = &self.complete_list {
            if let Some(list) = slot.downcast_ref::<CompleteList<S>>() {
                list.borrow_mut().push(Rc::new(f));
            }
        }
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let chars: Vec<char> = self.edit.text.chars().collect();
        let active_index = chars.len().min(self.length - 1);
        let lit = self.invalid && !self.disabled;
        let raw = text_input(self.edit, t.typography.ui)
            .key("input")
            .w_full()
            .h(self.size)
            .color(Color::TRANSPARENT)
            .placeholder("", Color::TRANSPARENT)
            .caret(Color::TRANSPARENT, Color::TRANSPARENT);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .description_opt(self.description.clone())
            .error_opt(self.error.clone())
            .invalid(self.invalid)
            .disabled(self.disabled)
            .with_edits(self.edits)
            .build();
        let mut boxes = row().key(format!("{}-boxes", self.key)).gap(8.0).items_center().justify_center();
        for i in 0..self.length {
            let filled = chars.get(i).copied();
            let active = i == active_index && chars.len() < self.length;
            let shown = match filled {
                Some(_) if self.masked => "•".to_owned(),
                Some(ch) => ch.to_string(),
                None => String::new(),
            };
            boxes = boxes.child(
                el()
                    .key(format!("{}-box-{i}", self.key))
                    .size(self.size, self.size)
                    .center()
                    .radius(t.radius.md)
                    .fill(if self.disabled { c.surface_disabled } else { c.surface })
                    .border(
                        if active { 2.0 } else { 1.0 },
                        if lit {
                            c.danger.solid
                        } else if active {
                            c.border_focus
                        } else if filled.is_some() {
                            c.border_strong
                        } else {
                            c.border
                        },
                    )
                    .a11y_hidden()
                    .child(
                        text(shown)
                            .font(rune::TextStyle::new((self.size * 0.42).clamp(14.0, 26.0), 600.0))
                            .color(if self.disabled { c.text_disabled } else { c.text }),
                    ),
            );
        }
        // The transparent editor sits over the boxes and takes the pointer and keyboard.
        let overlay = el()
            .key(format!("{}-field", self.key))
            .w_full()
            .h(self.size)
            .child(boxes)
            .child(el().absolute(0.0, 0.0).w_full().h_full().child(field));
        let mut root = col().key(self.key.clone()).w_full().gap(0.0).child(overlay);
        if let Some(error) = self.error.as_ref().filter(|e| !e.is_empty()) {
            root = root.child(
                text(error.clone())
                    .key("error")
                    .font(t.typography.small)
                    .color(if self.disabled { c.text_disabled } else { c.danger.fg })
                    .wrap()
                    .w_full()
                    .pt(6.0)
                    .live_region(rune::LiveRegion::Assertive),
            );
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        root
    }
}

// ============================================================================================
// MonthPicker / YearPicker
// ============================================================================================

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

const MONTH_NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

type YearAction = Rc<dyn Fn(&mut Acts)>;
type MonthPick = Rc<dyn Fn(i32, u32, &mut Acts)>;
type YearPick = Rc<dyn Fn(i32, u32, &mut Acts)>;

/// 12-month grid with previous/next year navigation.
pub struct MonthPicker<'a> {
    key: String,
    state: &'a MonthPickerState,
    selected: Option<(i32, u32)>,
    disabled: Option<Rc<dyn Fn(i32, u32) -> bool>>,
    actions: Option<(YearAction, YearAction, MonthPick)>,
    on_select: Option<Rc<dyn Fn(i32, u32) -> TxHandler>>,
}

impl<'a> MonthPicker<'a> {
    pub fn new(key: impl Into<String>, state: &'a MonthPickerState, selected: Option<(i32, u32)>) -> Self {
        Self { key: key.into(), state, selected, disabled: None, actions: None, on_select: None }
    }

    pub fn disabled(mut self, f: impl Fn(i32, u32) -> bool + 'static) -> Self {
        self.disabled = Some(Rc::new(f));
        self
    }

    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut MonthPickerState> = Rc::new(f);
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
        self.actions = Some((prev, next, pick));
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
            .child(nav(&rune_icons::CHEVRON_LEFT, t.labels.prev_month.clone(), self.actions.as_ref().map(|a| &a.0), "prev"))
            .child(text(self.state.year.to_string()).key(format!("{}-title", self.key)).font(t.typography.ui_strong).color(c.text).grow(1.0).justify_center())
            .child(nav(&rune_icons::CHEVRON_RIGHT, t.labels.next_month.clone(), self.actions.as_ref().map(|a| &a.1), "next"));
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
                    text(MONTH_NAMES[(month - 1) as usize])
                        .font(if selected { t.typography.ui_strong } else { t.typography.ui })
                        .color(if unavailable { c.text_disabled } else if selected { c.text_on_accent } else { c.text }),
                );
            if !selected && !unavailable {
                cell = cell.hover_fill(c.surface_hover);
            }
            if unavailable {
                cell = cell.opacity(0.5);
            }
            if let Some(actions) = &self.actions {
                if !unavailable {
                    let mut acts = Acts::new();
                    (actions.2)(self.state.year, month, &mut acts);
                    let mut button = rune_headless::Button::new(cell)
                        .label(format!("{} {}", MONTH_NAMES[(month - 1) as usize], self.state.year))
                        .with_acts(acts)
                        .build()
                        .a11y_selected(selected)
                        .focus_selected(selected);
                    if let Some(on_select) = &self.on_select {
                        button = button.chain_on_press(on_select(self.state.year, month));
                    }
                    grid = grid.child(t.focus(button));
                    continue;
                }
            }
            grid = grid.child(if unavailable { cell.disabled(true) } else { cell });
        }
        col().key(format!("{}-month-picker", self.key)).w(268.0).gap(8.0).child(header).child(grid)
    }
}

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
    key: String,
    state: &'a YearPickerState,
    selected: Option<i32>,
    min_year: Option<i32>,
    max_year: Option<i32>,
    actions: Option<(YearAction, YearAction, YearPick)>,
    on_select: Option<Rc<dyn Fn(i32) -> TxHandler>>,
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
            if let Some(actions) = &self.actions {
                if !unavailable {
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
            }
            grid = grid.child(if unavailable { cell.disabled(true) } else { cell });
        }
        col().key(format!("{}-year-picker", self.key)).w(268.0).gap(8.0).child(header).child(grid)
    }
}

// ============================================================================================
// ShortcutRecorder
// ============================================================================================

/// Formats a key event as a `"cmd+shift+p"`-style chord (modifiers first, then the key).
pub fn shortcut_from_event(ev: &KeyEvent) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let key_name = match &ev.key {
        Key::Text(t) => {
            let trimmed = t.trim();
            if trimmed.is_empty() {
                "space".to_owned()
            } else {
                trimmed.to_lowercase()
            }
        }
        Key::Enter => "enter".to_owned(),
        Key::Escape => "esc".to_owned(),
        Key::Tab => "tab".to_owned(),
        Key::Backspace => "backspace".to_owned(),
        Key::Delete => "delete".to_owned(),
        Key::Up => "up".to_owned(),
        Key::Down => "down".to_owned(),
        Key::Left => "left".to_owned(),
        Key::Right => "right".to_owned(),
        Key::Home => "home".to_owned(),
        Key::End => "end".to_owned(),
        Key::PageUp => "pageup".to_owned(),
        Key::PageDown => "pagedown".to_owned(),
        Key::Command(c) => {
            // Modifier-only presses arrive as command keys; treat letters as the chord key.
            if c.is_ascii_alphanumeric() {
                c.to_string()
            } else {
                return None;
            }
        }
        Key::Function(n) => format!("f{n}"),
        _ => return None,
    };
    // Ctrl on Windows/Linux and Cmd on macOS both map to "cmd" in stored shortcuts.
    let is_modifier_only = key_name.chars().all(|ch| ch.is_ascii_alphabetic());
    let _ = is_modifier_only;
    if ev.mods.cmd || ev.mods.ctrl {
        parts.push("cmd".to_owned());
    }
    if ev.mods.alt {
        parts.push("alt".to_owned());
    }
    if ev.mods.shift {
        parts.push("shift".to_owned());
    }
    if parts.is_empty() && matches!(ev.key, Key::Text(_)) {
        // Plain typed characters are not shortcuts.
        return None;
    }
    parts.push(key_name);
    Some(parts.join("+"))
}

type CaptureFactory = Rc<dyn Fn(Option<String>) -> TxHandler>;

/// Records a keyboard shortcut while focused.
///
/// ```ignore
/// ShortcutRecorder::new("toggle-theme", s.toggle_shortcut.as_deref())
///     .recording(s.recording)
///     .on_start(|s: &mut App| s.recording = true)
///     .on_change(|s: &mut App, shortcut, _: &mut Tx| { s.toggle_shortcut = shortcut; s.recording = false; })
///     .build(&theme)
/// ```
pub struct ShortcutRecorder {
    key: String,
    value: Option<String>,
    recording: bool,
    disabled: bool,
    on_start: Option<Rc<dyn Fn(&mut Acts)>>,
    on_clear: Option<Rc<dyn Fn(&mut Acts)>>,
    on_capture: Option<CaptureFactory>,
}

impl ShortcutRecorder {
    pub fn new(key: impl Into<String>, value: Option<&str>) -> Self {
        Self { key: key.into(), value: value.map(str::to_owned), recording: false, disabled: false, on_start: None, on_clear: None, on_capture: None }
    }

    /// Whether the recorder is listening for the next chord.
    pub fn recording(mut self, recording: bool) -> Self {
        self.recording = recording;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called when the field is pressed to begin recording.
    pub fn on_start<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_start = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Called with `None` when the clear button is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_clear = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Called with the recorded chord (or `None` when recording was cancelled with Escape).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_capture = Some(Rc::new(move |value: Option<String>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value.as_deref(), tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut field = row()
            .key(self.key.clone())
            .w_full()
            .h(t.field_height(ControlSize::Regular))
            .px(t.field_padding_x(ControlSize::Regular))
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(ControlSize::Regular))
            .fill(if self.recording { c.accent_soft } else { c.surface })
            .border(1.0, if self.recording { c.border_focus } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .role("button")
            .label("Record shortcut");
        if !self.disabled && !self.recording {
            field = field.hover_border(c.border_strong);
        }
        field = match (&self.value, self.recording) {
            (_, true) => field.child(
                text("Press keys…")
                    .grow(1.0)
                    .font(t.typography.ui)
                    .color(c.text_accent)
                    .live_region(rune::LiveRegion::Polite),
            ),
            (Some(value), false) => field.child(
                row().gap(4.0).items_center().grow(1.0).child(crate::display::Kbd::new(value.clone()).build(t)),
            ),
            (None, false) => field.child(
                text("Not set")
                    .grow(1.0)
                    .font(t.typography.ui)
                    .color(if self.disabled { c.text_disabled } else { c.text_subtle }),
            ),
        };
        let mut acts = Acts::new();
        if let Some(start) = &self.on_start {
            if !self.disabled && !self.recording {
                start(&mut acts);
            }
        }
        let mut el = if self.recording && self.on_capture.is_some() {
            // While recording, keys are captured on the root element (focused via Tx::focus).
            let factory = self.on_capture.clone().unwrap();
            let handler = KeyHandler::from_erased(move |state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
                if ev.key == Key::Escape {
                    factory(None).call(state, tx);
                    return true;
                }
                if ev.key == Key::Tab {
                    return false;
                }
                match shortcut_from_event(ev) {
                    Some(chord) if chord.contains('+') => {
                        factory(Some(chord)).call(state, tx);
                        true
                    }
                    Some(_) => true,
                    None => true,
                }
            });
            acts.apply(field.focusable(true).press_on_return(), true).on_key_handler(handler)
        } else {
            acts.apply(field.focusable(!self.disabled).press_on_return(), !self.disabled)
        };
        el = t.focus(el);
        if self.value.is_some() && !self.disabled {
            let mut clear_acts = Acts::new();
            if let Some(clear) = &self.on_clear {
                clear(&mut clear_acts);
            }
            let x = row()
                .key(format!("{}-clear", self.key))
                .role("button")
                .label(t.labels.clear.clone())
                .size(22.0, 22.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .child(glyph(&rune_icons::X, 12.0, c.text_muted));
            el = el.child(clear_acts.apply(x.focusable(true).press_on_return(), true));
        }
        el
    }
}

// ============================================================================================
// FindBar
// ============================================================================================

type FindAction = Rc<dyn Fn(&mut Acts)>;

/// In-page find bar: query box, match counter, previous/next and close.
///
/// ```ignore
/// FindBar::new("find", &s.find_query)
///     .open(s.find_open)
///     .matches(s.find_total, s.find_current)
///     .on_edit(|s: &mut App| &mut s.find_query)
///     .on_next(|s: &mut App| s.find_step(1))
///     .on_prev(|s: &mut App| s.find_step(-1))
///     .on_close(|s: &mut App| s.find_open = false)
///     .build(&theme)
/// ```
pub struct FindBar<'a> {
    key: String,
    query: &'a TextEdit,
    open: bool,
    matches: Option<(usize, usize)>,
    placeholder: Option<String>,
    edits: EditActs,
    on_next: Option<FindAction>,
    on_prev: Option<FindAction>,
    on_close: Option<FindAction>,
}

impl<'a> FindBar<'a> {
    pub fn new(key: impl Into<String>, query: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            query,
            open: true,
            matches: None,
            placeholder: None,
            edits: EditActs::new(),
            on_next: None,
            on_prev: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `(total, current)` where `current` is 1-based (`0` when there is no match).
    pub fn matches(mut self, total: usize, current: usize) -> Self {
        self.matches = Some((total, current));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        self.edits.edit(move |s: &mut S| lens(s));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_next<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_next = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn on_prev<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_prev = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        if !self.open {
            return el().key(format!("{}-find-bar", self.key)).hidden(true);
        }
        let placeholder = self.placeholder.unwrap_or_else(|| t.labels.search_placeholder.clone());
        let raw = text_input(self.query, t.typography.ui)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(Some(t.labels.search.clone()))
            .placeholder_text(placeholder)
            .with_edits(self.edits)
            .build();
        let mut bar = row()
            .key(format!("{}-find-bar", self.key))
            .w_full()
            .max_w(420.0)
            .h(40.0)
            .pl(10.0)
            .pr(4.0)
            .gap(6.0)
            .items_center()
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .role("search");
        bar = bar.child(glyph(&rune_icons::SEARCH, 14.0, c.text_subtle)).child(field);
        if let Some((total, current)) = self.matches {
            let (text_label, ink) = if total == 0 {
                (if self.query.text.is_empty() { String::new() } else { t.labels.no_matches.clone() }, c.danger.fg)
            } else {
                (format!("{current} {} {total}", t.labels.of), c.text_muted)
            };
            if !text_label.is_empty() {
                bar = bar.child(
                    text(text_label)
                        .key(format!("{}-count", self.key))
                        .font(t.typography.caption)
                        .color(ink)
                        .live_region(rune::LiveRegion::Polite),
                );
            }
        }
        let icon_button = |icon: &'static Icon, label: String, action: Option<&FindAction>, suffix: &str, enabled: bool| -> El {
            let mut acts = Acts::new();
            if let Some(action) = action {
                if enabled {
                    action(&mut acts);
                }
            }
            IconButton::new(icon)
                .label(label)
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(!enabled)
                .with_acts(acts)
                .build(t)
                .key(format!("{}-{suffix}", self.key))
        };
        bar = bar
            .child(icon_button(&rune_icons::CHEVRON_UP, t.labels.previous.clone(), self.on_prev.as_ref(), "prev", self.on_prev.is_some()))
            .child(icon_button(&rune_icons::CHEVRON_DOWN, t.labels.next.clone(), self.on_next.as_ref(), "next", self.on_next.is_some()))
            .child(icon_button(&rune_icons::X, t.labels.close.clone(), self.on_close.as_ref(), "close", self.on_close.is_some()));
        let mut card = bar;
        card = t.elevate(card, rune_tokens::ElevationLevel::Floating);
        card.transition(rune::Transition::offset(0.0, -8.0))
    }
}

// ============================================================================================
// Upload
// ============================================================================================

/// Status of one uploaded file.
#[derive(Clone, Debug, PartialEq)]
pub enum UploadStatus {
    /// Waiting to start.
    Queued,
    /// Uploading with progress `0.0..=1.0`.
    Uploading(f32),
    /// Finished.
    Done,
    /// Failed with a message.
    Error(String),
}

/// One file row of an [`Upload`] list.
#[derive(Clone, Debug)]
pub struct UploadFile {
    id: String,
    name: String,
    size: Option<String>,
    status: UploadStatus,
}

impl UploadFile {
    pub fn new(id: impl Into<String>, name: impl Into<String>, status: UploadStatus) -> Self {
        Self { id: id.into(), name: name.into(), size: None, status }
    }

    pub fn size(mut self, size: impl Into<String>) -> Self {
        self.size = Some(size.into());
        self
    }
}

type FilesFn = Rc<dyn Fn(Vec<PathBuf>) -> TxHandler>;
type IdFn = Rc<dyn Fn(&str, &mut Acts)>;
type HoverFn = Rc<dyn Fn(bool) -> TxHandler>;

/// Drag-and-drop upload area with a file list, per-file progress and retry/remove actions.
///
/// ```ignore
/// Upload::new("attachments", &s.files)
///     .hint("PNG, PDF up to 10 MB")
///     .multiple(true)
///     .on_drop(|s: &mut App, paths, _: &mut Tx| s.enqueue(paths))
///     .on_remove(|s: &mut App, id, _: &mut Tx| s.remove_file(id))
///     .on_browse(|s: &mut App| s.pick_files())
///     .build(&theme)
/// ```
pub struct Upload<'a> {
    key: String,
    files: &'a [UploadFile],
    title: Option<String>,
    hint: Option<String>,
    accept: Option<Vec<String>>,
    multiple: bool,
    disabled: bool,
    dragging: bool,
    pick: bool,
    height: f32,
    on_drop: Option<FilesFn>,
    on_hover: Option<HoverFn>,
    on_browse: Option<IdFn>,
    on_remove: Option<IdFn>,
    on_retry: Option<IdFn>,
}

impl<'a> Upload<'a> {
    pub fn new(key: impl Into<String>, files: &'a [UploadFile]) -> Self {
        Self {
            key: key.into(),
            files,
            title: None,
            hint: None,
            accept: None,
            multiple: true,
            disabled: false,
            dragging: false,
            pick: false,
            height: 140.0,
            on_drop: None,
            on_hover: None,
            on_browse: None,
            on_remove: None,
            on_retry: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Accepted file extensions without dots (e.g. `["png", "pdf"]`); drops of other files are rejected.
    pub fn accept(mut self, extensions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.accept = Some(extensions.into_iter().map(|e| e.into().trim_start_matches('.').to_lowercase()).collect());
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the drop zone while an external drag hovers it (from app state).
    pub fn dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(96.0);
        self
    }

    /// Called with the dropped file paths; set `.accepts_extensions` automatically from `accept`.
    pub fn on_drop<S: 'static>(mut self, f: impl Fn(&mut S, &[PathBuf], &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_drop = Some(Rc::new(move |paths: Vec<PathBuf>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &paths, tx))
        }));
        self
    }

    /// Called with the hover state while files are dragged over the zone.
    pub fn on_drag_hover<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_hover = Some(Rc::new(move |over: bool| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, over, tx))
        }));
        self
    }

    /// Shows the browse button and opens the system file dialog on press (single or multiple
    /// selection per [`Upload::multiple`], filtered by [`Upload::accept`]); chosen paths are
    /// delivered to [`Upload::on_drop`]. [`Upload::on_browse`] overrides this with a custom handler.
    pub fn pick(mut self) -> Self {
        self.pick = true;
        self
    }

    /// Called when the browse button is pressed (open a file picker in the app).
    pub fn on_browse<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_browse = Some(Rc::new(move |_: &str, acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_remove = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_retry = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let accent = if self.dragging { c.accent } else if self.disabled { c.border_disabled } else { c.border_strong };
        let mut zone = col()
            .key(format!("{}-dropzone", self.key))
            .w_full()
            .h(self.height)
            .center()
            .gap(6.0)
            .padding(16.0)
            .radius(t.radius.lg)
            .fill(if self.dragging { c.accent_soft } else { c.surface })
            .border(1.5, accent)
            .border_dash(6.0, 4.0)
            .role("group")
            .label(t.labels.upload.clone())
            .child(
                el()
                    .size(40.0, 40.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(if self.dragging { c.accent_soft_hover } else { c.surface_sunken })
                    .a11y_hidden()
                    .child(glyph(&rune_icons::UPLOAD, 18.0, if self.dragging { c.text_accent } else { c.text_muted })),
            )
            .child(
                text(self.title.clone().unwrap_or_else(|| t.labels.drop_files.clone()))
                    .font(t.typography.ui_strong)
                    .color(if self.disabled { c.text_disabled } else { c.text }),
            );
        if let Some(hint) = &self.hint {
            zone = zone.child(text(hint.clone()).font(t.typography.caption).color(c.text_subtle));
        }
        if self.on_browse.is_some() || self.pick {
            let mut acts = Acts::new();
            if !self.disabled {
                if let Some(browse) = &self.on_browse {
                    browse("", &mut acts);
                } else {
                    let drop_factory = self.on_drop.clone();
                    let multiple = self.multiple;
                    let mut options = rune::FileDialogOptions::default();
                    options.title = t.labels.pick_files.clone();
                    if let Some(accept) = &self.accept {
                        let label = accept.iter().map(|e| e.to_uppercase()).collect::<Vec<_>>().join(", ");
                        options.filters = vec![(label, accept.clone())];
                    }
                    acts.press_tx_any(move |tx: &mut Tx| {
                        let drop_factory = drop_factory.clone();
                        if multiple {
                            let options = options.clone();
                            tx.open_files_erased(options, move |state, result, tx| {
                                if let Ok(Some(paths)) = result && let Some(f) = &drop_factory {
                                    f(paths).call(state, tx);
                                }
                            });
                        } else {
                            let options = options.clone();
                            tx.open_file_erased(options, move |state, result, tx| {
                                if let Ok(Some(path)) = result && let Some(f) = &drop_factory {
                                    f(vec![path]).call(state, tx);
                                }
                            });
                        }
                    });
                }
            }
            let mut button = row()
                .key(format!("{}-browse", self.key))
                .role("button")
                .label(t.labels.browse.clone())
                .h(28.0)
                .px(12.0)
                .center()
                .radius(t.radius.md)
                .fill(c.surface)
                .border(1.0, c.border)
                .child(text(t.labels.browse.clone()).font(t.typography.small_strong).color(if self.disabled { c.text_disabled } else { c.text }));
            if !self.disabled {
                button = button.hover_fill(c.surface_hover);
            }
            zone = zone.child(acts.apply(button.focusable(!self.disabled).press_on_return(), !self.disabled));
        }
        if !self.disabled {
            if let Some(drop_factory) = self.on_drop.clone() {
                let multiple = self.multiple;
                let handler = rune::DropFilesHandler::from_erased(move |state: StateAccess<'_>, paths: &[PathBuf], tx: &mut Tx| {
                    let paths: Vec<PathBuf> = if multiple { paths.to_vec() } else { paths.iter().take(1).cloned().collect() };
                    drop_factory(paths).call(state, tx);
                });
                zone = zone.on_drop_files_handler(handler);
            }
            if let Some(hover_factory) = self.on_hover.clone() {
                let handler = rune::BoolHandler::from_erased(move |state: StateAccess<'_>, over: bool, tx: &mut Tx| {
                    hover_factory(over).call(state, tx);
                });
                zone = zone.on_drop_hover_handler(handler);
            }
        }
        if let Some(accept) = &self.accept {
            let owned: Vec<String> = accept.clone();
            zone = zone.accepts_files(move |path| {
                path.extension().and_then(|e| e.to_str()).is_some_and(|ext| owned.iter().any(|a| a == &ext.to_lowercase()))
            });
        }
        let mut root = col().key(self.key.clone()).w_full().gap(10.0).child(zone);
        if !self.files.is_empty() {
            let mut list = col().key("files").w_full().gap(6.0);
            for file in self.files {
                let mut row_el = row()
                    .key(format!("{}-file-{}", self.key, key_slug(&file.id)))
                    .w_full()
                    .min_h(48.0)
                    .px(12.0)
                    .py(8.0)
                    .gap(10.0)
                    .items_center()
                    .radius(t.radius.md)
                    .fill(c.surface)
                    .border(1.0, c.border_subtle)
                    .child(glyph(&rune_icons::FILE_TEXT, 16.0, c.text_muted));
                let mut info = col().key("info").grow(1.0).min_w(0.0).gap(4.0);
                info = info.child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(text(file.name.clone()).font(t.typography.ui).color(c.text).grow(1.0).truncate())
                        .child(text(file.size.clone().unwrap_or_default()).font(t.typography.caption).color(c.text_subtle)),
                );
                match &file.status {
                    UploadStatus::Uploading(progress) => {
                        info = info.child(Progress::new(Some(progress.clamp(0.0, 1.0))).height(4.0).build(t));
                    }
                    UploadStatus::Error(message) => {
                        let mut error_row = row()
                            .gap(6.0)
                            .items_center()
                            .child(text(message.clone()).font(t.typography.caption).color(c.danger.fg).grow(1.0).truncate());
                        if let Some(retry) = &self.on_retry {
                            let mut acts = Acts::new();
                            if !self.disabled {
                                retry(&file.id, &mut acts);
                            }
                            let mut button = row()
                                .key(format!("{}-retry-{}", self.key, key_slug(&file.id)))
                                .role("button")
                                .label(t.labels.retry.clone())
                                .h(22.0)
                                .px(8.0)
                                .center()
                                .radius(t.radius.xs)
                                .child(
                                    text(t.labels.retry.clone())
                                        .font(t.typography.caption)
                                        .color(if self.disabled { c.text_disabled } else { c.text_accent }),
                                );
                            if !self.disabled {
                                button = button.hover_fill(c.surface_hover);
                            }
                            button = acts.apply(button.focusable(!self.disabled).press_on_return(), !self.disabled);
                            if self.disabled {
                                button = button.disabled(true);
                            }
                            error_row = error_row.child(button);
                        }
                        info = info.child(error_row);
                    }
                    UploadStatus::Done => {
                        info = info.child(
                            row()
                                .gap(4.0)
                                .items_center()
                                .child(glyph(&rune_icons::CHECK_CIRCLE, 12.0, c.success.fg))
                                .child(text("Uploaded").font(t.typography.caption).color(c.success.fg)),
                        );
                    }
                    UploadStatus::Queued => {
                        info = info.child(text("Queued").font(t.typography.caption).color(c.text_subtle));
                    }
                }
                row_el = row_el.child(info);
                if let Some(remove) = &self.on_remove {
                    let mut acts = Acts::new();
                    if !self.disabled {
                        remove(&file.id, &mut acts);
                    }
                    let button = IconButton::new(&rune_icons::X)
                        .label(format!("{} {}", t.labels.remove_file, file.name))
                        .variant(IconButtonVariant::Ghost)
                        .size(ControlSize::Small)
                        .disabled(self.disabled)
                        .with_acts(acts)
                        .build(t)
                        .key(format!("{}-remove-{}", self.key, key_slug(&file.id)));
                    row_el = row_el.child(button);
                }
                list = list.child(row_el);
            }
            root = root.child(list);
        }
        root
    }
}


#[cfg(test)]
mod upload_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};
    use rune_tokens::Theme;

    struct UploadState {
        files: Vec<UploadFile>,
        picked: Vec<PathBuf>,
    }

    fn upload_view(s: &UploadState, _: &mut Cx<UploadState>) -> El {
        let t = Theme::dark();
        Upload::new("attachments", &s.files)
            .title("Drop files")
            .accept(["png", "pdf"])
            .pick()
            .on_drop(|s: &mut UploadState, paths, _| s.picked.extend(paths.iter().cloned()))
            .build(&t)
    }

    #[test]
    fn upload_native_picker_feeds_chosen_files_to_on_drop() {
        let mut rt = Runtime::new(
            UploadState { files: Vec::new(), picked: Vec::new() },
            upload_view,
            (600.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.click("attachments-browse");
        rt.frame(1.0 / 60.0);
        rt.resolve_file_dialog_files(Some(vec![PathBuf::from("a.png"), PathBuf::from("b.pdf")]))
            .expect("the picker opened a multi-file dialog");
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.picked, vec![PathBuf::from("a.png"), PathBuf::from("b.pdf")], "chosen paths flow into on_drop");
    }
}
