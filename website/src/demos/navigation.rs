//! Interactive demos: Tabs, Breadcrumb, Pagination, Steps and Dropdown.

use rune::{El, Tx, col, el, row, text};
use rune_components::{
    Breadcrumb, Button, ButtonVariant, Dropdown, MenuItem, Pagination, SegmentedControl, StepItem, Steps,
    TabItem, TabVariant, Tabs, Theme,
};
use rune_icons as ic;
use rune_tokens::ControlSize;

use crate::state::SiteState;
use crate::ui::demo_card;

const TABS_CODE: &str = r#"Tabs::new("workspace", items, Some(s.tab.as_str()))
    .variant(TabVariant::Card) // Line · Bar · Card · Segment
    .placement(TabPlacement::Top) // Top · Bottom · Left · Right
    .size(ControlSize::Regular)
    .on_select(|s: &mut State, id, _| s.tab = id.to_owned())
    .build(&theme)"#;

const CRUMB_CODE: &str = r#"Breadcrumb::new()
    .link("首页", |s: &mut State| s.last_action = "面包屑：首页".into())
    .link("组件", |s: &mut State| s.last_action = "面包屑：组件".into())
    .current("Breadcrumb")
    .build(&theme)"#;

const PAGE_CODE: &str = r#"Pagination::new("members", s.page, 12)
    .total(128, "项")
    .siblings(1)
    .on_change(|s: &mut State, page, _| s.page = page)
    .build(&theme)"#;

const STEPS_CODE: &str = r#"Steps::new("release", [StepItem::new("创建"), StepItem::new("审核"), StepItem::new("发布")], s.step)
    .on_select(|s: &mut State, index, _| s.step = index)
    .build(&theme)"#;

const DROPDOWN_CODE: &str = r#"Dropdown::new("workspace-menu")
    .trigger(trigger)
    .open(s.menu_open)
    .width(220.0)
    .on_close(|s: &mut State| s.menu_open = false)
    .group("工作区")
    .item(MenuItem::new("rename", "重命名").icon(&icons::PENCIL).shortcut("F2"))
    .item(MenuItem::new("duplicate", "复制").icon(&icons::COPY))
    .separator()
    .item(MenuItem::new("delete", "删除").icon(&icons::TRASH).danger(true))
    .on_select(|s: &mut State, id, _: &mut Tx| s.last_action = format!("菜单：{id}"))
    .build(&theme, &mut layer)"#;

fn readout(t: &Theme, key: &'static str, message: String) -> El {
    text(message)
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key(key)
}

pub fn tabs(s: &SiteState, t: &Theme) -> Vec<El> {
    let variant = match s.demo.tab_variant {
        1 => TabVariant::Bar,
        2 => TabVariant::Card,
        3 => TabVariant::Segment,
        _ => TabVariant::Line,
    };
    let items = vec![
        TabItem::new("overview", "概览").icon(&ic::LAYOUT_GRID),
        TabItem::new("members", "成员").count("3"),
        TabItem::new("settings", "设置"),
    ];
    let strip = Tabs::new("demo-tabs", items, Some(s.demo.tab.as_str()))
        .variant(variant)
        .on_select(|s: &mut SiteState, id, _| s.demo.tab = id.to_owned())
        .build(t)
        .key("demo-tabs");
    let body = match s.demo.tab.as_str() {
        "members" => "成员可以在这里被邀请与管理。",
        "settings" => "工作区设置对所有项目生效。",
        _ => "工作区概览：项目、动态与最近文件。",
    };
    let card = variant == TabVariant::Card;
    let mut body_el = el()
        .w_full()
        .padding(14.0)
        .radius(t.radius.lg)
        .fill(if card { t.colors.surface } else { t.colors.surface_sunken });
    if card {
        body_el = body_el.border(1.0, t.colors.border_subtle);
    }
    let picker = SegmentedControl::new(["Line", "Bar", "Card", "Segment"], Some(s.demo.tab_variant))
        .key("demo-tab-variant")
        .on_pick(|s: &mut SiteState, index, _| s.demo.tab_variant = index)
        .build(t);
    let preview = col()
        .w_full()
        .gap(10.0)
        .child(picker)
        .child(strip)
        .child(body_el.child(
            text(body.to_owned())
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .wrap()
                .key("demo-tabs-body"),
        ))
        .child(readout(
            t,
            "demo-tabs-value",
            format!("当前标签：{}", s.demo.tab),
        ));
    vec![demo_card(
        t,
        "tabs",
        "标签页",
        "四种形态（Line / Bar / Card / Segment）、可拖拽与可关闭的标签栏，切换时内容区同步更新。",
        preview,
        Some(TABS_CODE),
    )]
}

pub fn breadcrumb(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            Breadcrumb::new()
                .link("首页", |s: &mut SiteState| {
                    s.demo.last_action = "面包屑：首页".to_owned()
                })
                .link("组件", |s: &mut SiteState| {
                    s.demo.last_action = "面包屑：组件".to_owned()
                })
                .current("Breadcrumb")
                .build(t)
                .key("demo-breadcrumb"),
        )
        .child(readout(
            t,
            "demo-breadcrumb-value",
            format!("最近操作：{}", s.demo.last_action),
        ));
    vec![demo_card(
        t,
        "breadcrumb",
        "面包屑",
        "展示层级路径，前序节点可点击。",
        preview,
        Some(CRUMB_CODE),
    )]
}

pub fn pagination(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            Pagination::new("demo-pagination", s.demo.page, 12)
                .total(128, "项")
                .siblings(1)
                .on_change(|s: &mut SiteState, page, _| s.demo.page = page)
                .build(t)
                .key("demo-pagination"),
        )
        .child(readout(
            t,
            "demo-pagination-value",
            format!("当前第 {} 页（共 12 页）", s.demo.page.clamp(1, 12)),
        ));
    vec![demo_card(
        t,
        "pagination",
        "分页",
        "含省略号、相邻页与总数摘要的分页器。",
        preview,
        Some(PAGE_CODE),
    )]
}

pub fn steps(s: &SiteState, t: &Theme) -> Vec<El> {
    let current = s.demo.step.min(3);
    let preview = col()
        .w_full()
        .gap(10.0)
        .child(
            Steps::new(
                "demo-steps",
                [
                    StepItem::new("创建").description("12 月 20 日"),
                    StepItem::new("审核").description("12 月 22 日"),
                    StepItem::new("发布").description("待处理"),
                    StepItem::new("完成"),
                ],
                current,
            )
            .on_select(|s: &mut SiteState, index, _| s.demo.step = index)
            .build(t)
            .key("demo-steps"),
        )
        .child(readout(
            t,
            "demo-steps-value",
            format!(
                "当前第 {} / 4 步（点击已完成或未开始的步骤可切换）",
                current + 1
            ),
        ));
    vec![demo_card(
        t,
        "steps",
        "步骤条",
        "横向步骤指示器，已完成与待执行步骤可点击跳转。",
        preview,
        Some(STEPS_CODE),
    )]
}

pub fn dropdown(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let trigger = Button::new("更多操作")
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Small)
        .trailing_icon(&ic::CHEVRON_DOWN)
        .on_press(|s: &mut SiteState| s.demo.dropdown_open = !s.demo.dropdown_open)
        .build(t)
        .key("demo-dropdown-trigger");
    let trigger_el = Dropdown::new("demo-dropdown")
        .trigger(trigger)
        .label("工作区操作")
        .open(s.demo.dropdown_open)
        .width(220.0)
        .on_close(|s: &mut SiteState| s.demo.dropdown_open = false)
        .group("工作区")
        .item(
            MenuItem::new("rename", "重命名")
                .icon(&ic::PENCIL)
                .shortcut("F2"),
        )
        .item(MenuItem::new("duplicate", "复制").icon(&ic::COPY))
        .separator()
        .item(
            MenuItem::new("delete", "删除工作区")
                .icon(&ic::TRASH)
                .danger(true),
        )
        .on_select(|s: &mut SiteState, id, _: &mut Tx| {
            s.demo.dropdown_open = false;
            s.demo.last_action = format!("菜单：{id}");
        })
        .build(t, layer);
    let preview = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(12.0)
        .child(trigger_el)
        .child(readout(
            t,
            "demo-dropdown-value",
            format!("最近操作：{}", s.demo.last_action),
        ));
    vec![demo_card(
        t,
        "dropdown",
        "下拉菜单",
        "带分组、快捷键与危险项的锚定菜单。",
        preview,
        Some(DROPDOWN_CODE),
    )]
}
