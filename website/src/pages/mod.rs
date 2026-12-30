//! Website pages: home, components overview, component detail, guide, tokens and not-found.

pub mod component;
pub mod components;
pub mod guide;
pub mod home;
pub mod tokens;

use rune::{El, Tx, col, row};
use rune_components::{Button, ButtonVariant, Result, ResultStatus, Theme};

use crate::route::Route;
use crate::state::SiteState;
use crate::ui;

pub fn not_found(_s: &SiteState, t: &Theme, path: &str) -> El {
    col()
        .key("not-found")
        .w_full()
        .items_center()
        .padding(24.0)
        .child(
            Result::new(ResultStatus::NotFound, "页面未找到")
                .description(format!(
                    "路径 {path} 不存在，可能是地址写错了，或该组件已被重命名。"
                ))
                .extra(
                    row().gap(8.0).children([
                        Button::new("返回首页")
                            .variant(ButtonVariant::Primary)
                            .on_press_tx(|s: &mut SiteState, tx: &mut Tx| {
                                ui::navigate_to(s, Route::Home, tx)
                            })
                            .build(t)
                            .key("notfound-home"),
                        Button::new("组件总览")
                            .variant(ButtonVariant::Secondary)
                            .on_press_tx(|s: &mut SiteState, tx: &mut Tx| {
                                ui::navigate_to(s, Route::Components, tx)
                            })
                            .build(t)
                            .key("notfound-components"),
                    ]),
                )
                .build(t),
        )
}
