//! Application layout: sticky headers, back-to-top, app shell (page / toolbar / titlebar),
//! resizable split views, menubars and anchors.

use std::rc::Rc;

use rune::{Align, DragHandler, El, HasPopup, Key, KeyHandler, Phase, Side, StateAccess, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, Dismiss};
use rune_tokens::{ElevationLevel, Theme};

use crate::overlay::{MenuEntry, MenuItem};
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{glyph, key_slug};

// ============================================================================================
// Sticky
// ============================================================================================

mod core;
mod float_button;
mod part1;
mod part2;
mod part3;
mod part4;
mod part5;
mod part6;
pub use core::*;
pub use float_button::{FloatButton, FloatButtonPlacement};
pub use part1::*;
pub use part2::*;
pub use part3::*;
pub use part4::*;
pub use part5::*;
pub use part6::*;
