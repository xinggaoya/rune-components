
use super::*;

/// One row of a [`Sidebar`].
#[derive(Clone, Debug)]
pub struct SidebarItem {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) icon: Option<&'static Icon>,
    pub(super) badge: Option<String>,
    pub(super) group: Option<String>,
    pub(super) disabled: bool,
}

impl SidebarItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, badge: None, group: None, disabled: false }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Trailing count or text pill.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Section heading shown above the first item of the group.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub(super) type SelectIdFn = Rc<dyn Fn(&str, &mut Acts)>;

/// Collapsible application sidebar with grouped rows, icons, badges and header/footer slots.
///
/// ```ignore
/// Sidebar::new("main-nav", &s.nav_items)
///     .selected(Some(s.page.as_str()))
///     .collapsed(s.sidebar_collapsed)
///     .collapsible(true)
///     .on_toggle(|s: &mut App| s.sidebar_collapsed = !s.sidebar_collapsed)
///     .on_select(|s: &mut App, id, _: &mut Tx| s.open(id))
///     .build(&theme)
/// ```
/// Alias of [`Sidebar`], matching the `Sidenav` name used in the component catalog.
pub type Sidenav<'a> = Sidebar<'a>;

pub struct Sidebar<'a> {
    pub(super) key: String,
    pub(super) items: &'a [SidebarItem],
    pub(super) selected: Option<String>,
    pub(super) collapsed: bool,
    pub(super) collapsible: bool,
    pub(super) width: f32,
    pub(super) header: Option<El>,
    pub(super) footer: Option<El>,
    pub(super) on_select: Option<SelectIdFn>,
    pub(super) on_toggle: Option<Rc<dyn Fn(&mut Acts)>>,
}
