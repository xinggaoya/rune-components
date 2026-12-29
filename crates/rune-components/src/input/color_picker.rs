//! Colour picker: saturation/value area, hue and alpha sliders, hex input and presets.

use std::any::Any;
use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{Color, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{EditActs, TextField};
use rune_tokens::{Radius, Theme};

use crate::style::fill_template;

/// Converts HSV (hue `0..360`, saturation/value `0..1`) plus alpha to an sRGB [`Color`].
pub fn hsv_to_color(hue: f32, sat: f32, val: f32, alpha: f32) -> Color {
    let h = hue.rem_euclid(360.0) / 60.0;
    let s = sat.clamp(0.0, 1.0);
    let v = val.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::srgba_u8(ch(r + m), ch(g + m), ch(b + m), ch(alpha))
}

/// Converts a [`Color`] to `(hue 0..360, saturation 0..1, value 0..1, alpha 0..1)` in sRGB.
pub fn color_to_hsv(color: Color) -> (f32, f32, f32, f32) {
    let hex = color.hex();
    let p = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map(|v| v as f32 / 255.0).unwrap_or(0.0);
    let (r, g, b, a) = (p(1), p(3), p(5), p(7));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        60.0 * (((g - b) / delta) % 6.0)
    } else if (max - g).abs() < 1e-6 {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let hue = if hue < 0.0 { hue + 360.0 } else { hue };
    let sat = if max <= 1e-6 { 0.0 } else { delta / max };
    (hue, sat, max, a)
}

/// Formats a colour as `#rrggbb` (or `#rrggbbaa` when translucent).
pub fn color_hex(color: Color) -> String {
    let hex = color.hex();
    if hex.ends_with("ff") {
        hex[..7].to_owned()
    } else {
        hex
    }
}

/// Application-owned state of a [`ColorPicker`]: HSV channels plus the hex draft editor.
#[derive(Clone, Debug)]
pub struct ColorPickerState {
    pub hue: f32,
    pub sat: f32,
    pub val: f32,
    pub alpha: f32,
    pub hex: TextEdit,
}

impl ColorPickerState {
    pub fn new(color: Color) -> Self {
        let (hue, sat, val, alpha) = color_to_hsv(color);
        Self { hue, sat, val, alpha, hex: TextEdit::new(color_hex(color)) }
    }

    /// The current colour.
    pub fn color(&self) -> Color {
        hsv_to_color(self.hue, self.sat, self.val, self.alpha)
    }

    /// Sets the colour from HSV channels and refreshes the hex draft.
    pub fn set_hsv(&mut self, hue: f32, sat: f32, val: f32) {
        self.hue = hue.rem_euclid(360.0);
        self.sat = sat.clamp(0.0, 1.0);
        self.val = val.clamp(0.0, 1.0);
        let hex = color_hex(self.color());
        if self.hex.text != hex {
            self.hex = TextEdit::new(hex);
        }
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        self.alpha = alpha.clamp(0.0, 1.0);
        let hex = color_hex(self.color());
        if self.hex.text != hex {
            self.hex = TextEdit::new(hex);
        }
    }

    pub fn set_color(&mut self, color: Color) {
        let (hue, sat, val, alpha) = color_to_hsv(color);
        self.hue = hue;
        self.sat = sat;
        self.val = val;
        self.alpha = alpha;
        let hex = color_hex(color);
        if self.hex.text != hex {
            self.hex = TextEdit::new(hex);
        }
    }

    pub fn hex_text(&self) -> String {
        color_hex(self.color())
    }
}

type SetHsv = Rc<dyn Fn(f32, f32, f32) -> TxHandler>;
type SetF32 = Rc<dyn Fn(f32) -> TxHandler>;
type SetColor = Rc<dyn Fn(Color) -> TxHandler>;
type NotifyAny = Rc<dyn Any>;

struct Actions {
    set_hsv: SetHsv,
    set_hue: SetF32,
    set_alpha: SetF32,
    set_color: SetColor,
    edit_hex: Rc<dyn Fn() -> EditActs>,
}

/// Interactive colour picker with a saturation/value area, hue slider, optional alpha slider,
/// hex input and preset swatches.
///
/// ```ignore
/// ColorPicker::new("brand", &s.picker)
///     .label("Brand colour")
///     .presets([Color::WHITE, Color::BLACK, theme.colors.accent])
///     .show_alpha(true)
///     .on_state(|s: &mut App| &mut s.picker)
///     .on_change(|s: &mut App, color, _: &mut Tx| s.accent = color)
///     .build(&theme)
/// ```
pub struct ColorPicker<'a> {
    key: String,
    state: &'a ColorPickerState,
    label: Option<String>,
    presets: Vec<Color>,
    show_input: bool,
    show_alpha: bool,
    disabled: bool,
    width: Option<f32>,
    actions: Option<Actions>,
    on_change: Option<SetColor>,
    notify_slot: Rc<RefCell<Option<NotifyAny>>>,
}

impl<'a> ColorPicker<'a> {
    pub fn new(key: impl Into<String>, state: &'a ColorPickerState) -> Self {
        Self {
            key: key.into(),
            state,
            label: None,
            presets: Vec::new(),
            show_input: true,
            show_alpha: false,
            disabled: false,
            width: None,
            actions: None,
            on_change: None,
            notify_slot: Rc::new(RefCell::new(None)),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Preset swatches shown under the sliders.
    pub fn presets(mut self, presets: impl IntoIterator<Item = Color>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    /// Shows the hex input (default `true`).
    pub fn show_input(mut self, show: bool) -> Self {
        self.show_input = show;
        self
    }

    /// Shows the alpha slider (default `false`).
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fixed width in points; unset fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Binds the [`ColorPickerState`] in application state; pointer gestures and the hex input
    /// mutate it directly.
    pub fn on_state<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut ColorPickerState + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut ColorPickerState> = Rc::new(f);
        let a = f.clone();
        let set_hsv: SetHsv = Rc::new(move |h, s, v| {
            let a = a.clone();
            TxHandler::new(move |st: &mut S, tx: &mut Tx| {
                a(st).set_hsv(h, s, v);
                tx.instant();
            })
        });
        let b = f.clone();
        let set_hue: SetF32 = Rc::new(move |h| {
            let b = b.clone();
            TxHandler::new(move |st: &mut S, tx: &mut Tx| {
                let state = b(st);
                let (s, v) = (state.sat, state.val);
                state.set_hsv(h, s, v);
                tx.instant();
            })
        });
        let c = f.clone();
        let set_alpha: SetF32 = Rc::new(move |al| {
            let c = c.clone();
            TxHandler::new(move |st: &mut S, tx: &mut Tx| {
                c(st).set_alpha(al);
                tx.instant();
            })
        });
        let d = f.clone();
        let set_color: SetColor = Rc::new(move |color: Color| {
            let d = d.clone();
            TxHandler::new(move |st: &mut S, tx: &mut Tx| {
                d(st).set_color(color);
                tx.instant();
            })
        });
        let e = f.clone();
        let notify_slot = self.notify_slot.clone();
        let edit_hex = Rc::new(move || {
            let mut edits = EditActs::new();
            let e = e.clone();
            edits.edit(move |st: &mut S| &mut e(st).hex);
            let e2 = f.clone();
            let notify_slot = notify_slot.clone();
            edits.change(move |st: &mut S, tx: &mut Tx| {
                let text = e2(st).hex.text.clone();
                if let Some(color) = rune::hex(text.trim()) {
                    let (h, s, v, a) = color_to_hsv(color);
                    let state = e2(st);
                    state.hue = h;
                    state.sat = s;
                    state.val = v;
                    state.alpha = a;
                    let notify = notify_slot
                        .borrow()
                        .as_ref()
                        .and_then(|slot| slot.downcast_ref::<Rc<dyn Fn(&mut S, Color, &mut Tx)>>().cloned());
                    if let Some(notify) = notify {
                        notify(st, color, tx);
                    }
                    tx.instant();
                }
            });
            edits
        });
        self.actions = Some(Actions { set_hsv, set_hue, set_alpha, set_color, edit_hex });
        self
    }

    /// Called with the new colour after every pointer or keyboard change.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Color, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let typed: Rc<dyn Fn(&mut S, Color, &mut Tx)> = Rc::new(move |s: &mut S, color: Color, tx: &mut Tx| f(s, color, tx));
        *self.notify_slot.borrow_mut() = Some(Rc::new(typed.clone()) as NotifyAny);
        self.on_change = Some(Rc::new(move |color: Color| {
            let f = typed.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, color, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let state = self.state;
        let color = state.color();
        let hue_color = hsv_to_color(state.hue, 1.0, 1.0, 1.0);
        let actions = self.actions.as_ref();
        let disabled = self.disabled;
        let interactive = actions.is_some() && !disabled;
        let notify = self.on_change.clone();
        let name = self.label.clone().unwrap_or_else(|| self.key.clone());

        let mut root = col().key(format!("{}-color-picker", self.key)).gap(10.0);
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        if let Some(label) = &self.label {
            root = root.child(text(label.clone()).font(t.typography.small_strong).color(c.text));
        }

        // ---- saturation / value area ----
        let mut sv = el()
            .key(format!("{}-sv", self.key))
            .w_full()
            .h(140.0)
            .radius(t.radius.md)
            .clip_rounded(t.radius.md)
            .fill(hue_color)
            .role("slider")
            .label(fill_template(&t.labels.saturation_brightness, &[("{name}", &name)]))
            .a11y_value(color_hex(color))
            .child(
                el()
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .linear_gradient(FRAC_PI_2, [(0.0, Color::WHITE), (1.0, Color::WHITE.alpha(0.0))]),
            )
            .child(
                el()
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .linear_gradient(0.0, [(0.0, Color::BLACK), (1.0, Color::BLACK.alpha(0.0))]),
            )
            .child(
                el()
                    .absolute_frac(state.sat, 1.0 - state.val)
                    .size(14.0, 14.0)
                    .offset(-7.0, -7.0)
                    .radius(Radius::FULL)
                    .fill(Color::WHITE)
                    .border(2.0, Color::BLACK.alpha(0.35))
                    .box_shadow(rune::Shadow { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Color::BLACK.alpha(0.35), inset: false })
                    .a11y_hidden(),
            );
        if interactive {
            let set_hsv = actions.map(|a| a.set_hsv.clone());
            let hue = state.hue;
            let alpha = state.alpha;
            let notify_sv = notify.clone();
            let key_set = set_hsv.clone();
            let key_notify = notify_sv.clone();
            let drag = DragHandler::from_erased(move |mut st: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                if d.phase == Phase::Up {
                    return;
                }
                let sat = (d.x / d.w.max(1.0)).clamp(0.0, 1.0);
                let val = 1.0 - (d.y / d.h.max(1.0)).clamp(0.0, 1.0);
                if let Some(set_hsv) = &set_hsv {
                    set_hsv(hue, sat, val).call(st.reborrow(), tx);
                }
                if let Some(notify) = &notify_sv {
                    notify(hsv_to_color(hue, sat, val, alpha)).call(st, tx);
                }
            });
            let (k_sat, k_val) = (state.sat, state.val);
            let key_handler = KeyHandler::from_erased(move |mut st: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| -> bool {
                let step = 0.05;
                let (mut sat, mut val) = (k_sat, k_val);
                match ev.key {
                    Key::Left => sat = (sat - step).max(0.0),
                    Key::Right => sat = (sat + step).min(1.0),
                    Key::Down => val = (val - step).max(0.0),
                    Key::Up => val = (val + step).min(1.0),
                    Key::Home => {
                        sat = 0.0;
                        val = 1.0;
                    }
                    Key::End => {
                        sat = 1.0;
                        val = 0.0;
                    }
                    _ => return false,
                }
                if let Some(set_hsv) = &key_set {
                    set_hsv(hue, sat, val).call(st.reborrow(), tx);
                }
                if let Some(notify) = &key_notify {
                    notify(hsv_to_color(hue, sat, val, alpha)).call(st, tx);
                }
                true
            });
            sv = sv
                .on_drag_handler(drag)
                .on_key_handler(key_handler)
                .focusable(true)
                .press_on_return()
                .press_scale(0.99);
            sv = t.focus(sv);
        } else if disabled {
            sv = sv.opacity(0.6);
        }
        root = root.child(sv);

        // ---- hue slider ----
        let hue_stops = [
            (0.0, Color::srgb(0xff0000)),
            (1.0 / 6.0, Color::srgb(0xffff00)),
            (2.0 / 6.0, Color::srgb(0x00ff00)),
            (3.0 / 6.0, Color::srgb(0x00ffff)),
            (4.0 / 6.0, Color::srgb(0x0000ff)),
            (5.0 / 6.0, Color::srgb(0xff00ff)),
            (1.0, Color::srgb(0xff0000)),
        ];
        let mut hue = el()
            .key(format!("{}-hue", self.key))
            .w_full()
            .h(12.0)
            .radius(Radius::FULL)
            .linear_gradient(FRAC_PI_2, hue_stops)
            .role("slider")
            .label(fill_template(&t.labels.hue, &[("{name}", &name)]))
            .a11y_value(format!("{}°", state.hue.round()))
            .child(
                el()
                    .absolute_frac(state.hue / 360.0, 0.5)
                    .size(14.0, 14.0)
                    .offset(-7.0, -7.0)
                    .radius(Radius::FULL)
                    .fill(Color::WHITE)
                    .border(2.0, Color::BLACK.alpha(0.35))
                    .box_shadow(rune::Shadow { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Color::BLACK.alpha(0.35), inset: false })
                    .a11y_hidden(),
            );
        if interactive {
            let set_hue = actions.map(|a| a.set_hue.clone());
            let sat = state.sat;
            let val = state.val;
            let alpha = state.alpha;
            let notify_hue = notify.clone();
            let key_set = set_hue.clone();
            let key_notify = notify_hue.clone();
            let drag = DragHandler::from_erased(move |mut st: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                if d.phase == Phase::Up {
                    return;
                }
                let next = (d.x / d.w.max(1.0)).clamp(0.0, 1.0) * 360.0;
                if let Some(set_hue) = &set_hue {
                    set_hue(next).call(st.reborrow(), tx);
                }
                if let Some(notify) = &notify_hue {
                    notify(hsv_to_color(next, sat, val, alpha)).call(st, tx);
                }
            });
            let k_hue = state.hue;
            let key_handler = KeyHandler::from_erased(move |mut st: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| -> bool {
                let next = match ev.key {
                    Key::Left | Key::Down => (k_hue - 5.0).rem_euclid(360.0),
                    Key::Right | Key::Up => (k_hue + 5.0).rem_euclid(360.0),
                    Key::Home => 0.0,
                    Key::End => 359.0,
                    _ => return false,
                };
                if let Some(set_hue) = &key_set {
                    set_hue(next).call(st.reborrow(), tx);
                }
                if let Some(notify) = &key_notify {
                    notify(hsv_to_color(next, sat, val, alpha)).call(st, tx);
                }
                true
            });
            hue = t.focus(hue.on_drag_handler(drag).on_key_handler(key_handler).focusable(true).press_on_return());
        }
        root = root.child(hue);

        // ---- alpha slider ----
        if self.show_alpha {
            let opaque = Color { a: 1.0, ..color };
            let mut alpha_bar = el()
                .key(format!("{}-alpha", self.key))
                .w_full()
                .h(12.0)
                .radius(Radius::FULL)
                .fill(c.surface_sunken)
                .linear_gradient(FRAC_PI_2, [(0.0, opaque.alpha(0.0)), (1.0, opaque)])
                .role("slider")
                .label(fill_template(&t.labels.opacity, &[("{name}", &name)]))
                .a11y_value(format!("{}%", (state.alpha * 100.0).round()))
                .child(
                    el()
                        .absolute_frac(state.alpha, 0.5)
                        .size(14.0, 14.0)
                        .offset(-7.0, -7.0)
                        .radius(Radius::FULL)
                        .fill(Color::WHITE)
                        .border(2.0, Color::BLACK.alpha(0.35))
                        .box_shadow(rune::Shadow { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Color::BLACK.alpha(0.35), inset: false })
                        .a11y_hidden(),
                );
            if interactive {
                let set_alpha = actions.map(|a| a.set_alpha.clone());
                let (h, s, v) = (state.hue, state.sat, state.val);
                let notify_alpha = notify.clone();
                let key_set = set_alpha.clone();
                let key_notify = notify_alpha.clone();
                let drag = DragHandler::from_erased(move |mut st: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                    if d.phase == Phase::Up {
                        return;
                    }
                    let a = (d.x / d.w.max(1.0)).clamp(0.0, 1.0);
                    if let Some(set_alpha) = &set_alpha {
                        set_alpha(a).call(st.reborrow(), tx);
                    }
                    if let Some(notify) = &notify_alpha {
                        notify(hsv_to_color(h, s, v, a)).call(st, tx);
                    }
                });
                let k_alpha = state.alpha;
                let key_handler = KeyHandler::from_erased(move |mut st: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| -> bool {
                    let next = match ev.key {
                        Key::Left | Key::Down => (k_alpha - 0.05).max(0.0),
                        Key::Right | Key::Up => (k_alpha + 0.05).min(1.0),
                        Key::Home => 0.0,
                        Key::End => 1.0,
                        _ => return false,
                    };
                    if let Some(set_alpha) = &key_set {
                        set_alpha(next).call(st.reborrow(), tx);
                    }
                    if let Some(notify) = &key_notify {
                        notify(hsv_to_color(h, s, v, next)).call(st, tx);
                    }
                    true
                });
                alpha_bar = t
                    .focus(alpha_bar.on_drag_handler(drag).on_key_handler(key_handler).focusable(true).press_on_return());
            }
            root = root.child(alpha_bar);
        }

        // ---- hex input + swatch ----
        if self.show_input {
            let mut hex_row = row().key(format!("{}-hex-row", self.key)).w_full().gap(8.0).items_center();
            hex_row = hex_row.child(
                el()
                    .size(28.0, 28.0)
                    .radius(t.radius.sm)
                    .fill(color)
                    .border(1.0, c.border_strong)
                    .a11y_hidden(),
            );
            let placeholder = "#5b53e8".to_owned();
            let raw = text_input(&state.hex, t.typography.ui)
                .key("input")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .color(if disabled { c.text_disabled } else { c.text })
                .placeholder(placeholder.clone(), c.text_subtle)
                .caret(c.text, c.selection);
            let mut tf = TextField::wrap(raw)
                .single_line()
                .label_opt(Some(format!("Hex colour, {name}")))
                .placeholder_text(placeholder)
                .disabled(disabled || actions.is_none());
            if let Some(actions) = actions {
                tf = tf.with_edits((actions.edit_hex)());
            }
            hex_row = hex_row.child(
                row()
                    .key(format!("{}-hex", self.key))
                    .h(t.field_height(rune_tokens::ControlSize::Regular))
                    .px(8.0)
                    .items_center()
                    .radius(t.radius.md)
                    .fill(c.surface)
                    .border(1.0, c.border)
                    .focus_within_ring(1.0, -1.0, c.border_focus)
                    .hover_border(c.border_strong)
                    .grow(1.0)
                    .child(tf.build()),
            );
            root = root.child(hex_row);
        }

        // ---- presets ----
        if !self.presets.is_empty() {
            let mut presets = row().key(format!("{}-presets", self.key)).gap(6.0).items_center().flex_wrap();
            for (index, preset) in self.presets.iter().enumerate() {
                let selected = (preset.r - color.r).abs() < 0.01 && (preset.g - color.g).abs() < 0.01 && (preset.b - color.b).abs() < 0.01;
                let mut swatch = el()
                    .key(format!("{}-preset-{index}", self.key))
                    .role("button")
                    .label(fill_template(&t.labels.preset_colour, &[("{value}", &color_hex(*preset))]))
                    .a11y_selected(selected)
                    .size(22.0, 22.0)
                    .radius(t.radius.sm)
                    .fill(*preset)
                    .border(if selected { 2.0 } else { 1.0 }, if selected { c.text } else { c.border_strong });
                if interactive {
                    let set_color = actions.map(|a| a.set_color.clone());
                    let notify_preset = notify.clone();
                    let preset = *preset;
                    let key_set = set_color.clone();
                    let key_notify = notify_preset.clone();
                    let drag = DragHandler::from_erased(move |mut st: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                        if d.phase != Phase::Down {
                            return;
                        }
                        if let Some(set_color) = &set_color {
                            set_color(preset).call(st.reborrow(), tx);
                        }
                        if let Some(notify) = &notify_preset {
                            notify(preset).call(st, tx);
                        }
                    });
                    let key_handler = KeyHandler::from_erased(move |mut st: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| -> bool {
                        let activate = matches!(ev.key, Key::Enter) || matches!(&ev.key, Key::Text(text) if text == " ");
                        if !activate {
                            return false;
                        }
                        if let Some(set_color) = &key_set {
                            set_color(preset).call(st.reborrow(), tx);
                        }
                        if let Some(notify) = &key_notify {
                            notify(preset).call(st, tx);
                        }
                        true
                    });
                    swatch = swatch
                        .on_drag_handler(drag)
                        .on_key_handler(key_handler)
                        .focusable(true)
                        .focus_group_item(false)
                        .hover_scale(1.08)
                        .press_scale(0.94);
                    swatch = t.focus(swatch);
                }
                presets = presets.child(swatch);
            }
            root = root.child(presets);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trips() {
        assert_eq!(color_hex(hsv_to_color(0.0, 1.0, 1.0, 1.0)), "#ff0000");
        let green = hsv_to_color(120.0, 1.0, 1.0, 0.5);
        assert_eq!(green.hex(), "#00ff0080");
        let source = Color::srgba_u8(51, 102, 204, 191);
        let (h, s, v, a) = color_to_hsv(source);
        let back = hsv_to_color(h, s, v, a);
        assert_eq!(color_hex(back), color_hex(source));
        assert!((a - 191.0 / 255.0).abs() < 0.01);
        assert_eq!(color_hex(Color::srgb(0x5b53e8)), "#5b53e8");
    }
}
