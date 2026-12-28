//! Overview page: hero, colour tokens, typography and shape scales.

use rune::{Color, El, col, el, row, text};
use rune_components::{Button, ButtonVariant, IconButton, IconButtonVariant, Theme};
use rune_icons as ic;
use rune_tokens::ElevationLevel;

use crate::state::{Page, State};
use crate::ui::{caption, columns, hex6, page, panel};

pub fn view(s: &State, t: &Theme) -> El {
    page(
        t,
        "Overview",
        "Design tokens, icons and accessible components built directly on Rune.",
        vec![hero(s, t), colours(t), columns(typography(t), shapes(t))],
    )
}

fn hero(s: &State, t: &Theme) -> El {
    let c = &t.colors;
    let ink = c.text_on_accent;
    let gradient = c.accent.mix(Color::WHITE, 0.10);
    let gradient_end = c.accent.mix(c.info.solid, 0.62);
    let theme_icon = if s.dark { &ic::SUN } else { &ic::MOON };

    row()
        .key("hero")
        .w_full()
        .items_center()
        .gap(20.0)
        .padding(26.0)
        .radius(t.radius.xl)
        .fill(c.accent)
        .linear_gradient(std::f32::consts::PI * 0.75, [(0.0, gradient), (1.0, gradient_end)])
        .clip_rounded(t.radius.xl)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(
                    text("V0.1 · CORE COMPONENTS")
                        .font(t.typography.caption.tracking(0.08))
                        .color(ink.alpha(0.82)),
                )
                .child(text("Rune Components").font(t.typography.display).color(ink))
                .child(
                    text("A complete, themeable and accessible component library for the Rune UI framework.")
                        .font(t.typography.body)
                        .color(ink.alpha(0.9))
                        .wrap()
                        .max_w(520.0),
                ),
        )
        .child(
            Button::new("Explore components")
                .variant(ButtonVariant::Secondary)
                .trailing_icon(&ic::ARROW_RIGHT)
                .on_press(|s: &mut State| s.page = Page::Actions)
                .build(t)
                .key("hero-explore"),
        )
        .child(
            IconButton::new(theme_icon)
                .label("Toggle theme")
                .variant(IconButtonVariant::Secondary)
                .on_press(|s: &mut State| s.dark = !s.dark)
                .build(t)
                .key("hero-theme"),
        )
}

fn colours(t: &Theme) -> El {
    let c = &t.colors;
    let swatch = |name: &str, color: Color| {
        col()
            .grow(1.0)
            .min_w(90.0)
            .gap(6.0)
            .child(el().h(54.0).w_full().radius(t.radius.lg).fill(color).border(1.0, c.border_subtle))
            .child(text(name.to_owned()).font(t.typography.small_strong).color(c.text))
            .child(text(hex6(color)).font(t.typography.caption).color(c.text_subtle))
    };
    let accent_swatches = row().w_full().gap(12.0).children([
        swatch("Accent", c.accent),
        swatch("Success", c.success.solid),
        swatch("Warning", c.warning.solid),
        swatch("Danger", c.danger.solid),
        swatch("Info", c.info.solid),
        swatch("Text", c.text),
    ]);
    let surface_swatches = row().w_full().gap(12.0).children([
        swatch("Canvas", c.canvas),
        swatch("Surface", c.surface),
        swatch("Raised", c.surface_raised),
        swatch("Sunken", c.surface_sunken),
        swatch("Overlay", c.overlay),
        swatch("Border", c.border),
    ]);
    panel(t, "Colour tokens", vec![accent_swatches, surface_swatches])
}

fn typography(t: &Theme) -> El {
    let c = &t.colors;
    let rows: Vec<(&str, &str, rune::TextStyle)> = vec![
        ("Display", "Design with confidence", t.typography.display),
        ("Title", "Build native interfaces", t.typography.title),
        ("Heading", "Section heading", t.typography.heading),
        ("Subheading", "Card heading", t.typography.subheading),
        ("Body", "Body copy for longer descriptions and help text.", t.typography.body),
        ("Label", "Form label", t.typography.label),
        ("Small", "Secondary text and captions", t.typography.small),
        ("Mono", "cargo add rune-components", t.typography.mono),
    ];
    let body = rows
        .into_iter()
        .map(|(name, sample, style)| {
            row()
                .w_full()
                .items_baseline()
                .gap(12.0)
                .child(el().w(78.0).child(text(name.to_owned()).font(t.typography.caption).color(c.text_subtle)))
                .child(text(sample.to_owned()).font(style).color(c.text).truncate())
        })
        .collect::<Vec<_>>();
    let mut children = vec![col().w_full().gap(10.0).children(body)];
    children.push(caption(t, "Inter · weights 420–640"));
    col()
        .grow(1.0)
        .min_w(0.0)
        .child(panel(t, "Typography", children))
}

fn shapes(t: &Theme) -> El {
    let c = &t.colors;
    let radii = [("XS", t.radius.xs), ("SM", t.radius.sm), ("MD", t.radius.md), ("LG", t.radius.lg), ("XL", t.radius.xl)];
    let radius_tiles = row()
        .w_full()
        .gap(10.0)
        .children(radii.into_iter().map(|(name, r)| {
            col()
                .grow(1.0)
                .gap(6.0)
                .items_center()
                .child(
                    el()
                        .size(44.0, 44.0)
                        .radius(r)
                        .fill(c.accent_soft)
                        .border(1.0, c.accent.alpha(0.45)),
                )
                .child(text(format!("{name} · {r:.0}")).font(t.typography.caption).color(c.text_subtle))
        }));

    let levels = [
        ("None", ElevationLevel::None),
        ("Raised", ElevationLevel::Raised),
        ("Floating", ElevationLevel::Floating),
        ("Overlay", ElevationLevel::Overlay),
    ];
    let elevation_tiles = row()
        .w_full()
        .gap(14.0)
        .padding(8.0)
        .children(levels.into_iter().map(|(name, level)| {
            col()
                .grow(1.0)
                .h(54.0)
                .center()
                .radius(t.radius.lg)
                .fill(c.surface_raised)
                .border(1.0, c.border_subtle)
                .child(text(name.to_owned()).font(t.typography.caption).color(c.text_muted))
                .pipe(|e| t.elevate(e, level))
        }));

    col().grow(1.0).min_w(0.0).child(panel(
        t,
        "Radius & elevation",
        vec![radius_tiles, el().h(2.0), elevation_tiles],
    ))
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}
