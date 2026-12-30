//! Interactive demos: Button, SegmentedControl, ToggleGroup, CopyButton.

use rune::{El, Tx, col, el, row, text};
use rune_components::{Button, ButtonVariant, CopyButton, SegmentedControl, Theme, ToggleGroup};
use rune_icons as ic;

use crate::state::SiteState;
use crate::ui::demo_card;

const BUTTON_CODE: &str = r#"Button::new("主要按钮")
    .variant(ButtonVariant::Primary)
    .on_press(|s: &mut State| s.clicks += 1)
    .build(&theme)"#;

const SEGMENT_CODE: &str = r#"SegmentedControl::new(["日", "周", "月"], Some(s.segment))
    .label("时间范围")
    .width(Some(260.0))
    .on_pick(|s: &mut State, index, _| s.segment = index)
    .build(&theme)"#;

const TOGGLE_CODE: &str = r#"ToggleGroup::new(["加粗", "斜体", "下划线"], &s.toggles)
    .label("文字样式")
    .on_toggle(|s: &mut State, index, pressed, _| {
        if let Some(slot) = s.toggles.get_mut(index) { *slot = pressed; }
    })
    .build(&theme)"#;

const COPY_CODE: &str = r#"CopyButton::new("rune-components")
    .label("复制")
    .on_copy(|s: &mut State, _| s.copy_count += 1)
    .build(&theme)"#;

pub fn button(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .items_center()
                .child(
                    Button::new("主要按钮")
                        .variant(ButtonVariant::Primary)
                        .on_press(|s: &mut SiteState| s.demo.clicks += 1)
                        .build(t)
                        .key("demo-btn-primary"),
                )
                .child(
                    Button::new("次要按钮")
                        .variant(ButtonVariant::Secondary)
                        .build(t),
                )
                .child(Button::new("柔和").variant(ButtonVariant::Soft).build(t))
                .child(Button::new("描边").variant(ButtonVariant::Outline).build(t))
                .child(Button::new("幽灵").variant(ButtonVariant::Ghost).build(t))
                .child(Button::new("危险").variant(ButtonVariant::Danger).build(t))
                .child(Button::new("链接").variant(ButtonVariant::Link).build(t)),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(10.0)
                .items_center()
                .child(Button::new("带图标").icon(&ic::CHECK).build(t))
                .child(Button::new("加载中").loading(true).build(t))
                .child(Button::new("禁用").disabled(true).build(t))
                .child(
                    text(format!("主按钮已点击 {} 次", s.demo.clicks))
                        .font(t.typography.small)
                        .color(t.colors.text_muted)
                        .key("demo-button-clicks"),
                ),
        );
    vec![demo_card(
        t,
        "button",
        "按钮变体",
        "七种变体、图标、加载与禁用态全部由 Theme 驱动；点击主按钮可交互。",
        preview,
        Some(BUTTON_CODE),
    )]
}

pub fn segmented_control(s: &SiteState, t: &Theme) -> Vec<El> {
    let labels = ["日", "周", "月"];
    let preview = col()
        .gap(10.0)
        .items_start()
        .child(
            SegmentedControl::new(labels, Some(s.demo.segment))
                .label("时间范围")
                .width(Some(260.0))
                .on_pick(|s: &mut SiteState, index, _| s.demo.segment = index)
                .build(t)
                .key("demo-segment"),
        )
        .child(
            text(format!(
                "已选：{}",
                labels[s.demo.segment.min(labels.len() - 1)]
            ))
            .font(t.typography.small)
            .color(t.colors.text_muted)
            .key("demo-segment-value"),
        );
    vec![demo_card(
        t,
        "segment",
        "分段控件",
        "单选分段器，点击或方向键切换，受控状态由应用持有。",
        preview,
        Some(SEGMENT_CODE),
    )]
}

pub fn toggle_group(s: &SiteState, t: &Theme) -> Vec<El> {
    let active = s.demo.toggles.iter().filter(|on| **on).count();
    let preview = col()
        .gap(10.0)
        .items_start()
        .child(
            ToggleGroup::new(["加粗", "斜体", "下划线"], &s.demo.toggles)
                .label("文字样式")
                .on_toggle(|s: &mut SiteState, index, pressed, _| {
                    if let Some(slot) = s.demo.toggles.get_mut(index) {
                        *slot = pressed;
                    }
                })
                .build(t)
                .key("demo-toggles"),
        )
        .child(
            text(format!("已启用 {active} / 3"))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("demo-toggles-value"),
        );
    vec![demo_card(
        t,
        "toggle-group",
        "切换组",
        "多选切换按钮，适合加粗 / 斜体这类格式开关。",
        preview,
        Some(TOGGLE_CODE),
    )]
}

pub fn copy_button(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(10.0)
        .child(
            el().padding(10.0)
                .px(12.0)
                .radius(t.radius.md)
                .fill(t.colors.surface_sunken)
                .border(1.0, t.colors.border_subtle)
                .child(
                    text("rune-components")
                        .font(t.typography.mono)
                        .color(t.colors.text),
                ),
        )
        .child(
            CopyButton::new("rune-components")
                .label("复制")
                .on_copy(|s: &mut SiteState, _: &mut Tx| s.demo.copy_count += 1)
                .build(t)
                .key("demo-copy"),
        )
        .child(
            text(format!("已复制 {} 次", s.demo.copy_count))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("demo-copy-value"),
        );
    vec![demo_card(
        t,
        "copy",
        "复制按钮",
        "点击后图标短暂切换为对勾，并触发 on_copy 回调。",
        preview,
        Some(COPY_CODE),
    )]
}
