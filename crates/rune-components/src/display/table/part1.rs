
use super::*;

/// Column definition of a [`Table`].
#[derive(Clone, Debug)]
pub struct TableColumn {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) width: Option<f32>,
    pub(super) align: TableAlign,
    pub(super) sortable: bool,
    pub(super) filterable: bool,
    pub(super) aggregate: TableAggregate,
}

/// Horizontal alignment of a column's header and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableAlign {
    #[default]
    Start,
    Center,
    End,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: None,
            align: TableAlign::Start,
            sortable: false,
            filterable: false,
            aggregate: TableAggregate::None,
        }
    }

    /// Fixed column width in points; unset columns share the remaining width equally.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    /// Enables the sort button in the header; wire [`Table::on_sort`].
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Marks the column as filterable (pair with [`Table::filters`] or [`TableState::set_filter`]).
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Aggregation rendered in the footer row ([`Table::footer`] is implied).
    pub fn footer(mut self, aggregate: TableAggregate) -> Self {
        self.aggregate = aggregate;
        self
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Content of one cell: plain text or a custom element.
pub enum TableCell {
    Text(String),
    El(El),
}

impl TableCell {
    pub fn text(s: impl Into<String>) -> Self {
        TableCell::Text(s.into())
    }

    /// Custom cell content (badges, buttons, checkboxes…).
    pub fn el(el: El) -> Self {
        TableCell::El(el)
    }

    /// Plain text of the cell (used by filtering, grouping and aggregates).
    pub fn as_text(&self) -> Option<&str> {
        match self {
            TableCell::Text(s) => Some(s),
            TableCell::El(_) => None,
        }
    }
}

impl From<&str> for TableCell {
    fn from(s: &str) -> Self {
        TableCell::Text(s.to_owned())
    }
}

impl From<String> for TableCell {
    fn from(s: String) -> Self {
        TableCell::Text(s)
    }
}

impl From<El> for TableCell {
    fn from(el: El) -> Self {
        TableCell::El(el)
    }
}

/// One row of a [`Table`].
pub struct TableRow {
    pub(super) key: String,
    pub(super) cells: Vec<TableCell>,
}

impl TableRow {
    /// `key` must be stable across renders; `cells` are in column order.
    pub fn new(key: impl Into<String>, cells: impl IntoIterator<Item = impl Into<TableCell>>) -> Self {
        Self { key: key.into(), cells: cells.into_iter().map(Into::into).collect() }
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

/// A filter editor bound to `TextEdit` state in the application, shown in the table's filter row
/// under `column`'s header.
pub struct TableFilter<'a> {
    pub(super) column: &'a str,
    pub(super) edit: &'a TextEdit,
    pub(super) placeholder: Option<String>,
}

impl<'a> TableFilter<'a> {
    pub fn new(column: &'a str, edit: &'a TextEdit) -> Self {
        Self { column, edit, placeholder: None }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

pub(super) type SortFn = Rc<dyn Fn(&str, Option<SortDirection>, &mut Acts)>;
pub(super) type RowFn = Rc<dyn Fn(&str, bool, &mut Acts)>;
pub(super) type AllFn = Rc<dyn Fn(bool, &mut Acts)>;
pub(super) type PageFn = Rc<dyn Fn(usize, &mut Acts)>;
pub(super) type GroupFn = Rc<dyn Fn(&str, &mut Acts)>;
pub(super) type FilterLensFactory = Rc<dyn Fn(&str) -> EditActs>;
