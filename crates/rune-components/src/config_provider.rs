//! App-level configuration preset: builds a [`Theme`] with shared locale, type, radius and
//! metric overrides applied in one place.

use rune_tokens::{Labels, Metrics, Radius, Theme, Typography};

/// Aggregates global overrides into a single [`Theme`] that the app passes to its components.
///
/// Components read `&Theme` explicitly, so apply this once at startup (or wherever the root theme
/// is built) instead of threading individual overrides through every call site:
///
/// ```ignore
/// let theme = ConfigProvider::new(&Theme::light())
///     .locale(Labels::zh_cn())
///     .radius(Radius { xs: 4.0, sm: 6.0, md: 10.0, lg: 14.0, xl: 18.0 })
///     .metrics(|m| m.button_height.regular = 36.0)
///     .build();
/// ```
pub struct ConfigProvider {
    theme: Theme,
}

impl ConfigProvider {
    pub fn new(theme: &Theme) -> Self {
        Self { theme: theme.clone() }
    }

    /// Replaces all built-in copy with a locale pack such as [`Labels::zh_cn`].
    pub fn locale(mut self, labels: Labels) -> Self {
        self.theme.labels = labels;
        self
    }

    /// Adjusts individual labels in place.
    pub fn labels(mut self, f: impl FnOnce(&mut Labels)) -> Self {
        f(&mut self.theme.labels);
        self
    }

    /// Replaces the corner-radius scale.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.theme.radius = radius;
        self
    }

    /// Adjusts the type scale in place.
    pub fn typography(mut self, f: impl FnOnce(&mut Typography)) -> Self {
        f(&mut self.theme.typography);
        self
    }

    /// Adjusts control sizes and metrics in place.
    pub fn metrics(mut self, f: impl FnOnce(&mut Metrics)) -> Self {
        f(&mut self.theme.metrics);
        self
    }

    pub fn build(self) -> Theme {
        self.theme
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_provider_applies_locale_and_metric_overrides() {
        let theme = ConfigProvider::new(&Theme::dark())
            .locale(Labels::zh_cn())
            .metrics(|m| m.button_height.regular = 38.0)
            .radius(Radius { xs: 4.0, sm: 6.0, md: 10.0, lg: 14.0, xl: 18.0 })
            .build();
        assert_eq!(theme.labels.add, "添加");
        assert_eq!(theme.metrics.button_height.regular, 38.0);
        assert_eq!(theme.radius.md, 10.0);
        assert!(theme.dark);
    }
}
