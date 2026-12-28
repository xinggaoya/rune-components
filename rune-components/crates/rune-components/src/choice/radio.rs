//! Single-select radio group.

use std::rc::Rc;

use rune::{El, Orientation, Tx, col, el, row, text};
use rune_headless::{Acts, Toggle as HeadlessToggle};
use rune_tokens::{Radius, Theme};

/// One choice in a [`RadioGroup`].
#[derive(Clone, Debug)]
pub struct RadioOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub disabled: bool,
}

impl RadioOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), description: None, disabled: false }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl From<&str> for RadioOption {
    fn from(value: &str) -> Self {
        RadioOption::new(value, value)
    }
}

impl From<(&str, &str)> for RadioOption {
    fn from((value, label): (&str, &str)) -> Self {
        RadioOption::new(value, label)
    }
}

/// Radio group with description support, disabled options and roving arrow-key navigation.
///
/// ```ignore
/// RadioGroup::new([("free", "Free"), ("pro", "Pro")], Some(s.plan.as_str()))
///     .label("Plan")
///     .on_select(|s: &mut App, value, _: &mut Tx| s.plan = value.to_owned())
///     .build(&theme)
/// ```
pub struct RadioGroup {
    label: Option<String>,
    options: Vec<RadioOption>,
    selected: Option<String>,
    orientation: Orientation,
    disabled: bool,
    key: Option<String>,
    select: Option<Rc<dyn Fn(&str, &mut Acts)>>,
}

impl RadioGroup {
    pub fn new(
        options: impl IntoIterator<Item = impl Into<RadioOption>>,
        selected: Option<impl Into<String>>,
    ) -> Self {
        Self {
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            selected: selected.map(Into::into),
            orientation: Orientation::Vertical,
            disabled: false,
            key: None,
            select: None,
        }
    }

    /// Accessible name of the group; also drawn above the options.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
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

    /// Called with the value of the chosen option.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |value: &str, acts: &mut Acts| {
            let f = f.clone();
            let value = value.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &value, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let size = 18.0;
        let mut group = match self.orientation {
            Orientation::Horizontal => row().items_center().gap(16.0),
            Orientation::Vertical => col().items_start().gap(10.0),
        };
        group = group.key("radio-group").role("radiogroup").focus_group().focus_group_wrap(true);

        for option in self.options {
            let selected = self.selected.as_deref() == Some(option.value.as_str());
            let disabled = self.disabled || option.disabled;
            let mut circle = el()
                .size(size, size)
                .center()
                .radius(Radius::FULL)
                .fill(if selected { c.accent } else { c.surface })
                .border(1.5, if selected { c.accent } else if disabled { c.border_disabled } else { c.border_strong })
                .a11y_hidden();
            if selected {
                circle = circle.child(el().size(8.0, 8.0).radius(Radius::FULL).fill(rune::Color::WHITE).a11y_hidden());
            }
            let mut copy = col().gap(1.0).min_w(0.0);
            copy = copy.child(
                text(option.label.clone())
                    .font(t.typography.ui)
                    .color(if disabled { c.text_disabled } else { c.text }),
            );
            if let Some(description) = option.description.clone() {
                copy = copy.child(
                    text(description).font(t.typography.small).color(if disabled { c.text_disabled } else { c.text_muted }),
                );
            }
            let visual = row()
                .key(format!("radio-{}", crate::style::key_slug(&option.value)))
                .items_center()
                .gap(8.0)
                .px(2.0)
                .py(2.0)
                .min_h(24.0)
                .radius(t.radius.sm)
                .child(circle)
                .child(copy);
            let mut acts = Acts::new();
            if let Some(select) = &self.select {
                select(&option.value, &mut acts);
            }
            let mut item = HeadlessToggle::new(selected, visual)
                .label(option.label.clone())
                .disabled(disabled)
                .with_acts(acts)
                .build()
                .role("radio")
                .focus_selected(selected);
            if let Some(description) = option.description {
                item = item.description(description);
            }
            if disabled {
                item = item.opacity(0.6);
            }
            item = t.focus(item);
            group = group.child(item);
        }

        let mut root = col().key("radio").w_full().gap(8.0);
        if let Some(label) = &self.label {
            root = root.child(text(label.clone()).font(t.typography.small_strong).color(c.text_muted).a11y_hidden());
            group = group.label(label.clone());
        }
        root = root.child(group);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}
