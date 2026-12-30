//! Home page: hero, capability stats, feature cards, quick start and featured live previews.

use rune::{Color, El, Tx, col, el, icon, row, text};
use rune_components::{Button, ButtonVariant, Card, Progress, Slider, Statistic, Switch, Theme};
use rune_icons as ic;
use rune_tokens::ControlSize;

use crate::route::Route;
use crate::state::SiteState;
use crate::ui;

const DEPS: &str = r#"[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "0d37cf922cfcb891d4fad74a70f79cd95b99cd72" }
rune-components = { git = "https://github.com/xinggaoya/rune-components", branch = "main" }
"#;

const MAIN: &str = r#"use rune::{AppSpec, Cx, El, col, text};
use rune_components::{Button, ButtonVariant, Theme};

#[derive(Default)]
struct App {
    clicks: u32,
}

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    let t = Theme::dark();
    col()
        .padding(24.0)
        .gap(12.0)
        .fill(t.colors.canvas)
        .child(text(format!("Clicked {} times", s.clicks)).font(t.typography.body).color(t.colors.text))
        .child(
            Button::new("Click me")
                .variant(ButtonVariant::Primary)
                .on_press(|s: &mut App| s.clicks += 1)
                .build(&t),
        )
}

fn main() {
    rune::run(AppSpec::new("My App", (720.0, 480.0), App::default, view));
}
"#;

pub fn view(s: &SiteState, t: &Theme) -> El {
    col()
        .key("home")
        .w_full()
        .gap(24.0)
        .child(hero(t))
        .child(stats(t))
        .child(features(t))
        .child(quick_start(t))
        .child(featured(s, t))
}

fn hero(t: &Theme) -> El {
    let c = &t.colors;
    let ink = c.text_on_accent;
    let gradient = c.accent.mix(Color::WHITE, 0.10);
    let gradient_end = c.accent.mix(c.info.solid, 0.62);
    let tile = |glyph: &'static rune::Icon| -> El {
        el().size(56.0, 56.0)
            .center()
            .radius(t.radius.lg)
            .fill(ink.alpha(0.14))
            .child(icon(glyph, 24.0).color(ink))
    };
    row()
        .key("home-hero")
        .w_full()
        .items_center()
        .gap(24.0)
        .flex_wrap()
        .padding(32.0)
        .radius(t.radius.xl)
        .fill(c.accent)
        .linear_gradient(std::f32::consts::PI * 0.75, [(0.0, gradient), (1.0, gradient_end)])
        .clip_rounded(t.radius.xl)
        .child(
            col()
                .grow(1.0)
                .min_w(320.0)
                .gap(10.0)
                .child(
                    text("V0.3.0 · RUNE COMPONENTS")
                        .font(t.typography.caption.tracking(0.08))
                        .color(ink.alpha(0.82)),
                )
                .child(text("Rune Components").font(t.typography.display).color(ink))
                .child(
                    text("基于 Rune 的通用组件库：自研 Aurora 明暗 design tokens、101 个图标与 128 项组件能力，全部由 Rune 的 El 树构建。")
                        .font(t.typography.body)
                        .color(ink.alpha(0.92))
                        .wrap()
                        .max_w(560.0),
                )
                .child(
                    row()
                        .gap(10.0)
                        .flex_wrap()
                        .items_center()
                        .child(
                            Button::new("开始使用")
                                .variant(ButtonVariant::Secondary)
                                .trailing_icon(&ic::ARROW_RIGHT)
                                .on_press_tx(|s: &mut SiteState, tx: &mut Tx| ui::navigate_to(s, Route::Guide, tx))
                                .build(t)
                                .key("hero-start"),
                        )
                        .child(
                            Button::new("组件总览")
                                .variant(ButtonVariant::Secondary)
                                .icon(&ic::LAYOUT_GRID)
                                .on_press_tx(|s: &mut SiteState, tx: &mut Tx| ui::navigate_to(s, Route::Components, tx))
                                .build(t)
                                .key("hero-components"),
                        ),
                ),
        )
        .child(
            col()
                .key("home-hero-tiles")
                .gap(12.0)
                .children([
                    row().gap(12.0).children([tile(&ic::LAYOUT_GRID), tile(&ic::SPARKLES)]),
                    row().gap(12.0).children([tile(&ic::BAR_CHART), tile(&ic::COMMAND)]),
                ]),
        )
}

fn stats(t: &Theme) -> El {
    let items = [
        ("组件", "128"),
        ("分类", "10"),
        ("图标", "101"),
        ("主题", "2"),
    ];
    col()
        .key("home-stats")
        .w_full()
        .padding(20.0)
        .radius(t.radius.xl)
        .fill(t.colors.surface)
        .border(1.0, t.colors.border_subtle)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .items_start()
                .gap(28.0)
                .children(items.into_iter().map(|(label, value)| {
                    el().grow(1.0)
                        .min_w(140.0)
                        .child(Statistic::new(label, value).build(t))
                })),
        )
}

fn features(t: &Theme) -> El {
    let cards: [(&'static rune::Icon, &str, &str, &str); 4] = [
        (
            &ic::SLIDERS,
            "Design Token",
            "Aurora 明暗双主题",
            "语义色、字体、圆角、间距、阴影与动效全部经 Theme 暴露；支持 from_palette 与 from_kit 扩展。",
        ),
        (
            &ic::LAYOUT_GRID,
            "完整组件体系",
            "128 项组件 / 10 个分类",
            "从按钮、表单到图表与重型编辑器，覆盖设计文档 §5 的 P0–P3 全部组件行。",
        ),
        (
            &ic::SHIELD,
            "无障碍与可测",
            "焦点圈闭 · 键盘导航 · 无头快照",
            "行为原语复用 rune-headless；Gallery 与官网都支持 --scene 无头快照与脚本回归。",
        ),
        (
            &ic::GLOBE,
            "Web 预览",
            "同一视图桌面与浏览器",
            "cargo run -p rune-website 桌面运行；node scripts/website.mjs 构建 wasm 并在浏览器预览。",
        ),
    ];
    row()
        .key("home-features")
        .w_full()
        .flex_wrap()
        .items_start()
        .gap(16.0)
        .children(cards.into_iter().map(|(glyph, title, desc, body)| {
            col().grow(1.0).min_w(240.0).child(
                Card::new()
                    .title(title)
                    .description(desc)
                    .icon(glyph)
                    .child(
                        text(body)
                            .font(t.typography.small)
                            .color(t.colors.text_muted)
                            .wrap(),
                    )
                    .build(t),
            )
        }))
}

fn quick_start(t: &Theme) -> El {
    col()
        .key("home-quick-start")
        .w_full()
        .gap(12.0)
        .child(ui::section_title(
            t,
            "快速开始",
            "加入依赖，十行代码启动第一个窗口",
        ))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .items_start()
                .gap(16.0)
                .child(col().grow(1.0).min_w(320.0).child(ui::code_panel_titled(
                    t,
                    "home-deps",
                    "Cargo.toml",
                    DEPS,
                )))
                .child(col().grow(1.0).min_w(320.0).child(ui::code_panel_titled(
                    t,
                    "home-main",
                    "src/main.rs",
                    MAIN,
                ))),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.0)
                .flex_wrap()
                .child(
                    Button::new("阅读上手指南")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .trailing_icon(&ic::ARROW_RIGHT)
                        .on_press_tx(|s: &mut SiteState, tx: &mut Tx| {
                            ui::navigate_to(s, Route::Guide, tx)
                        })
                        .build(t)
                        .key("home-goto-guide"),
                )
                .child(
                    text("更多主题、表单与浮层用法见指南；组件 API 与实时示例见组件详情页。")
                        .font(t.typography.small)
                        .color(t.colors.text_muted),
                ),
        )
}

fn feature_card(t: &Theme, id: &'static str, title: &str, preview: El) -> El {
    let c = &t.colors;
    col()
        .key(format!("home-feature-{id}"))
        .grow(1.0)
        .min_w(240.0)
        .gap(12.0)
        .padding(16.0)
        .radius(t.radius.xl)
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
                    text(title.to_owned())
                        .font(t.typography.small_strong)
                        .color(c.text),
                )
                .child(el().grow(1.0))
                .child(text("查看 →").font(t.typography.small).color(c.text_accent)),
        )
        .child(preview)
}

fn featured(s: &SiteState, t: &Theme) -> El {
    let button = row()
        .items_center()
        .gap(10.0)
        .flex_wrap()
        .child(
            Button::new("点我")
                .variant(ButtonVariant::Primary)
                .on_press(|s: &mut SiteState| s.demo.clicks += 1)
                .build(t)
                .key("home-btn"),
        )
        .child(
            text(format!("已点击 {} 次", s.demo.clicks))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("home-btn-count"),
        );
    let switch = Switch::new(s.demo.notify)
        .label("通知")
        .description("产品更新与提示")
        .on_toggle(|s: &mut SiteState| s.demo.notify = !s.demo.notify)
        .build(t)
        .key("home-switch");
    let slider = Slider::new("home-volume", s.demo.volume)
        .range(0.0..=100.0)
        .step(5.0)
        .label("音量")
        .show_value()
        .width(Some(260.0))
        .on_change(|s: &mut SiteState, value, _| s.demo.volume = value)
        .build(t)
        .key("home-slider");
    let progress = Progress::new(Some(s.demo.progress))
        .label("存储空间")
        .show_value()
        .build(t)
        .key("home-progress");
    col()
        .key("home-featured")
        .w_full()
        .gap(12.0)
        .child(ui::section_title(
            t,
            "实时预览",
            "官网自身也由 rune-components 构建，下面的控件都可以直接交互",
        ))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .items_start()
                .gap(16.0)
                .child(feature_card(t, "button", "Button", button))
                .child(feature_card(t, "switch", "Switch", switch))
                .child(feature_card(t, "slider", "Slider", slider))
                .child(feature_card(t, "progress", "Progress", progress)),
        )
}
