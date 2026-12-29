//! Web preview example for rune-components.
//!
//! The same view runs as a desktop window (`cargo run -p rune-web-preview`) and in the browser
//! (`node scripts/web-preview.mjs`, which builds `wasm32-unknown-unknown` and serves the bundle).

#![forbid(unsafe_code)]

use rune::{AppSpec, Color, Cx, El, TextEdit, col, el, icon, row, text};
use rune_components::{
    Alert, Badge, Button, Card, Checkbox, IconButton, IconButtonVariant, Progress, ScrollArea, Switch, TextInput,
    Theme,
};
use rune_icons as ic;
use rune_tokens::Tone;

pub struct State {
    dark: bool,
    name: TextEdit,
    clicks: u32,
    remember: bool,
    updates: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { dark: true, name: TextEdit::new(""), clicks: 0, remember: true, updates: false }
    }
}

fn target_name(s: &State) -> &str {
    let trimmed = s.name.text.trim();
    if trimmed.is_empty() { "world" } else { trimmed }
}

pub fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let t = if s.dark { Theme::dark() } else { Theme::light() };
    let content = col()
        .key("preview-content")
        .w_full()
        .items_center()
        .padding(28.0)
        .pb(56.0)
        .child(
            col()
                .key("preview-column")
                .w_full()
                .max_w(960.0)
                .gap(20.0)
                .child(greeting(s, &t))
                .child(preferences(s, &t))
                .child(tokens(&t)),
        );
    let scroller = ScrollArea::vertical()
        .key("preview-scroll")
        .edge_fade(20.0)
        .child(content)
        .build(&t);
    col()
        .key("frame")
        .w_full()
        .h_full()
        .fill(t.colors.canvas)
        .child(header(s, &t))
        .child(scroller.w_full().grow(1.0).min_h(0.0))
}

fn header(s: &State, t: &Theme) -> El {
    let c = &t.colors;
    let theme_icon = if s.dark { &ic::SUN } else { &ic::MOON };
    row()
        .key("header")
        .w_full()
        .h(58.0)
        .px(20.0)
        .gap(12.0)
        .items_center()
        .fill(c.canvas)
        .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
        .child(
            el()
                .size(30.0, 30.0)
                .center()
                .radius(t.radius.md)
                .fill(c.accent)
                .linear_gradient(
                    std::f32::consts::PI * 0.75,
                    [
                        (0.0, c.accent.mix(Color::WHITE, 0.14)),
                        (1.0, c.accent.mix(c.info.solid, 0.6)),
                    ],
                )
                .a11y_hidden()
                .child(icon(&ic::LAYOUT_GRID, 16.0).color(Color::WHITE)),
        )
        .child(text("Rune Components").font(t.typography.subheading).color(c.text))
        .child(Badge::new("Web Preview").tone(Tone::Accent).build(t))
        .child(el().grow(1.0))
        .child(text(t.name.clone()).font(t.typography.small).color(c.text_subtle))
        .child(
            IconButton::new(theme_icon)
                .label("Toggle theme")
                .variant(IconButtonVariant::Ghost)
                .help(if s.dark { "Switch to light theme" } else { "Switch to dark theme" })
                .on_press(|s: &mut State| s.dark = !s.dark)
                .build(t)
                .key("theme-toggle"),
        )
}

fn greeting(s: &State, t: &Theme) -> El {
    let input = TextInput::new(&s.name)
        .label("Name")
        .placeholder("Ada Lovelace")
        .leading_icon(&ic::USER)
        .clearable()
        .on_edit(|s: &mut State| &mut s.name)
        .build(t)
        .key("name-input");
    let button = Button::new("Greet")
        .icon(&ic::SPARKLES)
        .on_press(|s: &mut State| s.clicks += 1)
        .build(t)
        .key("greet-button");
    let counter = Badge::new(format!("{} pressed", s.clicks))
        .tone(if s.clicks > 0 { Tone::Success } else { Tone::Neutral })
        .build(t);
    let mut card = Card::new()
        .key("card-greeting")
        .title("Greeting")
        .icon(&ic::MAIL)
        .action(counter)
        .child(row().w_full().gap(10.0).items_center().child(input.grow(1.0)).child(button));
    if s.clicks > 0 {
        card = card.child(
            Alert::new(format!("Hello, {}!", target_name(s)))
                .tone(Tone::Success)
                .description(format!("Button pressed {} time{}", s.clicks, if s.clicks == 1 { "" } else { "s" }))
                .build(t)
                .key("greeting-alert"),
        );
    }
    card.build(t)
}

fn preferences(s: &State, t: &Theme) -> El {
    let remember = Checkbox::new(s.remember)
        .label("Remember this device")
        .description("Skip verification for 30 days")
        .on_toggle(|s: &mut State| s.remember = !s.remember)
        .build(t)
        .key("check-remember");
    let updates = Switch::new(s.updates)
        .label("Product updates")
        .description("Release notes and maintenance notices")
        .on_toggle(|s: &mut State| s.updates = !s.updates)
        .build(t)
        .key("switch-updates");
    Card::new()
        .key("card-preferences")
        .title("Preferences")
        .icon(&ic::SLIDERS)
        .child(remember)
        .child(updates)
        .build(t)
}

fn tokens(t: &Theme) -> El {
    let tones = [
        (Tone::Neutral, "Neutral"),
        (Tone::Accent, "Accent"),
        (Tone::Success, "Success"),
        (Tone::Warning, "Warning"),
        (Tone::Danger, "Danger"),
        (Tone::Info, "Info"),
    ];
    let badges = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .children(tones.into_iter().map(|(tone, label)| Badge::new(label).tone(tone).dot().build(t)));
    Card::new()
        .key("card-tokens")
        .title("Tokens")
        .icon(&ic::SPARKLES)
        .action(Badge::new(t.name.clone()).tone(Tone::Neutral).build(t))
        .child(badges)
        .child(Progress::new(Some(0.64)).label("Storage").show_value().build(t))
        .build(t)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::run(AppSpec::new("Rune Components Web Preview", (1080.0, 840.0), State::default, view));
}
