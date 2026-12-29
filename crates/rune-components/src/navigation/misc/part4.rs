
use super::*;

impl<'a> Sidebar<'a> {
    pub fn new(key: impl Into<String>, items: &'a [SidebarItem]) -> Self {
        Self {
            key: key.into(),
            items,
            selected: None,
            collapsed: false,
            collapsible: false,
            width: 232.0,
            header: None,
            footer: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn selected(mut self, selected: Option<&str>) -> Self {
        self.selected = selected.map(str::to_owned);
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Shows a collapse/expand toggle at the bottom.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Expanded width in points (default 232); collapsed width is 56.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.collapsible = true;
        self.on_toggle = Some(press_action(f));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let collapsed = self.collapsed;
        let width = if collapsed { 56.0 } else { self.width };
        let mut nav = col().key("items").w_full().gap(2.0);
        let mut current_group: Option<&str> = None;
        for item in self.items {
            if let Some(group) = item.group.as_deref() {
                if !collapsed && current_group != Some(group) {
                    nav = nav.child(
                        text(group.to_owned())
                            .key(format!("group-{}", key_slug(group)))
                            .font(t.typography.caption.tracking(0.06))
                            .color(c.text_subtle)
                            .px(8.0)
                            .pt(10.0)
                            .pb(2.0),
                    );
                }
                current_group = Some(group);
            }
            let selected = self.selected.as_deref() == Some(item.id.as_str());
            let mut visual = row()
                .key(format!("item-{}", key_slug(&item.id)))
                .w_full()
                .h(32.0)
                .px(if collapsed { 0.0 } else { 10.0 })
                .gap(8.0)
                .items_center()
                .justify_center_or_start(collapsed)
                .radius(t.radius.md)
                .fill(if selected { c.accent_soft } else { Color::TRANSPARENT });
            if !item.disabled && !selected {
                visual = visual.hover_fill(c.surface_hover);
            }
            if let Some(icon) = item.icon {
                visual = visual.child(glyph(
                    icon,
                    16.0,
                    if item.disabled { c.text_disabled } else if selected { c.text_accent } else { c.text_muted },
                ));
            }
            if !collapsed {
                visual = visual.child(
                    text(item.label.clone())
                        .font(if selected { t.typography.ui_strong } else { t.typography.ui })
                        .color(if item.disabled { c.text_disabled } else if selected { c.text_accent } else { c.text })
                        .grow(1.0)
                        .truncate(),
                );
                if let Some(badge) = &item.badge {
                    visual = visual.child(
                        el()
                            .h(18.0)
                            .px(6.0)
                            .center()
                            .radius(Radius::FULL)
                            .fill(if selected { c.accent } else { c.surface_sunken })
                            .child(
                                text(badge.clone())
                                    .font(t.typography.caption)
                                    .color(if selected { c.text_on_accent } else { c.text_muted }),
                            ),
                    );
                }
            }
            let mut acts = Acts::new();
            if let Some(select) = &self.on_select
                && !item.disabled {
                    select(&item.id, &mut acts);
                }
            let mut button = HeadlessButton::new(visual)
                .label(item.label.clone())
                .disabled(item.disabled)
                .with_acts(acts)
                .build()
                .a11y_selected(selected)
                .focus_selected(selected);
            if collapsed {
                button = button.help(item.label.clone());
            }
            nav = nav.child(t.focus(button).key(format!("{}-{}", self.key, key_slug(&item.id))));
        }

        let mut sidebar = col()
            .key(self.key.clone())
            .h_full()
            .animated_width(width, t.motion.disclosure)
            .clip_x()
            .gap(8.0)
            .padding(if collapsed { 8.0 } else { 12.0 })
            .fill(c.canvas)
            .border_sides([0.0, 1.0, 0.0, 0.0], c.border_subtle);
        if let Some(header) = self.header {
            sidebar = sidebar.child(header);
        }
        let nav_key = format!("{}-nav-scroll", self.key);
        let viewport = col().key(&nav_key).scroll(rune::ScrollSpec { stick_bottom: false }).child(nav);
        sidebar = sidebar.child(with_scroll_bar(viewport, &nav_key, ScrollAxis::Vertical, t).grow(1.0).min_h(0.0));
        if let Some(footer) = self.footer {
            sidebar = sidebar.child(footer);
        }
        if self.collapsible {
            let mut acts = Acts::new();
            if let Some(toggle) = &self.on_toggle {
                toggle(&mut acts);
            }
            let icon_static: &'static Icon = if collapsed { &rune_icons::CHEVRON_RIGHT } else { &rune_icons::CHEVRON_LEFT };
            let button = row()
                .key(format!("{}-toggle", self.key))
                .role("button")
                .label(t.labels.toggle_sidebar.clone())
                .w_full()
                .h(32.0)
                .gap(8.0)
                .items_center()
                .justify_center_or_start(collapsed)
                .px(if collapsed { 0.0 } else { 10.0 })
                .radius(t.radius.md)
                .hover_fill(c.surface_hover)
                .press_fill(c.surface_active)
                .child(glyph(icon_static, 14.0, c.text_muted));
            let button = if collapsed {
                button
            } else {
                button.child(text(t.labels.collapse.clone()).font(t.typography.small).color(c.text_muted))
            };
            sidebar = sidebar.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
        }
        sidebar
    }
}

pub(super) trait JustifyHelper {
    fn justify_center_or_start(self, centered: bool) -> Self;
}

impl JustifyHelper for El {
    fn justify_center_or_start(self, centered: bool) -> Self {
        if centered {
            self.justify_center()
        } else {
            self.items_center()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_slots_collapse_middle_pages() {
        let slots = page_items(10, 20, 1);
        let rendered: Vec<String> = slots
            .into_iter()
            .map(|s| match s {
                PageSlot::Page(p) => p.to_string(),
                PageSlot::Ellipsis(side) => format!("…{side}"),
            })
            .collect();
        assert_eq!(rendered, vec!["1", "…start", "9", "10", "11", "…end", "20"]);

        let small = page_items(2, 5, 1);
        assert_eq!(small.len(), 5);
        let edge = page_items(1, 12, 1);
        let rendered: Vec<String> = edge
            .into_iter()
            .map(|s| match s {
                PageSlot::Page(p) => p.to_string(),
                PageSlot::Ellipsis(_) => "…".to_owned(),
            })
            .collect();
        assert_eq!(rendered, vec!["1", "2", "…", "12"]);
    }
}

#[cfg(test)]
mod sidebar_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct Nav {
        collapsed: bool,
        items: Vec<SidebarItem>,
    }

    fn nav_view(s: &Nav, _: &mut Cx<Nav>) -> El {
        let t = Theme::dark();
        row().key("root").size(400.0, 300.0).child(
            Sidebar::new("nav", &s.items)
                .collapsed(s.collapsed)
                .width(220.0)
                .on_toggle(|s: &mut Nav| s.collapsed = !s.collapsed)
                .build(&t),
        )
    }

    #[test]
    fn sidebar_collapse_animates_its_width() {
        let items = vec![
            SidebarItem::new("home", "Home").icon(&rune_icons::HOME),
            SidebarItem::new("inbox", "Inbox").icon(&rune_icons::INBOX).badge("3"),
        ];
        let mut rt = Runtime::new(Nav { collapsed: false, items }, nav_view, (400.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let mut t = 0.0;
        for _ in 0..3 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let expanded = rt.presented("nav").expect("sidebar").0;
        assert!((expanded[2] - 220.0).abs() < 1.0, "starts expanded: {expanded:?}");
        rt.click("nav-toggle");
        let mid = rt.presented("nav").expect("sidebar").0;
        for _ in 0..60 {
            t += 1.0 / 60.0;
            rt.frame(t);
        }
        let collapsed = rt.presented("nav").expect("sidebar").0;
        assert!((collapsed[2] - 56.0).abs() < 1.0, "settles at the collapsed width: {collapsed:?}");
        assert!(
            mid[2] > 56.5 && mid[2] < 219.5,
            "width is mid-flight right after the toggle: expanded {expanded:?}, mid {mid:?}, collapsed {collapsed:?}"
        );
    }
}
