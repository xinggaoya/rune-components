//! Checkbox and checkbox group.

use std::rc::Rc;

use rune::{El, Transition, Tx, col, el, row, text};
use rune_headless::{Acts, Checkbox as HeadlessCheckbox};
use rune_tokens::Theme;

use crate::primitives::Stack;
use crate::style::glyph;

/// Checkbox with optional label, description, indeterminate state and custom label content.
///
/// ```ignore
/// Checkbox::new(s.remember)
///     .label("Remember me")
///     .on_toggle(|s: &mut App| s.remember = !s.remember)
///     .build(&theme)
/// ```
pub struct Checkbox {
    checked: bool,
    indeterminate: bool,
    label: String,
    description: Option<String>,
    hide_label: bool,
    hide_description: bool,
    disabled: bool,
    content: Option<El>,
    key: Option<String>,
    acts: Acts,
}

impl Checkbox {
    pub fn new(checked: bool) -> Self {
        Self {
            checked,
            indeterminate: false,
            label: String::new(),
            description: None,
            hide_label: false,
            hide_description: false,
            disabled: false,
            content: None,
            key: None,
            acts: Acts::new(),
        }
    }

    /// Accessible name and, unless hidden, visible label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Secondary line under the label (also the accessible description).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Mixed state: drawn as a dash and reported as `aria-checked="mixed"`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Keeps the label for assistive technology only.
    pub fn hide_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Keeps the description for assistive technology only.
    pub fn hide_description(mut self) -> Self {
        self.hide_description = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Custom label content replacing the default title/description text (still use
    /// [`Checkbox::label`] for the accessible name).
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    /// Replaces the queued toggle handlers (used by [`CheckboxGroup`]).
    pub(crate) fn with_acts(mut self, acts: Acts) -> Self {
        self.acts = acts;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let on = self.checked || self.indeterminate;
        let size = t.metrics.checkbox_size;
        let fill = if on { c.accent } else { c.surface };
        let border = if on { c.accent } else if self.disabled { c.border_disabled } else { c.border_strong };
        let mark = if self.disabled { c.text_on_accent.alpha(0.85) } else { c.text_on_accent };
        let mut box_el = el()
            .key("box")
            .size(size, size)
            .center()
            .radius(t.radius.xs + 1.0)
            .fill(fill)
            .border(1.5, border)
            .a11y_hidden();
        if !self.disabled {
            box_el = box_el.group_border(if on { c.accent_hover } else { c.accent });
        }
        let mark_transition = Transition::scale(0.6).allow_small_scale();
        if self.indeterminate {
            box_el = box_el.child(glyph(&rune_icons::MINUS, size - 6.0, mark).key("mark").transition(mark_transition));
        } else if self.checked {
            box_el = box_el.child(glyph(&rune_icons::CHECK, size - 4.0, mark).key("mark").transition(mark_transition));
        }

        let mut visual = row().key("control").items_center().gap(8.0).child(box_el);
        if let Some(content) = self.content {
            visual = visual.child(content);
        } else if !self.label.is_empty() || self.description.is_some() {
            let mut copy = col().gap(1.0).min_w(0.0);
            if !self.hide_label && !self.label.is_empty() {
                copy = copy.child(
                    text(self.label.clone())
                        .font(t.typography.ui)
                        .color(if self.disabled { c.text_disabled } else { c.text }),
                );
            }
            if let Some(description) = self.description.clone().filter(|_| !self.hide_description) {
                copy = copy.child(text(description).font(t.typography.small).color(if self.disabled { c.text_disabled } else { c.text_muted }));
            }
            visual = visual.child(copy);
        }

        let mut el = HeadlessCheckbox::new(self.checked, visual)
            .indeterminate(self.indeterminate)
            .label(self.label.clone())
            .disabled(self.disabled)
            .with_acts(self.acts)
            .build();
        if let Some(description) = self.description {
            el = el.description(description);
        }
        if self.disabled {
            el = el.opacity(0.6);
        } else {
            el = el.hover_group();
        }
        el = crate::style::hover_motion_within(el);
        el = t.focus(el).radius(t.radius.xs + 1.0);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// A group of checkboxes with an optional "select all" header.
///
/// ```ignore
/// CheckboxGroup::new(["Design", "Engineering", "Marketing"], &s.teams)
///     .label("Teams")
///     .on_change(|s: &mut App, selected: &[bool]| s.teams = selected.to_vec())
///     .build(&theme)
/// ```
pub struct CheckboxGroup {
    label: Option<String>,
    options: Vec<String>,
    checked: Vec<bool>,
    select_all: bool,
    disabled: bool,
    key: Option<String>,
    change: Option<Rc<dyn Fn(&[bool], &mut Acts)>>,
}

impl CheckboxGroup {
    /// `checked` holds one flag per option (missing entries count as `false`).
    pub fn new(options: impl IntoIterator<Item = impl Into<String>>, checked: &[bool]) -> Self {
        Self {
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            checked: checked.to_vec(),
            select_all: false,
            disabled: false,
            key: None,
            change: None,
        }
    }

    /// Accessible name of the group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows a tri-state "select all" checkbox above the options.
    pub fn select_all(mut self, select_all: bool) -> Self {
        self.select_all = select_all;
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

    /// Called with the full updated selection vector whenever an option (or select-all) toggles.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &[bool]) + 'static) -> Self {
        let f = Rc::new(f);
        self.change = Some(Rc::new(move |next: &[bool], acts: &mut Acts| {
            let f = f.clone();
            let next = next.to_vec();
            acts.press(move |s: &mut S| f(s, &next));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let total = self.options.len();
        let flags: Vec<bool> = (0..total).map(|i| self.checked.get(i).copied().unwrap_or(false)).collect();
        let count = flags.iter().filter(|on| **on).count();
        let all = total > 0 && count == total;
        let mixed = count > 0 && count < total;

        let mut stack = Stack::new().gap(t.spacing.sm);
        if let Some(label) = &self.label {
            stack = stack.child(text(label.clone()).font(t.typography.small_strong).color(t.colors.text_muted).a11y_hidden());
        }
        if self.select_all && total > 0 {
            let next: Vec<bool> = vec![!all; total];
            let mut acts = Acts::new();
            if let Some(change) = &self.change {
                change(&next, &mut acts);
            }
            stack = stack.child(
                Checkbox::new(all)
                    .indeterminate(mixed)
                    .label(t.labels.select_all.clone())
                    .disabled(self.disabled)
                    .with_acts(acts)
                    .build(t)
                    .key("select-all"),
            );
        }
        for (i, option) in self.options.into_iter().enumerate() {
            let mut next = flags.clone();
            next[i] = !flags[i];
            let slug = crate::style::key_slug(&option);
            let mut acts = Acts::new();
            if let Some(change) = &self.change {
                change(&next, &mut acts);
            }
            stack = stack.child(
                Checkbox::new(flags[i])
                    .label(option)
                    .disabled(self.disabled)
                    .with_acts(acts)
                    .build(t)
                    .key(format!("checkbox-{i}-{slug}")),
            );
        }
        let mut root = stack.build().key("checkbox-group").role("group");
        if let Some(label) = self.label {
            root = root.label(label);
        }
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
        checked: bool,
    }

    fn view(s: &Form, _: &mut Cx<Form>) -> El {
        let t = Theme::dark();
        col()
            .key("root")
            .size(320.0, 120.0)
            .padding(16.0)
            .child(Checkbox::new(s.checked).label("Remember me").key("remember").build(&t))
    }

    fn mark<S>(rt: &Runtime<S>) -> Option<ElementInfo> {
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some("mark"))
    }

    fn frames<S>(rt: &mut Runtime<S>, count: usize) {
        for _ in 0..count {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn checkbox_mark_scales_and_fades_in_and_out() {
        let mut rt = Runtime::new(Form { checked: false }, view, (320.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        frames(&mut rt, 1);
        assert!(mark(&rt).is_none(), "no mark while unchecked");

        rt.update(|s, _| s.checked = true);
        rt.frame(1.0 / 60.0);
        let entering = mark(&rt).expect("mark mounts when checked");
        assert!(entering.opacity < 0.99 || entering.scale < 0.99, "mark animates in: {entering:?}");
        frames(&mut rt, 40);
        let settled = mark(&rt).expect("mark stays mounted");
        assert!(settled.opacity > 0.99 && settled.scale > 0.99 && !settled.exiting, "mark settles: {settled:?}");

        rt.update(|s, _| s.checked = false);
        rt.frame(1.0 / 60.0);
        let exiting = mark(&rt).expect("mark exits before unmounting");
        assert!(exiting.exiting || exiting.opacity < 0.99, "mark animates out: {exiting:?}");
        frames(&mut rt, 40);
        assert!(mark(&rt).is_none(), "mark unmounts after exit");
    }
}
