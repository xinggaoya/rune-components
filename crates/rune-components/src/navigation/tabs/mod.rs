//! Tabs: an accessible tab strip with line, bar, card and segmented styles.

mod render;

use std::rc::Rc;

use rune::{El, Icon, Tx, TxHandler};
use rune_headless::Acts;
use rune_tokens::{ControlSize, Theme};

/// Visual treatment of a [`Tabs`] strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabVariant {
    /// Minimal underline tabs over a hairline divider (default).
    #[default]
    Line,
    /// Accent label with a thick rounded indicator bar and no divider.
    Bar,
    /// Connected, bordered folder tabs with rounded outer corners.
    Card,
    /// Raised capsule inside a recessed track (segmented control style); always laid out
    /// horizontally.
    Segment,
}

/// Edge of the content area where the tab strip sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabPlacement {
    /// Strip above the content, indicator on the bottom edge (default).
    #[default]
    Top,
    /// Strip below the content, indicator on the top edge.
    Bottom,
    /// Strip left of the content, indicator on the right edge.
    Left,
    /// Strip right of the content, indicator on the left edge.
    Right,
}

/// What activates a tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabTrigger {
    /// Click, `Space` or `Enter` activates a tab (default).
    #[default]
    Click,
    /// Moving the pointer onto a tab activates it as well.
    Hover,
}

/// Main-axis distribution of tabs for the `Line` and `Bar` variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabJustify {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// One tab in a [`Tabs`] strip.
#[derive(Clone, Debug)]
pub struct TabItem {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
    count: Option<String>,
    disabled: bool,
    closable: bool,
}

impl TabItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            disabled: false,
            closable: false,
        }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Small counter pill after the label.
    pub fn count(mut self, count: impl Into<String>) -> Self {
        self.count = Some(count.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a close button after the tab.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Tab strip with selectable variants, placement, sizes, roving arrow-key navigation, close and
/// add buttons, drag reordering and overflow scrolling.
///
/// ```ignore
/// Tabs::new("workspace", [
///     TabItem::new("overview", "Overview"),
///     TabItem::new("members", "Members").count("8"),
///     TabItem::new("settings", "Settings").closable(true),
/// ], Some(s.tab.as_str()))
/// .variant(TabVariant::Card)
/// .size(ControlSize::Regular)
/// .addable(true)
/// .on_select(|s: &mut App, id, _: &mut Tx| s.tab = id.to_owned())
/// .on_close(|s: &mut App, id, _: &mut Tx| s.close_tab(id))
/// .on_add(|s: &mut App, _: &mut Tx| s.add_tab())
/// .build(&theme)
/// ```
/// Alias of [`Tabs`], matching the `TabStrip` name used in the component catalog.
pub type TabStrip = Tabs;

pub struct Tabs {
    key: String,
    tabs: Vec<TabItem>,
    selected: Option<String>,
    on_select: Option<Rc<dyn Fn(&str, &mut Acts)>>,
    hover_select: Option<Rc<dyn Fn(&str) -> TxHandler>>,
    on_close: Option<Rc<dyn Fn(&str, &mut Acts)>>,
    on_add: Option<Rc<dyn Fn(&mut Acts)>>,
    on_reorder: Option<Rc<dyn Fn(&str, usize) -> TxHandler>>,
    variant: TabVariant,
    placement: TabPlacement,
    size: ControlSize,
    trigger: TabTrigger,
    justify: Option<TabJustify>,
    closable: bool,
    addable: bool,
    stretch: bool,
    reorderable: bool,
    scrollable: bool,
}

impl Tabs {
    pub fn new(
        key: impl Into<String>,
        tabs: impl IntoIterator<Item = TabItem>,
        selected: Option<&str>,
    ) -> Self {
        Self {
            key: key.into(),
            tabs: tabs.into_iter().collect(),
            selected: selected.map(str::to_owned),
            on_select: None,
            hover_select: None,
            on_close: None,
            on_add: None,
            on_reorder: None,
            variant: TabVariant::Line,
            placement: TabPlacement::Top,
            size: ControlSize::Regular,
            trigger: TabTrigger::Click,
            justify: None,
            closable: false,
            addable: false,
            stretch: false,
            reorderable: false,
            scrollable: false,
        }
    }

    /// Visual treatment of the strip. Defaults to [`TabVariant::Line`].
    pub fn variant(mut self, variant: TabVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Which edge of the content area the strip sits on. Defaults to [`TabPlacement::Top`];
    /// [`TabVariant::Segment`] always stays horizontal.
    pub fn placement(mut self, placement: TabPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Control size driving tab height, horizontal padding, icon size and label type.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Whether pointer hover can activate a tab in addition to click and keyboard.
    pub fn trigger(mut self, trigger: TabTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// Main-axis distribution for `Line` and `Bar` strips.
    pub fn justify(mut self, justify: TabJustify) -> Self {
        self.justify = Some(justify);
        self
    }

    /// Shows a close button on every tab in addition to per-item `.closable(true)`.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Shows an add button after the last tab; wire [`Tabs::on_add`].
    pub fn addable(mut self, addable: bool) -> Self {
        self.addable = addable;
        self
    }

    /// Called when the add button is pressed.
    pub fn on_add<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_add = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, tx));
        }));
        self
    }

    /// Called with the tab id when a tab is activated. Also reveals the selected tab in a
    /// scrollable strip.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let key = self.key.clone();
        let click = f.clone();
        let click_key = key.clone();
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = click.clone();
            let id = id.to_owned();
            let key = click_key.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                f(s, &id, tx);
                tx.scroll_into_view(format!("{}-tab-{}", key, crate::style::key_slug(&id)));
            });
        }));
        self.hover_select = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            let key = key.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                f(s, &id, tx);
                tx.scroll_into_view(format!("{}-tab-{}", key, crate::style::key_slug(&id)));
            })
        }));
        self
    }

    /// Called with the tab id when its close button is pressed.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    /// Shares the strip width equally between tabs.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// Lets tabs be dragged sideways to a new slot (the dragged tab follows the pointer on a
    /// live offset and springs back on release); wire Tabs::on_reorder. Vertical placements drag
    /// along the vertical axis.
    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// Called with the dragged tab id and its new 0-based index when dropped in a new slot.
    pub fn on_reorder<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, usize, &mut Tx) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.on_reorder = Some(Rc::new(move |id: &str, to: usize| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, to, tx))
        }));
        self
    }

    /// Puts the strip in a scroll viewport with edge fades when tabs overflow; the
    /// selected tab is scrolled into view on selection.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        render::build(self, t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};
    use rune_tokens::Theme;

    struct TabsState {
        selected: String,
        closed: Vec<String>,
        added: usize,
        variant: TabVariant,
        placement: TabPlacement,
    }

    fn view(s: &TabsState, _: &mut Cx<TabsState>) -> El {
        let t = Theme::light();
        let items = [
            TabItem::new("overview", "Overview"),
            TabItem::new("members", "Members").count("3"),
            TabItem::new("settings", "Settings").closable(true),
            TabItem::new("billing", "Billing").disabled(true),
        ];
        let strip = Tabs::new("t", items, Some(s.selected.as_str()))
            .variant(s.variant)
            .placement(s.placement)
            .addable(true)
            .on_select(|s: &mut TabsState, id, _| s.selected = id.to_owned())
            .on_close(|s: &mut TabsState, id, _| s.closed.push(id.to_owned()))
            .on_add(|s: &mut TabsState, _| s.added += 1)
            .build(&t);
        col().key("root").padding(16.0).child(strip)
    }

    fn runtime(variant: TabVariant, placement: TabPlacement) -> Runtime<TabsState> {
        let state = TabsState {
            selected: "overview".to_owned(),
            closed: Vec::new(),
            added: 0,
            variant,
            placement,
        };
        Runtime::new(state, view, (520.0, 280.0), Env::new(true, 1.0))
    }

    #[test]
    fn every_variant_selects_tabs_on_click() {
        for variant in [
            TabVariant::Line,
            TabVariant::Bar,
            TabVariant::Card,
            TabVariant::Segment,
        ] {
            let mut rt = runtime(variant, TabPlacement::Top);
            rt.frame(0.0);
            let keys: Vec<_> = rt.elements().into_iter().filter_map(|e| e.key).collect();
            for key in ["t-tab-overview", "t-tab-members", "t-tab-settings", "t-add"] {
                assert!(keys.iter().any(|k| k == key), "{variant:?} exposes {key}");
            }
            rt.click("t-tab-members");
            rt.frame(1.0 / 60.0);
            assert_eq!(
                rt.state.selected, "members",
                "{variant:?} selects the clicked tab"
            );
        }
    }

    #[test]
    fn close_and_add_buttons_fire_callbacks() {
        let mut rt = runtime(TabVariant::Card, TabPlacement::Top);
        rt.frame(0.0);
        rt.click("t-close-settings");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.closed, ["settings"]);
        rt.click("t-add");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.added, 1);
    }

    #[test]
    fn placements_keep_tabs_clickable_and_disable_pointer_activation_when_disabled() {
        for placement in [
            TabPlacement::Top,
            TabPlacement::Bottom,
            TabPlacement::Left,
            TabPlacement::Right,
        ] {
            let mut rt = runtime(TabVariant::Line, placement);
            rt.frame(0.0);
            rt.click("t-tab-settings");
            rt.frame(1.0 / 60.0);
            assert_eq!(
                rt.state.selected, "settings",
                "{placement:?} keeps tabs clickable"
            );
            rt.click("t-tab-billing");
            rt.frame(1.0 / 60.0);
            assert_eq!(
                rt.state.selected, "settings",
                "{placement:?} ignores disabled tabs"
            );
        }
    }
}
