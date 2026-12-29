
use super::*;

/// Edge a [`Drawer`] slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

/// Edge-anchored panel that slides over the page with a scrim.
///
/// ```ignore
/// Drawer::new("filters", "Filters")
///     .side(DrawerSide::Right)
///     .width(360.0)
///     .open(s.drawer_open)
///     .on_close(|s: &mut App| s.drawer_open = false)
///     .child(filter_body)
///     .footer(apply_row)
///     .build(&theme, &mut layer);
/// ```
pub struct Drawer {
    pub(super) key: String,
    pub(super) title: Option<String>,
    pub(super) description: Option<String>,
    pub(super) side: DrawerSide,
    pub(super) width: f32,
    pub(super) open: bool,
    pub(super) modal: bool,
    pub(super) closable: bool,
    pub(super) close_label: Option<String>,
    pub(super) padded: bool,
    pub(super) children: Vec<El>,
    pub(super) footer: Option<El>,
    pub(super) on_close: Option<CloseFactory>,
}

impl Drawer {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: Some(title.into()),
            description: None,
            side: DrawerSide::Right,
            width: 360.0,
            open: false,
            modal: true,
            closable: true,
            close_label: None,
            padded: true,
            children: Vec::new(),
            footer: None,
            on_close: None,
        }
    }

    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Panel width (Left/Right) or height (Top/Bottom) in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Called on Escape, an outside press or the close button.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(close_tx_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let horizontal = matches!(self.side, DrawerSide::Left | DrawerSide::Right);
        let (edge, transition) = match self.side {
            DrawerSide::Right => (Edge::Trailing, Transition::move_edge(Edge::Trailing)),
            DrawerSide::Left => (Edge::Leading, Transition::move_edge(Edge::Leading)),
            DrawerSide::Top => (Edge::Top, Transition::move_edge(Edge::Top)),
            DrawerSide::Bottom => (Edge::Bottom, Transition::move_edge(Edge::Bottom)),
        };
        let _ = edge;
        let mut panel = col().key("panel").fill(c.overlay).border(1.0, c.border).transition(transition);
        panel = if horizontal {
            
            panel.h_full().w(self.width).border_sides(match self.side {
                DrawerSide::Right => [0.0, 0.0, 0.0, 1.0],
                _ => [0.0, 1.0, 0.0, 0.0],
            }, c.border)
        } else {
            panel.w_full().h(self.width).border_sides(match self.side {
                DrawerSide::Top => [0.0, 0.0, 1.0, 0.0],
                _ => [1.0, 0.0, 0.0, 0.0],
            }, c.border)
        };
        panel = t.elevate(panel, ElevationLevel::Overlay);

        if self.title.is_some() || self.closable {
            let mut header = row().key("header").w_full().px(20.0).pt(18.0).pb(12.0).gap(12.0).items_start();
            let mut titles = col().key("titles").grow(1.0).min_w(0.0).gap(2.0);
            if let Some(title) = &self.title {
                titles = titles.child(text(title.clone()).font(t.typography.title).color(c.text));
            }
            if let Some(description) = &self.description {
                titles = titles.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
            }
            header = header.child(titles);
            if self.closable {
                let mut acts = Acts::new();
                if let Some(close) = &close {
                    acts.press_handler(close.clone());
                }
                let label = self.close_label.clone().unwrap_or_else(|| t.labels.close.clone());
                let button = IconButton::new(&rune_icons::X)
                    .label(label)
                    .variant(IconButtonVariant::Ghost)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key("close");
                header = header.child(button);
            }
            panel = panel.child(header);
        }
        let body = if self.padded {
            col().key("body").w_full().px(20.0).pb(18.0).gap(12.0)
        } else {
            col().key("body").w_full().gap(0.0)
        };
        let body = ScrollArea::vertical()
            .key(format!("{}-body-scroll", self.key))
            .child(body.children(self.children))
            .build(t)
            .w_full()
            .grow(1.0)
            .min_h(0.0);
        panel = panel.child(body);
        if let Some(footer) = self.footer {
            panel = panel
                .child(el().key("footer-rule").w_full().h(1.0).fill(c.border_subtle))
                .child(row().key("footer").w_full().px(20.0).py(14.0).gap(8.0).items_center().justify_end().child(footer));
        }

        let layer_box = match self.side {
            DrawerSide::Right => row().justify_end().items_start(),
            DrawerSide::Left => row().justify_start().items_start(),
            DrawerSide::Top => col().justify_start().items_center(),
            DrawerSide::Bottom => col().justify_end().items_center(),
        };
        let mut builder = HeadlessDialog::new(&self.key)
            .open(self.open)
            .modal(self.modal)
            .role("dialog")
            .click_outside(self.closable && self.modal)
            .escape_dismiss(self.closable)
            .close_disabled(false)
            .label(self.title.clone().unwrap_or_else(|| t.labels.drawer.clone()))
            .scrim(el().fill(c.scrim).transition(Transition::opacity()))
            .layer_box(layer_box)
            .content(panel);
        if let Some(description) = &self.description {
            builder = builder.description(description.clone());
        }
        if let Some(handler) = close {
            builder = builder.on_close_handler(handler);
        }
        builder.build(layer);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}
