//! A compact 16 px outline icon set for `rune-components`.
//!
//! Every icon is a static [`rune::Icon`] drawn in `currentColor`, so it inherits the colour of
//! the [`rune::icon`] element it is placed in. [`ALL`] lists the set for galleries and tooling.

use rune::Icon;

macro_rules! icon {
    ($name:ident, $slug:literal, $body:literal) => {
        #[doc = concat!("`", $slug, "` icon.")]
        pub static $name: Icon = Icon { name: $slug, view: 16.0, body: $body };
    };
}

icon!(CHECK, "check", r#"<path d="M3.5 8.4L6.6 11.5L12.5 4.8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(CHEVRON_DOWN, "chevron-down", r#"<path d="M4 6L8 10L12 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(CHEVRON_UP, "chevron-up", r#"<path d="M4 10L8 6L12 10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(CHEVRON_LEFT, "chevron-left", r#"<path d="M10 4L6 8L10 12" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(CHEVRON_RIGHT, "chevron-right", r#"<path d="M6 4L10 8L6 12" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(CHEVRONS_UP_DOWN, "chevrons-up-down", r#"<path d="M5 6.5L8 3.5L11 6.5M5 9.5L8 12.5L11 9.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(X, "x", r#"<path d="M4.25 4.25L11.75 11.75M11.75 4.25L4.25 11.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(PLUS, "plus", r#"<path d="M8 3.5V12.5M3.5 8H12.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(MINUS, "minus", r#"<path d="M3.5 8H12.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(SEARCH, "search", r#"<circle cx="7" cy="7" r="4.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M10.25 10.25L13.5 13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(EYE, "eye", r#"<path d="M1.75 8C3.25 5.25 5.45 4 8 4C10.55 4 12.75 5.25 14.25 8C12.75 10.75 10.55 12 8 12C5.45 12 3.25 10.75 1.75 8Z" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><circle cx="8" cy="8" r="2" stroke="currentColor" stroke-width="1.5"/>"#);
icon!(EYE_OFF, "eye-off", r#"<path d="M2.5 2.5L13.5 13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M6.4 4.25C6.9 4.08 7.44 4 8 4C10.55 4 12.75 5.25 14.25 8C13.78 8.88 13.22 9.6 12.58 10.17M10.3 11.72C9.57 11.91 8.8 12 8 12C5.45 12 3.25 10.75 1.75 8C2.42 6.75 3.3 5.78 4.33 5.12" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><path d="M6.6 6.6A2 2 0 0 0 9.4 9.4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(INFO, "info", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M8 7.4V11.1" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="8" cy="4.9" r="0.9" fill="currentColor"/>"#);
icon!(ALERT_TRIANGLE, "alert-triangle", r#"<path d="M8 2.4L14.2 13H1.8L8 2.4Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M8 6.4V9.4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="8" cy="11.2" r="0.85" fill="currentColor"/>"#);
icon!(ALERT_CIRCLE, "alert-circle", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M8 4.75V8.6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="8" cy="11" r="0.85" fill="currentColor"/>"#);
icon!(CHECK_CIRCLE, "check-circle", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M5.25 8.3L7.1 10.15L10.85 5.9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(X_CIRCLE, "x-circle", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M5.9 5.9L10.1 10.1M10.1 5.9L5.9 10.1" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(HELP_CIRCLE, "help-circle", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M6.1 6.3A2 2 0 1 1 9.1 8.4C8.5 8.8 8 9.2 8 10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><circle cx="8" cy="11.9" r="0.85" fill="currentColor"/>"#);
icon!(SUN, "sun", r#"<circle cx="8" cy="8" r="2.9" stroke="currentColor" stroke-width="1.5"/><path d="M8 1.6V3.2M8 12.8V14.4M1.6 8H3.2M12.8 8H14.4M3.5 3.5L4.65 4.65M11.35 11.35L12.5 12.5M12.5 3.5L11.35 4.65M4.65 11.35L3.5 12.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(MOON, "moon", r#"<path d="M13.25 9.6A5.5 5.5 0 0 1 6.4 2.75 5.5 5.5 0 1 0 13.25 9.6Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(COPY, "copy", r#"<rect x="5.5" y="5.5" width="8" height="8" rx="1.6" stroke="currentColor" stroke-width="1.5"/><path d="M10.5 5.5V4.1C10.5 3.22 9.78 2.5 8.9 2.5H4.1C3.22 2.5 2.5 3.22 2.5 4.1V8.9C2.5 9.78 3.22 10.5 4.1 10.5H5.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(TRASH, "trash", r#"<path d="M2.75 4.5H13.25M6 4.5V3.1C6 2.77 6.27 2.5 6.6 2.5H9.4C9.73 2.5 10 2.77 10 3.1V4.5M4.4 4.5L5 12.55C5.04 13.1 5.5 13.5 6.05 13.5H9.95C10.5 13.5 10.96 13.1 11 12.55L11.6 4.5M6.6 7V11M9.4 7V11" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(PENCIL, "pencil", r#"<path d="M11.3 2.7L13.3 4.7L5.6 12.4L3 13L3.6 10.4L11.3 2.7Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(STAR, "star", r#"<path d="M8 2.25L9.78 5.86L13.76 6.44L10.88 9.25L11.56 13.22L8 11.35L4.44 13.22L5.12 9.25L2.24 6.44L6.22 5.86L8 2.25Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(STAR_FILLED, "star-filled", r#"<path d="M8 2.25L9.78 5.86L13.76 6.44L10.88 9.25L11.56 13.22L8 11.35L4.44 13.22L5.12 9.25L2.24 6.44L6.22 5.86L8 2.25Z" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(SLIDERS, "sliders", r#"<path d="M2.5 5H7.6M11 5H13.5M2.5 11H4.8M8.2 11H13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="9.3" cy="5" r="1.7" stroke="currentColor" stroke-width="1.5"/><circle cx="6.5" cy="11" r="1.7" stroke="currentColor" stroke-width="1.5"/>"#);
icon!(USER, "user", r#"<circle cx="8" cy="5.25" r="2.75" stroke="currentColor" stroke-width="1.5"/><path d="M2.75 13.5C3.4 10.9 5.4 9.5 8 9.5C10.6 9.5 12.6 10.9 13.25 13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(USERS, "users", r#"<circle cx="6" cy="6" r="2.5" stroke="currentColor" stroke-width="1.5"/><path d="M1.75 13.25C2.3 11 4 9.75 6 9.75C8 9.75 9.7 11 10.25 13.25M10.5 3.8A2.5 2.5 0 0 1 10.5 8.45M11.75 9.9C12.9 10.35 13.75 11.5 14.1 13.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(CALENDAR, "calendar", r#"<rect x="2.5" y="3.5" width="11" height="10" rx="1.75" stroke="currentColor" stroke-width="1.5"/><path d="M2.5 6.75H13.5M5.5 2.25V4.5M10.5 2.25V4.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(CLOCK, "clock", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M8 4.75V8L10.25 9.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(FILTER, "filter", r#"<path d="M2.5 3.5H13.5L9.5 8.25V12.5L6.5 11V8.25L2.5 3.5Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(MORE_HORIZONTAL, "more-horizontal", r#"<circle cx="3.5" cy="8" r="1.15" fill="currentColor"/><circle cx="8" cy="8" r="1.15" fill="currentColor"/><circle cx="12.5" cy="8" r="1.15" fill="currentColor"/>"#);
icon!(MORE_VERTICAL, "more-vertical", r#"<circle cx="8" cy="3.5" r="1.15" fill="currentColor"/><circle cx="8" cy="8" r="1.15" fill="currentColor"/><circle cx="8" cy="12.5" r="1.15" fill="currentColor"/>"#);
icon!(ARROW_UP, "arrow-up", r#"<path d="M8 12.5V3.5M4.25 7.25L8 3.5L11.75 7.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(ARROW_DOWN, "arrow-down", r#"<path d="M8 3.5V12.5M4.25 8.75L8 12.5L11.75 8.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(ARROW_LEFT, "arrow-left", r#"<path d="M12.5 8H3.5M7.25 4.25L3.5 8L7.25 11.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(ARROW_RIGHT, "arrow-right", r#"<path d="M3.5 8H12.5M8.75 4.25L12.5 8L8.75 11.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(EXTERNAL_LINK, "external-link", r#"<path d="M9.5 2.5H13.5V6.5M13.5 2.5L7.5 8.5M7 3.5H4C3.17 3.5 2.5 4.17 2.5 5V12C2.5 12.83 3.17 13.5 4 13.5H11C11.83 13.5 12.5 12.83 12.5 12V9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(LOADER, "loader", r#"<path d="M8 1.75A6.25 6.25 0 1 0 14.25 8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#);
icon!(INBOX, "inbox", r#"<path d="M2.25 9.25L4 3.25H12L13.75 9.25V12.25C13.75 12.8 13.3 13.25 12.75 13.25H3.25C2.7 13.25 2.25 12.8 2.25 12.25V9.25Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M2.25 9.25H5.75L6.5 10.75H9.5L10.25 9.25H13.75" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(FOLDER, "folder", r#"<path d="M2.25 4.25C2.25 3.7 2.7 3.25 3.25 3.25H6.2L7.7 4.75H12.75C13.3 4.75 13.75 5.2 13.75 5.75V11.75C13.75 12.3 13.3 12.75 12.75 12.75H3.25C2.7 12.75 2.25 12.3 2.25 11.75V4.25Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(FILE, "file", r#"<path d="M4 2.25H9.25L12.75 5.75V12.75C12.75 13.3 12.3 13.75 11.75 13.75H4C3.45 13.75 3 13.3 3 12.75V3.25C3 2.7 3.45 2.25 4 2.25Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M9.25 2.25V5.75H12.75" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(UPLOAD, "upload", r#"<path d="M8 10.5V2.75M4.5 6.25L8 2.75L11.5 6.25M2.75 10.5V12.25C2.75 12.8 3.2 13.25 3.75 13.25H12.25C12.8 13.25 13.25 12.8 13.25 12.25V10.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(DOWNLOAD, "download", r#"<path d="M8 2.75V10.5M4.5 7L8 10.5L11.5 7M2.75 10.5V12.25C2.75 12.8 3.2 13.25 3.75 13.25H12.25C12.8 13.25 13.25 12.8 13.25 12.25V10.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(GRIP, "grip", r#"<circle cx="6" cy="4" r="1" fill="currentColor"/><circle cx="10" cy="4" r="1" fill="currentColor"/><circle cx="6" cy="8" r="1" fill="currentColor"/><circle cx="10" cy="8" r="1" fill="currentColor"/><circle cx="6" cy="12" r="1" fill="currentColor"/><circle cx="10" cy="12" r="1" fill="currentColor"/>"#);
icon!(DOT, "dot", r#"<circle cx="8" cy="8" r="2.25" fill="currentColor"/>"#);
icon!(MENU, "menu", r#"<path d="M2.5 4.5H13.5M2.5 8H13.5M2.5 11.5H13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(REFRESH, "refresh", r#"<path d="M13.25 8A5.25 5.25 0 1 1 11.7 4.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M13.25 2.5V5.75H10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(HOME, "home", r#"<path d="M2.5 7.5L8 2.75L13.5 7.5V12.5C13.5 13.05 13.05 13.5 12.5 13.5H10.25V9.5H5.75V13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V7.5Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(MAIL, "mail", r#"<rect x="2" y="3.5" width="12" height="9" rx="1.75" stroke="currentColor" stroke-width="1.5"/><path d="M2.5 4.75L8 8.5L13.5 4.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(LOCK, "lock", r#"<rect x="3" y="7" width="10" height="6.5" rx="1.6" stroke="currentColor" stroke-width="1.5"/><path d="M5.25 7V5.25C5.25 3.73 6.48 2.5 8 2.5C9.52 2.5 10.75 3.73 10.75 5.25V7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(UNLOCK, "unlock", r#"<rect x="3" y="7" width="10" height="6.5" rx="1.6" stroke="currentColor" stroke-width="1.5"/><path d="M5.25 7V5.25C5.25 3.73 6.48 2.5 8 2.5C9.12 2.5 10.08 3.17 10.52 4.14" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(CIRCLE, "circle", r#"<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5"/>"#);
icon!(CIRCLE_DOT, "circle-dot", r#"<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5"/><circle cx="8" cy="8" r="2.4" fill="currentColor"/>"#);
icon!(SQUARE, "square", r#"<rect x="3" y="3" width="10" height="10" rx="1.6" stroke="currentColor" stroke-width="1.5"/>"#);
icon!(PANEL_LEFT, "panel-left", r#"<rect x="2.25" y="2.75" width="11.5" height="10.5" rx="1.75" stroke="currentColor" stroke-width="1.5"/><path d="M6 2.75V13.25" stroke="currentColor" stroke-width="1.5"/>"#);
icon!(TAG, "tag", r#"<path d="M2.5 8.1V3.25C2.5 2.84 2.84 2.5 3.25 2.5H8.1L13.5 7.9L8.4 13L2.5 8.1Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><circle cx="5.5" cy="5.5" r="0.95" fill="currentColor"/>"#);
icon!(BELL, "bell", r#"<path d="M4 11V7.25C4 5.04 5.79 3.25 8 3.25C10.21 3.25 12 5.04 12 7.25V11L13.25 12.25H2.75L4 11Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M6.5 12.5C6.75 13.25 7.3 13.75 8 13.75C8.7 13.75 9.25 13.25 9.5 12.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(LINK, "link", r#"<path d="M6.75 9.25L9.25 6.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M5.5 7.25L4.1 8.65A2.65 2.65 0 0 0 7.85 12.4L9.25 11" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M6.75 5L8.15 3.6A2.65 2.65 0 0 1 11.9 7.35L10.5 8.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);
icon!(LIST, "list", r#"<path d="M5.5 4.25H13.5M5.5 8H13.5M5.5 11.75H13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="2.75" cy="4.25" r="0.9" fill="currentColor"/><circle cx="2.75" cy="8" r="0.9" fill="currentColor"/><circle cx="2.75" cy="11.75" r="0.9" fill="currentColor"/>"#);
icon!(SORT, "sort", r#"<path d="M5 3.5V12.5M5 12.5L2.75 10.25M5 12.5L7.25 10.25M11 12.5V3.5M11 3.5L8.75 5.75M11 3.5L13.25 5.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(SORT_ASC, "sort-asc", r#"<path d="M4.5 12.5V3.5M4.5 3.5L2.25 5.75M4.5 3.5L6.75 5.75M9.5 5H13.5M9.5 8H12.5M9.5 11H11.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(SORT_DESC, "sort-desc", r#"<path d="M4.5 3.5V12.5M4.5 12.5L2.25 10.25M4.5 12.5L6.75 10.25M9.5 5H11.5M9.5 8H12.5M9.5 11H13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);
icon!(COMMAND, "command", r#"<path d="M6 6V4C6 3.17 5.33 2.5 4.5 2.5C3.67 2.5 3 3.17 3 4C3 4.83 3.67 5.5 4.5 5.5H6ZM6 6V10M6 6H10M6 10V12C6 12.83 5.33 13.5 4.5 13.5C3.67 13.5 3 12.83 3 12C3 11.17 3.67 10.5 4.5 10.5H6ZM10 6H12C12.83 6 13.5 5.33 13.5 4.5C13.5 3.67 12.83 3 12 3C11.17 3 10.5 3.67 10.5 4.5V6ZM10 6H10.5M10 6V10M10 10H12C12.83 10 13.5 10.67 13.5 11.5C13.5 12.33 12.83 13 12 13C11.17 13 10.5 12.33 10.5 11.5V10Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);
icon!(LAYOUT_GRID, "layout-grid", r#"<rect x="2.5" y="2.5" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.5"/><rect x="9" y="2.5" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.5"/><rect x="2.5" y="9" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.5"/><rect x="9" y="9" width="4.5" height="4.5" rx="1" stroke="currentColor" stroke-width="1.5"/>"#);
icon!(SPARKLES, "sparkles", r#"<path d="M6.5 2.5L7.55 5.95L11 7L7.55 8.05L6.5 11.5L5.45 8.05L2 7L5.45 5.95L6.5 2.5Z" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="M12 9.5L12.55 11.45L14.5 12L12.55 12.55L12 14.5L11.45 12.55L9.5 12L11.45 11.45L12 9.5Z" fill="currentColor"/>"#);

icon!(IMAGE, "image", r#"<rect x="2.25" y="3" width="11.5" height="10" rx="1.75" stroke="currentColor" stroke-width="1.5"/><circle cx="5.6" cy="6.4" r="1.25" stroke="currentColor" stroke-width="1.3"/><path d="M2.6 11.6L6.1 8.4L8.7 10.6L10.5 9L13.4 11.6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(PLAY, "play", r#"<path d="M4.75 3.1L12.5 8L4.75 12.9V3.1Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(PAUSE, "pause", r#"<rect x="4" y="3" width="2.75" height="10" rx="0.9" stroke="currentColor" stroke-width="1.5"/><rect x="9.25" y="3" width="2.75" height="10" rx="0.9" stroke="currentColor" stroke-width="1.5"/>"#);

icon!(SKIP_BACK, "skip-back", r#"<path d="M3.25 3.25V12.75M12.75 3.4L5.75 8L12.75 12.6V3.4Z" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(SKIP_FORWARD, "skip-forward", r#"<path d="M12.75 3.25V12.75M3.25 3.4L10.25 8L3.25 12.6V3.4Z" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(VOLUME, "volume", r#"<path d="M2.5 6.1H5L8.1 3.4V12.6L5 9.9H2.5V6.1Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M10.4 6.1C11.1 6.6 11.5 7.3 11.5 8C11.5 8.7 11.1 9.4 10.4 9.9M12.4 4.4C13.5 5.3 14.1 6.6 14.1 8C14.1 9.4 13.5 10.7 12.4 11.6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(VOLUME_OFF, "volume-off", r#"<path d="M2.5 6.1H5L8.1 3.4V12.6L5 9.9H2.5V6.1Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M10.5 6L14 9.5M14 6L10.5 9.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(ZOOM_IN, "zoom-in", r#"<circle cx="7" cy="7" r="4.25" stroke="currentColor" stroke-width="1.5"/><path d="M10.25 10.25L13.5 13.5M5.25 7H8.75M7 5.25V8.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(ZOOM_OUT, "zoom-out", r#"<circle cx="7" cy="7" r="4.25" stroke="currentColor" stroke-width="1.5"/><path d="M10.25 10.25L13.5 13.5M5.25 7H8.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(BOLD, "bold", r#"<path d="M4.5 2.75H8.6C10.15 2.75 11.2 3.65 11.2 5.05C11.2 6.1 10.55 6.85 9.55 7.15C10.8 7.4 11.65 8.3 11.65 9.55C11.65 11.1 10.45 12.25 8.75 12.25H4.5V2.75ZM6.5 6.4H8.4C9.1 6.4 9.5 6 9.5 5.35C9.5 4.7 9.1 4.3 8.4 4.3H6.5V6.4ZM6.5 10.7H8.6C9.4 10.7 9.85 10.25 9.85 9.55C9.85 8.85 9.4 8.4 8.6 8.4H6.5V10.7Z" fill="currentColor"/>"#);

icon!(ITALIC, "italic", r#"<path d="M6.75 2.75H11.25M4.75 13.25H9.25M9.4 2.75L6.6 13.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(UNDERLINE, "underline", r#"<path d="M4.25 2.75V7.25C4.25 9.3 5.9 10.95 8 10.95C10.1 10.95 11.75 9.3 11.75 7.25V2.75M3.25 13.25H12.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(CODE, "code", r#"<path d="M5.5 4.5L2 8L5.5 11.5M10.5 4.5L14 8L10.5 11.5M9 2.75L7 13.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(QUOTE, "quote", r#"<path d="M3 7.25C3 5 4.4 3.5 6.5 3.1V4.9C5.5 5.2 5 5.9 5 6.85H6.5V10.9H3V7.25ZM9 7.25C9 5 10.4 3.5 12.5 3.1V4.9C11.5 5.2 11 5.9 11 6.85H12.5V10.9H9V7.25Z" fill="currentColor"/>"#);

icon!(TABLE, "table", r#"<rect x="2.25" y="2.75" width="11.5" height="10.5" rx="1.6" stroke="currentColor" stroke-width="1.5"/><path d="M2.25 6.25H13.75M2.25 9.75H13.75M6.25 2.75V13.25" stroke="currentColor" stroke-width="1.5"/>"#);

icon!(GLOBE, "globe", r#"<circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/><path d="M1.9 8H14.1M8 1.75C9.8 3.55 10.75 5.7 10.75 8C10.75 10.3 9.8 12.45 8 14.25C6.2 12.45 5.25 10.3 5.25 8C5.25 5.7 6.2 3.55 8 1.75Z" stroke="currentColor" stroke-width="1.4"/>"#);

icon!(MAP_PIN, "map-pin", r#"<path d="M8 14C8 14 12.5 10.15 12.5 6.5C12.5 4 10.5 2.25 8 2.25C5.5 2.25 3.5 4 3.5 6.5C3.5 10.15 8 14 8 14Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><circle cx="8" cy="6.5" r="1.9" stroke="currentColor" stroke-width="1.5"/>"#);

icon!(SHIELD, "shield", r#"<path d="M8 2L13 4V7.6C13 10.6 11 12.7 8 13.9C5 12.7 3 10.6 3 7.6V4L8 2Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(ZAP, "zap", r#"<path d="M9 2L3.5 9H7.6L7 14L12.5 7H8.4L9 2Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(HEART, "heart", r#"<path d="M8 13.25C8 13.25 2.25 9.9 2.25 5.9C2.25 4.05 3.65 2.75 5.35 2.75C6.4 2.75 7.4 3.3 8 4.2C8.6 3.3 9.6 2.75 10.65 2.75C12.35 2.75 13.75 4.05 13.75 5.9C13.75 9.9 8 13.25 8 13.25Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(FLAG, "flag", r#"<path d="M3.75 14V2.75M3.75 3.25H12.25L10.5 6.25L12.25 9.25H3.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(BOOKMARK, "bookmark", r#"<path d="M4 2.5H12V13.75L8 10.9L4 13.75V2.5Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(SEND, "send", r#"<path d="M2.25 7.5L13.75 2.5L10.25 13.5L7.9 9.1L2.25 7.5Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(PAPERCLIP, "paperclip", r#"<path d="M12.75 7.1L7.7 12.15C6.5 13.35 4.6 13.35 3.4 12.15C2.2 10.95 2.2 9.05 3.4 7.85L8.8 2.45C9.6 1.65 10.9 1.65 11.7 2.45C12.5 3.25 12.5 4.55 11.7 5.35L6.45 10.6C6.05 11 5.4 11 5 10.6C4.6 10.2 4.6 9.55 5 9.15L9.8 4.35" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(SAVE, "save", r#"<path d="M3 2.75H10.4L13.25 5.6V12.25C13.25 12.8 12.8 13.25 12.25 13.25H3.75C3.2 13.25 2.75 12.8 2.75 12.25V3.75C2.75 3.2 3.2 2.75 3.75 2.75ZM5.25 2.75V6.25H10V2.75M5 13.25V9.25H11V13.25" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(FOLDER_OPEN, "folder-open", r#"<path d="M2.25 5.25V4.25C2.25 3.7 2.7 3.25 3.25 3.25H6.2L7.7 4.75H12C12.55 4.75 13 5.2 13 5.75V6.75M2.25 5.25L1.9 11.5C1.87 12.15 2.4 12.75 3.05 12.75H11.95C12.5 12.75 12.95 12.4 13.1 11.9L14.2 7.8C14.35 7.2 13.9 6.75 13.3 6.75H4.4C3.8 6.75 3.3 7.15 3.1 7.7L2.25 10.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(FILE_TEXT, "file-text", r#"<path d="M4 2.25H9.25L12.75 5.75V12.75C12.75 13.3 12.3 13.75 11.75 13.75H4C3.45 13.75 3 13.3 3 12.75V3.25C3 2.7 3.45 2.25 4 2.25Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M9.25 2.25V5.75H12.75M5.5 8.25H10.25M5.5 10.75H9" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#);

icon!(BAR_CHART, "bar-chart", r#"<path d="M2.75 13.25H13.25M4.75 13.25V8.5M8 13.25V4.5M11.25 13.25V6.75" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#);

icon!(PIE_CHART, "pie-chart", r#"<path d="M8 2.25V8H13.75A5.75 5.75 0 0 1 8 2.25ZM6.6 3.3A5.75 5.75 0 1 0 12.7 9.4H6.6V3.3Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#);

icon!(ACTIVITY, "activity", r#"<path d="M1.75 8.5H4.5L6.25 3.75L9.5 12.25L11.25 8.5H14.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(GIT_BRANCH, "git-branch", r#"<circle cx="4.75" cy="3.75" r="1.6" stroke="currentColor" stroke-width="1.5"/><circle cx="4.75" cy="12.25" r="1.6" stroke="currentColor" stroke-width="1.5"/><circle cx="11.25" cy="5.75" r="1.6" stroke="currentColor" stroke-width="1.5"/><path d="M4.75 5.35V10.65M11.25 7.35C11.25 9.4 9.8 10.35 7.5 10.35H6.35" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#);

icon!(TERMINAL, "terminal", r#"<rect x="2.25" y="3" width="11.5" height="10" rx="1.75" stroke="currentColor" stroke-width="1.5"/><path d="M5 6.5L7.25 8.5L5 10.5M8.5 10.75H11" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(UNDO, "undo", r#"<path d="M4.5 6H9.75C11.6 6 13.25 7.5 13.25 9.5C13.25 11.5 11.6 13 9.75 13H6.75M4.5 6L7 3.5M4.5 6L7 8.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(REDO, "redo", r#"<path d="M11.5 6H6.25C4.4 6 2.75 7.5 2.75 9.5C2.75 11.5 4.4 13 6.25 13H9.25M11.5 6L9 3.5M11.5 6L9 8.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

icon!(MAXIMIZE, "maximize", r#"<path d="M9.5 2.75H13.25V6.5M6.5 13.25H2.75V9.5M13.25 2.75L8.75 7.25M2.75 13.25L7.25 8.75" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#);

/// Every icon in the set, in declaration order.
pub static ALL: &[&Icon] = &[
    &CHECK,
    &CHEVRON_DOWN,
    &CHEVRON_UP,
    &CHEVRON_LEFT,
    &CHEVRON_RIGHT,
    &CHEVRONS_UP_DOWN,
    &X,
    &PLUS,
    &MINUS,
    &SEARCH,
    &EYE,
    &EYE_OFF,
    &INFO,
    &ALERT_TRIANGLE,
    &ALERT_CIRCLE,
    &CHECK_CIRCLE,
    &X_CIRCLE,
    &HELP_CIRCLE,
    &SUN,
    &MOON,
    &COPY,
    &TRASH,
    &PENCIL,
    &STAR,
    &STAR_FILLED,
    &SLIDERS,
    &USER,
    &USERS,
    &CALENDAR,
    &CLOCK,
    &FILTER,
    &MORE_HORIZONTAL,
    &MORE_VERTICAL,
    &ARROW_UP,
    &ARROW_DOWN,
    &ARROW_LEFT,
    &ARROW_RIGHT,
    &EXTERNAL_LINK,
    &LOADER,
    &INBOX,
    &FOLDER,
    &FILE,
    &UPLOAD,
    &DOWNLOAD,
    &GRIP,
    &DOT,
    &MENU,
    &REFRESH,
    &HOME,
    &MAIL,
    &LOCK,
    &UNLOCK,
    &CIRCLE,
    &CIRCLE_DOT,
    &SQUARE,
    &PANEL_LEFT,
    &TAG,
    &BELL,
    &LINK,
    &LIST,
    &SORT,
    &SORT_ASC,
    &SORT_DESC,
    &COMMAND,
    &LAYOUT_GRID,
    &SPARKLES,
    &IMAGE,
    &PLAY,
    &PAUSE,
    &SKIP_BACK,
    &SKIP_FORWARD,
    &VOLUME,
    &VOLUME_OFF,
    &ZOOM_IN,
    &ZOOM_OUT,
    &BOLD,
    &ITALIC,
    &UNDERLINE,
    &CODE,
    &QUOTE,
    &TABLE,
    &GLOBE,
    &MAP_PIN,
    &SHIELD,
    &ZAP,
    &HEART,
    &FLAG,
    &BOOKMARK,
    &SEND,
    &PAPERCLIP,
    &SAVE,
    &FOLDER_OPEN,
    &FILE_TEXT,
    &BAR_CHART,
    &PIE_CHART,
    &ACTIVITY,
    &GIT_BRANCH,
    &TERMINAL,
    &UNDO,
    &REDO,
    &MAXIMIZE,
];

/// Looks up an icon by its slug (e.g. `"check"`).
pub fn by_name(name: &str) -> Option<&'static Icon> {
    ALL.iter().copied().find(|i| i.name == name)
}

/// Static lookup over the bundled icon set.
pub struct IconRegistry;

impl IconRegistry {
    /// Every icon in the set, in declaration order.
    pub fn all() -> &'static [&'static Icon] {
        ALL
    }

    /// Looks up an icon by slug.
    pub fn get(name: &str) -> Option<&'static Icon> {
        by_name(name)
    }

    /// Number of bundled icons.
    pub fn len() -> usize {
        ALL.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_a_unique_slug_and_valid_view_box() {
        let mut seen = std::collections::HashSet::new();
        for icon in ALL {
            assert!(seen.insert(icon.name), "duplicate icon slug {}", icon.name);
            assert!(icon.view_box().is_some(), "icon {} has an invalid view box", icon.name);
        }
        assert!(by_name("check").is_some());
        assert!(by_name("missing").is_none());
    }

    #[test]
    fn all_declared_icons_are_registered_by_name() {
        assert_eq!(ALL.len(), 101);
        for name in ["check", "image", "terminal", "bar-chart", "maximize", "sparkles"] {
            assert!(by_name(name).is_some(), "icon {name} missing from ALL");
        }
    }
}
