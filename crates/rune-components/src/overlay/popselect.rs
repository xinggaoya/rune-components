//! Popselect: a popover panel of selectable options anchored to a trigger.

use std::rc::Rc;

use rune::{Color, El, Tx, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, Placement};
use rune_tokens::Theme;

use super::popover::Popover;
use super::select::SelectOption;
use crate::style::{glyph, hover_motion, key_slug};

/// Trigger-anchored option panel without a search field: a Popover carrying a single-select list.
///
/// ```ignore
/// Popselect::new("sort", ["Newest", "Oldest"], )
///     .selected(s.sort.as_str())
///     .trigger(Button::new("Sort").build(&theme))
///     .open(s.sort_open)
///     .on_select(|s: &mut App, value, _: &mut Tx| { s.sort = value.to_owned(); s.sort_open = false; })
///     .on_close(|s: &mut App| s.sort_open = false)
///     .build(&theme, &mut layer)
/// ```
pub struct Popselect {
    key: String,
    options: Vec<SelectOption>,
    selected: Option<String>,
    trigger: Option<El>,
    open: bool,
    width: Option<f32>,
    placement: Placement,
    on_select: Option<Rc<dyn Fn(&str, &mut Acts)>>,
    close_factory: Option<Rc<dyn Fn(Popover) -> Popover>>,
}

impl Popselect {
    pub fn new(key: impl Into<String>, options: impl IntoIterator<Item = impl Into<SelectOption>>) -> Self {
        Self {
            key: key.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected: None,
            trigger: None,
            open: false,
            width: None,
            placement: Placement::BottomStart,
            on_select: None,
            close_factory: None,
        }
    }

    pub fn selected(mut self, value: impl Into<String>) -> Self {
        self.selected = Some(value.into());
        self
    }

    /// Trigger element rendered in place; it receives `aria-expanded` / `aria-controls`.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Panel width in points (default `220`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Called with the option value when an option is pressed; close the panel by setting `open`
    /// to `false` in the callback.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |value: &str, acts: &mut Acts| {
            let f = f.clone();
            let value = value.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &value, tx));
        }));
        self
    }

    /// Called on Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.close_factory = Some(Rc::new(move |pop: Popover| {
            let f = f.clone();
            pop.on_close(move |s: &mut S| f(s))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let mut list = col().key(format!("{}-panel", self.key)).w_full().gap(2.0).padding(6.0);
        for option in &self.options {
            if option.is_heading() {
                list = list.child(
                    el().px(8.0).pt(6.0).pb(2.0).child(
                        text(option.label().to_owned()).font(t.typography.caption).color(t.colors.text_subtle),
                    ),
                );
                continue;
            }
            let selected = self.selected.as_deref() == Some(option.value());
            list = list.child(option_row(&self.key, option, selected, self.on_select.as_ref(), t));
        }
        let mut pop = Popover::new(&self.key)
            .open(self.open)
            .padded(false)
            .width(self.width.unwrap_or(220.0))
            .placement(self.placement)
            .child(list);
        if let Some(trigger) = self.trigger {
            pop = pop.trigger(trigger);
        }
        if let Some(factory) = &self.close_factory {
            pop = factory(pop);
        }
        pop.build(t, layer)
    }
}

fn option_row(
    key: &str,
    option: &SelectOption,
    selected: bool,
    select: Option<&Rc<dyn Fn(&str, &mut Acts)>>,
    t: &Theme,
) -> El {
    let c = &t.colors;
    let disabled = option.is_disabled();
    let ink = if disabled { c.text_disabled } else if selected { c.text_accent } else { c.text };
    let mut visual = row()
        .w_full()
        .min_h(34.0)
        .py(6.0)
        .px(8.0)
        .items_center()
        .gap(8.0)
        .radius(t.radius.sm)
        .fill(if selected { c.accent_soft } else { Color::TRANSPARENT });
    if !disabled {
        visual = visual.hover_fill(c.surface_hover).press_fill(c.surface_active);
    }
    let tick = el()
        .size(16.0, 16.0)
        .center()
        .child(if selected { glyph(&rune_icons::CHECK, 14.0, c.text_accent) } else { el() });
    visual = visual.child(tick);
    let mut labels = col().grow(1.0).gap(1.0).items_start().child(text(option.label().to_owned()).font(t.typography.ui_strong).color(ink));
    if let Some(desc) = option.desc() {
        labels = labels.child(text(desc.to_owned()).font(t.typography.small).color(if disabled { c.text_disabled } else { c.text_muted }));
    }
    let visual = hover_motion(visual.child(labels));
    let mut acts = Acts::new();
    if let Some(select) = select {
        select(option.value(), &mut acts);
    }
    let button = HeadlessButton::new(visual)
        .label(option.label().to_owned())
        .disabled(disabled)
        .with_acts(acts)
        .build()
        .role("option")
        .a11y_selected(selected)
        .key(format!("{key}-option-{}", key_slug(option.value())));
    t.focus(button)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col, text};

    struct PopState {
        open: bool,
        value: String,
    }

    fn view(s: &PopState, _: &mut Cx<PopState>) -> El {
        let t = Theme::light();
        let mut layer = Vec::new();
        let trigger = Popselect::new("sort", [SelectOption::new("new", "Newest"), SelectOption::new("old", "Oldest")])
            .selected(s.value.as_str())
            .trigger(el().key("pop-trigger").child(text("Sort")))
            .open(s.open)
            .on_select(|s: &mut PopState, value, _| {
                s.value = value.to_owned();
                s.open = false;
            })
            .on_close(|s: &mut PopState| s.open = false)
            .build(&t, &mut layer);
        col().key("root").child(trigger).children(layer)
    }

    #[test]
    fn choosing_an_option_updates_value_and_closes() {
        let state = PopState { open: true, value: "new".to_owned() };
        let mut rt = Runtime::new(state, view, (360.0, 360.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let keys: Vec<_> = rt.elements().into_iter().filter_map(|e| e.key).collect();
        assert!(keys.iter().any(|k| k == "sort-option-new") && keys.iter().any(|k| k == "sort-option-old"));
        rt.click("sort-option-old");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.value, "old");
        assert!(!rt.state.open);
    }
}
