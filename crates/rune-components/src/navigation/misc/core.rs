
use super::*;

pub(super) fn press_action<S: 'static>(f: impl Fn(&mut S) + 'static) -> Rc<dyn Fn(&mut Acts)> {
    let f = Rc::new(f);
    Rc::new(move |acts: &mut Acts| {
        let f = f.clone();
        acts.press(move |s: &mut S| f(s));
    })
}

// ============================================================================================
// Breadcrumb
// ============================================================================================

pub(super) struct Crumb {
    pub(super) label: String,
    pub(super) icon: Option<&'static Icon>,
    pub(super) act: Option<Rc<dyn Fn(&mut Acts)>>,
    pub(super) current: bool,
}

/// Hierarchical trail of links ending in the current page.
///
/// ```ignore
/// Breadcrumb::new()
///     .link("Home", |s: &mut App| s.go("home"))
///     .link("Projects", |s: &mut App| s.go("projects"))
///     .current("Rune")
///     .build(&theme)
/// ```
pub struct Breadcrumb {
    pub(super) key: Option<String>,
    pub(super) crumbs: Vec<Crumb>,
    pub(super) separator: Option<String>,
    pub(super) max_items: Option<usize>,
    pub(super) pending_icon: Option<&'static Icon>,
}

impl Breadcrumb {
    pub fn new() -> Self {
        Self { key: None, crumbs: Vec::new(), separator: None, max_items: None, pending_icon: None }
    }

    /// A navigable earlier page.
    pub fn link<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self {
        let icon = self.pending_icon.take();
        self.crumbs.push(Crumb { label: label.into(), icon, act: Some(press_action(f)), current: false });
        self
    }

    /// Leading icon for the next added crumb (call before `link`/`current`).
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.pending_icon = Some(icon);
        self
    }

    /// The current, non-navigable page.
    pub fn current(mut self, label: impl Into<String>) -> Self {
        let icon = self.pending_icon.take();
        self.crumbs.push(Crumb { label: label.into(), icon, act: None, current: true });
        self
    }

    /// Separator text (default `"/"`).
    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.separator = Some(separator.into());
        self
    }

    /// Collapses middle crumbs into an ellipsis when there are more than `max`.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = Some(max.max(2));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let separator = self.separator.unwrap_or_else(|| "/".to_owned());
        let mut crumbs = self.crumbs;
        let mut ellipsis_at: Option<usize> = None;
        if let Some(max) = self.max_items
            && crumbs.len() > max {
                // Keep the first crumb, an ellipsis, and the trailing crumbs.
                let tail = max - 1;
                let keep_from = crumbs.len() - tail;
                crumbs.drain(1..keep_from);
                ellipsis_at = Some(1);
            }
        let root_key = self.key.unwrap_or_else(|| "breadcrumb".to_owned());
        let mut trail =
            row().key(root_key.clone()).role("navigation").label(t.labels.breadcrumb.clone()).items_center().gap(6.0);
        let total = crumbs.len();
        for (index, crumb) in crumbs.into_iter().enumerate() {
            if index > 0 {
                trail = trail.child(
                    text(separator.clone())
                        .key(format!("{root_key}-sep-{index}"))
                        .font(t.typography.small)
                        .color(c.text_subtle)
                        .a11y_hidden(),
                );
            }
            if ellipsis_at == Some(index) {
                trail = trail
                    .child(
                        el()
                            .key(format!("{root_key}-ellipsis"))
                            .h(24.0)
                            .px(6.0)
                            .center()
                            .radius(t.radius.sm)
                            .child(text("…").font(t.typography.small).color(c.text_subtle)),
                    )
                    .child(
                        text(separator.clone())
                            .key(format!("{root_key}-sep-{index}-after"))
                            .font(t.typography.small)
                            .color(c.text_subtle)
                            .a11y_hidden(),
                    );
            }
            let mut inner = row().items_center().gap(4.0);
            if let Some(icon) = crumb.icon {
                inner = inner.child(glyph(icon, 13.0, if crumb.current { c.text } else { c.text_muted }));
            }
            inner = inner.child(
                text(crumb.label.clone())
                    .font(if crumb.current { t.typography.small_strong } else { t.typography.small })
                    .color(if crumb.current { c.text } else { c.text_muted }),
            );
            if let Some(act) = crumb.act {
                let mut acts = Acts::new();
                act(&mut acts);
                let button = HeadlessButton::new(
                    inner
                        .h(24.0)
                        .px(6.0)
                        .radius(t.radius.sm)
                        .hover_fill(c.surface_hover)
                        .press_fill(c.surface_active),
                )
                .label(crumb.label.clone())
                .with_acts(acts)
                .build()
                .key(format!("{root_key}-crumb-{}", key_slug(&crumb.label)));
                trail = trail.child(t.focus(button));
            } else {
                let mut item: El = inner.h(24.0).px(4.0);
                if crumb.current || index + 1 == total {
                    item = item.current(rune::Current::Location);
                }
                trail = trail.child(item.key(format!("{root_key}-crumb-{}", key_slug(&crumb.label))));
            }
        }
        trail
    }
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================================
// Pagination
// ============================================================================================
