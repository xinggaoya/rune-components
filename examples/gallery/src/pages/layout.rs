//! Layout page: breadcrumbs, pagination, steps, split view, menubar, anchor, reorderable tabs
//! and the advanced table (filter row, grouping, pagination, footer aggregates).

use rune::{El, col, el, row, text};
use rune_components::{
    Anchor, AnchorItem, Breadcrumb, FloatButton, MasterDetail, Menubar, MenubarMenu, MenuItem, NavigationStack,
    Pagination, SplitView, StepItem, Steps, Table, TableAggregate, TableAlign, TableColumn, TableFilter, TableRow,
    TabItem, Tabs, Theme,
};

use crate::state::{MEMBERS, State};
use crate::ui::{columns, page, panel};

fn menus() -> Vec<MenubarMenu> {
    vec![
        MenubarMenu::new("file", "File")
            .item(MenuItem::new("new", "New file").shortcut("cmd+n"))
            .item(MenuItem::new("open", "Open…").shortcut("cmd+o"))
            .separator()
            .item(MenuItem::new("save", "Save").shortcut("cmd+s")),
        MenubarMenu::new("edit", "Edit").item(MenuItem::new("undo", "Undo").shortcut("cmd+z")).item(MenuItem::new("redo", "Redo").shortcut("cmd+shift+z")),
        MenubarMenu::new("view", "View").item(MenuItem::new("zoom-in", "Zoom in")).item(MenuItem::new("zoom-out", "Zoom out")),
    ]
}

fn toc() -> Vec<AnchorItem> {
    vec![
        AnchorItem::new("sec-overview", "Overview"),
        AnchorItem::new("sec-tokens", "Tokens").level(2),
        AnchorItem::new("sec-components", "Components").level(2),
        AnchorItem::new("sec-tables", "Tables"),
        AnchorItem::new("sec-layout", "Layout"),
    ]
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let x = &s.extra;

    // ---- floating action button ----
    FloatButton::new("layout-fab", &rune_icons::PLUS)
        .label("New")
        .tooltip("Create item")
        .on_press(|s: &mut State, _| s.last_action = "Floating action".to_owned())
        .build(t, layer);

    // ---- menubar overlay ----
    let menubar = Menubar::new("app-menu", menus())
        .open(x.menubar_open.as_deref())
        .on_open(|s: &mut State, id, _| s.extra.menubar_open = id.map(str::to_owned))
        .on_select(|s: &mut State, id, _| s.last_action = format!("Menu: {id}"))
        .build(t, layer);

    // ---- advanced table ----
    let mut adv = s.extra.adv_table.clone();
    let filter_text = s.extra.filter_name.text.trim().to_owned();
    if !filter_text.is_empty() {
        adv.set_filter("name", filter_text);
    }
    // Client-side sort driven by the table state (ascending first click, then descending).
    let mut ordered: Vec<&crate::state::MemberRow> = MEMBERS.iter().collect();
    if let Some(sort) = adv.sort() {
        let column = sort.column.as_str();
        ordered.sort_by(|a, b| {
            let ord = match column {
                "commits" => a.commits.cmp(&b.commits),
                "status" => a.status.cmp(b.status),
                "team" => a.team.cmp(b.team),
                _ => a.name.cmp(b.name),
            };
            if sort.direction == rune_components::SortDirection::Descending { ord.reverse() } else { ord }
        });
    }
    let table = Table::new(
        "team-table",
        [
            TableColumn::new("name", "Member").sortable(true).filterable(true),
            TableColumn::new("team", "Team"),
            TableColumn::new("status", "Status").width(110.0).sortable(true),
            TableColumn::new("commits", "Commits").width(110.0).align(TableAlign::End).sortable(true).footer(TableAggregate::Sum),
        ],
        ordered.iter().map(|m| TableRow::new(m.id, [m.name, m.team, m.status, &m.commits.to_string()])),
    )
    .state(&adv)
    .filters([TableFilter::new("name", &s.extra.filter_name).placeholder("Filter by name…")])
    .on_filter_edit(|s: &mut State, _column| &mut s.extra.filter_name)
    .group_by("team")
    .pagination(true)
    .footer(true)
    .density(rune_components::TableDensity::Compact)
    .selectable(true)
    .on_group_toggle(|s: &mut State, group, _| { s.extra.adv_table.toggle_group(group); })
    .on_page(|s: &mut State, page, _| s.extra.adv_table.set_page(page))
    .on_sort(|s: &mut State, column, _, _| { s.extra.adv_table.toggle_sort(column); })
    .on_select(|s: &mut State, key, on, _| s.extra.adv_table.set_row(key, on))
    .on_select_all(|s: &mut State, on, _| { let keys: Vec<String> = MEMBERS.iter().map(|m| m.id.to_owned()).collect(); s.extra.adv_table.select_all(&keys, on); })
    .build(t);

    // ---- reorderable + scrollable tabs ----
    let tabs = Tabs::new(
        "work-tabs",
        x.drag_tabs.iter().map(|id| {
            let label = match id.as_str() {
                "overview" => "Overview",
                "members" => "Members",
                "settings" => "Settings",
                "billing" => "Billing",
                _ => "Logs",
            };
            TabItem::new(id.clone(), label)
        }),
        Some(x.drag_tab.as_str()),
    )
    .reorderable(true)
    .scrollable(true)
    .on_select(|s: &mut State, id, _| s.extra.drag_tab = id.to_owned())
    .on_reorder(|s: &mut State, id, to, _| {
        if let Some(from) = s.extra.drag_tabs.iter().position(|t| t == id) {
            let item = s.extra.drag_tabs.remove(from);
            let to = to.min(s.extra.drag_tabs.len());
            s.extra.drag_tabs.insert(to, item);
        }
    })
    .build(t);

    let split = el().w_full().h(180.0).child(
        SplitView::new("split", x.split_ratio)
            .min_ratio(0.2)
            .max_ratio(0.8)
            .first(col().key("pane-a").w_full().h_full().padding(12.0).gap(6.0).radius(t.radius.md).fill(t.colors.surface).border(1.0, t.colors.border_subtle).child(text("Sidebar pane").font(t.typography.ui_strong).color(t.colors.text)).child(text("Drag the divider").font(t.typography.caption).color(t.colors.text_muted)))
            .second(col().key("pane-b").w_full().h_full().padding(12.0).gap(6.0).radius(t.radius.md).fill(t.colors.surface).border(1.0, t.colors.border_subtle).child(text("Content pane").font(t.typography.ui_strong).color(t.colors.text)).child(text(format!("Ratio: {:.2}", x.split_ratio)).font(t.typography.caption).color(t.colors.text_muted)))
            .on_ratio(|s: &mut State, ratio, _| s.extra.split_ratio = ratio)
            .build(t),
    );

    page(
        t,
        "Layout",
        "Breadcrumbs, pagination, steps, split view, menubar, anchors, reorderable tabs and the advanced table.",
        vec![
            panel(t, "Advanced table (filter, group, paginate, aggregate)", vec![table]),
            panel(t, "Navigation stack & master-detail", vec![
                columns(
                    NavigationStack::new("settings-stack", [
                        ("Settings", text("Root page").font(t.typography.small).color(t.colors.text_muted)),
                        ("Notifications", col().gap(4.0).child(text("Notification preferences").font(t.typography.ui_strong).color(t.colors.text)).child(text("Email, push and digest settings.").font(t.typography.small).color(t.colors.text_muted))),
                    ]).show_header(true).build(t),
                    MasterDetail::new("inbox", col().w_full().gap(4.0).padding(10.0).radius(t.radius.md).fill(t.colors.surface).border(1.0, t.colors.border_subtle).child(text("Inbox").font(t.typography.small_strong).color(t.colors.text)).child(text("3 conversations").font(t.typography.caption).color(t.colors.text_muted)))
                        .master_width(150.0)
                        .detail(Some(col().w_full().padding(10.0).child(text("Selected conversation").font(t.typography.ui).color(t.colors.text))))
                        .on_close_detail(|s: &mut State| s.last_action = "Detail closed".to_owned())
                        .build(t),
                ),
            ]),
            panel(t, "Navigation trails", vec![
                Breadcrumb::new().link("Home", |s: &mut State| s.last_action = "Breadcrumb: Home".to_owned()).link("Projects", |s: &mut State| s.last_action = "Breadcrumb: Projects".to_owned()).current("Rune Components").build(t),
                columns(
                    col().gap(8.0).items_start().child(Pagination::new("members-page", s.extra.page, 12).total(128, "members").siblings(1).on_change(|s: &mut State, page, _| s.extra.page = page).build(t)),
                    col().gap(8.0).items_start().child(Steps::new("checkout", [StepItem::new("Cart").description("3 items"), StepItem::new("Address"), StepItem::new("Payment"), StepItem::new("Review")], 1).build(t)),
                ),
                Steps::new("vertical-steps", [StepItem::new("Created").description("Dec 20"), StepItem::new("Reviewed").description("Dec 22"), StepItem::new("Published").description("Pending")], 1).vertical().build(t),
            ]),
            panel(t, "Menubar", vec![
                menubar,
                text(format!("Menu choice: {}", s.last_action)).font(t.typography.small).color(t.colors.text_muted).key("layout-last"),
            ]),
            columns(
                panel(t, "Split view", vec![split]),
                panel(t, "Anchor", vec![
                    row().gap(16.0).items_start().children([
                        el().w(180.0).child(Anchor::new("toc", toc()).active(x.anchor_active.as_deref()).on_select(|s: &mut State, id, _| s.extra.anchor_active = Some(id.to_owned())).build(t)),
                        col().gap(4.0).children([
                            text("Overview").font(t.typography.small_strong).color(t.colors.text).key("sec-overview"),
                            text("Tokens").font(t.typography.small).color(t.colors.text_muted).key("sec-tokens"),
                            text("Components").font(t.typography.small).color(t.colors.text_muted).key("sec-components"),
                            text("Tables").font(t.typography.small).color(t.colors.text_muted).key("sec-tables"),
                            text("Layout").font(t.typography.small).color(t.colors.text_muted).key("sec-layout"),
                        ]),
                    ]),
                ]),
            ),
            panel(t, "Reorderable & scrollable tabs", vec![tabs, text(format!("Active tab: {}", x.drag_tab)).font(t.typography.small).color(t.colors.text_muted).key("drag-tab-value")]),
        ],
    )
}

