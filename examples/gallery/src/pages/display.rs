//! Display page: badges, tags, alerts, cards, lists, empty states, progress and skeletons.

use rune::{El, col, el, row, text};
use rune_components::{
    Alert, Badge, BadgeVariant, Blockquote, Button, ButtonVariant, Callout, Card, Collapse, Countdown, Date, Divider,
    Ellipsis, Empty, Equation, GradientText, HeadingLevel, IconButton, IconButtonVariant, InfiniteScroll, List,
    ListItem, Marquee, NumberAnimation, Paragraph, Progress, ProgressCircle, Skeleton, SkeletonGroup, Spinner, Tag,
    Text, Theme, Time, TimeKind, TimeValue, Title,
};
use rune_icons as ic;
use rune_tokens::{ControlSize, Tone};

use crate::state::State;
use crate::ui::{columns, page, panel, sample};

pub fn view(s: &State, t: &Theme) -> El {
    page(
        t,
        "Display",
        "Cards, badges, alerts, lists, progress indicators and loading placeholders.",
        vec![
            columns(badges(t), tags(s, t)),
            panel(t, "Alerts & callouts", vec![alerts(s, t)]),
            panel(t, "Cards", vec![cards(t)]),
            columns(list(s, t), empty(t)),
            panel(t, "Typography & motion", vec![typography_demo(s, t)]),
            panel(t, "Time, countdown & equation", vec![time_equation_demo(s, t)]),
            panel(t, "Infinite scroll", vec![infinite_scroll_demo(s, t)]),
            panel(t, "Progress & loading", vec![progress(t)]),
            columns(skeletons(t), dividers_and_collapse(s, t)),
        ],
    )
}

fn badges(t: &Theme) -> El {
    let tones = [Tone::Neutral, Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger, Tone::Info];
    let label = |tone: Tone| match tone {
        Tone::Neutral => "Neutral",
        Tone::Accent => "Accent",
        Tone::Success => "Success",
        Tone::Warning => "Warning",
        Tone::Danger => "Danger",
        Tone::Info => "Info",
    };
    let soft = row().w_full().flex_wrap().gap(8.0).children(tones.into_iter().map(|tone| {
        Badge::new(label(tone)).tone(tone).dot().build(t)
    }));
    let solid = row().w_full().flex_wrap().gap(8.0).children(tones.into_iter().map(|tone| {
        Badge::new(label(tone)).tone(tone).variant(BadgeVariant::Solid).build(t)
    }));
    let outline = row().w_full().flex_wrap().gap(8.0).items_center().children([
        Badge::new("Outline").tone(Tone::Accent).variant(BadgeVariant::Outline).build(t),
        Badge::new("With icon").tone(Tone::Success).icon(&ic::CHECK).build(t),
        Badge::new("12 open").tone(Tone::Neutral).build(t),
    ]);
    col().grow(1.0).child(panel(t, "Badges", vec![soft, solid, outline]))
}

fn tags(s: &State, t: &Theme) -> El {
    let tones = [Tone::Accent, Tone::Info, Tone::Success, Tone::Warning];
    let mut tags_row = row().w_full().flex_wrap().gap(8.0);
    for (i, tag) in s.tags.iter().enumerate() {
        let name = tag.clone();
        tags_row = tags_row.child(
            Tag::new(tag.clone())
                .tone(tones[i % tones.len()])
                .removable()
                .on_remove(move |s: &mut State| s.tags.retain(|x| x != &name))
                .build(t)
                .key(format!("tag-{i}")),
        );
    }
    if s.tags.is_empty() {
        tags_row = tags_row.child(text("All tags removed").font(t.typography.small).color(t.colors.text_subtle));
    }
    let examples = row().w_full().flex_wrap().gap(8.0).items_center().children([
        Tag::new("With icon").icon(&ic::TAG).build(t),
        Tag::new("Disabled").disabled(true).build(t),
        Tag::new("Neutral").tone(Tone::Neutral).build(t),
    ]);
    col().grow(1.0).child(panel(t, "Tags", vec![tags_row, examples]))
}

fn alerts(s: &State, t: &Theme) -> El {
    let mut items: Vec<El> = Vec::new();
    if s.alert_visible {
        items.push(
            Alert::new("Update available")
                .tone(Tone::Info)
                .description("Version 0.2 is ready to install with new components and fixes.")
                .action(
                    Button::new("Install")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .build(t),
                )
                .closable()
                .on_close(|s: &mut State| s.alert_visible = false)
                .build(t)
                .key("alert-update"),
        );
    } else {
        items.push(
            row().key("alert-restore-row").items_center().gap(10.0).child(
                Button::new("Restore alert")
                    .variant(ButtonVariant::Soft)
                    .size(ControlSize::Small)
                    .on_press(|s: &mut State| s.alert_visible = true)
                    .build(t)
                    .key("alert-restore"),
            ),
        );
    }
    items.push(
        Alert::new("Changes saved")
            .tone(Tone::Success)
            .description("Your workspace settings were updated.")
            .build(t),
    );
    items.push(
        Alert::new("Storage almost full")
            .tone(Tone::Warning)
            .description("You have used 92% of your plan's storage.")
            .build(t),
    );
    items.push(
        Alert::new("Deployment failed")
            .tone(Tone::Danger)
            .description("Build exited with status 1. Check the logs for details.")
            .build(t),
    );
    items.push(
        Callout::new("Keyboard tip")
            .tone(Tone::Accent)
            .description("Press ⌘K to open the command palette from anywhere.")
            .build(t),
    );
    col().w_full().gap(10.0).children(items)
}

fn cards(t: &Theme) -> El {
    let settings = Card::new()
        .title("Project settings")
        .description("Manage workspace defaults")
        .icon(&ic::SLIDERS)
        .action(IconButton::new(&ic::MORE_HORIZONTAL).label("More options").variant(IconButtonVariant::Ghost).build(t))
        .child(
            text("Changes apply to every member of the workspace.")
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .wrap(),
        )
        .child(
            row().gap(8.0).items_center().flex_wrap().children([
                Badge::new("Private").tone(Tone::Neutral).build(t),
                Badge::new("Region eu-west").tone(Tone::Info).build(t),
                Badge::new("Verified").tone(Tone::Success).icon(&ic::CHECK).build(t),
            ]),
        )
        .footer(
            row().w_full().gap(8.0).items_center().child(el().grow(1.0)).child(
                Button::new("Save changes")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Small)
                    .build(t),
            ),
        )
        .build(t);

    let deployment = Card::new()
        .title("Deployment")
        .description("Production · eu-west-1")
        .icon(&ic::SPARKLES)
        .accent(t.colors.info.solid)
        .elevated(true)
        .action(Badge::new("In progress").tone(Tone::Info).dot().build(t))
        .child(Progress::new(Some(0.72)).label("Rolling out build 482").show_value().build(t))
        .child(
            row().gap(8.0).items_center().child(
                text("3 of 4 instances updated")
                    .font(t.typography.small)
                    .color(t.colors.text_muted),
            ),
        )
        .build(t);

    row().w_full().gap(16.0).items_start().children([settings.grow(1.0), deployment.grow(1.0)])
}

fn list(s: &State, t: &Theme) -> El {
    let item = |key: &str, title: &str, meta: &str, icon: &'static rune::Icon, badge: (&str, Tone)| {
        ListItem::new(key, title)
            .description(meta)
            .leading(
                el()
                    .size(30.0, 30.0)
                    .center()
                    .radius(t.radius.md)
                    .fill(t.colors.accent_soft)
                    .child(rune::icon(icon, 15.0).color(t.colors.text_accent)),
            )
            .trailing(Badge::new(badge.0).tone(badge.1).build(t))
    };
    let items = [
        item("design", "Design system", "128 components · updated 2h ago", &ic::LAYOUT_GRID, ("Active", Tone::Success)),
        item("docs", "Documentation", "42 pages · published", &ic::FILE, ("Public", Tone::Info)),
        item("icons", "Icon library", "64 icons · 16 px grid", &ic::SPARKLES, ("New", Tone::Accent)),
        item("archive", "Archive", "Read-only · 2025", &ic::FOLDER, ("Archived", Tone::Neutral)),
    ];
    let list_el = List::new(items)
        .selected(s.list_selected.as_deref())
        .dividers(true)
        .on_select(|s: &mut State, key, _| s.list_selected = Some(key.to_owned()))
        .build(t)
        .key("spaces-list");
    col().grow(1.0).child(panel(
        t,
        "List",
        vec![
            list_el,
            text(format!("Selected: {}", s.list_selected.as_deref().unwrap_or("none")))
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .key("list-selected"),
        ],
    ))
}

fn empty(t: &Theme) -> El {
    let placeholder = Empty::new()
        .icon(&ic::INBOX)
        .title("No files yet")
        .description("Upload a file or create a folder to get started.")
        .action(
            Button::new("Upload file")
                .variant(ButtonVariant::Soft)
                .icon(&ic::UPLOAD)
                .size(ControlSize::Small)
                .build(t),
        )
        .build(t);
    let compact = Empty::new()
        .compact(true)
        .icon(&ic::SEARCH)
        .title("No results")
        .description("Try a different search term.")
        .build(t);
    col().grow(1.0).child(panel(t, "Empty states", vec![placeholder, rune_components::Divider::horizontal().build(t), compact]))
}

fn typography_demo(s: &State, t: &Theme) -> El {
    let long = "Aurora design tokens keep every surface, border and accent legible across light and dark themes without hand-tuned hex values.";
    let type_col = col()
        .grow(1.0)
        .min_w(260.0)
        .gap(8.0)
        .items_start()
        .child(Title::new("Design with confidence").level(HeadingLevel::H2).build(t))
        .child(Paragraph::new("Semantic tokens drive typography, spacing and colour across every component.").build(t))
        .child(
            row()
                .gap(12.0)
                .flex_wrap()
                .items_center()
                .child(Text::new("Strong").strong(true).build(t))
                .child(Text::new("Inline code").code(true).build(t))
                .child(Text::new("Accent").tone(Tone::Accent).build(t)),
        )
        .child(Blockquote::new("Clarity is the presence of intent, not the absence of decoration.").cite("Design principles").build(t));
    let trunc = col()
        .w(300.0)
        .gap(8.0)
        .items_start()
        .child(Ellipsis::new(long).tooltip(long).build(t).key("ellipsis-single"))
        .child(Ellipsis::new(long).lines(2).tooltip(long).build(t).key("ellipsis-multi"));
    let motion = col()
        .w(300.0)
        .gap(10.0)
        .items_start()
        .child(GradientText::new("Gradient headline").font(t.typography.title).build(t))
        .child(
            row()
                .gap(12.0)
                .items_center()
                .child(NumberAnimation::new("number-anim", s.extra.number_value).prefix("¥").build(t))
                .child(
                    Button::new("Add 250")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .on_press(|s: &mut State| s.extra.number_value += 250.0)
                        .build(t)
                        .key("number-bump"),
                ),
        );
    let marquee = Marquee::new("gallery-marquee", |t| {
        vec![
            text("Release notes").font(t.typography.small_strong).color(t.colors.text_accent),
            text("Design tokens").font(t.typography.small_strong).color(t.colors.text_accent),
            text("Component gallery").font(t.typography.small_strong).color(t.colors.text_accent),
        ]
    })
    .duration(18.0)
    .gap(36.0)
    .build(t);
    col()
        .w_full()
        .gap(16.0)
        .child(row().w_full().gap(24.0).items_start().child(type_col.min_w(260.0)).child(trunc).child(motion))
        .child(marquee)
}

fn time_equation_demo(s: &State, t: &Theme) -> El {
    let today = Date::new(2026, 12, 31).unwrap_or(Date { year: 2026, month: 12, day: 31 });
    let times = row()
        .gap(24.0)
        .flex_wrap()
        .items_center()
        .child(Time::new(today).time(TimeValue::new(14, 30)).build(t).key("time-datetime"))
        .child(Time::new(today).kind(TimeKind::Relative).relative_to(today.add_days(-3)).build(t).key("time-relative"))
        .child(Time::new(today).format("yyyy-MM-dd").build(t).key("time-format"));
    let countdown = row()
        .gap(12.0)
        .items_center()
        .child(Countdown::new("countdown-demo", &s.extra.countdown, s.extra.now).tone(Tone::Accent).build(t))
        .child(
            Button::new("Restart")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Small)
                .on_press(|s: &mut State| {
                    s.extra.countdown.start(s.extra.now, std::time::Duration::from_secs(90));
                    s.extra.countdown_armed = true;
                })
                .build(t)
                .key("countdown-restart"),
        );
    let equations = col()
        .gap(8.0)
        .items_start()
        .child(Equation::new(r"E = mc^2").build(t).key("equation-inline"))
        .child(
            Equation::new(r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a} + \sum_{i=1}^{n} \alpha_i")
                .display(true)
                .build(t)
                .key("equation-display"),
        );
    col().w_full().gap(12.0).child(times).child(countdown).child(equations)
}

fn infinite_scroll_demo(s: &State, t: &Theme) -> El {
    let items = (0..s.extra.feed_count)
        .map(|i| {
            row()
                .key(format!("feed-row-{i}"))
                .w_full()
                .py(8.0)
                .px(12.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], t.colors.border_subtle)
                .child(text(format!("Activity #{:02}", i + 1)).font(t.typography.small).color(t.colors.text))
        })
        .collect::<Vec<_>>();
    let feed = InfiniteScroll::new("gallery-feed")
        .height(220.0)
        .has_more(s.extra.feed_count < 120)
        .end_label("All caught up")
        .on_load(|s: &mut State, _| {
            s.extra.feed_count = (s.extra.feed_count + 30).min(120);
        })
        .children(items)
        .build(t);
    el()
        .w_full()
        .radius(t.radius.lg)
        .border(1.0, t.colors.border_subtle)
        .clip_rounded(t.radius.lg)
        .child(feed)
}

fn progress(t: &Theme) -> El {
    let bar = col().grow(1.0).gap(16.0).children([
        Progress::new(Some(0.64)).label("Storage used").show_value().build(t),
        Progress::new(Some(0.36)).label("Warning level").tone(Tone::Warning).show_value().build(t),
        Progress::new(Some(0.82)).label("Success level").tone(Tone::Success).show_value().height(6.0).build(t),
        Progress::new(None).label("Indeterminate").build(t),
    ]);
    let rings = row().items_center().gap(22.0).padding(4.0).children([
        ProgressCircle::new(0.62).size(56.0).show_value().label("Upload").build(t),
        ProgressCircle::new(0.25).size(40.0).tone(Tone::Warning).label("Quota").build(t),
        ProgressCircle::new(0.9).size(40.0).tone(Tone::Success).label("Health").build(t),
        ProgressCircle::new(1.0).size(40.0).tone(Tone::Info).label("Synced").build(t),
    ]);
    let spinners = row().items_center().gap(16.0).children([
        Spinner::new().size(14.0).label("Loading small").build(t),
        Spinner::new().size(20.0).label("Loading").build(t),
        Spinner::new().size(28.0).tone(Tone::Neutral).label("Loading large").build(t),
    ]);
    row().w_full().gap(24.0).items_center().children([bar, col().gap(16.0).items_start().child(rings).child(spinners)])
}

fn skeletons(t: &Theme) -> El {
    let group = SkeletonGroup::new().avatar(true).lines(3).build(t);
    let shapes = row().w_full().gap(12.0).items_center().children([
        Skeleton::circle(36.0).build(t),
        col().grow(1.0).gap(8.0).children([
            Skeleton::new().height(14.0).build(t),
            Skeleton::new().height(14.0).width(140.0).build(t),
        ]),
    ]);
    col().grow(1.0).child(panel(t, "Skeleton", vec![group, shapes]))
}

fn dividers_and_collapse(s: &State, t: &Theme) -> El {
    let divider_row = row().w_full().gap(12.0).items_center().child(
        text("Left").font(t.typography.small).color(t.colors.text_muted),
    ).child(Divider::vertical().build(t)).child(
        text("Right").font(t.typography.small).color(t.colors.text_muted),
    );
    let collapse_body = el()
        .w_full()
        .padding(12.0)
        .radius(t.radius.md)
        .fill(t.colors.surface_sunken)
        .child(
            text("Collapse animates its height between zero and the content's intrinsic height while keeping the child mounted.")
                .font(t.typography.small)
                .color(t.colors.text_muted)
                .wrap(),
        );
    let toggle = Button::new(if s.task_collapsed { "Show details" } else { "Hide details" })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Small)
        .on_press(|s: &mut State| s.task_collapsed = !s.task_collapsed)
        .build(t)
        .key("collapse-toggle");
    let collapse = Collapse::new(s.task_collapsed).child(collapse_body).build(t);
    col().grow(1.0).child(panel(
        t,
        "Dividers & collapse",
        vec![
            sample(t, "Horizontal", Divider::horizontal().build(t)),
            sample(t, "With label", Divider::horizontal().label("OR").build(t)),
            sample(t, "Vertical", divider_row),
            sample(t, "Collapse", col().gap(10.0).items_start().child(toggle).child(collapse)),
        ],
    ))
}
