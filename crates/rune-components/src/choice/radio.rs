//! Single-select radio group.

use std::rc::Rc;

use rune::{El, Orientation, Transition, Tx, col, el, row, text};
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
            let circle = el()
                .size(size, size)
                .center()
                .radius(Radius::FULL)
                .fill(if selected { c.accent } else { c.surface })
                .border(1.5, if selected { c.accent } else if disabled { c.border_disabled } else { c.border_strong })
                .a11y_hidden();
            let mut circle = if disabled {
                circle
            } else {
                circle.group_border(if selected { c.accent_hover } else { c.accent })
            };
            if selected {
                circle = circle.child(
                    el().key("dot")
                        .size(8.0, 8.0)
                        .radius(Radius::FULL)
                        .fill(c.text_on_accent)
                        .a11y_hidden()
                        .transition(Transition::scale(0.5).allow_small_scale()),
                );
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
            } else {
                item = item.hover_group();
            }
            item = crate::style::hover_motion_within(item);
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


#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, ElementInfo, Env, Runtime};

    struct Form {
        plan: String,
    }

    fn view(s: &Form, _: &mut Cx<Form>) -> El {
        let t = Theme::dark();
        col().key("root").size(320.0, 180.0).padding(16.0).child(
            RadioGroup::new([("free", "Free"), ("pro", "Pro")], Some(s.plan.as_str())).key("plan").build(&t),
        )
    }

    fn dots<S>(rt: &Runtime<S>) -> Vec<ElementInfo> {
        rt.elements().into_iter().filter(|e| e.key.as_deref() == Some("dot")).collect()
    }

    #[test]
    fn radio_dot_scales_in_when_selection_moves() {
        let mut rt = Runtime::new(Form { plan: "free".into() }, view, (320.0, 180.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let initial = dots(&rt);
        assert_eq!(initial.len(), 1, "selected option shows one dot");
        assert!(initial[0].opacity > 0.99 && initial[0].scale > 0.99, "initial dot rests full size: {:?}", initial[0]);

        rt.update(|s, _| s.plan = "pro".into());
        rt.frame(1.0 / 60.0);
        let moving = dots(&rt);
        assert!(
            moving.iter().any(|e| !e.exiting && (e.opacity < 0.99 || e.scale < 0.99)),
            "new dot animates in: {moving:?}"
        );
        assert!(moving.iter().any(|e| e.exiting || e.opacity < 0.99), "old dot animates out: {moving:?}");
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let settled = dots(&rt);
        assert_eq!(settled.len(), 1, "old dot unmounts after its exit");
        assert!(settled[0].opacity > 0.99 && settled[0].scale > 0.99 && !settled[0].exiting, "dot settles: {:?}", settled[0]);
    }
}
