//! Read-only display components: cards, badges, alerts, lists, progress, tables and placeholders.

mod accordion;
mod alert;
mod badge;
mod card;
mod countdown;
mod data_grid;
mod divider;
mod ellipsis;
mod empty;
mod equation;
mod gradient_text;
mod list;
mod loading_bar;
mod marquee;
mod media;
mod misc;
mod number_animation;
mod progress;
mod qr;
mod skeleton;
mod table;
mod time;
mod tree;
mod typography;

pub use accordion::{Accordion, AccordionItem};
pub use alert::{Alert, AlertAppearance, Callout};
pub use badge::{Badge, BadgeVariant, Tag};
pub use card::Card;
pub use countdown::{Countdown, CountdownState};
pub use divider::{Divider, DividerOrientation};
pub use ellipsis::Ellipsis;
pub use empty::Empty;
pub use equation::Equation;
pub use gradient_text::GradientText;
pub use list::{List, ListItem, ListRow};
pub use loading_bar::LoadingBar;
pub use marquee::{Marquee, MarqueeDirection};
pub use media::{Carousel, CarouselAutoplay, CodeBlock, Markdown, MarkdownOptions, TokenKind, Watermark, highlight_spans};
pub use qr::{QRCode, QrEcc, QrMatrix, encode_qr, encode_qr_with};
pub use misc::{
    Avatar, AvatarGroup, AvatarShape, Descriptions, Image, ImageState, Kbd, Keybind, Result, ResultStatus, Statistic,
    Timeline, TimelineItem, Trend, VirtualGrid, VirtualList,
};
pub use number_animation::NumberAnimation;
pub use progress::{Loader, Progress, ProgressCircle, Spinner};
pub use skeleton::{Skeleton, SkeletonGroup};
pub use table::{
    SortDirection, Table, TableAggregate, TableAlign, TableCell, TableColumn, TableDensity, TableFilter, TableRow, TableSort,
    TableState,
};
pub use time::{Time, TimeKind};
pub use tree::{Tree, TreeNode, TreeState, TreeTable, TreeTableColumn, TreeTableRow};
pub use typography::{Blockquote, HeadingLevel, Paragraph, Text, Title};
pub use data_grid::{DataGrid, DataGridColumn, DataGridColumnAction, DataGridSelection, DataGridState};
