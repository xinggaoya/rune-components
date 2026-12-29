//! Star rating with optional half stars, clear-on-reclick and a value readout.

use std::rc::Rc;

use rune::{Color, DragHandler, El, GridTrack, Key, KeyHandler, Phase, StateAccess, Tx, TxHandler, el, row, text};
use rune_tokens::Theme;

use crate::style::glyph;

type ChangeFactory = Rc<dyn Fn(f32) -> TxHandler>;

/// Star rating control.
///
/// ```ignore
/// Rating::new("score", s.score, 5)
///     .allow_half(true)
///     .clearable(true)
///     .show_value()
///     .on_change(|s: &mut App, value, _: &mut Tx| s.score = value)
///     .build(&theme)
/// ```
pub struct Rating {
    key: String,
    value: f32,
    max: u32,
    size: f32,
    allow_half: bool,
    clearable: bool,
    read_only: bool,
    show_value: bool,
    disabled: bool,
    color: Option<Color>,
    value_text: Option<String>,
    on_change: Option<ChangeFactory>,
}

impl Rating {
    /// `max` is the number of stars (clamped to 1..=10); `value` is clamped to `0..=max`.
    pub fn new(key: impl Into<String>, value: f32, max: u32) -> Self {
        let max = max.clamp(1, 10);
        Self {
            key: key.into(),
            value: if value.is_finite() { value.clamp(0.0, max as f32) } else { 0.0 },
            max,
            size: 20.0,
            allow_half: false,
            clearable: false,
            read_only: false,
            show_value: false,
            disabled: false,
            color: None,
            value_text: None,
            on_change: None,
        }
    }

    /// Star edge length in points (default 20).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(10.0);
        self
    }

    /// Allows half-star values: clicking the left half of a star selects `n - 0.5`.
    pub fn allow_half(mut self, allow: bool) -> Self {
        self.allow_half = allow;
        self
    }

    /// Pressing the current value again clears the rating to `0`.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Shows the value readout after the stars.
    pub fn show_value(mut self) -> Self {
        self.show_value = true;
        self
    }

    /// Human-readable value readout text (e.g. `"4.5 out of 5"`).
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// Displays a static rating without interaction.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fill colour of selected stars (defaults to `theme.colors.warning.solid`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Called with the new value when a star is pressed or changed by keyboard.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |value: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let fill = self.color.unwrap_or(c.warning.solid);
        let empty = if self.disabled { c.text_disabled } else { c.border_strong };
        let interactive = !self.read_only && !self.disabled;
        let value = self.value;
        let size = self.size;
        let glyph_size = (size * 0.86).max(10.0);

        let star_el = |index: u32| -> El {
            let threshold = index as f32;
            let filled = if value + 1e-6 >= threshold {
                Some(1.0)
            } else if self.allow_half && value + 1e-6 >= threshold - 0.5 && value > threshold - 1.0 {
                Some(0.5)
            } else {
                None
            };
            let outlined = glyph(&rune_icons::STAR, glyph_size, empty);
            let body = match filled {
                None => outlined,
                Some(1.0) => glyph(&rune_icons::STAR_FILLED, glyph_size, fill),
                Some(_) => el()
                    .size(size, size)
                    .grid_columns(&[GridTrack::fixed(size)])
                    .child(
                        el()
                            .grid_place(0, 1, 0, 1)
                            .center()
                            .a11y_hidden()
                            .child(glyph(&rune_icons::STAR, glyph_size, empty)),
                    )
                    .child(
                        el()
                            .grid_place(0, 1, 0, 1)
                            .w(size * 0.5)
                            .h(size)
                            .clip_x()
                            .child(glyph(&rune_icons::STAR_FILLED, glyph_size, fill)),
                    ),
            };
            let star_key = format!("{}-star-{}", self.key, index);
            let star_visual = el()
                .key(star_key)
                .role("radio")
                .label(format!("{index} {}", if index == 1 { &t.labels.star } else { &t.labels.stars }))
                .checked(filled == Some(1.0))
                .size(size, size)
                .center()
                .radius(t.radius.xs)
                .child(body);
            if !interactive {
                let star = star_visual.disabled(self.disabled);
                return star;
            }
            // Both halves map to values through the pointer's local X inside the star.
            let allow_half = self.allow_half;
            let clearable = self.clearable;
            let current = value;
            let max = self.max;
            let factory = self.on_change.clone();
            let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                if d.phase != Phase::Down {
                    return;
                }
                let next = if allow_half && d.x < d.w * 0.5 { threshold - 0.5 } else { threshold };
                let next = if clearable && (current - next).abs() < 1e-6 { 0.0 } else { next };
                if let Some(factory) = &factory {
                    factory(next).call(state, tx);
                }
            });
            let key_factory = self.on_change.clone();
            let key_handler = KeyHandler::from_erased(move |state: StateAccess<'_>, ev: &rune::KeyEvent, tx: &mut Tx| -> bool {
                let step = if allow_half { 0.5 } else { 1.0 };
                let next = match &ev.key {
                    Key::Left | Key::Down => Some((current - step).max(0.0)),
                    Key::Right | Key::Up => Some((current + step).min(max as f32)),
                    Key::Home => Some(0.0),
                    Key::End => Some(max as f32),
                    Key::Enter => {
                        let picked = if clearable && (current - threshold).abs() < 1e-6 { 0.0 } else { threshold };
                        Some(picked)
                    }
                    Key::Text(text) if text == " " => {
                        let picked = if clearable && (current - threshold).abs() < 1e-6 { 0.0 } else { threshold };
                        Some(picked)
                    }
                    _ => None,
                };
                let Some(next) = next else { return false };
                if let Some(factory) = &key_factory {
                    factory(next).call(state, tx);
                }
                true
            });
            let star = star_visual.focusable(true).hover_scale(1.08).press_scale(0.92);
            t.focus(star.on_drag_handler(drag).on_key_handler(key_handler))
        };

        let group_label = self
            .value_text
            .clone()
            .unwrap_or_else(|| format!("Rating, {} of {}", format_value(value), self.max));
        let mut group = row()
            .key(self.key.clone())
            .role("radiogroup")
            .label(group_label)
            .disabled(self.disabled)
            .items_center()
            .gap(2.0);
        for i in 1..=self.max {
            group = group.child(star_el(i));
        }
        if self.show_value {
            let label = self.value_text.clone().unwrap_or_else(|| format!("{} / {}", format_value(value), self.max));
            group = group.child(
                text(label)
                    .key(format!("{}-value", self.key))
                    .font(t.typography.small_strong)
                    .color(if self.disabled { c.text_disabled } else { c.text_muted })
                    .ml(6.0),
            );
        }
        group
    }
}

fn format_value(value: f32) -> String {
    if (value - value.round()).abs() < 1e-6 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    }
}

