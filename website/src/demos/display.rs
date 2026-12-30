//! Interactive demos: Icon grid, Badge, Alert, Accordion, Progress, Table, Statistic, CodeBlock.

use rune::{El, Tx, col, el, icon, row, text};
use rune_components::{
    Accordion, AccordionItem, Alert, Badge, BadgeVariant, Button, ButtonVariant, Callout,
    CodeBlock, Empty, Progress, Slider, SortDirection, Statistic, Table, TableAlign, TableCell,
    TableColumn, TableRow, Theme, Trend,
};
use rune_tokens::{ControlSize, Tone};

use crate::state::SiteState;
use crate::ui::demo_card;

const MEMBERS: [(&str, &str, &str, &str, u32, &str); 6] = [
    (
        "maya",
        "Maya Chen",
        "Staff engineer",
        "Platform",
        128,
        "Active",
    ),
    ("tomas", "Tomas Rivera", "Designer", "Design", 64, "Active"),
    (
        "lena",
        "Lena Fischer",
        "Product manager",
        "Product",
        21,
        "Away",
    ),
    ("arjun", "Arjun Patel", "Engineer", "Platform", 93, "Active"),
    ("sofia", "Sofia Rossi", "Engineer", "Growth", 12, "Offline"),
    (
        "noah",
        "Noah Williams",
        "Engineering manager",
        "Platform",
        47,
        "Active",
    ),
];

const ICON_CODE: &str = r#"for icon in rune_icons::ALL {
    row()
        .child(rune::icon(icon, 20.0))
        .child(text(icon.name));
}"#;

const BADGE_CODE: &str = r#"Badge::new("成功").tone(Tone::Success).dot().build(&theme)
Badge::new("强调").tone(Tone::Accent).variant(BadgeVariant::Solid).build(&theme)"#;

const ALERT_CODE: &str = r#"Alert::new("有可用更新")
    .tone(Tone::Info)
    .description("v0.3.0 已发布，包含新组件与修复。")
    .action(Button::new("安装").variant(ButtonVariant::Secondary).size(ControlSize::Small).build(&theme))
    .closable()
    .on_close(|s: &mut State| s.alert_visible = false)
    .build(&theme)"#;

const ACCORDION_CODE: &str = r#"Accordion::new(items, &s.open_sections)
    .on_toggle(|s: &mut State, id, open, _| {
        if open { s.open_sections.push(id.to_owned()); }
        else { s.open_sections.retain(|x| x != id); }
    })
    .build(&theme)"#;

const PROGRESS_CODE: &str = r#"Progress::new(Some(s.progress))
    .label("存储空间")
    .show_value()
    .build(&theme)"#;

const TABLE_CODE: &str = r#"Table::new("members", columns, rows)
    .state(&s.table)
    .selectable(true)
    .on_sort(|s: &mut State, column, _, _| s.table.toggle_sort(column))
    .on_select(|s: &mut State, key, on, _| s.table.set_row(key, on))
    .build(&theme)"#;

const STATISTIC_CODE: &str = r#"Statistic::new("月收入", "48,290")
    .prefix("¥")
    .trend(Trend::Up, "+12.4% 环比")
    .build(&theme)"#;

const CODE_BLOCK_CODE: &str = r#"CodeBlock::new(source)
    .language("rust")
    .title("greet.rs")
    .build(&theme)"#;

fn readout(t: &Theme, key: &'static str, message: String) -> El {
    text(message)
        .font(t.typography.small)
        .color(t.colors.text_muted)
        .key(key)
}

pub fn icon_grid(t: &Theme) -> Vec<El> {
    let c = &t.colors;
    let tiles = rune_icons::ALL
        .iter()
        .map(|entry| {
            let glyph = *entry;
            col()
                .w(78.0)
                .items_center()
                .gap(4.0)
                .padding(6.0)
                .child(icon(glyph, 20.0).color(c.text))
                .child(
                    text(glyph.name.to_owned())
                        .font(t.typography.caption)
                        .color(c.text_subtle)
                        .truncate(),
                )
        })
        .collect::<Vec<_>>();
    let preview = col()
        .w_full()
        .gap(10.0)
        .child(row().w_full().flex_wrap().gap(4.0).children(tiles))
        .child(readout(
            t,
            "demo-icon-count",
            format!(
                "共 {} 个 16px 描边图标；IconRegistry::by_name(\"search\") 可按名查找。",
                rune_icons::ALL.len()
            ),
        ));
    vec![demo_card(
        t,
        "icon",
        "图标集",
        "101 个 16px 描边图标，全部是 rune::Icon 静态量，颜色跟随 currentColor。",
        preview,
        Some(ICON_CODE),
    )]
}

pub fn badge(t: &Theme) -> Vec<El> {
    let tones = [
        Tone::Neutral,
        Tone::Accent,
        Tone::Success,
        Tone::Warning,
        Tone::Danger,
        Tone::Info,
    ];
    let label = |tone: Tone| match tone {
        Tone::Neutral => "中性",
        Tone::Accent => "强调",
        Tone::Success => "成功",
        Tone::Warning => "警告",
        Tone::Danger => "危险",
        Tone::Info => "信息",
    };
    let soft = row().w_full().flex_wrap().gap(8.0).children(
        tones
            .into_iter()
            .map(|tone| Badge::new(label(tone)).tone(tone).dot().build(t)),
    );
    let solid = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .children(tones.into_iter().map(|tone| {
            Badge::new(label(tone))
                .tone(tone)
                .variant(BadgeVariant::Solid)
                .build(t)
        }));
    let outline = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .items_center()
        .children([
            Badge::new("描边")
                .tone(Tone::Accent)
                .variant(BadgeVariant::Outline)
                .build(t),
            Badge::new("12 条").tone(Tone::Neutral).build(t),
        ]);
    let preview = col()
        .w_full()
        .gap(10.0)
        .child(soft)
        .child(solid)
        .child(outline);
    vec![demo_card(
        t,
        "badge",
        "徽章",
        "六种语义语气 × 柔和 / 实心 / 描边三种形态。",
        preview,
        Some(BADGE_CODE),
    )]
}

pub fn alert(s: &SiteState, t: &Theme) -> Vec<El> {
    let mut items = col().w_full().gap(10.0);
    if s.demo.alert_visible {
        items = items.child(
            Alert::new("有可用更新")
                .tone(Tone::Info)
                .description("v0.3.0 已发布，包含新组件与修复。")
                .action(
                    Button::new("安装")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .on_press(|s: &mut SiteState| s.demo.last_action = "已点击安装".to_owned())
                        .build(t),
                )
                .closable()
                .on_close(|s: &mut SiteState| s.demo.alert_visible = false)
                .build(t)
                .key("demo-alert-update"),
        );
    } else {
        items = items.child(
            Button::new("恢复提示")
                .variant(ButtonVariant::Soft)
                .size(ControlSize::Small)
                .on_press(|s: &mut SiteState| s.demo.alert_visible = true)
                .build(t)
                .key("demo-alert-restore"),
        );
    }
    items = items
        .child(
            Alert::new("更改已保存")
                .tone(Tone::Success)
                .description("工作区设置已更新。")
                .build(t),
        )
        .child(
            Alert::new("存储即将用满")
                .tone(Tone::Warning)
                .description("已使用套餐存储的 92%。")
                .build(t),
        )
        .child(
            Alert::new("部署失败")
                .tone(Tone::Danger)
                .description("构建退出码 1，请查看日志。")
                .build(t),
        )
        .child(
            Callout::new("键盘提示")
                .tone(Tone::Accent)
                .description("点击顶栏「搜索组件…」可打开命令面板，输入组件名即可跳转。")
                .build(t),
        );
    vec![demo_card(
        t,
        "alert",
        "警告与提示",
        "四种语气、可关闭的横幅，以及轻量的 Callout 提示块。",
        items,
        Some(ALERT_CODE),
    )]
}

pub fn accordion(s: &SiteState, t: &Theme) -> Vec<El> {
    let items = vec![
        AccordionItem::new("shipping", "配送与运费")
            .description("配送时效与承运商")
            .content(
                text("订单会在两个工作日内发货，承运商揽收后会通过邮件发送物流单号。")
                    .font(t.typography.small)
                    .color(t.colors.text_muted)
                    .wrap()
                    .w_full(),
            ),
        AccordionItem::new("returns", "退换与退款")
            .description("30 天无理由退货")
            .content(
                text("未拆封商品可在 30 天内退回并按原支付方式全额退款。")
                    .font(t.typography.small)
                    .color(t.colors.text_muted)
                    .wrap()
                    .w_full(),
            ),
        AccordionItem::new("warranty", "质保")
            .description("两年有限质保")
            .content(
                text("质保详情请联系客服。")
                    .font(t.typography.small)
                    .color(t.colors.text_muted),
            ),
    ];
    let accordion = Accordion::new(items, &s.demo.open_sections)
        .on_toggle(|s: &mut SiteState, id, open, _| {
            if open {
                if !s.demo.open_sections.iter().any(|x| x == id) {
                    s.demo.open_sections.push(id.to_owned());
                }
            } else {
                s.demo.open_sections.retain(|x| x != id);
            }
        })
        .key("demo-accordion")
        .build(t);
    let preview = col().w_full().gap(8.0).child(accordion).child(readout(
        t,
        "demo-accordion-value",
        format!("已展开 {} 项", s.demo.open_sections.len()),
    ));
    vec![demo_card(
        t,
        "accordion",
        "折叠面板",
        "可多项展开的内容面板，展开状态由应用持有。",
        preview,
        Some(ACCORDION_CODE),
    )]
}

pub fn progress(s: &SiteState, t: &Theme) -> Vec<El> {
    let preview = col()
        .w_full()
        .gap(14.0)
        .items_start()
        .child(
            Progress::new(Some(s.demo.progress))
                .label("存储空间")
                .show_value()
                .build(t)
                .key("demo-progress"),
        )
        .child(
            Progress::new(Some(0.82))
                .label("成功阈值")
                .tone(Tone::Success)
                .show_value()
                .height(6.0)
                .build(t),
        )
        .child(
            Slider::new("demo-progress-slider", s.demo.progress)
                .range(0.0..=1.0)
                .step(0.05)
                .label("调整进度")
                .show_value()
                .width(Some(340.0))
                .on_change(|s: &mut SiteState, value, _| s.demo.progress = value)
                .build(t)
                .key("demo-progress-slider"),
        );
    vec![demo_card(
        t,
        "progress",
        "进度条",
        "确定态进度条与语气，配合滑块实时联动。",
        preview,
        Some(PROGRESS_CODE),
    )]
}

fn sorted_members(
    s: &SiteState,
) -> Vec<(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u32,
    &'static str,
)> {
    let mut rows: Vec<_> = MEMBERS.to_vec();
    if let Some(sort) = s.demo.table.sort() {
        match sort.column.as_str() {
            "name" => rows.sort_by(|a, b| a.1.cmp(b.1)),
            "role" => rows.sort_by(|a, b| a.2.cmp(b.2)),
            "team" => rows.sort_by(|a, b| a.3.cmp(b.3)),
            "commits" => rows.sort_by_key(|r| r.4),
            _ => {}
        }
        if sort.direction == SortDirection::Descending {
            rows.reverse();
        }
    }
    rows
}

pub fn table(s: &SiteState, t: &Theme) -> Vec<El> {
    let columns = vec![
        TableColumn::new("name", "成员").sortable(true),
        TableColumn::new("role", "角色").sortable(true),
        TableColumn::new("team", "团队").sortable(true).width(110.0),
        TableColumn::new("commits", "提交")
            .sortable(true)
            .align(TableAlign::End)
            .width(80.0),
        TableColumn::new("status", "状态").width(100.0),
    ];
    let rows: Vec<TableRow> = if s.demo.table_empty {
        Vec::new()
    } else {
        sorted_members(s)
            .into_iter()
            .map(|(id, name, role, team, commits, status)| {
                let tone = match status {
                    "Active" => Tone::Success,
                    "Away" => Tone::Warning,
                    _ => Tone::Neutral,
                };
                TableRow::new(
                    id,
                    vec![
                        TableCell::text(name),
                        TableCell::text(role),
                        TableCell::text(team),
                        TableCell::text(commits.to_string()),
                        TableCell::el(Badge::new(status).tone(tone).dot().build(t)),
                    ],
                )
            })
            .collect()
    };
    let row_count = rows.len();
    let table_el = Table::new("demo-members-table", columns, rows)
        .state(&s.demo.table)
        .selectable(true)
        .on_sort(
            |s: &mut SiteState, column, _: Option<SortDirection>, _: &mut Tx| {
                s.demo.table.toggle_sort(column);
            },
        )
        .on_select(|s: &mut SiteState, key, selected, _: &mut Tx| {
            s.demo.table.set_row(key, selected)
        })
        .on_select_all(|s: &mut SiteState, selected, _: &mut Tx| {
            let keys: Vec<String> = MEMBERS.iter().map(|m| m.0.to_owned()).collect();
            s.demo.table.select_all(&keys, selected);
        })
        .empty(
            Empty::new()
                .compact(true)
                .title("暂无成员")
                .description("邀请成员后会显示在这里。")
                .build(t),
        )
        .build(t)
        .key("demo-members-table");
    let toggle_label = if s.demo.table_empty {
        "显示数据"
    } else {
        "显示空状态"
    };
    let preview = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.0)
                .flex_wrap()
                .child(readout(
                    t,
                    "demo-table-status",
                    format!("{row_count} 行 · 已选 {} 项", s.demo.table.selected_count()),
                ))
                .child(el().grow(1.0))
                .child(
                    Button::new(toggle_label)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .on_press(|s: &mut SiteState| s.demo.table_empty = !s.demo.table_empty)
                        .build(t)
                        .key("demo-table-toggle"),
                ),
        )
        .child(table_el);
    vec![demo_card(
        t,
        "table",
        "数据表格",
        "可排序、可多选、带空状态与横向滚动的数据表。",
        preview,
        Some(TABLE_CODE),
    )]
}

pub fn statistic(t: &Theme) -> Vec<El> {
    let preview = row()
        .w_full()
        .flex_wrap()
        .gap(28.0)
        .items_start()
        .children([
            Statistic::new("月收入", "48,290")
                .prefix("¥")
                .trend(Trend::Up, "+12.4% 环比")
                .build(t),
            Statistic::new("流失率", "2.1%")
                .tone(Tone::Danger)
                .trend(Trend::Down, "-0.4 个百分点")
                .build(t),
            Statistic::new("席位", "128")
                .suffix("/ 150")
                .trend(Trend::Flat, "无变化")
                .build(t),
        ]);
    vec![demo_card(
        t,
        "statistic",
        "统计数值",
        "带前后缀与趋势说明的指标展示。",
        preview,
        Some(STATISTIC_CODE),
    )]
}

pub fn code_block(t: &Theme) -> Vec<El> {
    const SOURCE: &str = "fn greet(name: &str) -> String {\n    // Build a greeting\n    format!(\"Hello, {name}!\")\n}\n\nlet total = 40 + 2;";
    let preview = col().w_full().child(
        CodeBlock::new(SOURCE)
            .language("rust")
            .title("greet.rs")
            .build(t),
    );
    vec![demo_card(
        t,
        "code-block",
        "代码块",
        "内置标题、语言标签与复制按钮的代码展示块。",
        preview,
        Some(CODE_BLOCK_CODE),
    )]
}
