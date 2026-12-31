//! Official website for rune-components, built with rune-components itself.
//!
//! The same view runs as a desktop app (`cargo run -p rune-website`) and in the browser
//! (`node scripts/website.mjs`, which builds wasm32 and serves on http://127.0.0.1:4173/).

#![forbid(unsafe_code)]

mod catalog;
mod content;
mod demos;
mod pages;
mod route;
mod state;
mod ui;
mod view;

use route::Route;
use rune::AppSpec;
use state::SiteState;

fn page(route: Route, dark: bool) -> impl Fn(&mut SiteState) {
    move |s: &mut SiteState| {
        s.dark = dark;
        s.route = route.clone();
    }
}

/// Application specification shared by the desktop binary and the wasm entry point.
pub fn spec() -> AppSpec<SiteState> {
    AppSpec::<SiteState> {
        scenes: &[
            ("default", |_| {}),
            ("home", |s| page(Route::Home, true)(s)),
            ("home-light", |s| page(Route::Home, false)(s)),
            ("components", |s| page(Route::Components, true)(s)),
            ("components-light", |s| page(Route::Components, false)(s)),
            ("component-button", |s| {
                page(Route::Component("button".to_owned()), true)(s)
            }),
            ("component-table", |s| {
                page(Route::Component("table".to_owned()), true)(s)
            }),
            ("component-icon", |s| {
                page(Route::Component("icon".to_owned()), true)(s)
            }),
            ("component-dialog", |s| {
                page(Route::Component("dialog".to_owned()), true)(s)
            }),
            ("component-time", |s| {
                page(Route::Component("time".to_owned()), true)(s)
            }),
            ("component-equation", |s| {
                page(Route::Component("equation".to_owned()), true)(s)
            }),
            ("component-infinite-scroll", |s| {
                page(Route::Component("infinite-scroll".to_owned()), true)(s)
            }),
            ("component-ellipsis", |s| {
                page(Route::Component("ellipsis".to_owned()), true)(s)
            }),
            ("guide", |s| page(Route::Guide, true)(s)),
            ("guide-light", |s| page(Route::Guide, false)(s)),
            ("tokens", |s| page(Route::Tokens, true)(s)),
            ("tokens-light", |s| page(Route::Tokens, false)(s)),
            ("not-found", |s| {
                page(Route::NotFound("/missing".to_owned()), true)(s)
            }),
        ],
        min_size: Some((960.0, 640.0)),
        ..AppSpec::new(
            "Rune Components",
            (1280.0, 860.0),
            SiteState::default,
            view::view,
        )
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::run(spec());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn scenes_are_unique_and_cover_every_page() {
        let spec = spec();
        let names: Vec<&str> = spec.scenes.iter().map(|(name, _)| *name).collect();
        let unique: HashSet<&str> = names.iter().copied().collect();
        assert_eq!(unique.len(), names.len(), "duplicate scene names");
        for expected in [
            "home",
            "home-light",
            "components",
            "components-light",
            "component-button",
            "component-table",
            "component-icon",
            "component-dialog",
            "component-time",
            "component-equation",
            "component-infinite-scroll",
            "component-ellipsis",
            "guide",
            "guide-light",
            "tokens",
            "tokens-light",
            "not-found",
        ] {
            assert!(unique.contains(expected), "missing scene {expected}");
        }
    }

    #[test]
    fn scenes_switch_theme_and_route() {
        let spec = spec();
        let (_, apply) = spec
            .scenes
            .iter()
            .find(|(name, _)| *name == "tokens-light")
            .expect("tokens-light scene");
        let mut s = SiteState {
            dark: true,
            ..SiteState::default()
        };
        apply(&mut s);
        assert!(!s.dark);
        assert_eq!(s.route, Route::Tokens);

        let (_, apply) = spec
            .scenes
            .iter()
            .find(|(name, _)| *name == "component-button")
            .expect("component-button scene");
        apply(&mut s);
        assert_eq!(s.route, Route::Component("button".to_owned()));
    }
}
