//! Rune Components: a complete, themeable, accessible component library built on Rune.
//!
//! Every component is a builder that ends in `.build(&Theme) -> El` (overlays also take the
//! overlay layer). Themes come from [`rune_tokens::Theme`]: the built-in light/dark themes,
//! [`Theme::from_palette`] or [`Theme::from_kit`] (feature `kit` of `rune-tokens`).

#![forbid(unsafe_code)]

mod button;
mod button_group;
mod charts;
mod choice;
mod copy_button;
mod display;
mod form;
mod heavy;
mod input;
mod layout;
mod navigation;
mod overlay;
mod primitives;
mod style;
mod toggle_group;

pub use button::{Button, ButtonVariant, IconButton, IconButtonVariant, Link};
pub use button_group::{ButtonGroup, SplitButton};
pub use charts::{BarChart, Gauge, Heatmap, LineChart, PieChart, RadarChart, ScatterChart, Series, Slice, Sparkline};
pub use choice::{Checkbox, CheckboxGroup, RadioGroup, RadioOption, RangeSlider, Rating, Slider, Switch};
pub use copy_button::CopyButton;
pub use display::{
    Accordion, AccordionItem, Alert, AlertAppearance, Avatar, AvatarGroup, AvatarShape, Badge, BadgeVariant, Callout, Card,
    Carousel, CodeBlock, DataGrid, DataGridColumn, DataGridColumnAction, DataGridSelection, DataGridState, Descriptions, Divider,
    DividerOrientation, Empty, Image, ImageState, Kbd, List, ListItem, ListRow,
    Markdown, MarkdownOptions, Progress, ProgressCircle, QRCode, QrMatrix, Result, ResultStatus, Skeleton, SkeletonGroup,
    SortDirection, Spinner, Statistic, Table, TableAggregate, TableAlign, TableCell, TableColumn, TableDensity, TableFilter,
    TableRow, TableSort, TableState, Tag, Timeline, TimelineItem, TokenKind, Tree, TreeNode, TreeState, TreeTable,
    TreeTableColumn, TreeTableRow, Trend, VirtualGrid, VirtualList, Watermark, encode_qr, highlight_spans,
};
pub use heavy::{
    AnsiLog, CalendarEvent, CodeEditor, DiffView, EventCalendar, Gantt, GanttTask, GraphEdge, GraphNode, Kanban, KanbanCard,
    KanbanColumn, MediaViewer, NodeGraph, RichTextAction, RichTextEditor, TimelineClip, TimelineEditor, ansi_spans,
};
pub use form::{
    FieldError, FieldValue, Form, FormActions, FormFooter, FormItem, FormList, FormState, FormValues, Rule, ValidateOn,
    validate_rules,
};
pub use input::{
    Calendar, CalendarMode, CalendarState, Cascader, CascaderOption, CascaderState, ColorPicker, ColorPickerState, Date,
    DatePicker, DateRange, DateRangePicker, DateTimePicker, FindBar, MaskedInput, MentionItem, Mentions, MonthPicker,
    MonthPickerState, NumberInput, OTPInput, PasswordInput, SearchInput, ShortcutRecorder, TagsInput, TextArea, TextInput,
    TimePicker, TimeValue, Transfer, TransferItem, TransferSide, TransferState, TreeSelect, TreeSelectState, Upload,
    UploadFile, UploadStatus, YearPicker, YearPickerState, apply_mask, color_hex, color_to_hsv, days_in_month,
    hsv_to_color, mention_query, shortcut_from_event,
};
pub use layout::{
    Anchor, AnchorItem, AppShell, BackTop, MasterDetail, Menubar, MenubarMenu, NavigationStack, Page, SplitOrientation,
    SplitView, Sticky, Titlebar, Toolbar,
};
pub use navigation::{Breadcrumb, Pagination, Sidebar, SidebarItem, StepItem, Steps, TabItem, Tabs};
pub use overlay::{
    Combobox, CommandItem, CommandPalette, ConfirmDialog, ContextMenu, Dialog, DialogRole, Drawer, DrawerSide, Dropdown,
    HoverCard, LoadingOverlay, Menu, MenuEntry, MenuItem, MultiSelect, Notification, NotificationRegion, Popover,
    Popconfirm, Select, SelectOption, Sheet, Timeout, Toast, ToastRegion, Tooltip, Tour, context_menu_target,
};
pub use primitives::{
    AspectRatio, Center, Cluster, Collapse, FocusScope, ItemsAlign, Justify, OverlayHost, Presence, ScrollArea, ScrollAxis,
    Stack, overlay_root, sr_only, visually_hidden,
};
pub use rune_headless::{Placement, RangeHandle};
pub use rune_icons as icons;
pub use rune_tokens::{self as tokens, Theme};
pub use toggle_group::{SegmentedControl, ToggleGroup};
