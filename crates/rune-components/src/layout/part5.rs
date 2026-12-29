
use super::*;

impl AnchorItem {
    /// `id` is the key of the target element to scroll to.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), level: 1 }
    }

    /// Nesting depth (1 = top level); deeper levels are indented.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 4);
        self
    }
}

pub(super) type AnchorFn = Rc<dyn Fn(&str, &mut Acts)>;

/// Scroll-spy table of contents: a vertical anchor list with the active section highlighted.
///
/// ```ignore
/// Anchor::new("toc", &TOC)
///     .active(s.active_section.as_deref())
///     .on_select(|s: &mut App, id, tx: &mut Tx| { s.active_section = Some(id.to_owned()); tx.scroll_into_view(id); })
///     .build(&theme)
/// ```
pub struct Anchor {
    pub(super) key: String,
    pub(super) items: Vec<AnchorItem>,
    pub(super) active: Option<String>,
    pub(super) on_select: Option<AnchorFn>,
    pub(super) sticky: Option<f32>,
}

impl Anchor {
    pub fn new(key: impl Into<String>, items: impl IntoIterator<Item = AnchorItem>) -> Self {
        Self { key: key.into(), items: items.into_iter().collect(), active: None, on_select: None, sticky: None }
    }

    /// Id of the section currently in view (controlled by scroll observation in the app).
    pub fn active(mut self, active: Option<&str>) -> Self {
        self.active = active.map(str::to_owned);
        self
    }

    /// Sticks the list `top` points below the scroll viewport's top edge.
    pub fn sticky(mut self, top: f32) -> Self {
        self.sticky = Some(top);
        self
    }

    /// Called with the item id when an entry is pressed (scroll to it with `tx.scroll_into_view`).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut list = col().key(self.key).w_full().gap(1.0).role("navigation").label(t.labels.table_of_contents.clone());
        for item in self.items {
            let active = self.active.as_deref() == Some(item.id.as_str());
            let mut visual = row()
                .key(format!("anchor-{}", key_slug(&item.id)))
                .w_full()
                .h(28.0)
                .pl(10.0 + (item.level.saturating_sub(1)) as f32 * 12.0)
                .pr(8.0)
                .items_center()
                .radius(t.radius.sm)
                .border_sides([0.0, 0.0, 0.0, 2.0], if active { c.accent } else { rune::Color::TRANSPARENT })
                .fill(if active { c.accent_soft } else { rune::Color::TRANSPARENT })
                .child(
                    text(item.label.clone())
                        .font(if active { t.typography.small_strong } else { t.typography.small })
                        .color(if active { c.text_accent } else { c.text_muted })
                        .truncate(),
                );
            if !active {
                visual = visual.hover_fill(c.surface_hover);
            }
            let mut acts = Acts::new();
            if let Some(select) = &self.on_select {
                select(&item.id, &mut acts);
            }
            let button = HeadlessButton::new(visual)
                .label(item.label.clone())
                .with_acts(acts)
                .build()
                .a11y_current_opt(active);
            list = list.child(t.focus(button));
        }
        match self.sticky {
            Some(top) => el().sticky_top(top).child(list),
            None => list,
        }
    }
}

pub(super) trait CurrentOpt {
    fn a11y_current_opt(self, active: bool) -> Self;
}

impl CurrentOpt for El {
    fn a11y_current_opt(self, active: bool) -> Self {
        if active {
            self.current(rune::Current::Location)
        } else {
            self
        }
    }
}

// ============================================================================================
// NavigationStack / MasterDetail
// ============================================================================================
