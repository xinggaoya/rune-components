//! Single-select segmented control and multi-select toggle group.

use std::rc::Rc;

use rune::{Color, El, Tx, row, text};
use rune_headless::{Acts, Toggle as HeadlessToggle};
use rune_tokens::{ControlSize, ElevationLevel, Theme};

use crate::style::hover_motion;

/// Single-choice segmented control (a recessed track with a raised active segment).
///
/// ```ignore
/// SegmentedControl::new(["All", "Active", "Done"], Some(state.filter))
///     .label("Filter tasks")
///     .on_pick(|s: &mut App, index, _: &mut Tx| s.filter = index)
///     .build(&theme)
/// ```
pub struct SegmentedControl {
    label: Option<String>,
    options: Vec<String>,
    selected: Option<usize>,
    width: Option<Option<f32>>,
    size: ControlSize,
    disabled: bool,
    key: Option<String>,
    pick: Option<Rc<dyn Fn(usize, &mut Acts)>>,
}

impl SegmentedControl {
    pub fn new(options: impl IntoIterator<Item = impl Into<String>>, selected: Option<usize>) -> Self {
        Self {
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            selected,
            width: None,
            size: ControlSize::Regular,
            disabled: false,
            key: None,
            pick: None,
        }
    }

    /// Accessible name of the group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Fixed width in points, or `None` to fill the parent. Unset sizes to the content.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = Some(width);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Called with the index of the picked segment.
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |index, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, index, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let height = t.button_height(self.size);
        let radius = t.control_radius(self.size);
        let font = t.control_font(self.size);
        let stretch = !self.width.is_none();

        let mut track = row()
            .key("track")
            .h(height)
            .padding(2.0)
            .gap(2.0)
            .items_center()
            .radius(radius)
            .fill(c.surface_sunken)
            .border(1.0, c.border_subtle);

        let key_prefix = self.key.clone();
        for (i, option) in self.options.iter().enumerate() {
            let selected = self.selected == Some(i);
            let selected_fill = if t.dark { c.surface_active } else { c.surface_raised };
            let item_key = match &key_prefix {
                Some(key) => format!("{key}-segment-{i}"),
                None => format!("segment-{i}"),
            };
            let mut segment = row()
                .key(item_key)
                .h(height - 4.0)
                .px(if stretch { 6.0 } else { 12.0 })
                .center()
                .radius((radius - 2.0).max(2.0))
                .fill(if selected { selected_fill } else { Color::TRANSPARENT });
            if selected {
                segment = segment.border(1.0, c.border_subtle);
                segment = t.elevate(segment, ElevationLevel::Raised);
            } else if !self.disabled {
                segment = segment.hover_fill(c.surface_hover).press_fill(c.surface_active);
            }
            if stretch {
                segment = segment.grow(1.0);
            }
            let color = if self.disabled {
                c.text_disabled
            } else if selected {
                c.text
            } else {
                c.text_muted
            };
            segment = segment.child(text(option.clone()).font(font).color(color).truncate());
            let segment = hover_motion(segment);

            let mut acts = Acts::new();
            if let Some(pick) = &self.pick {
                pick(i, &mut acts);
            }
            let mut item = HeadlessToggle::new(selected, segment)
                .label(option.clone())
                .disabled(self.disabled)
                .with_acts(acts)
                .build()
                .role("radio")
                .focus_selected(selected);
            item = t.focus(item);
            track = track.child(item);
        }

        let mut root = row().key("segmented").role("radiogroup").focus_group().focus_group_wrap(true).child(track);
        if let Some(label) = &self.label {
            root = root.label(label.clone());
        }
        match self.width {
            Some(Some(w)) => root = root.w(w),
            Some(None) => root = root.w_full(),
            None => {}
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

/// Multi-select group of toggle buttons.
///
/// ```ignore
/// ToggleGroup::new(["Bold", "Italic", "Underline"], &state.marks)
///     .label("Formatting")
///     .on_toggle(|s: &mut App, index, pressed, _: &mut Tx| s.marks[index] = pressed)
///     .build(&theme)
/// ```
pub struct ToggleGroup {
    label: Option<String>,
    options: Vec<String>,
    pressed: Vec<bool>,
    size: ControlSize,
    disabled: bool,
    key: Option<String>,
    toggle: Option<Rc<dyn Fn(usize, bool, &mut Acts)>>,
}

impl ToggleGroup {
    /// `pressed` holds one flag per option (missing entries count as `false`).
    pub fn new(options: impl IntoIterator<Item = impl Into<String>>, pressed: &[bool]) -> Self {
        Self {
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            pressed: pressed.to_vec(),
            size: ControlSize::Regular,
            disabled: false,
            key: None,
            toggle: None,
        }
    }

    /// Accessible name of the group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Called with the option index and the requested pressed state.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, usize, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.toggle = Some(Rc::new(move |index, pressed, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, index, pressed, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let height = t.button_height(self.size);
        let font = t.control_font(self.size);
        let radius = t.control_radius(self.size);
        let mut group = row().key("toggle-group").role("group").gap(4.0).items_center();
        for (i, option) in self.options.iter().enumerate() {
            let on = self.pressed.get(i).copied().unwrap_or(false);
            let mut visual = row()
                .key(format!("toggle-{i}"))
                .h(height)
                .px(t.button_padding_x(self.size))
                .center()
                .radius(radius)
                .fill(if on { c.accent_soft } else { Color::TRANSPARENT });
            if !self.disabled {
                visual = visual
                    .hover_fill(if on { c.accent_soft_hover } else { c.surface_hover })
                    .press_fill(if on { c.accent_soft } else { c.surface_active });
            }
            let mut visual = hover_motion(visual);
            let color = if self.disabled {
                c.text_disabled
            } else if on {
                c.text_accent
            } else {
                c.text
            };
            visual = visual.child(text(option.clone()).font(font).color(color));
            let mut acts = Acts::new();
            if let Some(toggle) = &self.toggle {
                toggle(i, !on, &mut acts);
            }
            let mut item = HeadlessToggle::new(on, visual)
                .label(option.clone())
                .disabled(self.disabled)
                .with_acts(acts)
                .build();
            item = t.focus(item);
            group = group.child(item);
        }
        if let Some(label) = &self.label {
            group = group.label(label.clone());
        }
        if let Some(key) = self.key {
            group = group.key(key);
        }
        group
    }
}
