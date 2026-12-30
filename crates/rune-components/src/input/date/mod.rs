//! Date and time pickers: civil date maths, [`Calendar`], [`DatePicker`], [`DateRangePicker`],
//! [`TimePicker`] and [`DateTimePicker`].

use std::rc::Rc;

use rune::{El, HasPopup, Icon, Key, KeyEvent, KeyHandler, StateAccess, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, Placement, Popover as HeadlessPopover};
use rune_tokens::{ControlSize, ElevationLevel, Labels, Theme};

use crate::primitives::ScrollArea;
use crate::style::{fill_template, glyph};

mod core;
mod part1;
use part1::*;
mod part2;
mod part3;
mod part4;
mod part5;
pub use core::*;
pub use part2::*;
pub use part3::*;
pub use part4::*;
pub use part5::*;
