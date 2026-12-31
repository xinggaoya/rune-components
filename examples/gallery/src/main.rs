//! Rune Components Gallery: every component in both themes, with headless snapshot and script
//! support inherited from `rune::run`.
//!
//! ```sh
//! cargo run -p rune-gallery                                    # desktop window
//! cargo run -p rune-gallery -- --list-scenes                   # list headless scenes
//! cargo run -p rune-gallery -- --scene actions --snap out.png  # headless snapshot
//! ```

#![forbid(unsafe_code)]

mod extra;
mod pages;
mod state;
mod ui;
mod view;

use rune::{AppSpec, Tx};
use state::{Page, State};

fn scene(page: Page, dark: bool) -> impl Fn(&mut State) {
    move |s: &mut State| {
        s.dark = dark;
        s.page = page;
    }
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("default", |_| {}),
            ("light", |s| s.dark = false),
            ("overview-dark", |s| scene(Page::Overview, true)(s)),
            ("overview-light", |s| scene(Page::Overview, false)(s)),
            ("actions", |s| scene(Page::Actions, true)(s)),
            ("actions-light", |s| scene(Page::Actions, false)(s)),
            ("inputs", |s| scene(Page::Inputs, true)(s)),
            ("inputs-light", |s| scene(Page::Inputs, false)(s)),
            ("selects", |s| scene(Page::Selects, true)(s)),
            ("selects-light", |s| scene(Page::Selects, false)(s)),
            ("selects-open", |s| {
                scene(Page::Selects, true)(s);
                s.role_open = true;
            }),
            ("selects-multi-open", |s| {
                scene(Page::Selects, true)(s);
                s.tags_open = true;
            }),
            ("selects-combo-open", |s| {
                scene(Page::Selects, true)(s);
                s.city_edit = rune::TextEdit::new("to");
                s.city_open = true;
            }),
            ("forms", |s| scene(Page::Forms, true)(s)),
            ("forms-light", |s| scene(Page::Forms, false)(s)),
            ("display", |s| scene(Page::Display, true)(s)),
            ("display-light", |s| scene(Page::Display, false)(s)),
            ("navigation", |s| scene(Page::Navigation, true)(s)),
            ("navigation-light", |s| scene(Page::Navigation, false)(s)),
            ("overlays", |s| scene(Page::Overlays, true)(s)),
            ("overlays-light", |s| scene(Page::Overlays, false)(s)),
            ("overlays-dialog", |s| {
                scene(Page::Overlays, true)(s);
                s.dialog_open = true;
            }),
            ("overlays-popover", |s| {
                scene(Page::Overlays, true)(s);
                s.popover_open = true;
            }),
            ("overlays-dropdown", |s| {
                scene(Page::Overlays, true)(s);
                s.dropdown_open = true;
            }),
            ("overlays-context", |s| {
                scene(Page::Overlays, true)(s);
                s.context_at = Some((760.0, 560.0));
            }),
            ("overlays-toast", |s| {
                scene(Page::Overlays, true)(s);
                s.toast = Some(state::ToastKind::Undo);
            }),
            ("primitives", |s| scene(Page::Primitives, true)(s)),
            ("primitives-light", |s| scene(Page::Primitives, false)(s)),
            ("inputs-extra", |s| scene(Page::InputsExtra, true)(s)),
            ("inputs-extra-light", |s| scene(Page::InputsExtra, false)(s)),
            ("display-extra", |s| scene(Page::DisplayExtra, true)(s)),
            ("display-extra-light", |s| scene(Page::DisplayExtra, false)(s)),
            ("feedback", |s| scene(Page::Feedback, true)(s)),
            ("feedback-light", |s| scene(Page::Feedback, false)(s)),
            ("feedback-confirm", |s| {
                scene(Page::Feedback, true)(s);
                s.extra.confirm_open = true;
            }),
            ("feedback-drawer", |s| {
                scene(Page::Feedback, true)(s);
                s.extra.drawer_open = true;
            }),
            ("feedback-palette", |s| {
                scene(Page::Feedback, true)(s);
                s.extra.palette_open = true;
            }),
            ("layout", |s| scene(Page::Layout, true)(s)),
            ("layout-light", |s| scene(Page::Layout, false)(s)),
            ("layout-menubar", |s| {
                scene(Page::Layout, true)(s);
                s.extra.menubar_open = Some("file".to_owned());
            }),
            ("advanced", |s| scene(Page::Advanced, true)(s)),
            ("advanced-light", |s| scene(Page::Advanced, false)(s)),
        ],
        min_size: Some((960.0, 640.0)),
        poll: Some(poll),
        ..AppSpec::new("Rune Components", (1280.0, 860.0), State::default, view::view)
    });
}

fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    s.extra.now = now;
    if !s.extra.countdown_armed {
        s.extra.countdown.start(now, std::time::Duration::from_secs(90));
        s.extra.countdown_armed = true;
    }
    s.extra.countdown.poll(now, tx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn gallery_pages_scroll_with_the_wheel() {
        let state = State { page: Page::DisplayExtra, ..Default::default() };
        let mut rt = Runtime::new(state, view::view, (1280.0, 860.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let before = rt.presented("account").expect("descriptions panel is drawn").0;
        assert!(before[1] + before[3] <= 860.0, "starts within the first viewport: {before:?}");
        rt.wheel(640.0, 420.0, -240.0);
        for i in 1..=40 {
            rt.frame(i as f64 / 60.0);
        }
        let after = rt.presented("account").expect("still drawn after scrolling").0;
        assert!(after[1] < before[1] - 100.0, "wheel scrolls the page content: before {before:?}, after {after:?}");
    }

    #[test]
    fn gallery_scroll_bar_follows_wheel_and_drag() {
        let state = State { page: Page::DisplayExtra, ..Default::default() };
        let mut rt = Runtime::new(state, view::view, (1280.0, 860.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let (track, opacity) = rt.presented("gallery-scroll-scrollbar").expect("scroll bar track is drawn");
        let (thumb, _) = rt.presented("gallery-scroll-scrollbar-thumb").expect("scroll bar thumb is drawn");
        let (viewport, _) = rt.presented("gallery-scroll").expect("gallery viewport");
        assert!(opacity > 0.99, "bar shows while the page overflows: {opacity}");
        assert!(
            (track[0] + track[2] - (viewport[0] + viewport[2] - 2.0)).abs() <= 1.0,
            "bar hugs the viewport's right edge: track {track:?}, viewport {viewport:?}"
        );

        // A wheel over the bar scrolls the page it belongs to; the thumb follows.
        let bar_x = track[0] + track[2] * 0.5;
        let before = rt.presented("account").expect("descriptions panel").0;
        rt.wheel(bar_x, 400.0, -120.0);
        for i in 1..=40 {
            rt.frame(i as f64 / 60.0);
        }
        let after_wheel = rt.presented("account").expect("still drawn after wheel").0;
        assert!(after_wheel[1] < before[1] - 40.0, "wheel over the bar scrolls the page: {before:?} -> {after_wheel:?}");
        let (thumb_wheel, _) = rt.presented("gallery-scroll-scrollbar-thumb").expect("thumb after wheel");
        assert!(thumb_wheel[1] > thumb[1] + 2.0, "thumb follows the wheel scroll: {thumb:?} -> {thumb_wheel:?}");

        // Dragging the thumb down scrolls the page further.
        let y = thumb_wheel[1] + thumb_wheel[3] * 0.5;
        rt.pointer_move(bar_x, y);
        rt.frame(41.0 / 60.0);
        rt.pointer_down(bar_x, y);
        rt.pointer_move(bar_x, y + 160.0);
        rt.frame(42.0 / 60.0);
        rt.pointer_up(bar_x, y + 160.0);
        rt.frame(43.0 / 60.0);
        let after_drag = rt.presented("account").expect("still drawn after drag").0;
        assert!(after_drag[1] < after_wheel[1] - 100.0, "thumb drag scrolls the page: {after_wheel:?} -> {after_drag:?}");
        assert!(rt.state.back_top, "scrolling past the threshold reveals BackTop");
        assert!(rt.presented("back-top").is_some(), "the BackTop button is drawn in the overlay layer");

        // BackTop glides the gallery viewport back to the top and hides itself.
        rt.click("back-top");
        for i in 44..=140 {
            rt.frame(i as f64 / 60.0);
        }
        assert!(!rt.state.back_top, "reaching the top hides BackTop again");
        assert!(rt.presented("back-top").is_none(), "BackTop leaves the overlay layer at the top");
        let at_top = rt.presented("account").expect("account").0;
        assert!((at_top[1] - before[1]).abs() < 2.0, "the page glides back to the top: {before:?} -> {at_top:?}");
    }
}
