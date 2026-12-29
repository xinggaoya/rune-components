
use super::*;

/// Window skeleton: optional titlebar, sidebar, toolbar, scrollable content and footer.
///
/// ```ignore
/// AppShell::new("app")
///     .titlebar(titlebar)
///     .sidebar(sidebar)
///     .toolbar(toolbar)
///     .content(page)
///     .build(&theme)
/// ```
pub struct AppShell {
    pub(super) key: String,
    pub(super) titlebar: Option<El>,
    pub(super) sidebar: Option<El>,
    pub(super) toolbar: Option<El>,
    pub(super) content: Option<El>,
    pub(super) footer: Option<El>,
    pub(super) background: bool,
}

impl AppShell {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), titlebar: None, sidebar: None, toolbar: None, content: None, footer: None, background: true }
    }

    pub fn titlebar(mut self, titlebar: El) -> Self {
        self.titlebar = Some(titlebar);
        self
    }

    pub fn sidebar(mut self, sidebar: El) -> Self {
        self.sidebar = Some(sidebar);
        self
    }

    pub fn toolbar(mut self, toolbar: El) -> Self {
        self.toolbar = Some(toolbar);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Paints the theme canvas behind everything (default `true`).
    pub fn background(mut self, background: bool) -> Self {
        self.background = background;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut shell = col().key(self.key).w_full().h_full();
        if self.background {
            shell = shell.fill(t.colors.canvas);
        }
        if let Some(titlebar) = self.titlebar {
            shell = shell.child(titlebar);
        }
        let mut middle = row().key("middle").w_full().grow(1.0).min_h(0.0);
        if let Some(sidebar) = self.sidebar {
            middle = middle.child(sidebar);
        }
        let mut main = col().key("main").grow(1.0).min_w(0.0).min_h(0.0);
        if let Some(toolbar) = self.toolbar {
            main = main.child(toolbar);
        }
        let viewport = col()
            .key("content-scroll")
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .scroll_edge_fade(16.0)
            .child(el().w_full().padding(24.0).child(self.content.unwrap_or_else(el)));
        let scroll = with_scroll_bar(viewport, "content-scroll", ScrollAxis::Vertical, t)
            .w_full()
            .grow(1.0)
            .min_h(0.0);
        main = main.child(scroll);
        if let Some(footer) = self.footer {
            main = main.child(footer);
        }
        middle = middle.child(main);
        shell.child(middle)
    }
}

/// Top application title bar with left/centre/right slots.
pub struct Titlebar {
    pub(super) title: String,
    pub(super) left: Option<El>,
    pub(super) center: Option<El>,
    pub(super) right: Option<El>,
    pub(super) height: f32,
}

impl Titlebar {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), left: None, center: None, right: None, height: 44.0 }
    }

    pub fn left(mut self, left: El) -> Self {
        self.left = Some(left);
        self
    }

    pub fn center(mut self, center: El) -> Self {
        self.center = Some(center);
        self
    }

    pub fn right(mut self, right: El) -> Self {
        self.right = Some(right);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(28.0);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut bar = row()
            .key("titlebar")
            .w_full()
            .h(self.height)
            .px(14.0)
            .gap(10.0)
            .items_center()
            .fill(c.canvas)
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
        if let Some(left) = self.left {
            bar = bar.child(left);
        }
        if let Some(center) = self.center {
            bar = bar.child(el().grow(1.0).justify_center().child(center));
        } else {
            bar = bar.child(
                text(self.title.clone())
                    .font(t.typography.subheading)
                    .color(c.text)
                    .grow(1.0)
                    .truncate(),
            );
        }
        if let Some(right) = self.right {
            bar = bar.child(right);
        }
        bar
    }
}
