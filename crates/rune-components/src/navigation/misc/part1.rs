
use super::*;

pub(super) type PageFn = Rc<dyn Fn(usize, &mut Acts)>;

/// Page navigator with sibling pages, ellipses, previous/next and an optional total summary.
///
/// ```ignore
/// Pagination::new("members", s.page, page_count)
///     .total(128, "members")
///     .on_change(|s: &mut App, page, _: &mut Tx| s.page = page)
///     .build(&theme)
/// ```
pub struct Pagination {
    pub(super) key: String,
    pub(super) page: usize,
    pub(super) page_count: usize,
    pub(super) siblings: usize,
    pub(super) total: Option<(usize, String)>,
    pub(super) on_change: Option<PageFn>,
}

impl Pagination {
    /// `page` is 1-based and clamped to `1..=page_count`.
    pub fn new(key: impl Into<String>, page: usize, page_count: usize) -> Self {
        let page_count = page_count.max(1);
        Self { key: key.into(), page: page.clamp(1, page_count), page_count, siblings: 1, total: None, on_change: None }
    }

    /// Pages shown on each side of the current page (default 1).
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings.min(4);
        self
    }

    /// Summary text before the pager, e.g. `total(128, "members")` renders `128 members`.
    pub fn total(mut self, count: usize, noun: impl Into<String>) -> Self {
        self.total = Some((count, noun.into()));
        self
    }

    /// Called with the requested 1-based page when a page button is pressed.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |page: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, page, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let pages = page_items(self.page, self.page_count, self.siblings);
        let mut bar = row().key(self.key.clone()).items_center().gap(4.0);
        if let Some((count, noun)) = &self.total {
            bar = bar.child(
                text(format!("{count} {noun}"))
                    .key(format!("{}-total", self.key))
                    .font(t.typography.small)
                    .color(c.text_muted)
                    .mr(8.0),
            );
        }
        let nav_button = |icon: &'static Icon, label: String, target: usize, disabled: bool, suffix: &str| -> El {
            let mut acts = Acts::new();
            if let Some(change) = &self.on_change
                && !disabled {
                    change(target, &mut acts);
                }
            IconButton::new(icon)
                .label(label)
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(disabled)
                .with_acts(acts)
                .build(t)
                .key(format!("{}-{suffix}", self.key))
        };
        bar = bar
            .child(nav_button(&rune_icons::CHEVRON_LEFT, t.labels.previous.clone(), self.page.saturating_sub(1).max(1), self.page <= 1, "prev"))
            .child(el().w_full().max_w(8.0));
        for item in pages {
            match item {
                PageSlot::Page(page) => {
                    let active = page == self.page;
                    let mut acts = Acts::new();
                    if let Some(change) = &self.on_change
                        && !active {
                            change(page, &mut acts);
                        }
                    let cell = el()
                        .size(28.0, 28.0)
                        .center()
                        .radius(t.radius.sm)
                        .fill(if active { c.accent } else { Color::TRANSPARENT })
                        .border(1.0, if active { c.accent } else { Color::TRANSPARENT })
                        .child(
                            text(page.to_string())
                                .font(t.typography.small_strong)
                                .color(if active { c.text_on_accent } else { c.text_muted }),
                        );
                    let mut button = HeadlessButton::new(if active {
                        cell
                    } else {
                        cell.hover_fill(c.surface_hover).press_fill(c.surface_active)
                    })
                    .label(format!("{} {page}", t.labels.page))
                    .with_acts(acts)
                    .build()
                    .focusable(!active);
                    if active {
                        button = button.a11y_selected(true).current(rune::Current::Page);
                    }
                    bar = bar.child(t.focus(button).key(format!("{}-page-{page}", self.key)));
                }
                PageSlot::Ellipsis(side) => {
                    bar = bar.child(
                        el()
                            .key(format!("{}-ellipsis-{side}", self.key))
                            .size(24.0, 28.0)
                            .center()
                            .a11y_hidden()
                            .child(text("…").font(t.typography.small).color(c.text_subtle)),
                    );
                }
            }
        }
        bar = bar
            .child(el().w_full().max_w(8.0))
            .child(nav_button(
                &rune_icons::CHEVRON_RIGHT,
                t.labels.next.clone(),
                (self.page + 1).min(self.page_count),
                self.page >= self.page_count,
                "next",
            ));
        bar.role("navigation").label(t.labels.pagination.clone())
    }
}

pub(super) enum PageSlot {
    Page(usize),
    Ellipsis(&'static str),
}

pub(super) fn page_items(page: usize, count: usize, siblings: usize) -> Vec<PageSlot> {
    if count <= 7 {
        return (1..=count).map(PageSlot::Page).collect();
    }
    let mut pages: Vec<usize> = vec![1, count];
    let start = page.saturating_sub(siblings).max(2);
    let end = (page + siblings).min(count - 1);
    for p in start..=end {
        pages.push(p);
    }
    pages.sort_unstable();
    pages.dedup();
    let mut out = Vec::new();
    let mut previous = 0usize;
    for p in pages {
        if previous != 0 && p > previous + 1 {
            out.push(PageSlot::Ellipsis(if previous == 1 { "start" } else { "end" }));
        }
        out.push(PageSlot::Page(p));
        previous = p;
    }
    out
}

// ============================================================================================
// Steps
// ============================================================================================
