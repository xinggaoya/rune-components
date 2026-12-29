
use super::*;

/// Sort direction of a table column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    /// The opposite direction.
    pub fn reversed(self) -> SortDirection {
        match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        }
    }
}

/// Active sort of a [`TableState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: String,
    pub direction: SortDirection,
}

/// Aggregation shown in a column footer over the filtered rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableAggregate {
    #[default]
    None,
    /// Number of non-empty cells.
    Count,
    /// Sum of the numeric cells.
    Sum,
    /// Mean of the numeric cells.
    Avg,
    /// Smallest numeric cell.
    Min,
    /// Largest numeric cell.
    Max,
}

impl TableAggregate {
    /// Prefix shown before the aggregated value.
    pub fn prefix(self) -> &'static str {
        match self {
            TableAggregate::None => "",
            TableAggregate::Count => "count",
            TableAggregate::Sum => "Σ",
            TableAggregate::Avg => "avg",
            TableAggregate::Min => "min",
            TableAggregate::Max => "max",
        }
    }

    pub(super) fn compute(self, values: &[&str]) -> Option<String> {
        match self {
            TableAggregate::None => None,
            TableAggregate::Count => Some(values.iter().filter(|v| !v.trim().is_empty()).count().to_string()),
            TableAggregate::Sum | TableAggregate::Avg | TableAggregate::Min | TableAggregate::Max => {
                let numbers: Vec<f64> = values.iter().filter_map(|v| v.trim().parse::<f64>().ok()).collect();
                if numbers.is_empty() {
                    return Some("–".to_owned());
                }
                let value = match self {
                    TableAggregate::Sum => numbers.iter().sum(),
                    TableAggregate::Avg => numbers.iter().sum::<f64>() / numbers.len() as f64,
                    TableAggregate::Min => numbers.iter().cloned().fold(f64::INFINITY, f64::min),
                    TableAggregate::Max => numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                    _ => 0.0,
                };
                let text = if (value - value.round()).abs() < 1e-9 { format!("{}", value.round() as i64) } else { format!("{value:.2}") };
                Some(format!("{} {text}", self.prefix()))
            }
        }
    }
}

/// Row density of a [`Table`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableDensity {
    /// 36 pt rows.
    Compact,
    /// 44 pt rows.
    #[default]
    Default,
    /// 56 pt rows.
    Comfortable,
}

impl TableDensity {
    pub(super) fn row_height(self) -> f32 {
        match self {
            TableDensity::Compact => 36.0,
            TableDensity::Default => 44.0,
            TableDensity::Comfortable => 56.0,
        }
    }
}

/// Reusable table state: sort column / direction, selected row keys, filters, pagination and
/// collapsed groups.
#[derive(Clone, Debug)]
pub struct TableState {
    pub(super) sort: Option<TableSort>,
    pub(super) selected: HashSet<String>,
    pub(super) filters: HashMap<String, String>,
    pub(super) page: Cell<usize>,
    pub(super) page_size: usize,
    pub(super) collapsed_groups: HashSet<String>,
    pub(super) last_filter_signature: RefCell<String>,
}

impl Default for TableState {
    fn default() -> Self {
        Self {
            sort: None,
            selected: HashSet::new(),
            filters: HashMap::new(),
            page: Cell::new(0),
            page_size: 10,
            collapsed_groups: HashSet::new(),
            last_filter_signature: RefCell::new(String::new()),
        }
    }
}

impl TableState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Active sort, if any.
    pub fn sort(&self) -> Option<&TableSort> {
        self.sort.as_ref()
    }

    /// Sort direction currently applied to `column`.
    pub fn sort_indicator(&self, column: &str) -> Option<SortDirection> {
        self.sort.as_ref().filter(|s| s.column == column).map(|s| s.direction)
    }

    /// Cycles `None → Ascending → Descending → None` for `column` and returns the new sort.
    pub fn toggle_sort(&mut self, column: &str) -> Option<TableSort> {
        let next = match &self.sort {
            Some(sort) if sort.column == column => match sort.direction {
                SortDirection::Ascending => Some(TableSort { column: column.to_owned(), direction: SortDirection::Descending }),
                SortDirection::Descending => None,
            },
            _ => Some(TableSort { column: column.to_owned(), direction: SortDirection::Ascending }),
        };
        self.sort = next.clone();
        next
    }

    /// Sets an explicit sort (or clears it with `None`).
    pub fn set_sort(&mut self, sort: Option<TableSort>) {
        self.sort = sort;
    }

    pub fn is_selected(&self, key: &str) -> bool {
        self.selected.contains(key)
    }

    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    pub fn selected_keys(&self) -> impl Iterator<Item = &str> {
        self.selected.iter().map(String::as_str)
    }

    pub fn set_row(&mut self, key: &str, selected: bool) {
        if selected {
            self.selected.insert(key.to_owned());
        } else {
            self.selected.remove(key);
        }
    }

    pub fn toggle_row(&mut self, key: &str) {
        if !self.selected.remove(key) {
            self.selected.insert(key.to_owned());
        }
    }

    /// Selects or deselects every key in `keys`.
    pub fn select_all(&mut self, keys: &[String], selected: bool) {
        for key in keys {
            self.set_row(key, selected);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    /// Stored filter text of `column` (when no filter editor is bound).
    pub fn filter(&self, column: &str) -> Option<&str> {
        self.filters.get(column).map(String::as_str)
    }

    /// Stores a filter text for `column`; an empty value removes it and resets to the first page.
    pub fn set_filter(&mut self, column: &str, value: impl Into<String>) {
        let value = value.into();
        if value.trim().is_empty() {
            self.filters.remove(column);
        } else {
            self.filters.insert(column.to_owned(), value);
        }
        self.page.set(0);
    }

    pub fn clear_filters(&mut self) {
        self.filters.clear();
        self.page.set(0);
    }

    pub fn has_filters(&self) -> bool {
        !self.filters.is_empty()
    }

    /// Current 0-based page.
    pub fn page(&self) -> usize {
        self.page.get()
    }

    /// Sets the 0-based page.
    pub fn set_page(&mut self, page: usize) {
        self.page.set(page);
    }

    /// Resets the page when the externally bound filter text changed since the last render.
    pub(super) fn sync_filter_signature(&self, signature: &str) {
        let mut last = self.last_filter_signature.borrow_mut();
        if last.as_str() != signature {
            *last = signature.to_owned();
            if !signature.is_empty() {
                self.page.set(0);
            }
        }
    }

    /// Rows per page (default 10).
    pub fn page_size(&self) -> usize {
        self.page_size.max(1)
    }

    pub fn set_page_size(&mut self, size: usize) {
        self.page_size = size.max(1);
        self.page.set(0);
    }

    /// Collapses or expands a group header; returns `true` when the group is now collapsed.
    pub fn toggle_group(&mut self, group: &str) -> bool {
        if !self.collapsed_groups.remove(group) {
            self.collapsed_groups.insert(group.to_owned());
            true
        } else {
            false
        }
    }

    pub fn is_group_collapsed(&self, group: &str) -> bool {
        self.collapsed_groups.contains(group)
    }
}

#[cfg(test)]
mod state_tests {
    use super::*;

    #[test]
    fn external_filter_change_resets_page_once() {
        let mut state = TableState::new();
        state.set_page(2);
        state.sync_filter_signature("name=ada");
        assert_eq!(state.page(), 0);
        state.set_page(2);
        state.sync_filter_signature("name=ada");
        assert_eq!(state.page(), 2);
        state.sync_filter_signature("name=ben");
        assert_eq!(state.page(), 0);
    }
}
