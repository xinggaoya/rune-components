//! Interactive demos: Toolbar, LineChart, BarChart, PieChart and AnsiLog.

use rune::{El, col, el, row, text};
use rune_components::{
    AnsiLog, BarChart, Button, ButtonVariant, LineChart, PieChart, Series, Slice, Theme, Toolbar,
};
use rune_icons as ic;
use rune_tokens::ControlSize;

use crate::state::SiteState;
use crate::ui::demo_card;

const TOOLBAR_CODE: &str = r#"Toolbar::new()
    .label("编辑工具栏")
    .child(Button::new("加粗").variant(ButtonVariant::Soft).size(ControlSize::Small).icon(&icons::BOLD).build(&theme))
    .child(Button::new("斜体").variant(ButtonVariant::Ghost).size(ControlSize::Small).icon(&icons::ITALIC).build(&theme))
    .child(el().grow(1.0))
    .child(Button::new("保存").variant(ButtonVariant::Soft).size(ControlSize::Small).icon(&icons::SAVE).build(&theme))
    .build(&theme)"#;

const LINE_CODE: &str = r#"LineChart::new("traffic", labels, [
    Series::new("访问量", [120.0, 180.0, 150.0, 220.0, 260.0, 210.0, 290.0]),
    Series::new("注册量", [18.0, 28.0, 22.0, 36.0, 44.0, 38.0, 52.0]),
])
.area(true)
.height(200.0)
.build(&theme)"#;

const BAR_CODE: &str = r#"BarChart::new("revenue", ["Q1", "Q2", "Q3", "Q4"], [
    Series::new("新签", [42.0, 58.0, 64.0, 81.0]),
    Series::new("续约", [30.0, 36.0, 41.0, 48.0]),
])
.height(200.0)
.build(&theme)"#;

const PIE_CODE: &str = r#"PieChart::new("share", [
    Slice::new("桌面端", 52.0),
    Slice::new("移动端", 31.0),
    Slice::new("平板", 11.0),
    Slice::new("其他", 6.0),
])
.donut(true)
.size(160.0)
.build(&theme)"#;

const ANSI_CODE: &str = r#"AnsiLog::new("\u{1b}[32m✔\u{1b}[0m 12 tests passed\n\u{1b}[31m✖\u{1b}[0m build failed")
    .max_height(140.0)
    .build(&theme)"#;

pub fn toolbar(s: &SiteState, t: &Theme) -> Vec<El> {
    let bold = Button::new("加粗")
        .variant(if s.demo.toolbar_bold {
            ButtonVariant::Soft
        } else {
            ButtonVariant::Ghost
        })
        .size(ControlSize::Small)
        .icon(&ic::BOLD)
        .on_press(|s: &mut SiteState| s.demo.toolbar_bold = !s.demo.toolbar_bold)
        .build(t)
        .key("demo-toolbar-bold");
    let italic = Button::new("斜体")
        .variant(if s.demo.toolbar_italic {
            ButtonVariant::Soft
        } else {
            ButtonVariant::Ghost
        })
        .size(ControlSize::Small)
        .icon(&ic::ITALIC)
        .on_press(|s: &mut SiteState| s.demo.toolbar_italic = !s.demo.toolbar_italic)
        .build(t)
        .key("demo-toolbar-italic");
    let save = Button::new("保存")
        .variant(ButtonVariant::Soft)
        .size(ControlSize::Small)
        .icon(&ic::SAVE)
        .on_press(|s: &mut SiteState| s.demo.last_action = "已保存草稿".to_owned())
        .build(t)
        .key("demo-toolbar-save");
    let bar = Toolbar::new()
        .label("编辑工具栏")
        .child(bold)
        .child(italic)
        .child(el().grow(1.0))
        .child(save)
        .build(t)
        .key("demo-toolbar");
    let preview = col().w_full().gap(10.0).child(bar).child(
        text(format!(
            "加粗：{} · 斜体：{} · 最近操作：{}",
            if s.demo.toolbar_bold { "开" } else { "关" },
            if s.demo.toolbar_italic { "开" } else { "关" },
            s.demo.last_action
        ))
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key("demo-toolbar-value"),
    );
    vec![demo_card(
        t,
        "toolbar",
        "工具栏",
        "横向工具栏条，可混排切换按钮、弹性占位与操作按钮。",
        preview,
        Some(TOOLBAR_CODE),
    )]
}

pub fn line_chart(t: &Theme) -> Vec<El> {
    let labels = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    let chart = LineChart::new(
        "demo-traffic",
        labels,
        [
            Series::new("访问量", [120.0, 180.0, 150.0, 220.0, 260.0, 210.0, 290.0]),
            Series::new("注册量", [18.0, 28.0, 22.0, 36.0, 44.0, 38.0, 52.0]),
        ],
    )
    .area(true)
    .height(200.0)
    .build(t);
    vec![demo_card(
        t,
        "line-chart",
        "折线图 / 面积图",
        "多系列矢量折线，支持面积填充与悬停提示。",
        col().w_full().child(chart),
        Some(LINE_CODE),
    )]
}

pub fn bar_chart(t: &Theme) -> Vec<El> {
    let chart = BarChart::new(
        "demo-revenue",
        ["Q1", "Q2", "Q3", "Q4"],
        [
            Series::new("新签", [42.0, 58.0, 64.0, 81.0]),
            Series::new("续约", [30.0, 36.0, 41.0, 48.0]),
        ],
    )
    .height(200.0)
    .build(t);
    vec![demo_card(
        t,
        "bar-chart",
        "柱状图",
        "分组柱状图，适合季度对比与分类统计。",
        col().w_full().child(chart),
        Some(BAR_CODE),
    )]
}

pub fn pie_chart(t: &Theme) -> Vec<El> {
    let chart = PieChart::new(
        "demo-share",
        [
            Slice::new("桌面端", 52.0),
            Slice::new("移动端", 31.0),
            Slice::new("平板", 11.0),
            Slice::new("其他", 6.0),
        ],
    )
    .donut(true)
    .size(160.0)
    .build(t);
    let preview = row()
        .w_full()
        .items_center()
        .gap(20.0)
        .flex_wrap()
        .child(chart)
        .children([
            text("桌面端 52%")
                .font(t.typography.small)
                .color(t.colors.text_muted),
            text("移动端 31%")
                .font(t.typography.small)
                .color(t.colors.text_muted),
            text("平板 11%")
                .font(t.typography.small)
                .color(t.colors.text_muted),
            text("其他 6%")
                .font(t.typography.small)
                .color(t.colors.text_muted),
        ]);
    vec![demo_card(
        t,
        "pie-chart",
        "饼图 / 环形图",
        "矢量扇区渲染，donut(true) 切换为环形图。",
        preview,
        Some(PIE_CODE),
    )]
}

pub fn ansi_log(t: &Theme) -> Vec<El> {
    const ANSI: &str = "\u{1b}[32m✔\u{1b}[0m 12 tests passed\n\u{1b}[33m⚠\u{1b}[0m 1 warning in table.rs\n\u{1b}[31m✖\u{1b}[0m build failed: \u{1b}[1;31mexit code 1\u{1b}[0m\n\u{1b}[36m→\u{1b}[0m run `cargo check` for details";
    let preview = col()
        .w_full()
        .child(AnsiLog::new(ANSI).max_height(140.0).build(t));
    let _ = t.colors;
    vec![demo_card(
        t,
        "ansi-log",
        "ANSI 日志",
        "解析 ANSI 颜色与样式序列的终端日志视图，可限制最大高度并滚动。",
        preview,
        Some(ANSI_CODE),
    )]
}
