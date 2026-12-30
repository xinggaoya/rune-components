//! Guide page: sticky section index plus the structured guide article.

use rune::{El, Tx, col, row, text};
use rune_components::{Callout, ListRow, Theme};
use rune_tokens::Tone;

use crate::content::guide::{Block, GUIDE};
use crate::state::SiteState;
use crate::ui;

pub fn view(_s: &SiteState, t: &Theme) -> El {
    let c = &t.colors;
    let mut nav = col()
        .key("guide-nav")
        .w(220.0)
        .gap(2.0)
        .padding(12.0)
        .radius(t.radius.lg)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(
            text("上手指南")
                .font(t.typography.small_strong)
                .color(c.text)
                .padding(6.0),
        );
    for section in GUIDE {
        let target = format!("guide-{}", section.id);
        nav = nav.child(
            ListRow::new(section.title)
                .key(format!("guide-link-{}", section.id))
                .on_press_tx(move |_s: &mut SiteState, tx: &mut Tx| {
                    tx.scroll_into_view(target.clone())
                })
                .build(t),
        );
    }

    let mut article = col().key("guide-article").grow(1.0).min_w(420.0).gap(24.0);
    for section in GUIDE {
        let mut sec = col()
            .key(format!("guide-{}", section.id))
            .w_full()
            .gap(10.0)
            .child(text(section.title).font(t.typography.title).color(c.text));
        for (i, block) in section.blocks.iter().enumerate() {
            match block {
                Block::Paragraph(body) => {
                    sec = sec.child(
                        text(*body)
                            .font(t.typography.body)
                            .color(c.text_muted)
                            .wrap(),
                    );
                }
                Block::Code { title, code } => {
                    sec = sec.child(ui::code_panel_titled(
                        t,
                        &format!("guide-code-{}-{}", section.id, i),
                        title,
                        code,
                    ));
                }
                Block::Tip(tip) => {
                    sec = sec.child(
                        Callout::new("提示")
                            .tone(Tone::Info)
                            .description(*tip)
                            .build(t),
                    );
                }
            }
        }
        article = article.child(sec);
    }

    col()
        .key("guide-page")
        .w_full()
        .gap(18.0)
        .child(ui::page_header(
            t,
            "上手指南",
            "从引入依赖到表单、浮层与无头测试的完整路径；所有代码示例与仓库中的真实用法一致。",
        ))
        .child(
            row()
                .w_full()
                .items_start()
                .gap(20.0)
                .flex_wrap()
                .child(nav)
                .child(article),
        )
}
