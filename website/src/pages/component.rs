//! Component detail page: metadata, API signature, interactive demos and category navigation.

use rune::{El, Tx, col, row, text};
use rune_components::{Badge, Button, ButtonVariant, ListRow, Theme};
use rune_tokens::{ControlSize, Tone};

use crate::catalog;
use crate::demos;
use crate::route::Route;
use crate::state::SiteState;
use crate::ui;

pub fn view(s: &SiteState, t: &Theme, id: &str, layer: &mut Vec<El>) -> El {
    let Some((cat, meta)) = catalog::find(id) else {
        return super::not_found(s, t, &format!("/components/{id}"));
    };
    let c = &t.colors;

    let mut main = col().grow(1.0).min_w(420.0).gap(16.0);
    if let Some(demo) = meta.demo {
        let cards = demos::view(demo, s, t, layer);
        if cards.is_empty() {
            main = main.child(no_demo_card(t));
        } else {
            for card in cards {
                main = main.child(card);
            }
        }
    } else {
        main = main.child(no_demo_card(t));
    }

    let mut cat_list = col()
        .key("side-category")
        .w_full()
        .gap(2.0)
        .padding(12.0)
        .radius(t.radius.lg)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(
            text(cat.title)
                .font(t.typography.small_strong)
                .color(c.text)
                .padding(6.0),
        )
        .child(
            text(format!("{} 项组件", cat.items.len()))
                .font(t.typography.caption)
                .color(c.text_subtle)
                .padding(6.0)
                .pb(6.0),
        );
    for item in cat.items {
        let item_id = item.id;
        cat_list = cat_list.child(
            ListRow::new(item.name)
                .key(format!("side-item-{}", item.id))
                .selected(item.id == meta.id)
                .on_press_tx(move |s: &mut SiteState, tx: &mut Tx| {
                    ui::navigate_to(s, Route::Component(item_id.to_owned()), tx)
                })
                .build(t),
        );
    }

    let (prev, next) = catalog::neighbors(meta.id);
    let mut neighbors = col()
        .key("side-neighbors")
        .w_full()
        .gap(2.0)
        .padding(12.0)
        .radius(t.radius.lg)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(
            text("相邻组件")
                .font(t.typography.small_strong)
                .color(c.text)
                .padding(6.0),
        );
    if let Some(prev) = prev {
        let prev_id = prev.id;
        neighbors = neighbors.child(
            ListRow::new(prev.name)
                .description("上一项")
                .key("prev-component")
                .on_press_tx(move |s: &mut SiteState, tx: &mut Tx| {
                    ui::navigate_to(s, Route::Component(prev_id.to_owned()), tx)
                })
                .build(t),
        );
    }
    if let Some(next) = next {
        let next_id = next.id;
        neighbors = neighbors.child(
            ListRow::new(next.name)
                .description("下一项")
                .key("next-component")
                .on_press_tx(move |s: &mut SiteState, tx: &mut Tx| {
                    ui::navigate_to(s, Route::Component(next_id.to_owned()), tx)
                })
                .build(t),
        );
    }
    if cat.items.len() <= 1 {
        neighbors = neighbors.child(text("无").font(t.typography.small).color(c.text_subtle));
    }
    let side = col()
        .key("component-side")
        .w(252.0)
        .gap(12.0)
        .child(cat_list)
        .child(neighbors);

    let crumbs = row()
        .key("crumbs")
        .items_center()
        .gap(4.0)
        .flex_wrap()
        .child(
            Button::new("组件")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .on_press_tx(|s: &mut SiteState, tx: &mut Tx| {
                    ui::navigate_to(s, Route::Components, tx)
                })
                .build(t)
                .key("crumb-components"),
        )
        .child(text("/").font(t.typography.small).color(c.text_subtle))
        .child(text(cat.title).font(t.typography.small).color(c.text_muted))
        .child(text("/").font(t.typography.small).color(c.text_subtle))
        .child(text(meta.name).font(t.typography.small).color(c.text));

    let title_row = row()
        .w_full()
        .items_center()
        .gap(10.0)
        .flex_wrap()
        .child(text(meta.name).font(t.typography.display).color(c.text))
        .child(ui::status_badge(t, meta.status))
        .child(if meta.demo.is_some() {
            Badge::new("实时示例").tone(Tone::Accent).dot().build(t)
        } else {
            Badge::new("文档").tone(Tone::Neutral).build(t)
        });

    col()
        .key("component-detail")
        .w_full()
        .gap(16.0)
        .child(crumbs)
        .child(title_row)
        .child(
            text(meta.summary)
                .font(t.typography.body)
                .color(c.text_muted)
                .wrap(),
        )
        .child(ui::code_panel_titled(
            t,
            "component-api",
            "API 签名",
            meta.api,
        ))
        .child(
            row()
                .w_full()
                .items_start()
                .gap(20.0)
                .flex_wrap()
                .child(main)
                .child(side),
        )
}

fn no_demo_card(t: &Theme) -> El {
    let c = &t.colors;
    col()
        .w_full()
        .gap(8.0)
        .padding(24.0)
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(text("在线示例暂未提供").font(t.typography.subheading).color(c.text))
        .child(
            text("该组件的实时交互演示可在 Gallery 中查看（cargo run -p rune-gallery），或参考上方 API 签名与上手指南直接使用。")
                .font(t.typography.small)
                .color(c.text_muted)
                .wrap(),
        )
        .child(
            row().gap(8.0).child(
                Button::new("查看上手指南")
                    .variant(ButtonVariant::Soft)
                    .size(ControlSize::Small)
                    .on_press_tx(|s: &mut SiteState, tx: &mut Tx| ui::navigate_to(s, Route::Guide, tx))
                    .build(t)
                    .key("goto-guide"),
            ),
        )
}
