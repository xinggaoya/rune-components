//! URL routes for the website: pure path parsing shared by the browser and desktop builds.

/// A website page. The browser URL is the source of truth on wasm; desktop builds keep the
/// route in state and navigate in memory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Home,
    Components,
    Component(String),
    Guide,
    Tokens,
    NotFound(String),
}

/// Strips scheme/host, query and fragment from a URL or path and normalises it to a leading-slash
/// path without a trailing slash (except the root).
pub fn path_from_url(url: &str) -> String {
    let mut s = url.trim();
    if let Some(i) = s.find("://") {
        let after = &s[i + 3..];
        s = match after.find('/') {
            Some(j) => &after[j..],
            None => "/",
        };
    }
    if let Some(i) = s.find('#') {
        s = &s[..i];
    }
    if let Some(i) = s.find('?') {
        s = &s[..i];
    }
    let s = s.trim();
    if s.is_empty() {
        return "/".to_owned();
    }
    let mut path = if s.starts_with('/') {
        s.to_owned()
    } else {
        format!("/{s}")
    };
    while path.len() > 1 && path.ends_with('/') {
        path.pop();
    }
    path
}

impl Route {
    pub fn from_path(path: &str) -> Route {
        let normalized = path_from_url(path);
        match normalized.as_str() {
            "/" | "/index.html" => Route::Home,
            "/components" => Route::Components,
            "/guide" => Route::Guide,
            "/tokens" => Route::Tokens,
            other => {
                if let Some(rest) = other.strip_prefix("/components/") {
                    let rest = rest.trim_matches('/');
                    if !rest.is_empty() && !rest.contains('/') {
                        return Route::Component(rest.to_owned());
                    }
                }
                Route::NotFound(other.to_owned())
            }
        }
    }

    pub fn path(&self) -> String {
        match self {
            Route::Home => "/".to_owned(),
            Route::Components => "/components".to_owned(),
            Route::Component(id) => format!("/components/{id}"),
            Route::Guide => "/guide".to_owned(),
            Route::Tokens => "/tokens".to_owned(),
            Route::NotFound(path) => path.clone(),
        }
    }

    /// Top-level section used to highlight the matching header nav item.
    pub fn section(&self) -> &'static str {
        match self {
            Route::Home => "home",
            Route::Components | Route::Component(_) => "components",
            Route::Guide => "guide",
            Route::Tokens => "tokens",
            Route::NotFound(_) => "",
        }
    }

    pub fn title(&self) -> String {
        match self {
            Route::Home => "首页".to_owned(),
            Route::Components => "组件总览".to_owned(),
            Route::Component(id) => format!("组件 · {id}"),
            Route::Guide => "上手指南".to_owned(),
            Route::Tokens => "设计 Token".to_owned(),
            Route::NotFound(_) => "页面未找到".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_roundtrip_through_paths() {
        let routes = [
            Route::Home,
            Route::Components,
            Route::Component("button".to_owned()),
            Route::Component("date-picker".to_owned()),
            Route::Guide,
            Route::Tokens,
        ];
        for route in routes {
            assert_eq!(
                Route::from_path(&route.path()),
                route,
                "roundtrip failed for {route:?}"
            );
        }
    }

    #[test]
    fn full_urls_and_trailing_slashes_parse() {
        assert_eq!(
            path_from_url("http://127.0.0.1:4173/components/button?x=1#top"),
            "/components/button"
        );
        assert_eq!(path_from_url("https://example.com"), "/");
        assert_eq!(path_from_url("/guide/"), "/guide");
        assert_eq!(path_from_url(""), "/");
        assert_eq!(
            Route::from_path("http://127.0.0.1:4173/tokens#colors"),
            Route::Tokens
        );
        assert_eq!(Route::from_path("/components/"), Route::Components);
        assert_eq!(Route::from_path("/index.html"), Route::Home);
    }

    #[test]
    fn unknown_paths_are_not_found() {
        assert_eq!(
            Route::from_path("/nope"),
            Route::NotFound("/nope".to_owned())
        );
        assert_eq!(
            Route::from_path("/components/a/b"),
            Route::NotFound("/components/a/b".to_owned())
        );
        assert_eq!(
            Route::from_path("/components/button/").section(),
            "components"
        );
    }

    #[test]
    fn sections_map_to_nav_highlights() {
        assert_eq!(Route::Home.section(), "home");
        assert_eq!(Route::Components.section(), "components");
        assert_eq!(
            Route::Component("button".to_owned()).section(),
            "components"
        );
        assert_eq!(Route::Guide.section(), "guide");
        assert_eq!(Route::Tokens.section(), "tokens");
    }
}
