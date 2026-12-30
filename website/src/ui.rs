//! Shared site chrome: header, footer, page headers, badges, code panels and demo cards.

use rune::{Color, El, Tx, col, el, icon, row, text};
use rune_components::{
    Badge, Button, ButtonVariant, CopyButton, IconButton, IconButtonVariant, Theme,
};
use rune_icons as ic;
use rune_tokens::{ControlSize, Tone};

use crate::catalog::{self, ComponentStatus};
use crate::route::Route;
use crate::state::SiteState;

pub const MAX_WIDTH: f32 = 1200.0;
pub const VERSION: &str = catalog::VERSION;

pub fn hex6(c: Color) -> String {
    c.hex().chars().take(7).collect()
}

/// Navigate to a route: pushes browser history on the web (a no-op on desktop) and updates state.
pub fn navigate_to(s: &mut SiteState, route: Route, tx: &mut Tx) {
    let _ = tx.push_url(&route.path());
    s.route = route;
    s.back_top = false;
    s.palette_open = false;
    s.palette_active = None;
}

fn brand(t: &Theme) -> El {
    let c = &t.colors;
    let accent = c.accent.mix(Color::WHITE, 0.12);
    let accent_end = c.accent.mix(c.info.solid, 0.62);
    row()
        .key("brand")
        .items_center()
        .gap(8.0)
        .role("link")
        .on_press(|s: &mut SiteState, tx: &mut Tx| navigate_to(s, Route::Home, tx))
        .child(
            el().size(30.0, 30.0)
                .center()
                .radius(t.radius.md)
                .fill(c.accent)
                .linear_gradient(
                    std::f32::consts::PI * 0.75,
                    [(0.0, accent), (1.0, accent_end)],
                )
                .a11y_hidden()
                .child(icon(&ic::LAYOUT_GRID, 16.0).color(Color::WHITE)),
        )
        .child(
            text("Rune Components")
                .font(t.typography.subheading)
                .color(c.text),
        )
}

/// Sticky top bar: brand, primary navigation, search (command palette), version and theme toggle.
pub fn header(s: &SiteState, t: &Theme, section: &str) -> El {
    let c = &t.colors;
    let nav_item = |label: &'static str, target: Route, active: bool, key: &'static str| -> El {
        Button::new(label)
            .variant(if active {
                ButtonVariant::Soft
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Regular)
            .on_press_tx(move |s: &mut SiteState, tx: &mut Tx| navigate_to(s, target.clone(), tx))
            .build(t)
            .key(key)
    };
    row()
        .key("site-header")
        .w_full()
        .h(60.0)
        .px(24.0)
        .gap(14.0)
        .items_center()
        .fill(c.canvas)
        .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
        .child(brand(t))
        .child(el().grow(1.0))
        .child(
            row()
                .key("site-nav")
                .gap(4.0)
                .items_center()
                .child(nav_item("首页", Route::Home, section == "home", "nav-home"))
                .child(nav_item(
                    "组件",
                    Route::Components,
                    section == "components",
                    "nav-components",
                ))
                .child(nav_item(
                    "指南",
                    Route::Guide,
                    section == "guide",
                    "nav-guide",
                ))
                .child(nav_item(
                    "Token",
                    Route::Tokens,
                    section == "tokens",
                    "nav-tokens",
                )),
        )
        .child(el().grow(1.0))
        .child(
            Button::new("搜索组件…")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Small)
                .icon(&ic::SEARCH)
                .on_press(|s: &mut SiteState| {
                    s.palette_open = true;
                    s.palette_query.clear();
                    s.palette_active = None;
                })
                .build(t)
                .key("header-search"),
        )
        .child(
            Badge::new(format!("v{VERSION}"))
                .tone(Tone::Neutral)
                .build(t),
        )
        .child(
            IconButton::new(if s.dark { &ic::SUN } else { &ic::MOON })
                .label("切换主题")
                .variant(IconButtonVariant::Ghost)
                .help(if s.dark {
                    "切换到明亮主题"
                } else {
                    "切换到暗色主题"
                })
                .on_press(|s: &mut SiteState| s.toggle_theme())
                .build(t)
                .key("theme-toggle"),
        )
}

/// Footer shown at the bottom of every page.
pub fn footer(t: &Theme) -> El {
    let c = &t.colors;
    row()
        .key("site-footer")
        .w_full()
        .items_center()
        .gap(12.0)
        .flex_wrap()
        .padding(24.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], c.border_subtle)
        .child(
            text("© 2026 Rune Components · 基于 Rune 构建 · Apache-2.0 License")
                .font(t.typography.small)
                .color(c.text_muted),
        )
        .child(el().grow(1.0))
        .child(
            text(format!(
                "v{VERSION} · {} · {} 项组件 / {} 个图标",
                t.name,
                catalog::total(),
                catalog::ICON_COUNT
            ))
            .font(t.typography.small)
            .color(c.text_subtle),
        )
}

/// Page title and lead paragraph.
pub fn page_header(t: &Theme, title: &str, description: &str) -> El {
    col()
        .key("page-header")
        .w_full()
        .gap(6.0)
        .child(
            text(title.to_owned())
                .font(t.typography.display)
                .color(t.colors.text),
        )
        .child(
            text(description.to_owned())
                .font(t.typography.body)
                .color(t.colors.text_muted)
                .wrap(),
        )
}

/// Small heading row: section title plus a muted subtitle.
pub fn section_title(t: &Theme, title: &str, subtitle: &str) -> El {
    row()
        .w_full()
        .items_baseline()
        .gap(10.0)
        .flex_wrap()
        .child(
            text(title.to_owned())
                .font(t.typography.heading)
                .color(t.colors.text),
        )
        .child(
            text(subtitle.to_owned())
                .font(t.typography.small)
                .color(t.colors.text_subtle),
        )
}

pub fn status_badge(t: &Theme, status: ComponentStatus) -> El {
    let tone = match status {
        ComponentStatus::Stable => Tone::Success,
        ComponentStatus::Partial => Tone::Warning,
    };
    Badge::new(status.label()).tone(tone).dot().build(t)
}

pub fn code_panel(t: &Theme, key: &str, code: &str) -> El {
    code_panel_inner(t, key, None, code)
}

pub fn code_panel_titled(t: &Theme, key: &str, title: &str, code: &str) -> El {
    code_panel_inner(t, key, Some(title), code)
}

fn code_panel_inner(t: &Theme, key: &str, title: Option<&str>, code: &str) -> El {
    let c = &t.colors;
    let mut bar = row().w_full().items_center().gap(8.0);
    if let Some(title) = title {
        bar = bar.child(
            text(title.to_owned())
                .font(t.typography.caption)
                .color(c.text_subtle),
        );
    }
    bar = bar.child(el().grow(1.0)).child(
        CopyButton::new(code.to_owned())
            .size(ControlSize::Small)
            .label("复制代码")
            .help("复制代码")
            .key(format!("{key}-copy"))
            .build(t),
    );
    col()
        .key(key)
        .w_full()
        .gap(8.0)
        .padding(14.0)
        .radius(t.radius.lg)
        .fill(c.surface_sunken)
        .border(1.0, c.border_subtle)
        .child(bar)
        .child(
            text(code.to_owned())
                .font(t.typography.mono)
                .color(c.text)
                .wrap(),
        )
}

/// A documented live example: title, description, interactive preview and optional code sample.
pub fn demo_card(
    t: &Theme,
    key: &str,
    title: &str,
    desc: &str,
    preview: El,
    code: Option<&str>,
) -> El {
    let c = &t.colors;
    let mut card = col()
        .key(format!("demo-{key}"))
        .w_full()
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .clip_rounded(t.radius.xl)
        .child(
            col()
                .w_full()
                .gap(14.0)
                .padding(20.0)
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text(title.to_owned())
                                .font(t.typography.subheading)
                                .color(c.text),
                        )
                        .child(
                            text(desc.to_owned())
                                .font(t.typography.small)
                                .color(c.text_muted)
                                .wrap(),
                        ),
                )
                .child(preview),
        );
    if let Some(code) = code {
        card = card.child(col().w_full().px(20.0).pb(20.0).child(code_panel(
            t,
            &format!("{key}-code"),
            code,
        )));
    }
    card
}
