
use super::*;

/// One step of a [`Steps`] indicator.
#[derive(Clone, Debug)]
pub struct StepItem {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) icon: Option<&'static Icon>,
}

impl StepItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, icon: None }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Horizontal or vertical step indicator with done / active / upcoming states.
///
/// ```ignore
/// Steps::new("checkout", [StepItem::new("Cart"), StepItem::new("Address"), StepItem::new("Payment")], s.step)
///     .on_select(|s: &mut App, index, _: &mut Tx| s.step = index)
///     .build(&theme)
/// ```
pub struct Steps {
    pub(super) key: String,
    pub(super) steps: Vec<StepItem>,
    pub(super) current: usize,
    pub(super) vertical: bool,
    pub(super) on_select: Option<PageFn>,
}

impl Steps {
    /// `current` is the 0-based index of the active step.
    pub fn new(key: impl Into<String>, steps: impl IntoIterator<Item = StepItem>, current: usize) -> Self {
        Self { key: key.into(), steps: steps.into_iter().collect(), current, vertical: false, on_select: None }
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Makes completed and upcoming steps clickable.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |index: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, index, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let total = self.steps.len();
        let current = self.current.min(total.saturating_sub(1));
        let mut root = if self.vertical {
            col().key(self.key.clone()).w_full().gap(0.0)
        } else {
            row().key(self.key.clone()).w_full().items_start().gap(0.0)
        };
        root = root.role("list").label(t.labels.step_of.replace("{n}", &(current + 1).to_string()).replace("{m}", &total.to_string()));
        for (index, step) in self.steps.into_iter().enumerate() {
            let done = index < current;
            let active = index == current;
            let label = t.labels.step_of.replace("{n}", &(index + 1).to_string()).replace("{m}", &total.to_string());
            let marker = el()
                .size(28.0, 28.0)
                .center()
                .radius(Radius::FULL)
                .fill(if active { c.accent } else if done { c.accent_soft } else { c.surface_sunken })
                .border(1.0, if active { c.accent } else if done { c.accent_soft_hover } else { c.border })
                .a11y_hidden()
                .child(match step.icon {
                    Some(icon) if active => glyph(icon, 14.0, c.text_on_accent),
                    _ if done => glyph(&rune_icons::CHECK, 14.0, c.text_accent),
                    Some(icon) => glyph(icon, 14.0, c.text_muted),
                    None => text((index + 1).to_string())
                        .font(t.typography.small_strong)
                        .color(if active { c.text_on_accent } else if done { c.text_accent } else { c.text_muted }),
                });
            let mut copy = col().gap(1.0).min_w(0.0);
            copy = copy.child(
                text(step.title.clone())
                    .font(if active { t.typography.ui_strong } else { t.typography.ui })
                    .color(if active || done { c.text } else { c.text_muted }),
            );
            if let Some(description) = &step.description {
                copy = copy.child(text(description.clone()).font(t.typography.caption).color(c.text_subtle).wrap());
            }
            let mut head = row().key(format!("{}-head-{index}", self.key)).items_center().gap(8.0).child(marker).child(copy);
            if self.on_select.is_some() && !active {
                head = head.radius(t.radius.md).hover_fill(c.surface_hover);
            }
            let step_key = format!("{}-step-{index}", self.key);
            let mut column = if self.vertical {
                let mut column = col().w_full().gap(0.0).items_start();
                if index > 0 {
                    column = column.child(
                        el()
                            .w_full()
                            .pl(13.0)
                            .child(el().w(2.0).h(12.0).fill(if done || active { c.accent } else { c.border_subtle }).a11y_hidden()),
                    );
                }
                column
            } else {
                col().items_start().gap(6.0).min_w(0.0)
            };
            let step_el = match &self.on_select {
                Some(select) => {
                    let mut acts = Acts::new();
                    if !active {
                        select(index, &mut acts);
                    }
                    let button = HeadlessButton::new(head)
                        .label(label.clone())
                        .disabled(active)
                        .with_acts(acts)
                        .build()
                        .role("listitem")
                        .a11y_selected(active)
                        .focus_selected(active);
                    t.focus(button).key(step_key.clone())
                }
                None => head.role("listitem").a11y_selected(active).key(step_key.clone()),
            };
            column = column.child(step_el);
            if index + 1 < total {
                if self.vertical {
                    column = column.child(
                        el()
                            .w_full()
                            .pl(13.0)
                            .child(el().w(2.0).h(14.0).fill(if done { c.accent } else { c.border_subtle }).a11y_hidden()),
                    );
                } else {
                    column = column.child(el().w_full().h(2.0).fill(if done { c.accent } else { c.border_subtle }).a11y_hidden());
                }
            }
            if self.vertical {
                root = root.child(column);
            } else {
                root = root.child(column.grow(1.0));
            }
        }
        root
    }
}

// ============================================================================================
// Sidebar
// ============================================================================================
