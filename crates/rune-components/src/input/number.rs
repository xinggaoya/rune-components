//! Numeric input with stepper buttons, bounds, step quantisation and drag scrubbing.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{Drag, DragHandler, El, Icon, Phase, TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::style::{glyph, icon_gap};

type ValueListener<S> = Rc<dyn Fn(&mut S, f64, &mut Tx)>;
type ListenerList<S> = Rc<RefCell<Vec<ValueListener<S>>>>;

#[derive(Clone, Copy)]
struct ScrubCfg {
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    precision: Option<usize>,
    fallback: f64,
}

fn decimals_of(step: f64) -> usize {
    let s = format!("{step}");
    match s.split_once('.') {
        Some((_, frac)) => frac.trim_end_matches('0').len(),
        None => 0,
    }
}

fn format_value(value: f64, precision: usize) -> String {
    format!("{value:.precision$}")
}

fn round_to_step(value: f64, step: f64) -> f64 {
    if step <= 0.0 || !step.is_finite() {
        return value;
    }
    (value / step).round() * step
}

/// Numeric input with increment / decrement steppers bound to a [`TextEdit`].
///
/// ```ignore
/// NumberInput::new(&s.quantity)
///     .label("Quantity")
///     .min(1.0)
///     .max(99.0)
///     .step(1.0)
///     .on_edit(|s: &mut App| &mut s.quantity)
///     .on_value(|s: &mut App, value, _: &mut Tx| s.total = value * s.price)
///     .build(&theme)
/// ```
pub struct NumberInput<'a> {
    edit: &'a TextEdit,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: String,
    size: ControlSize,
    width: Option<f32>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    precision: Option<usize>,
    value: Option<f64>,
    leading: Option<El>,
    trailing: Option<El>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    style: Option<TextStyle>,
    key: Option<String>,
    edits: EditActs,
    set_text: Option<Rc<dyn Fn(String) -> TxHandler>>,
    on_value: Option<Rc<dyn Fn(f64) -> TxHandler>>,
    scrub: bool,
    scrub_cfg: Rc<RefCell<ScrubCfg>>,
    scrub_act: Option<DragHandler>,
    value_listeners: Option<Rc<dyn Any>>,
}

impl<'a> NumberInput<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            label: None,
            description: None,
            error: None,
            placeholder: String::new(),
            size: ControlSize::Regular,
            width: None,
            min: None,
            max: None,
            step: 1.0,
            precision: None,
            value: None,
            leading: None,
            trailing: None,
            invalid: false,
            disabled: false,
            read_only: false,
            required: false,
            style: None,
            key: None,
            edits: EditActs::new(),
            set_text: None,
            on_value: None,
            scrub: false,
            scrub_cfg: Rc::new(RefCell::new(ScrubCfg { min: None, max: None, step: 1.0, precision: None, fallback: 0.0 })),
            scrub_act: None,
            value_listeners: None,
        }
    }

    /// Accessible name of the editor.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Validation message; also marks the field invalid if non-empty.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        if !error.is_empty() {
            self.invalid = true;
        }
        self.error = Some(error);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Fixed width in points; unset or `None` fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Smallest allowed value.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self.scrub_cfg.borrow_mut().min = Some(min);
        self
    }

    /// Largest allowed value.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self.scrub_cfg.borrow_mut().max = Some(max);
        self
    }

    /// Stepper increment (default 1.0).
    pub fn step(mut self, step: f64) -> Self {
        self.step = if step > 0.0 && step.is_finite() { step } else { 1.0 };
        self.scrub_cfg.borrow_mut().step = self.step;
        self
    }

    /// Decimal places used when formatting a stepped value; defaults to the step's precision.
    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = Some(precision);
        self.scrub_cfg.borrow_mut().precision = Some(precision);
        self
    }

    /// Fallback value used when the text does not parse as a number.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self.scrub_cfg.borrow_mut().fallback = value;
        self
    }

    /// Dragging the stepper vertically changes the value (drag up to increase, down to decrease).
    /// Requires [`NumberInput::on_edit`].
    pub fn scrub(mut self, scrub: bool) -> Self {
        self.scrub = scrub;
        self
    }

    /// Leading accessory element (e.g. a currency symbol).
    pub fn leading(mut self, leading: El) -> Self {
        self.leading = Some(leading);
        self
    }

    /// Trailing accessory element placed before the steppers.
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Binds the editor to a `TextEdit` in application state. Required for the steppers to work.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = f.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let set_f = f.clone();
        self.set_text = Some(Rc::new(move |value: String| {
            let f = set_f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                f(s).replace_text(value.clone());
                tx.instant();
            })
        }));

        // Drag-to-scrub: the gesture is created here because it needs the concrete state type `S`.
        let listeners: ListenerList<S> = match &self.value_listeners {
            Some(slot) => slot.downcast_ref::<ListenerList<S>>().cloned().unwrap_or_else(|| Rc::new(RefCell::new(Vec::new()))),
            None => Rc::new(RefCell::new(Vec::new())),
        };
        self.value_listeners = Some(listeners.clone());
        let cfg = self.scrub_cfg.clone();
        let scrub_f = f.clone();
        self.scrub_act = Some(DragHandler::new(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
            let cfg = *cfg.borrow();
            let precision = cfg.precision.unwrap_or_else(|| decimals_of(cfg.step));
            let clamp = |mut v: f64| {
                if let Some(min) = cfg.min {
                    v = v.max(min);
                }
                if let Some(max) = cfg.max {
                    v = v.min(max);
                }
                v
            };
            match d.phase {
                Phase::Down => {
                    let start = scrub_f(s).text.trim().parse::<f64>().ok().unwrap_or(cfg.fallback);
                    d.data_rect[0] = start as f32;
                    d.data_rect[1] = f32::NAN;
                }
                Phase::Move => {
                    let steps = (-(d.dy as f64) / 6.0).round();
                    let next = clamp(round_to_step(clamp(d.data_rect[0] as f64 + steps * cfg.step), cfg.step));
                    let last = d.data_rect[1] as f64;
                    if last.is_finite() && (next - last).abs() < 1e-9 {
                        return;
                    }
                    d.data_rect[1] = next as f32;
                    scrub_f(s).replace_text(format_value(next, precision));
                    for listener in listeners.borrow().iter() {
                        listener(s, next, tx);
                    }
                    tx.instant();
                }
                Phase::Up => {}
            }
        }));
        self
    }

    /// Called with the new numeric value when a stepper is pressed or the value is scrubbed.
    pub fn on_value<S: 'static>(mut self, f: impl Fn(&mut S, f64, &mut Tx) + 'static) -> Self {
        let f: Rc<dyn Fn(&mut S, f64, &mut Tx)> = Rc::new(f);
        if self.value_listeners.is_none() {
            self.value_listeners = Some(Rc::new(RefCell::new(Vec::<ValueListener<S>>::new())));
        }
        if let Some(slot) = &self.value_listeners
            && let Some(list) = slot.downcast_ref::<ListenerList<S>>() {
                list.borrow_mut().push(f.clone());
            }
        self.on_value = Some(Rc::new(move |value: f64| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value, tx))
        }));
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let height = t.field_height(self.size);
        let radius = t.control_radius(self.size);
        let px = t.field_padding_x(self.size);
        let style = self.style.unwrap_or(match self.size {
            ControlSize::Mini | ControlSize::Small => t.typography.small,
            _ => t.typography.ui,
        });
        let precision = self.precision.unwrap_or_else(|| decimals_of(self.step));
        let lit = self.invalid && !self.disabled;
        let ink = if self.disabled { c.text_disabled } else if lit { c.danger.fg } else { c.text };
        let hint = if lit { c.danger.fg } else { c.text_subtle };

        let raw = text_input(self.edit, style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(ink)
            .placeholder(self.placeholder.clone(), hint)
            .caret(ink, c.selection);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(self.placeholder.clone())
            .description_opt(self.description.clone())
            .error_opt(self.error.clone())
            .invalid(self.invalid)
            .read_only(self.read_only)
            .required_opt(self.required.then_some(true))
            .disabled(self.disabled)
            .with_edits(self.edits)
            .build();

        let parsed = self.edit.text.trim().parse::<f64>().ok();
        let current = parsed.or(self.value).unwrap_or(0.0);
        let clamp = |v: f64| -> f64 {
            let mut v = v;
            if let Some(min) = self.min {
                v = v.max(min);
            }
            if let Some(max) = self.max {
                v = v.min(max);
            }
            v
        };
        let root_key = self.key.clone().unwrap_or_else(|| "number".to_owned());
        let interactive = !self.disabled && !self.read_only && self.set_text.is_some();
        let at_min = self.min.is_some_and(|min| current <= min + 1e-9);
        let at_max = self.max.is_some_and(|max| current >= max - 1e-9);

        let stepper = |delta: f64, enabled: bool, up: bool, suffix: &str| -> El {
            let mut handlers: Vec<TxHandler> = Vec::new();
            if enabled {
                let next = clamp(round_to_step(current + delta, self.step));
                if let Some(set_text) = &self.set_text {
                    handlers.push(set_text(format_value(next, precision)));
                }
                if let Some(on_value) = &self.on_value {
                    handlers.push(on_value(next));
                }
            }
            let tint = if enabled { c.text_muted } else { c.text_disabled };
            let icon_static: &'static Icon = if up { &rune_icons::CHEVRON_UP } else { &rune_icons::CHEVRON_DOWN };
            let button = row()
                .key(format!("{root_key}-{suffix}"))
                .role("button")
                .label(if up { t.labels.increase.clone() } else { t.labels.decrease.clone() })
                .size(18.0, ((height - 4.0) * 0.5).max(8.0))
                .center()
                .radius(t.radius.xs)
                .child(glyph(icon_static, 11.0, tint));
            let mut button = if enabled { button.hover_fill(c.surface_hover).press_fill(c.surface_active) } else { button };
            if enabled {
                button = button.focusable(true).press_on_return();
                for handler in handlers {
                    // `on_press` replaces, so chain each handler (set text, then notify) in order.
                    button = button.chain_on_press(handler);
                }
            } else {
                button = button.focusable(false).disabled(true);
            }
            button
        };
        let inc = stepper(self.step, interactive && !at_max, true, "inc");
        let dec = stepper(-self.step, interactive && !at_min, false, "dec");
        let mut steppers = col().key("steppers").gap(1.0).child(inc).child(dec);
        if self.scrub && !self.disabled && !self.read_only
            && let Some(drag) = self.scrub_act {
                steppers = steppers.on_drag_handler(drag).claims_drag_axis(false).touch_drag_axis(false);
            }

        let mut value_row = row().key("value").grow(1.0).min_w(0.0).items_center().gap(icon_gap(self.size));
        let has_leading = self.leading.is_some();
        if let Some(leading) = self.leading {
            value_row = value_row.child(el().pl(px).center_y().child(leading));
        }
        let pad_left = if has_leading { 0.0 } else { px };
        value_row = value_row.child(el().pl(pad_left).grow(1.0).min_w(0.0).child(field));

        let ring_color = if lit { c.danger.fg } else { c.border_focus };
        let mut box_el = TextField::textbox_container(row())
            .key("field")
            .h(height)
            .pr(4.0)
            .gap(2.0)
            .items_center()
            .radius(radius)
            .fill(t.colors.surface)
            .border(1.0, if lit { c.danger.solid } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, ring_color);
        if !self.disabled && !lit {
            box_el = box_el.hover_border(c.border_strong);
        }
        box_el = crate::style::hover_motion(box_el);
        box_el = box_el.child(value_row);
        if let Some(trailing) = self.trailing {
            box_el = box_el.child(trailing);
        }
        box_el = box_el.child(steppers);

        let mut root = col().key("number-input").w_full().gap(0.0);
        match self.width {
            Some(w) => root = root.w(w),
            None => root = root.w_full(),
        }
        root = root.child(box_el);
        if let Some(error) = self.error.as_ref().filter(|e| !e.is_empty()) {
            root = root.child(
                text(error.clone())
                    .key("error")
                    .font(t.typography.small)
                    .color(if self.disabled { c.text_disabled } else { c.danger.fg })
                    .wrap()
                    .w_full()
                    .pt(4.0)
                    .live_region(rune::LiveRegion::Assertive),
            );
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        root.key(root_key)
    }
}
