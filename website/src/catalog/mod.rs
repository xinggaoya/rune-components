//! Component catalog shown on the website: 143 items across 10 categories, plus query helpers.
//! Keep this list in sync with README.md — the unit tests below check both sides.

mod part1;
mod part2;

use crate::demos::DemoId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComponentStatus {
    Stable,
    #[allow(dead_code)]
    Partial,
}

impl ComponentStatus {
    pub fn label(self) -> &'static str {
        match self {
            ComponentStatus::Stable => "稳定",
            ComponentStatus::Partial => "部分完善",
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ComponentMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub status: ComponentStatus,
    pub summary: &'static str,
    pub api: &'static str,
    pub demo: Option<DemoId>,
}

pub struct Category {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub items: &'static [ComponentMeta],
}

pub const VERSION: &str = "0.3.0";
pub const ICON_COUNT: usize = 101;

/// All categories in catalog order.
pub fn categories() -> impl Iterator<Item = &'static Category> {
    part1::CATEGORIES.iter().chain(part2::CATEGORIES.iter())
}

pub fn category_count() -> usize {
    10
}

pub fn total() -> usize {
    categories().map(|c| c.items.len()).sum()
}

pub fn find(id: &str) -> Option<(&'static Category, &'static ComponentMeta)> {
    categories().find_map(|c| c.items.iter().find(|m| m.id == id).map(|m| (c, m)))
}

/// Previous and next component within the same category.
pub fn neighbors(
    id: &str,
) -> (
    Option<&'static ComponentMeta>,
    Option<&'static ComponentMeta>,
) {
    for c in categories() {
        if let Some(i) = c.items.iter().position(|m| m.id == id) {
            let prev = if i > 0 { Some(&c.items[i - 1]) } else { None };
            let next = c.items.get(i + 1);
            return (prev, next);
        }
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_has_ten_categories_and_143_items() {
        let cats: Vec<&Category> = categories().collect();
        assert_eq!(cats.len(), 10);
        assert_eq!(total(), 143);
        assert_eq!(VERSION, "0.3.0");
        for c in cats {
            assert!(!c.items.is_empty(), "category {} is empty", c.id);
        }
    }

    #[test]
    fn ids_are_unique_kebab_case_and_statuses_valid() {
        let mut seen = HashSet::new();
        for c in categories() {
            for item in c.items {
                assert!(seen.insert(item.id), "duplicate id {}", item.id);
                assert!(
                    item.id
                        .chars()
                        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-'),
                    "bad id {}",
                    item.id
                );
                assert!(
                    item.id.starts_with(|ch: char| ch.is_ascii_lowercase()),
                    "id must start with a letter: {}",
                    item.id
                );
                assert!(
                    !item.summary.is_empty() && !item.api.is_empty(),
                    "{} lacks metadata",
                    item.name
                );
                let _ = item.status.label();
            }
        }
    }

    #[test]
    fn catalog_matches_readme_and_changelog() {
        let readme = include_str!("../../../README.md").replace(['`', '*'], "");
        for c in categories() {
            for item in c.items {
                let primary = item.name.split(" / ").next().unwrap();
                let primary = primary.split('(').next().unwrap().trim();
                assert!(
                    readme.contains(primary),
                    "README.md does not mention \"{primary}\" (from catalog \"{}\")",
                    item.name
                );
            }
        }
        let changelog = include_str!("../../../CHANGELOG.md");
        assert!(
            changelog.contains(&format!("[{VERSION}]")),
            "CHANGELOG.md has no section for [{VERSION}]"
        );
    }

    #[test]
    fn demos_are_unique_cover_all_categories_and_match_demo_ids() {
        let mut demos = HashSet::new();
        let mut with_demo = 0usize;
        let mut cats: HashSet<&str> = HashSet::new();
        for c in categories() {
            for item in c.items {
                if let Some(demo) = item.demo {
                    assert!(
                        demos.insert(demo),
                        "demo {demo:?} is attached to more than one component"
                    );
                    with_demo += 1;
                    cats.insert(c.id);
                }
            }
        }
        assert!(
            (30..=40).contains(&with_demo),
            "expected 30-40 interactive demos, got {with_demo}"
        );
        assert_eq!(
            cats.len(),
            10,
            "interactive demos must cover all 10 categories"
        );
        assert_eq!(
            demos.len(),
            DemoId::ALL.len(),
            "catalog and DemoId::ALL disagree"
        );
        for demo in DemoId::ALL {
            assert!(
                demos.contains(&demo),
                "DemoId {demo:?} is not attached to any catalog item"
            );
        }
    }

    #[test]
    fn find_and_neighbors_work() {
        let (cat, meta) = find("button").expect("button exists");
        assert_eq!(cat.id, "actions");
        assert_eq!(meta.name, "Button");
        assert_eq!(
            neighbors("button"),
            (None, Some(find("icon-button").unwrap().1))
        );
        assert_eq!(neighbors("no-such-component"), (None, None));
        assert!(find("select").is_some());
    }
}
