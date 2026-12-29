
use super::*;

/// Stack-based navigation: renders the top page of a stack with an optional back header.
///
/// ```ignore
/// NavigationStack::new("settings-stack", s.stack_pages())
///     .show_header(true)
///     .on_back(|s: &mut App| { s.stack.pop(); })
///     .build(&theme)
/// ```
pub struct NavigationStack {
    pub(super) key: String,
    pub(super) pages: Vec<(String, El)>,
    pub(super) show_header: bool,
    pub(super) back_label: Option<String>,
    pub(super) on_back: Option<Rc<dyn Fn(&mut Acts)>>,
}

impl NavigationStack {
    /// `pages` is ordered from the root (first) to the current page (last).
    pub fn new(key: impl Into<String>, pages: impl IntoIterator<Item = (impl Into<String>, El)>) -> Self {
        Self {
            key: key.into(),
            pages: pages.into_iter().map(|(title, content)| (title.into(), content)).collect(),
            show_header: true,
            back_label: None,
            on_back: None,
        }
    }

    pub fn show_header(mut self, show_header: bool) -> Self {
        self.show_header = show_header;
        self
    }

    /// Accessible name of the back button (defaults to `theme.labels.previous`).
    pub fn back_label(mut self, label: impl Into<String>) -> Self {
        self.back_label = Some(label.into());
        self
    }

    /// Called when the back button is pressed.
    pub fn on_back<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_back = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let depth = self.pages.len();
        let mut root = col().key(self.key.clone()).w_full().gap(10.0).role("region").label(t.labels.navigation_stack.clone());
        if self.show_header
            && let Some((title, _)) = self.pages.last() {
                let mut header = row().key("header").w_full().items_center().gap(8.0);
                if depth > 1 && self.on_back.is_some() {
                    let mut acts = Acts::new();
                    if let Some(back) = &self.on_back {
                        back(&mut acts);
                    }
                    let label = self.back_label.clone().unwrap_or_else(|| t.labels.previous.clone());
                    let button = row()
                        .key(format!("{}-back", self.key))
                        .role("button")
                        .label(label.clone())
                        .h(28.0)
                        .px(8.0)
                        .gap(4.0)
                        .items_center()
                        .radius(t.radius.sm)
                        .hover_fill(c.surface_hover)
                        .press_fill(c.surface_active)
                        .child(glyph(&rune_icons::CHEVRON_LEFT, 13.0, c.text_muted))
                        .child(text(label).font(t.typography.small_strong).color(c.text_muted));
                    header = header.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
                }
                header = header.child(
                    text(title.clone())
                        .key(format!("{}-title", self.key))
                        .font(t.typography.heading)
                        .color(c.text)
                        .grow(1.0)
                        .truncate(),
                );
                root = root.child(header);
            }
        match self.pages.into_iter().enumerate().last() {
            Some((index, (_, content))) => {
                root = root.child(content.key(format!("{}-page-{index}", self.key)).w_full().transition(Transition::offset(12.0, 0.0)));
            }
            None => {
                root = root.child(
                    col()
                        .key(format!("{}-empty", self.key))
                        .w_full()
                        .py(24.0)
                        .center()
                        .child(text(t.labels.empty_title.clone()).font(t.typography.small).color(c.text_muted)),
                );
            }
        }
        root
    }
}

/// Master-detail layout: a fixed-width master pane beside a detail pane; collapses to the master
/// pane when no detail is open.
///
/// ```ignore
/// MasterDetail::new("inbox", list_el)
///     .detail(s.mail_detail_open.then(|| mail_el))
///     .master_width(280.0)
///     .on_close_detail(|s: &mut App| s.mail_detail_open = false)
///     .build(&theme)
/// ```
pub struct MasterDetail {
    pub(super) key: String,
    pub(super) master: Option<El>,
    pub(super) detail: Option<El>,
    pub(super) master_width: f32,
    pub(super) on_close_detail: Option<Rc<dyn Fn(&mut Acts)>>,
}

impl MasterDetail {
    pub fn new(key: impl Into<String>, master: El) -> Self {
        Self { key: key.into(), master: Some(master), detail: None, master_width: 300.0, on_close_detail: None }
    }

    /// The open detail pane; `None` shows only the master pane.
    pub fn detail(mut self, detail: Option<El>) -> Self {
        self.detail = detail;
        self
    }

    /// Master pane width in points (default 300).
    pub fn master_width(mut self, width: f32) -> Self {
        self.master_width = width.clamp(160.0, 560.0);
        self
    }

    /// Shows a close button in the detail header and runs `f` on press.
    pub fn on_close_detail<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close_detail = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let master = self.master.unwrap_or_else(el);
        let mut root = row().key(self.key.clone()).w_full().gap(0.0).items_start();
        match self.detail {
            None => {
                root = root.child(master.w_full());
            }
            Some(detail) => {
                let mut detail_col = col().key("detail").grow(1.0).min_w(0.0).gap(0.0);
                if self.on_close_detail.is_some() {
                    let mut acts = Acts::new();
                    if let Some(close) = &self.on_close_detail {
                        close(&mut acts);
                    }
                    let button = row()
                        .key(format!("{}-close-detail", self.key))
                        .role("button")
                        .label(t.labels.close.clone())
                        .h(28.0)
                        .px(8.0)
                        .gap(4.0)
                        .items_center()
                        .radius(t.radius.sm)
                        .hover_fill(c.surface_hover)
                        .child(glyph(&rune_icons::X, 12.0, c.text_muted))
                        .child(text(t.labels.close.clone()).font(t.typography.small).color(c.text_muted));
                    detail_col = detail_col.child(
                        row()
                            .key("detail-toolbar")
                            .w_full()
                            .px(12.0)
                            .py(6.0)
                            .justify_end()
                            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                            .child(t.focus(acts.apply(button.focusable(true).press_on_return(), true))),
                    );
                }
                detail_col = detail_col.child(detail.w_full());
                root = root
                    .child(el().key("master").w(self.master_width).shrink().child(master))
                    .child(el().key("divider").w(1.0).h_full().fill(c.border_subtle).a11y_hidden())
                    .child(detail_col);
            }
        }
        root
    }
}
