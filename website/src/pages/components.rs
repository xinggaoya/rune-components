//! Components overview: searchable grid of all 128 catalog items grouped by category.

use rune::{El, Tx, col, el, row, text};
use rune_components::{Badge, Button, ButtonVariant, Empty, SearchInput, Theme};
use rune_icons as ic;
use rune_tokens::{ControlSize, Tone};

use crate::catalog::{self, ComponentMeta};
use crate::route::Route;
use crate::state::SiteState;
use crate::ui;

pub fn view(s: &SiteState, t: &Theme) -> El {
    let c = &t.colors;
    let query = s.catalog_search.text.trim().to_lowercase();
    let matches = |meta: &ComponentMeta| -> bool {
        if query.is_empty() {
            return true;
        }
        let hay = format!("{} {} {} {}", meta.id, meta.name, meta.summary, meta.api).to_lowercase();
        query.split_whitespace().all(|word| hay.contains(word))
    };
    let hits: usize = catalog::categories()
        .map(|cat| cat.items.iter().filter(|m| matches(m)).count())
        .sum();
    let mut body = col()
        .key("components-page")
        .w_full()
        .gap(18.0)
        .child(ui::page_header(
            t,
            "组件总览",
            "10 个分类、128 项组件能力：全部由 Rune 的 El 树构建，统一读取 Theme，并支持明暗双主题与无头测试。带「实时示例」标记的组件可在详情页直接交互。",
        ))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap(12.0)
                .child(
                    col().grow(1.0).min_w(260.0).child(
                        SearchInput::new(&s.catalog_search)
                            .placeholder("搜索组件名称、摘要或 API…")
                            .width(None)
                            .on_edit(|s: &mut SiteState| &mut s.catalog_search)
                            .build(t)
                            .key("catalog-search"),
                    ),
                )
                .child(
                    text(format!(
                        "共 {} 项 · {} 个分类 · 当前匹配 {} 项",
                        catalog::total(),
                        catalog::category_count(),
                        hits
                    ))
                    .font(t.typography.small)
                    .color(c.text_muted)
                    .key("catalog-count"),
                ),
        );
    let mut found_any = false;
    for cat in catalog::categories() {
        let items: Vec<&ComponentMeta> = cat.items.iter().filter(|m| matches(m)).collect();
        if items.is_empty() {
            continue;
        }
        found_any = true;
        body = body.child(
            col()
                .key(format!("cat-{}", cat.id))
                .w_full()
                .gap(12.0)
                .child(
                    row()
                        .w_full()
                        .items_baseline()
                        .gap(10.0)
                        .flex_wrap()
                        .child(text(cat.title).font(t.typography.heading).color(c.text))
                        .child(
                            text(cat.subtitle)
                                .font(t.typography.small)
                                .color(c.text_subtle),
                        )
                        .child(el().grow(1.0))
                        .child(
                            Badge::new(format!("{} 项", items.len()))
                                .tone(Tone::Neutral)
                                .build(t),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .flex_wrap()
                        .items_start()
                        .gap(14.0)
                        .children(items.into_iter().map(|meta| card(t, meta))),
                ),
        );
    }
    if !found_any {
        body = body.child(
            col().w_full().items_center().padding(24.0).child(
                Empty::new()
                    .icon(&ic::SEARCH)
                    .title("没有匹配的组件")
                    .description("换个关键词试试，例如 input、date 或 chart。")
                    .action(
                        Button::new("清除搜索")
                            .variant(ButtonVariant::Soft)
                            .size(ControlSize::Small)
                            .on_press(|s: &mut SiteState| s.catalog_search.clear())
                            .build(t)
                            .key("catalog-clear"),
                    )
                    .build(t),
            ),
        );
    }
    body
}

fn card(t: &Theme, meta: &'static ComponentMeta) -> El {
    let c = &t.colors;
    let id = meta.id;
    col()
        .key(format!("component-card-{}", meta.id))
        .w(272.0)
        .gap(8.0)
        .padding(16.0)
        .radius(t.radius.lg)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .role("button")
        .on_press(move |s: &mut SiteState, tx: &mut Tx| {
            ui::navigate_to(s, Route::Component(id.to_owned()), tx)
        })
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    text(meta.name)
                        .font(t.typography.subheading)
                        .color(c.text)
                        .truncate(),
                )
                .child(el().grow(1.0))
                .child(ui::status_badge(t, meta.status)),
        )
        .child(
            text(meta.summary.to_owned())
                .font(t.typography.small)
                .color(c.text_muted)
                .wrap(),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .gap(6.0)
                .child(if meta.demo.is_some() {
                    Badge::new("实时示例").tone(Tone::Accent).dot().build(t)
                } else {
                    Badge::new("文档").tone(Tone::Neutral).build(t)
                })
                .child(el().grow(1.0))
                .child(text("查看 →").font(t.typography.small).color(c.text_accent)),
        )
}
