//! Display+ page: avatars, statistics, descriptions, timeline, key caps, virtual lists, trees,
//! carousel, QR code, watermark, code block, markdown and the data grid.

use rune::{El, col, el, row, text};
use rune_components::{
    Avatar, AvatarGroup, AvatarShape, Carousel, CodeBlock, DataGrid, DataGridColumn, DataGridColumnAction, DataGridSelection, Descriptions,
    Kbd, Markdown, QRCode, Result, ResultStatus, Statistic, TableAggregate, TableAlign, Theme, Timeline, TimelineItem,
    Trend, Tree, TreeNode, TreeTable, TreeTableColumn, TreeTableRow, VirtualList, Watermark,
};
use rune_icons as ic;
use rune_tokens::Tone;

use crate::state::{GridMember, State};
use crate::ui::{columns, page, panel};

fn tree_nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new("src", "src")
            .child(
                TreeNode::new("components", "components")
                    .child(TreeNode::new("button", "button.rs"))
                    .child(TreeNode::new("table", "table.rs"))
                    .child(TreeNode::new("tree", "tree.rs")),
            )
            .child(TreeNode::new("lib", "lib.rs")),
        TreeNode::new("docs", "docs").child(TreeNode::new("readme", "README.md")),
        TreeNode::new("Cargo.toml", "Cargo.toml").icon(&ic::FILE_TEXT),
    ]
}

fn tree_table_rows() -> Vec<TreeTableRow> {
    vec![
        TreeTableRow::new("crates", ["crates/", "Directory", "—"])
            .child(TreeTableRow::new("tokens", ["rune-tokens", "Design tokens", "3 files"]))
            .child(TreeTableRow::new("components", ["rune-components", "Components", "42 files"]).child(TreeTableRow::new("table-rs", ["table.rs", "Table", "513 lines"]))),
        TreeTableRow::new("examples", ["examples/", "Directory", "—"]).child(TreeTableRow::new("gallery", ["gallery", "Component gallery", "14 files"])),
    ]
}

pub fn view(s: &State, t: &Theme) -> El {
    let x = &s.extra;
    let avatars = AvatarGroup::new()
        .names(["Maya Chen", "Tomas Rivera", "Lena Fischer", "Arjun Patel", "Sofia Rossi", "Noah Williams"])
        .max(4)
        .size(34.0)
        .build(t);
    page(
        t,
        "Display+",
        "Avatars, statistics, trees, virtualized lists, rich content blocks and the typed data grid.",
        vec![
            columns(
                panel(t, "Avatars", vec![
                    row().gap(10.0).items_center().children([
                        Avatar::new("Maya Chen").size(40.0).build(t),
                        Avatar::new("Release bot").icon(&ic::SPARKLES).size(40.0).build(t),
                        Avatar::new("Lena Fischer").shape(AvatarShape::Rounded).size(40.0).color(t.colors.info.solid).build(t),
                        Avatar::new("Noah Williams").shape(AvatarShape::Square).size(40.0).muted(true).build(t),
                    ]),
                    avatars,
                ]),
                panel(t, "Statistics", vec![
                    row().gap(24.0).items_start().children([
                        Statistic::new("Revenue", "48,290").prefix("$").trend(Trend::Up, "+12.4% vs last month").build(t),
                        Statistic::new("Churn", "2.1%").icon(&ic::ACTIVITY).tone(Tone::Danger).trend(Trend::Down, "-0.4 pts").build(t),
                        Statistic::new("Seats", "128").suffix("of 150").trend(Trend::Flat, "No change").build(t),
                    ]),
                ]),
            ),
            columns(
                panel(t, "Descriptions", vec![
                    Descriptions::new("account").columns(2).item("Plan", "Pro").item("Seats", "12").item("Region", "EU West").item("Renews", "Jan 4, 2027").item("Owner", "Maya Chen").item("SSO", "Enabled").build(t),
                ]),
                panel(t, "Timeline & key caps", vec![
                    Timeline::new("history")
                        .item(TimelineItem::new("Workspace created").time("09:12").tone(Tone::Success).icon(&ic::CHECK))
                        .item(TimelineItem::new("Invited 3 teammates").time("09:15").description("Maya, Tomas and Lena were added as editors."))
                        .item(TimelineItem::new("Deploy pending").time("now").tone(Tone::Accent).active(true)).build(t),
                    row().gap(8.0).items_center().children([
                        Kbd::new("cmd+k").build(t),
                        Kbd::new("cmd+shift+p").build(t),
                        Kbd::new("esc").tone(Tone::Neutral).build(t),
                        text("or").font(t.typography.caption).color(t.colors.text_subtle),
                        Kbd::new("enter").build(t),
                    ]),
                ]),
            ),
            columns(
                panel(t, "Result", vec![
                    Result::new(ResultStatus::Success, "Workspace provisioned").description("Everything is ready. Invite your team to get started.").extra(row().gap(8.0).children([rune_components::Button::new("Open workspace").build(t), rune_components::Button::new("View logs").variant(rune_components::ButtonVariant::Secondary).build(t)])).build(t),
                ]),
                panel(t, "Carousel", vec![
                    Carousel::new("gallery", [
                        col().size(560.0, 180.0).center().fill(t.colors.accent_soft).child(text("Design tokens").font(t.typography.title).color(t.colors.text_accent)),
                        col().size(560.0, 180.0).center().fill(t.colors.info.bg).child(text("Components").font(t.typography.title).color(t.colors.info.fg)),
                        col().size(560.0, 180.0).center().fill(t.colors.success.bg).child(text("Charts").font(t.typography.title).color(t.colors.success.fg)),
                    ], x.carousel).height(180.0).on_change(|s: &mut State, index, _| s.extra.carousel = index).build(t),
                ]),
            ),
            columns(
                panel(t, "Tree", vec![
                    Tree::new("files", &tree_nodes(), &x.tree).checkable(true).on_toggle(|s: &mut State, id, _| { s.extra.tree.toggle_expanded(id); }).on_select(|s: &mut State, id, _| s.extra.tree.select(id)).on_check(|s: &mut State, id, checked, _| s.extra.tree.set_checked(id, checked)).build(t),
                ]),
                panel(t, "Tree table", vec![
                    TreeTable::new("tree-table", [TreeTableColumn::new("Name"), TreeTableColumn::new("Kind").width(120.0), TreeTableColumn::new("Info").align(TableAlign::End)], &tree_table_rows(), &x.tree).on_toggle(|s: &mut State, id, _| { s.extra.tree.toggle_expanded(id); }).on_select(|s: &mut State, id, _| s.extra.tree.select(id)).build(t),
                ]),
            ),
            panel(t, "Virtual list (1,000 rows)", vec![{
                let vt = t.clone();
                el().h(220.0).w_full().child(
                    VirtualList::new("virtual-rows", 1000, 30.0, move |i| {
                        row().w_full().h(30.0).px(10.0).items_center().gap(8.0).border_sides([0.0, 0.0, 1.0, 0.0], vt.colors.border_subtle)
                            .child(text(format!("Row #{:04}", i + 1)).font(vt.typography.small).color(vt.colors.text))
                    })
                    .keep_mounted_up_to(40)
                    .build(t),
                )
            }]),
            columns(
                panel(t, "QR code", vec![
                    row().gap(16.0).items_center().children([
                        QRCode::new("https://github.com/anomalyco/rune").size(148.0).build(t),
                        col().gap(6.0).children([
                            text("https://github.com/anomalyco/rune").font(t.typography.small_strong).color(t.colors.text),
                            text("Byte mode, ECC L, vector modules").font(t.typography.caption).color(t.colors.text_muted),
                        ]),
                    ]),
                ]),
                panel(t, "Watermark", vec![
                    Watermark::new("Rune Components").opacity(0.14).font_size(13.0).content(
                        col().w_full().h(148.0).center().gap(4.0).radius(t.radius.lg).fill(t.colors.surface).border(1.0, t.colors.border_subtle).child(text("Draft preview").font(t.typography.subheading).color(t.colors.text)).child(text("Watermarked content").font(t.typography.small).color(t.colors.text_muted)),
                    ).build(t),
                ]),
            ),
            columns(
                panel(t, "Code block", vec![
                    CodeBlock::new("fn greet(name: &str) -> String {\n    // Build a greeting\n    format!(\"Hello, {name}!\")\n}\n\nlet total = 40 + 2;").language("rust").title("greet.rs").build(t),
                ]),
                panel(t, "Markdown", vec![
                    Markdown::new("# Release notes\n\nThis release adds **charts**, `QRCode` and a DataGrid with *sorting*, filtering and pagination.\n\n- Tables support **aggregates**\n- Trees are checkable\n\n> Design stays consistent across light and dark themes.\n\n| Component | Status |\n| --- | --- |\n| Charts | Stable |\n| DataGrid | Stable |\n\n```rust\nlet chart = LineChart::new(\"traffic\", labels, series);\n```\n\nSee the [guide](https://example.com/guide) for details.").build(t),
                ]),
            ),
            panel(t, "DataGrid", vec![{
                let theme = t.clone();
                DataGrid::new("members-grid", &x.grid, &x.grid_rows)
                    .columns([
                        DataGridColumn::new("name", "Member", |m: &GridMember| m.name.clone()).width(180.0).editable(true),
                        DataGridColumn::new("role", "Role", |m: &GridMember| m.role.clone()).width(180.0).editable(true),
                        DataGridColumn::new("team", "Team", |m: &GridMember| m.team.clone()).editable(true),
                        DataGridColumn::new("status", "Status", |m: &GridMember| m.status.clone()).width(96.0).cell(move |m: &GridMember| {
                            let tone = match m.status.as_str() { "Active" => Tone::Success, "Away" => Tone::Warning, _ => Tone::Neutral };
                            rune_components::Badge::new(m.status.clone()).tone(tone).build(&theme)
                        }),
                        DataGridColumn::new("commits", "Commits", |m: &GridMember| m.commits.to_string()).align(TableAlign::End).width(100.0).footer(TableAggregate::Sum),
                    ])
                    .row_key(|m: &GridMember| m.id.clone())
                    .search(&x.grid_search)
                    .on_search_edit(|s: &mut State| &mut s.extra.grid_search)
                    .selection(DataGridSelection::Multi)
                    .on_sort(|s: &mut State, column, _, _| { s.extra.grid.toggle_sort(column); })
                    .on_select(|s: &mut State, id, on, _| s.extra.grid.set_row(id, on))
                    .on_select_all(|s: &mut State, on, _| { let keys: Vec<String> = s.extra.grid_rows.iter().map(|m| m.id.clone()).collect(); s.extra.grid.select_all(&keys, on); })
                    .on_page(|s: &mut State, page, _| s.extra.grid.set_page(page))
                    .resizable(true)
                    .on_column_resize(|s: &mut State, column, width, _| match width {
                        Some(w) => s.extra.grid.set_column_width(column, w),
                        None => s.extra.grid.reset_column_width(column),
                    })
                    .on_column_settings(|s: &mut State, action, _| match action {
                        DataGridColumnAction::ToggleVisible(column) => s.extra.grid.toggle_column(&column),
                        DataGridColumnAction::MoveColumn(column, delta) => s.extra.grid.move_column(&column, delta),
                        DataGridColumnAction::SetMenuOpen(open) => s.extra.grid.set_columns_open(open),
                    })
                    .editing(
                        |s: &mut State| &mut s.extra.grid,
                        |s, row, column, value, tx| {
                            if let Some(member) = s.extra.grid_rows.iter_mut().find(|m| m.id == row) {
                                match column {
                                    "name" => member.name = value.to_owned(),
                                    "role" => member.role = value.to_owned(),
                                    "team" => member.team = value.to_owned(),
                                    _ => {}
                                }
                                tx.instant();
                            }
                        },
                    )
                    .build(t)
            }]),
        ],
    )
}
