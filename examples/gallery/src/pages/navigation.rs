//! Navigation page: tabs, accordion and a sortable, selectable table.

use rune::{El, col, el, row, text};
use rune_components::{
    Accordion, AccordionItem, Badge, Button, ButtonVariant, Empty, SegmentedControl, SortDirection, TabItem,
    TabPlacement, TabVariant, Table, TableAlign, TableCell, TableColumn, TableRow, Tabs, Theme,
};
use rune_icons as ic;
use rune_tokens::{ControlSize, Tone};

use crate::state::{MEMBERS, MemberRow, State, ToastKind};
use crate::ui::{page, panel};

pub fn view(s: &State, t: &Theme) -> El {
    page(
        t,
        "Navigation",
        "Tabs, accordions and a sortable, selectable data table.",
        vec![
            panel(t, "Tabs", vec![tabs(s, t)]),
            rune::row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(accordion_state(s, t).grow(1.0))
                .child(panel(t, "Usage", vec![usage(s, t)]).grow(1.0)),
            panel(t, "Table", vec![table(s, t)]),
        ],
    )
}

fn tabs(s: &State, t: &Theme) -> El {
    let variant = match s.tab_variant {
        1 => TabVariant::Bar,
        2 => TabVariant::Card,
        3 => TabVariant::Segment,
        _ => TabVariant::Line,
    };
    let placement = if variant == TabVariant::Segment {
        TabPlacement::Top
    } else {
        match s.tab_placement {
            1 => TabPlacement::Bottom,
            2 => TabPlacement::Left,
            3 => TabPlacement::Right,
            _ => TabPlacement::Top,
        }
    };

    let items: Vec<TabItem> = s
        .tabs
        .iter()
        .map(|(id, label)| {
            let mut item = TabItem::new(id.clone(), label.clone());
            match id.as_str() {
                "overview" => item = item.icon(&ic::LAYOUT_GRID),
                "members" => item = item.count(MEMBERS.len().to_string()),
                _ => item = item.closable(true),
            }
            item
        })
        .collect();
    let strip = Tabs::new("workspace", items, Some(s.tab.as_str()))
        .variant(variant)
        .placement(placement)
        .addable(true)
        .on_select(|s: &mut State, id, _| s.tab = id.to_owned())
        .on_close(|s: &mut State, id, _| {
            s.tabs.retain(|(tid, _)| tid != id);
            if s.tab == id {
                s.tab = s.tabs.first().map(|(tid, _)| tid.clone()).unwrap_or_default();
            }
        })
        .on_add(|s: &mut State, _| {
            s.tab_seq += 1;
            let id = format!("notes-{}", s.tab_seq);
            let label = format!("Notes {}", s.tab_seq);
            s.tabs.push((id.clone(), label));
            s.tab = id;
        })
        .build(t)
        .key("workspace-tabs");

    let body = match s.tab.as_str() {
        "members" => "Members can be invited from the Forms page.".to_owned(),
        "settings" => "Workspace settings apply to every project.".to_owned(),
        other if other.starts_with("notes-") => format!("Draft notes for {other} appear here."),
        _ => "Overview of the workspace: projects, activity and recent files.".to_owned(),
    };
    let card = variant == TabVariant::Card;
    let mut body_el = el()
        .w_full()
        .padding(16.0)
        .radius(t.radius.lg)
        .fill(if card { t.colors.surface } else { t.colors.surface_sunken });
    if card {
        body_el = body_el.border(1.0, t.colors.border_subtle);
    }
    let body_el = body_el.child(text(body).font(t.typography.small).color(t.colors.text_muted).wrap());
    let mut content = col().grow(1.0).gap(12.0).child(body_el);
    if s.tabs.len() < 3 {
        content = content.child(
            row().items_center().gap(8.0).child(
                Button::new("Restore tabs")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(|s: &mut State| {
                        s.tabs = vec![
                            ("overview".to_owned(), "Overview".to_owned()),
                            ("members".to_owned(), "Members".to_owned()),
                            ("settings".to_owned(), "Settings".to_owned()),
                        ];
                        s.tab = "overview".to_owned();
                    })
                    .build(t)
                    .key("restore-tabs"),
            ),
        );
    }

    let mut controls = row().w_full().flex_wrap().gap(12.0).items_center().child(
        SegmentedControl::new(["Line", "Bar", "Card", "Segment"], Some(s.tab_variant))
            .key("tab-variant")
            .on_pick(|s: &mut State, index, _| s.tab_variant = index)
            .build(t),
    );
    if variant != TabVariant::Segment {
        controls = controls.child(
            SegmentedControl::new(["Top", "Bottom", "Left", "Right"], Some(s.tab_placement))
                .key("tab-placement")
                .on_pick(|s: &mut State, index, _| s.tab_placement = index)
                .build(t),
        );
    }

    let stage = if matches!(placement, TabPlacement::Left | TabPlacement::Right) {
        let strip_col = col().w(180.0).child(strip);
        let mut r = row().w_full().gap(16.0).items_start();
        r = if placement == TabPlacement::Left {
            r.child(strip_col).child(content)
        } else {
            r.child(content).child(strip_col)
        };
        r
    } else {
        let mut c = col().w_full().gap(8.0);
        c = if placement == TabPlacement::Bottom {
            c.child(content).child(strip)
        } else {
            c.child(strip).child(content)
        };
        c
    };
    col().w_full().gap(12.0).child(controls).child(stage)
}

fn accordion_state(s: &State, t: &Theme) -> El {
    let items = vec![
        AccordionItem::new("shipping", "Shipping")
            .icon(&ic::UPLOAD)
            .description("Delivery times and carriers")
            .content(
                text("Orders ship within two business days. Tracking details arrive by email as soon as the carrier picks up the parcel.")
                    .font(t.typography.small)
                    .color(t.colors.text_muted)
                    .wrap()
                    .w_full(),
            ),
        AccordionItem::new("returns", "Returns & refunds")
            .icon(&ic::REFRESH)
            .description("30-day return policy")
            .content(
                text("Return any unopened item within 30 days for a full refund. Refunds are issued to the original payment method.")
                    .font(t.typography.small)
                    .color(t.colors.text_muted)
                    .wrap()
                    .w_full(),
            ),
        AccordionItem::new("warranty", "Warranty")
            .icon(&ic::CHECK_CIRCLE)
            .description("Two-year limited warranty")
            .disabled(true)
            .content(text("Warranty details").font(t.typography.small).color(t.colors.text_muted)),
    ];
    Accordion::new(items, &s.open_sections)
        .on_toggle(|s: &mut State, id, open, _| {
            if open {
                if !s.open_sections.iter().any(|x| x == id) {
                    s.open_sections.push(id.to_owned());
                }
            } else {
                s.open_sections.retain(|x| x != id);
            }
        })
        .key("faq-accordion")
        .build(t)
}

fn usage(s: &State, t: &Theme) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(text("Toast preview").font(t.typography.small_strong).color(t.colors.text))
        .child(
            text("The Overlays page triggers toasts; the last action lands here.")
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .wrap(),
        )
        .child(
            row().gap(8.0).items_center().flex_wrap().children([
                Button::new("Success toast")
                    .variant(ButtonVariant::Soft)
                    .size(ControlSize::Small)
                    .on_press(|s: &mut State| {
                        s.toast_count += 1;
                        s.toast = Some(ToastKind::Success);
                    })
                    .build(t)
                    .key("toast-success"),
                Button::new("Undo toast")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(|s: &mut State| {
                        s.toast_count += 1;
                        s.toast = Some(ToastKind::Undo);
                    })
                    .build(t)
                    .key("toast-undo"),
            ]),
        )
        .child(
            text(format!("Toasts shown: {}", s.toast_count))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("toast-count"),
        )
}

fn sorted_members(s: &State) -> Vec<MemberRow> {
    let mut rows: Vec<MemberRow> = MEMBERS.to_vec();
    if let Some(sort) = s.table.sort() {
        match sort.column.as_str() {
            "name" => rows.sort_by(|a, b| a.name.cmp(b.name)),
            "role" => rows.sort_by(|a, b| a.role.cmp(b.role)),
            "team" => rows.sort_by(|a, b| a.team.cmp(b.team)),
            "commits" => rows.sort_by_key(|r| r.commits),
            _ => {}
        }
        if sort.direction == SortDirection::Descending {
            rows.reverse();
        }
    }
    rows
}

fn status_tone(status: &str) -> Tone {
    match status {
        "Active" => Tone::Success,
        "Away" => Tone::Warning,
        _ => Tone::Neutral,
    }
}

fn table(s: &State, t: &Theme) -> El {
    let columns = vec![
        TableColumn::new("name", "Member").sortable(true),
        TableColumn::new("role", "Role").sortable(true),
        TableColumn::new("team", "Team").sortable(true).width(120.0),
        TableColumn::new("commits", "Commits").sortable(true).align(TableAlign::End).width(90.0),
        TableColumn::new("status", "Status").width(110.0),
    ];
    let rows: Vec<TableRow> = if s.table_empty {
        Vec::new()
    } else {
        sorted_members(s)
            .into_iter()
            .map(|m| {
                let badge = Badge::new(m.status).tone(status_tone(m.status)).dot().build(t);
                TableRow::new(
                    m.id,
                    vec![
                        TableCell::text(m.name),
                        TableCell::text(m.role),
                        TableCell::text(m.team),
                        TableCell::text(m.commits.to_string()),
                        TableCell::el(badge),
                    ],
                )
            })
            .collect()
    };
    let row_count = rows.len();
    let table = Table::new("members-table", columns, rows)
        .state(&s.table)
        .selectable(true)
        .on_sort(|s: &mut State, column, _: Option<SortDirection>, _: &mut rune::Tx| {
            s.table.toggle_sort(column);
        })
        .on_select(|s: &mut State, key, selected, _: &mut rune::Tx| s.table.set_row(key, selected))
        .on_select_all(|s: &mut State, selected, _: &mut rune::Tx| {
            let keys: Vec<String> = MEMBERS.iter().map(|m| m.id.to_owned()).collect();
            s.table.select_all(&keys, selected);
        })
        .empty(
            Empty::new()
                .compact(true)
                .icon(&ic::USERS)
                .title("No members yet")
                .description("Invite teammates from the Forms page.")
                .build(t),
        )
        .build(t)
        .key("members-table");

    let toggle_label = if s.table_empty { "Show rows" } else { "Show empty state" };
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.0)
                .child(
                    text(format!("{row_count} rows · {} selected", s.table.selected_count()))
                        .font(t.typography.small)
                        .color(t.colors.text_muted)
                        .key("table-status"),
                )
                .child(el().grow(1.0))
                .child(
                    Button::new(toggle_label)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .on_press(|s: &mut State| s.table_empty = !s.table_empty)
                        .build(t)
                        .key("table-toggle-empty"),
                ),
        )
        .child(table)
}
