//! Right-click context menu anchored at a window position.

use super::*;

/// Right-click menu anchored at a window position held in application state.
///
/// Attach the opening gesture to a target with [`context_menu_target`]; while `at` is `Some`,
/// the menu opens at that window point, clamped to the window edges.
///
/// ```ignore
/// let target = context_menu_target(area, |s: &mut App, x, y, _: &mut Tx| s.context_at = Some((x, y)));
/// ContextMenu::new("canvas-menu", s.context_at)
///     .on_close(|s: &mut App| s.context_at = None)
///     .item(MenuItem::new("copy", "Copy").shortcut("cmd+c"))
///     .on_select(|s: &mut App, id, _: &mut Tx| s.run(id))
///     .build(&theme, &mut layer);
/// ```
pub struct ContextMenu {
    key: String,
    entries: Vec<MenuEntry>,
    at: Option<(f32, f32)>,
    width: Option<f32>,
    label: Option<String>,
    on_close: Option<Rc<dyn Fn() -> TxHandler>>,
    on_select: Option<SelectFn>,
    submenu_open: Option<String>,
    on_submenu: Option<SubmenuFactory>,
}

impl ContextMenu {
    /// `at` is the window point of the right-click, or `None` while closed.
    pub fn new(key: impl Into<String>, at: Option<(f32, f32)>) -> Self {
        Self {
            key: key.into(),
            entries: Vec::new(),
            at,
            width: None,
            label: None,
            on_close: None,
            on_select: None,
            submenu_open: None,
            on_submenu: None,
        }
    }

    pub fn item(mut self, item: impl Into<MenuEntry>) -> Self {
        self.entries.push(item.into());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.entries.extend(items.into_iter().map(Into::into));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    pub fn group(mut self, title: impl Into<String>) -> Self {
        self.entries.push(MenuEntry::Group(title.into()));
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_handler(f));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(select_handler(f));
        self
    }

    /// Id of the submenu item whose submenu is open (controlled by the application).
    pub fn submenu_open(mut self, id: Option<impl Into<String>>) -> Self {
        self.submenu_open = id.map(Into::into);
        self
    }

    /// Called with the item id when the pointer enters a submenu parent (or another item, closing it).
    pub fn on_submenu<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_submenu = Some(submenu_handler(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let Some((x, y)) = self.at else {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        };
        let close = self.on_close.as_ref().map(|f| f());
        let panel = render_menu_panel(
            t,
            &self.key,
            self.entries,
            self.on_select.as_ref(),
            close.as_ref(),
            self.width,
            self.label.as_deref(),
            self.submenu_open.as_deref(),
            self.on_submenu.as_ref(),
            None,
        );
        let mut surface = panel;
        if let Some(close) = close {
            let dismiss = Dismiss::non_modal_handler(format!("{}-scrim", self.key), close);
            surface = dismiss.mount(surface, layer);
        }
        let positioned = surface.anchored_rect_fit([x, y, 0.0, 0.0], Side::Bottom, Align::Start, 2.0);
        layer.push(positioned);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

/// Attaches a right-click handler that reports the click position in window points.
pub fn context_menu_target<S: 'static>(
    target: El,
    f: impl Fn(&mut S, f32, f32, &mut Tx) + 'static,
) -> El {
    target.on_secondary_press(move |s: &mut S, press, tx| f(s, press.x, press.y, tx))
}
