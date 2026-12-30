//! Top-level view: resolves the route from the browser URL, assembles the chrome and hosts overlays.

use rune::{Cx, El, Tx, col};
use rune_components::{BackTop, CommandItem, CommandPalette, OverlayHost, ScrollArea};

use crate::catalog;
use crate::pages;
use crate::route::{Route, path_from_url};
use crate::state::SiteState;
use crate::ui::{self, MAX_WIDTH};

pub fn view(s: &SiteState, cx: &mut Cx<SiteState>) -> El {
    let route = cx
        .current_url()
        .map(|url| Route::from_path(&path_from_url(url)))
        .unwrap_or_else(|| s.route.clone());
    let t = s.theme();
    let c = &t.colors;
    let mut layer: Vec<El> = Vec::new();

    let body = match &route {
        Route::Home => pages::home::view(s, t),
        Route::Components => pages::components::view(s, t),
        Route::Component(id) => pages::component::view(s, t, id, &mut layer),
        Route::Guide => pages::guide::view(s, t),
        Route::Tokens => pages::tokens::view(s, t),
        Route::NotFound(path) => pages::not_found(s, t, path),
    };

    let scroll_key = format!("site-scroll{}", route.path().replace('/', "-"));
    let scroller = ScrollArea::vertical()
        .key(scroll_key.clone())
        .edge_fade(20.0)
        .on_scroll(|s: &mut SiteState, pos, tx| {
            let show = pos.offset[1] > 280.0;
            if s.back_top != show {
                s.back_top = show;
            } else {
                tx.live_only();
            }
        })
        .child(
            col()
                .w_full()
                .items_center()
                .padding(24.0)
                .pb(0.0)
                .child(
                    col()
                        .key("site-content")
                        .w_full()
                        .max_w(MAX_WIDTH)
                        .gap(20.0)
                        .child(body),
                )
                .child(col().w_full().max_w(MAX_WIDTH).child(ui::footer(t))),
        )
        .build(t);

    let entries = command_entries();
    let active = active_command(&entries, &s.palette_query.text, s.palette_active.as_deref());
    CommandPalette::new("site-palette", &s.palette_query, command_items(&entries))
        .open(s.palette_open)
        .placeholder("搜索页面或组件…")
        .label("搜索页面或组件")
        .active(active.as_deref())
        .on_edit(|s: &mut SiteState| &mut s.palette_query)
        .on_active(|s: &mut SiteState, value, _| s.palette_active = value.map(str::to_owned))
        .on_run(|s: &mut SiteState, id, tx| run_command(s, id, tx))
        .on_close(|s: &mut SiteState| s.palette_open = false)
        .build(t, &mut layer);
    BackTop::new("site-back-top")
        .visible(s.back_top)
        .scroll_to(scroll_key)
        .build(t, &mut layer);

    let frame = col()
        .key("site")
        .w_full()
        .h_full()
        .fill(c.canvas)
        .child(ui::header(s, t, route.section()))
        .child(scroller.w_full().grow(1.0).min_h(0.0));
    OverlayHost::new(frame).overlays(layer).build()
}

struct CommandEntry {
    id: String,
    label: &'static str,
    group: &'static str,
    keywords: String,
}

impl CommandEntry {
    fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let haystack = format!(
            "{} {} {}",
            self.label.to_lowercase(),
            self.group.to_lowercase(),
            self.keywords.to_lowercase()
        );
        q.split_whitespace().all(|word| haystack.contains(word))
    }
}

fn command_entries() -> Vec<CommandEntry> {
    let mut entries = vec![
        CommandEntry {
            id: "page:home".to_owned(),
            label: "首页",
            group: "页面",
            keywords: "home index 首页".to_owned(),
        },
        CommandEntry {
            id: "page:components".to_owned(),
            label: "组件总览",
            group: "页面",
            keywords: "components overview 组件总览 全部".to_owned(),
        },
        CommandEntry {
            id: "page:guide".to_owned(),
            label: "上手指南",
            group: "页面",
            keywords: "guide docs 上手指南 指南 安装 主题 表单 浮层".to_owned(),
        },
        CommandEntry {
            id: "page:tokens".to_owned(),
            label: "设计 Token",
            group: "页面",
            keywords: "tokens theme colors 设计 token 颜色 字体".to_owned(),
        },
    ];
    for cat in catalog::categories() {
        for meta in cat.items {
            entries.push(CommandEntry {
                id: format!("component:{}", meta.id),
                label: meta.name,
                group: cat.title,
                keywords: format!("{} {}", meta.id, meta.summary),
            });
        }
    }
    entries
}

fn command_items(entries: &[CommandEntry]) -> Vec<CommandItem> {
    entries
        .iter()
        .map(|entry| {
            CommandItem::new(entry.id.clone(), entry.label)
                .group(entry.group)
                .keywords(entry.keywords.clone())
        })
        .collect()
}

/// Highlighted command: keep the keyboard selection while it is still visible, otherwise default
/// to the first match so Enter runs the top result straight away.
fn active_command(entries: &[CommandEntry], query: &str, selected: Option<&str>) -> Option<String> {
    let visible: Vec<&CommandEntry> = entries
        .iter()
        .filter(|entry| entry.matches(query))
        .collect();
    if let Some(selected) = selected
        && let Some(entry) = visible.iter().find(|entry| entry.id == selected)
    {
        return Some(entry.id.clone());
    }
    visible.first().map(|entry| entry.id.clone())
}

fn run_command(s: &mut SiteState, id: &str, tx: &mut Tx) {
    if let Some(rest) = id.strip_prefix("page:") {
        let route = match rest {
            "home" => Route::Home,
            "components" => Route::Components,
            "guide" => Route::Guide,
            "tokens" => Route::Tokens,
            _ => Route::Home,
        };
        ui::navigate_to(s, route, tx);
    } else if let Some(component) = id.strip_prefix("component:") {
        ui::navigate_to(s, Route::Component(component.to_owned()), tx);
    }
    s.palette_open = false;
    s.palette_active = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_entries_cover_pages_and_all_components() {
        let entries = command_entries();
        assert_eq!(entries.len(), 4 + catalog::total());
        assert_eq!(
            entries
                .iter()
                .map(|e| e.id.as_str())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            entries.len()
        );
    }

    #[test]
    fn first_match_becomes_the_default_active_command() {
        let entries = command_entries();
        assert_eq!(
            active_command(&entries, "", None).as_deref(),
            Some("page:home")
        );
        assert_eq!(
            active_command(&entries, "date", None).as_deref(),
            Some("component:date-picker")
        );
        assert_eq!(
            active_command(&entries, "date picker", None).as_deref(),
            Some("component:date-picker")
        );
        assert_eq!(
            active_command(&entries, "tokens", Some("page:tokens")).as_deref(),
            Some("page:tokens")
        );
        // A stale keyboard selection falls back to the first match of the new query.
        assert_eq!(
            active_command(&entries, "上手指南", Some("page:tokens")).as_deref(),
            Some("page:guide")
        );
        assert_eq!(active_command(&entries, "no-such-command-xyz", None), None);
    }
}
