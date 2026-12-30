//! Design tokens page: live colours, typography, radius, spacing, elevation and motion samples.

use rune::{Color, El, col, el, row, text};
use rune_components::{Callout, Theme};
use rune_tokens::ElevationLevel;

use crate::state::SiteState;
use crate::ui;

pub fn view(_s: &SiteState, t: &Theme) -> El {
    let c = &t.colors;
    let surfaces = vec![
        ("canvas", c.canvas),
        ("surface", c.surface),
        ("surface_raised", c.surface_raised),
        ("surface_sunken", c.surface_sunken),
        ("surface_hover", c.surface_hover),
        ("surface_active", c.surface_active),
        ("surface_disabled", c.surface_disabled),
        ("overlay", c.overlay),
        ("hover", c.hover),
        ("active", c.active),
        ("scrim", c.scrim),
    ];
    let texts = vec![
        ("text", c.text),
        ("text_muted", c.text_muted),
        ("text_subtle", c.text_subtle),
        ("text_disabled", c.text_disabled),
        ("text_on_accent", c.text_on_accent),
        ("text_accent", c.text_accent),
    ];
    let borders = vec![
        ("border_subtle", c.border_subtle),
        ("border", c.border),
        ("border_strong", c.border_strong),
        ("border_focus", c.border_focus),
        ("border_disabled", c.border_disabled),
    ];
    let accents = vec![
        ("accent", c.accent),
        ("accent_hover", c.accent_hover),
        ("accent_active", c.accent_active),
        ("accent_soft", c.accent_soft),
        ("accent_soft_hover", c.accent_soft_hover),
        ("selection", c.selection),
        ("track", c.track),
        ("knob", c.knob),
    ];
    let mut status = Vec::new();
    for (name, palette) in [
        ("success", c.success),
        ("warning", c.warning),
        ("danger", c.danger),
        ("info", c.info),
    ] {
        status.push((format!("{name}.fg"), palette.fg));
        status.push((format!("{name}.bg"), palette.bg));
        status.push((format!("{name}.border"), palette.border));
        status.push((format!("{name}.solid"), palette.solid));
        status.push((format!("{name}.on_solid"), palette.on_solid));
    }

    col()
        .key("tokens-page")
        .w_full()
        .gap(18.0)
        .child(ui::page_header(
            t,
            "设计 Token",
            &format!(
                "当前主题：{} —— 以下样例全部实时读取当前 Theme，右上角切换明暗即可对比两套 Aurora 主题。",
                t.name
            ),
        ))
        .child(swatch_panel(t, "tokens-surfaces", "表面与背景", surfaces.into_iter().map(|(n, col)| (n.to_owned(), col))))
        .child(swatch_panel(t, "tokens-text", "文本", texts.into_iter().map(|(n, col)| (n.to_owned(), col))))
        .child(swatch_panel(t, "tokens-borders", "边框", borders.into_iter().map(|(n, col)| (n.to_owned(), col))))
        .child(swatch_panel(t, "tokens-accents", "强调", accents.into_iter().map(|(n, col)| (n.to_owned(), col))))
        .child(swatch_panel(t, "tokens-status", "状态色（success / warning / danger / info）", status))
        .child(typography_panel(t))
        .child(scale_panel(t))
        .child(elevation_panel(t))
        .child(motion_panel(t))
        .child(
            Callout::new("定制主题")
                .tone(Tone::Accent)
                .description(
                    "Theme::from_palette(PaletteSeed { bg, fg, accent }) 由三个种子色派生整套语义 token；Theme::from_kit(&kit)（feature kit）可导入 rune-kit 主题；所有字段公开，可用结构体更新语法局部覆盖。",
                )
                .build(t),
        )
}

use rune_tokens::Tone;

fn swatch(t: &Theme, name: &str, color: Color) -> El {
    let c = &t.colors;
    col()
        .grow(1.0)
        .min_w(112.0)
        .gap(6.0)
        .child(
            el().h(48.0)
                .w_full()
                .radius(t.radius.lg)
                .fill(color)
                .border(1.0, c.border_subtle),
        )
        .child(
            text(name.to_owned())
                .font(t.typography.small_strong)
                .color(c.text)
                .truncate(),
        )
        .child(
            text(ui::hex6(color))
                .font(t.typography.caption)
                .color(c.text_subtle),
        )
}

fn swatch_panel(
    t: &Theme,
    key: &str,
    title: &str,
    items: impl IntoIterator<Item = (String, Color)>,
) -> El {
    let c = &t.colors;
    col()
        .key(key)
        .w_full()
        .gap(12.0)
        .padding(18.0)
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(
            text(title.to_owned())
                .font(t.typography.subheading)
                .color(c.text),
        )
        .child(
            row().w_full().flex_wrap().items_start().gap(12.0).children(
                items
                    .into_iter()
                    .map(|(name, color)| swatch(t, &name, color)),
            ),
        )
}

fn typography_panel(t: &Theme) -> El {
    let c = &t.colors;
    let rows: [(&str, rune::TextStyle, &str); 13] = [
        ("display", t.typography.display, "Design with confidence"),
        ("title", t.typography.title, "构建原生界面"),
        ("heading", t.typography.heading, "章节标题"),
        ("subheading", t.typography.subheading, "卡片标题"),
        (
            "body",
            t.typography.body,
            "正文段落：用于较长的说明与帮助文字。",
        ),
        ("body_strong", t.typography.body_strong, "强调正文"),
        ("ui", t.typography.ui, "默认界面文字"),
        ("ui_strong", t.typography.ui_strong, "强调界面文字"),
        ("label", t.typography.label, "表单标签"),
        ("small", t.typography.small, "次要文字与说明"),
        ("small_strong", t.typography.small_strong, "强调次要文字"),
        ("caption", t.typography.caption, "徽章与辅助文字"),
        ("mono", t.typography.mono, "cargo add rune-components"),
    ];
    let body = rows
        .into_iter()
        .map(|(name, style, sample)| {
            row()
                .w_full()
                .items_baseline()
                .gap(12.0)
                .child(
                    el().w(92.0).child(
                        text(name.to_owned())
                            .font(t.typography.caption)
                            .color(c.text_subtle),
                    ),
                )
                .child(text(sample.to_owned()).font(style).color(c.text).truncate())
        })
        .collect::<Vec<_>>();
    col()
        .key("tokens-typography")
        .w_full()
        .gap(12.0)
        .padding(18.0)
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(text("字体层级").font(t.typography.subheading).color(c.text))
        .child(col().w_full().gap(10.0).children(body))
}

fn scale_panel(t: &Theme) -> El {
    let c = &t.colors;
    let radii = [
        ("xs", t.radius.xs),
        ("sm", t.radius.sm),
        ("md", t.radius.md),
        ("lg", t.radius.lg),
        ("xl", t.radius.xl),
    ];
    let radius_tiles = row()
        .w_full()
        .gap(10.0)
        .children(radii.into_iter().map(|(name, r)| {
            col()
                .grow(1.0)
                .gap(6.0)
                .items_center()
                .child(
                    el().size(44.0, 44.0)
                        .radius(r)
                        .fill(c.accent_soft)
                        .border(1.0, c.accent.alpha(0.45)),
                )
                .child(
                    text(format!("{name} · {r:.0}"))
                        .font(t.typography.caption)
                        .color(c.text_subtle),
                )
        }));
    let spacings = [
        ("xxs", t.spacing.xxs),
        ("xs", t.spacing.xs),
        ("sm", t.spacing.sm),
        ("md", t.spacing.md),
        ("lg", t.spacing.lg),
        ("xl", t.spacing.xl),
        ("xxl", t.spacing.xxl),
    ];
    let spacing_tiles =
        row()
            .w_full()
            .flex_wrap()
            .gap(14.0)
            .items_end()
            .children(spacings.into_iter().map(|(name, value)| {
                col()
                    .gap(6.0)
                    .items_center()
                    .child(el().h(28.0).w(value).radius(t.radius.xs).fill(c.accent))
                    .child(
                        text(format!("{name} {value:.0}"))
                            .font(t.typography.caption)
                            .color(c.text_subtle),
                    )
            }));
    col()
        .key("tokens-scale")
        .w_full()
        .gap(14.0)
        .padding(18.0)
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(text("圆角").font(t.typography.subheading).color(c.text))
        .child(radius_tiles)
        .child(
            text("间距（4pt 网格 + 2pt 半步）")
                .font(t.typography.subheading)
                .color(c.text),
        )
        .child(spacing_tiles)
}

fn elevation_panel(t: &Theme) -> El {
    let c = &t.colors;
    let levels = [
        ("None", ElevationLevel::None),
        ("Raised", ElevationLevel::Raised),
        ("Floating", ElevationLevel::Floating),
        ("Overlay", ElevationLevel::Overlay),
    ];
    let tiles = row()
        .w_full()
        .flex_wrap()
        .gap(14.0)
        .padding(8.0)
        .children(levels.into_iter().map(|(name, level)| {
            el().grow(1.0)
                .min_w(120.0)
                .h(60.0)
                .center()
                .radius(t.radius.lg)
                .fill(c.surface_raised)
                .border(1.0, c.border_subtle)
                .pipe_elevation(t, level)
                .child(
                    text(name.to_owned())
                        .font(t.typography.caption)
                        .color(c.text_muted),
                )
        }));
    col()
        .key("tokens-elevation")
        .w_full()
        .gap(12.0)
        .padding(18.0)
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(text("阴影层级").font(t.typography.subheading).color(c.text))
        .child(tiles)
}

fn motion_panel(t: &Theme) -> El {
    let c = &t.colors;
    let rows = [
        (
            "control",
            t.motion.control.duration,
            t.motion.control.bounce,
            "控件反馈：复选框、开关滑块、悬停变色",
        ),
        (
            "overlay",
            t.motion.overlay.duration,
            t.motion.overlay.bounce,
            "浮层开合：菜单、气泡、对话框",
        ),
        (
            "disclosure",
            t.motion.disclosure.duration,
            t.motion.disclosure.bounce,
            "展开折叠：手风琴、折叠面板",
        ),
    ];
    col()
        .key("tokens-motion")
        .w_full()
        .gap(10.0)
        .padding(18.0)
        .radius(t.radius.xl)
        .fill(c.surface)
        .border(1.0, c.border_subtle)
        .child(
            text("动效（解析弹簧）")
                .font(t.typography.subheading)
                .color(c.text),
        )
        .children(rows.into_iter().map(|(name, duration, bounce, desc)| {
            row()
                .w_full()
                .items_center()
                .gap(12.0)
                .flex_wrap()
                .child(
                    text(name.to_owned())
                        .font(t.typography.small_strong)
                        .color(c.text)
                        .w(96.0),
                )
                .child(
                    text(format!("duration {duration:.2}s · bounce {bounce:.2}"))
                        .font(t.typography.mono)
                        .color(c.text_accent),
                )
                .child(
                    text(desc.to_owned())
                        .font(t.typography.small)
                        .color(c.text_muted),
                )
        }))
}

trait ElevateExt {
    fn pipe_elevation(self, t: &Theme, level: ElevationLevel) -> El;
}

impl ElevateExt for El {
    fn pipe_elevation(self, t: &Theme, level: ElevationLevel) -> El {
        t.elevation.apply(self, level)
    }
}
