//! Interactive demos: Dialog, Drawer, Toast, Tooltip and Popover.

use rune::{El, col, row, text};
use rune_components::{
    Button, ButtonVariant, Checkbox, Dialog, Drawer, DrawerSide, Popover, Switch, TextInput, Theme,
    Toast, ToastRegion, Tooltip,
};
use rune_icons as ic;
use rune_tokens::{ControlSize, Tone};

use crate::demos::ToastKind;
use crate::state::SiteState;
use crate::ui::demo_card;

const DIALOG_CODE: &str = r#"Dialog::new("create-workspace", "创建工作区")
    .description("工作区用于组织项目、成员与计费。")
    .open(s.dialog_open)
    .on_close(|s: &mut State| s.dialog_open = false)
    .width(440.0)
    .body_padded(true)
    .focus_return("open-dialog")
    .child(text("工作区"))
    .child(name_input)
    .footer(footer)
    .build(&theme, &mut layer)"#;

const DRAWER_CODE: &str = r#"Drawer::new("filters-drawer", "筛选")
    .side(DrawerSide::Right)
    .width(320.0)
    .open(s.drawer_open)
    .on_close(|s: &mut State| s.drawer_open = false)
    .child(text("按团队与状态筛选成员。"))
    .footer(footer)
    .build(&theme, &mut layer)"#;

const TOAST_CODE: &str = r#"if let Some(kind) = s.toast {
    layer.push(
        ToastRegion::new()
            .toast(
                Toast::new("工作区已创建")
                    .description("新的工作区已就绪。")
                    .tone(Tone::Success)
                    .on_close(|s: &mut State| s.toast = None)
                    .build(&theme),
            )
            .build(),
    );
}"#;

const TOOLTIP_CODE: &str = r#"let copy = Button::new("复制").icon(&icons::COPY).build(&theme);
Tooltip::new("复制到剪贴板")
    .shortcut("ctrl+c")
    .trigger(copy)
    .build(&theme)"#;

const POPOVER_CODE: &str = r#"Popover::new("filters-popover")
    .trigger(trigger)
    .title("筛选")
    .description("细化结果列表。")
    .open(s.popover_open)
    .on_close(|s: &mut State| s.popover_open = false)
    .width(260.0)
    .child(filters)
    .build(&theme, &mut layer)"#;

fn readout(t: &Theme, key: &'static str, message: String) -> El {
    text(message)
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key(key)
}

pub fn dialog(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let open = Button::new("打开对话框")
        .variant(ButtonVariant::Primary)
        .on_press(|s: &mut SiteState| s.demo.dialog_open = true)
        .build(t)
        .key("demo-open-dialog");
    let name_input = TextInput::new(&s.demo.dialog_name)
        .label("工作区名称")
        .placeholder("Acme Inc.")
        .width(None)
        .on_edit(|s: &mut SiteState| &mut s.demo.dialog_name)
        .build(t)
        .key("demo-dialog-name");
    let footer = row()
        .gap(8.0)
        .items_center()
        .justify_end()
        .child(
            Button::new("取消")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut SiteState| s.demo.dialog_open = false)
                .build(t)
                .key("demo-dialog-cancel"),
        )
        .child(
            Button::new("创建工作区")
                .variant(ButtonVariant::Primary)
                .on_press(|s: &mut SiteState| {
                    s.demo.dialog_open = false;
                    s.demo.last_action = "对话框已确认".to_owned();
                })
                .build(t)
                .key("demo-dialog-confirm"),
        );
    Dialog::new("demo-dialog", "创建工作区")
        .description("工作区用于组织项目、成员与计费。")
        .open(s.demo.dialog_open)
        .on_close(|s: &mut SiteState| s.demo.dialog_open = false)
        .width(440.0)
        .body_padded(true)
        .focus_return("demo-open-dialog")
        .child(text("工作区").font(t.typography.label).color(t.colors.text))
        .child(name_input)
        .footer(footer)
        .build(t, layer);
    let preview = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(10.0)
        .child(open)
        .child(readout(
            t,
            "demo-dialog-value",
            format!("最近操作：{}", s.demo.last_action),
        ));
    vec![demo_card(
        t,
        "dialog",
        "对话框",
        "带焦点圈闭、Esc 关闭与关闭后焦点归还的模态对话框。",
        preview,
        Some(DIALOG_CODE),
    )]
}

pub fn drawer(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let open = Button::new("打开抽屉")
        .variant(ButtonVariant::Secondary)
        .on_press(|s: &mut SiteState| s.demo.drawer_open = true)
        .build(t)
        .key("demo-open-drawer");
    Drawer::new("demo-drawer", "筛选")
        .side(DrawerSide::Right)
        .width(320.0)
        .description("按团队与状态筛选成员。")
        .open(s.demo.drawer_open)
        .on_close(|s: &mut SiteState| s.demo.drawer_open = false)
        .child(
            text("团队：Platform · 状态：Active")
                .font(t.typography.small)
                .color(t.colors.text_muted),
        )
        .footer(
            row().gap(8.0).children([
                Button::new("重置")
                    .variant(ButtonVariant::Secondary)
                    .on_press(|s: &mut SiteState| s.demo.drawer_open = false)
                    .build(t)
                    .key("demo-drawer-reset"),
                Button::new("应用")
                    .on_press(|s: &mut SiteState| {
                        s.demo.drawer_open = false;
                        s.demo.last_action = "筛选已应用".to_owned();
                    })
                    .build(t)
                    .key("demo-drawer-apply"),
            ]),
        )
        .build(t, layer);
    let preview = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(10.0)
        .child(open)
        .child(readout(
            t,
            "demo-drawer-value",
            format!("最近操作：{}", s.demo.last_action),
        ));
    vec![demo_card(
        t,
        "drawer",
        "抽屉",
        "从屏幕右侧滑出的侧边面板，适合筛选与详情。",
        preview,
        Some(DRAWER_CODE),
    )]
}

fn toast_el(kind: ToastKind, t: &Theme) -> El {
    let (title, desc, tone) = match kind {
        ToastKind::Success => ("工作区已创建", "新的工作区已就绪。", Tone::Success),
        ToastKind::Info => ("提示", "点击创建后会发送邀请。", Tone::Info),
        ToastKind::Warning => ("存储即将用满", "已使用套餐存储的 92%。", Tone::Warning),
        ToastKind::Danger => ("部署失败", "构建退出码 1。", Tone::Danger),
    };
    Toast::new(title)
        .description(desc)
        .tone(tone)
        .on_close(|s: &mut SiteState| s.demo.toast = None)
        .build(t)
}

pub fn toast(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    if let Some(kind) = s.demo.toast {
        layer.push(ToastRegion::new().toast(toast_el(kind, t)).build());
    }
    let trigger =
        |label: &'static str, key: &'static str, kind: ToastKind, variant: ButtonVariant| -> El {
            Button::new(label)
                .variant(variant)
                .size(ControlSize::Small)
                .on_press(move |s: &mut SiteState| {
                    s.demo.toast_count += 1;
                    s.demo.toast = Some(kind);
                })
                .build(t)
                .key(key)
        };
    let preview = col()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .items_center()
                .children([
                    trigger(
                        "成功",
                        "demo-toast-success",
                        ToastKind::Success,
                        ButtonVariant::Soft,
                    ),
                    trigger(
                        "信息",
                        "demo-toast-info",
                        ToastKind::Info,
                        ButtonVariant::Secondary,
                    ),
                    trigger(
                        "警告",
                        "demo-toast-warning",
                        ToastKind::Warning,
                        ButtonVariant::Soft,
                    ),
                    trigger(
                        "危险",
                        "demo-toast-danger",
                        ToastKind::Danger,
                        ButtonVariant::Danger,
                    ),
                ]),
        )
        .child(readout(
            t,
            "demo-toast-count",
            format!(
                "已显示通知 {} 条（ToastRegion 挂载在 OverlayHost 上）",
                s.demo.toast_count
            ),
        ));
    vec![demo_card(
        t,
        "toast",
        "轻提示",
        "右下角的瞬时通知，可带描述、语气与关闭回调。",
        preview,
        Some(TOAST_CODE),
    )]
}

pub fn tooltip(t: &Theme) -> Vec<El> {
    let copy = Button::new("复制")
        .variant(ButtonVariant::Secondary)
        .icon(&ic::COPY)
        .build(t)
        .key("demo-tooltip-copy");
    let with_tip = Tooltip::new("复制到剪贴板")
        .shortcut("ctrl+c")
        .trigger(copy)
        .build(t);
    let save = Button::new("保存")
        .variant(ButtonVariant::Soft)
        .build(t)
        .key("demo-tooltip-save");
    let with_keys = Tooltip::new("保存更改")
        .shortcut("ctrl+s")
        .trigger(save)
        .build(t);
    let info = Tooltip::new("提示会在指针停留后出现，并可用快捷键补充说明。").build(t);
    let preview = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap(12.0)
                .child(with_tip)
                .child(with_keys),
        )
        .child(
            row().w_full().items_center().gap(8.0).child(info).child(
                text("把指针悬停在上方按钮或图标上查看提示。")
                    .font(t.typography.small)
                    .color(t.colors.text_muted),
            ),
        );
    vec![demo_card(
        t,
        "tooltip",
        "工具提示",
        "悬停或聚焦时出现，可用 shortcut 展示快捷键。",
        preview,
        Some(TOOLTIP_CODE),
    )]
}

pub fn popover(s: &SiteState, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
    let trigger = Button::new("筛选")
        .variant(ButtonVariant::Secondary)
        .icon(&ic::FILTER)
        .on_press(|s: &mut SiteState| s.demo.popover_open = !s.demo.popover_open)
        .build(t)
        .key("demo-popover-trigger");
    let filters = col().w_full().gap(10.0).children([
        Checkbox::new(true).label("仅看我的任务").build(t),
        Checkbox::new(false).label("本周到期").build(t),
        Switch::new(true).label("显示已完成").build(t),
        row().gap(8.0).items_center().justify_end().child(
            Button::new("应用")
                .variant(ButtonVariant::Soft)
                .size(ControlSize::Small)
                .on_press(|s: &mut SiteState| {
                    s.demo.popover_open = false;
                    s.demo.last_action = "筛选已应用".to_owned();
                })
                .build(t)
                .key("demo-popover-apply"),
        ),
    ]);
    let trigger_el = Popover::new("demo-popover")
        .trigger(trigger)
        .title("筛选")
        .description("细化结果列表。")
        .open(s.demo.popover_open)
        .on_close(|s: &mut SiteState| s.demo.popover_open = false)
        .width(260.0)
        .child(filters)
        .build(t, layer);
    let preview = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(12.0)
        .child(trigger_el)
        .child(readout(
            t,
            "demo-popover-value",
            format!("最近操作：{}", s.demo.last_action),
        ));
    vec![demo_card(
        t,
        "popover",
        "气泡卡片",
        "锚定在触发器旁的富内容面板，自动翻转并夹紧在窗口内。",
        preview,
        Some(POPOVER_CODE),
    )]
}
