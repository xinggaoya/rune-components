//! Site state: theme, current route, catalog search, command palette and demo state.

use std::sync::OnceLock;

use rune::TextEdit;
use rune_components::Theme;

use crate::demos::DemoState;
use crate::route::Route;

const THEME_KEY: &str = "rc-theme";

pub struct SiteState {
    pub dark: bool,
    pub route: Route,
    pub catalog_search: TextEdit,
    pub palette_open: bool,
    pub palette_query: TextEdit,
    pub palette_active: Option<String>,
    pub back_top: bool,
    pub demo: DemoState,
}

impl Default for SiteState {
    fn default() -> Self {
        let dark = match rune::web::storage::get(THEME_KEY) {
            Ok(Some(value)) => value != "light",
            _ => true,
        };
        Self {
            dark,
            route: Route::Home,
            catalog_search: TextEdit::new(""),
            palette_open: false,
            palette_query: TextEdit::new(""),
            palette_active: None,
            back_top: false,
            demo: DemoState::default(),
        }
    }
}

/// Cached Aurora themes (built once; Theme is cheap to borrow).
pub fn theme(dark: bool) -> &'static Theme {
    static DARK: OnceLock<Theme> = OnceLock::new();
    static LIGHT: OnceLock<Theme> = OnceLock::new();
    if dark {
        DARK.get_or_init(Theme::dark)
    } else {
        LIGHT.get_or_init(Theme::light)
    }
}

impl SiteState {
    pub fn theme(&self) -> &'static Theme {
        theme(self.dark)
    }

    pub fn toggle_theme(&mut self) {
        self.dark = !self.dark;
        let _ = rune::web::storage::set(THEME_KEY, if self.dark { "dark" } else { "light" });
    }
}
