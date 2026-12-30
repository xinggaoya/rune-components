//! Cascading and tree selectors plus the @-mention field.

use std::collections::HashSet;
use std::rc::Rc;

use rune::{El, HasPopup, Icon, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, Placement, Popover as HeadlessPopover, TextField};
use rune_tokens::{ControlSize, ElevationLevel, Theme};

use crate::{TreeNode, TreeState};
use crate::primitives::ScrollArea;
use crate::style::{glyph, hover_motion, key_slug};

mod core;
mod search;
mod part1;
mod part2;
pub use core::*;
pub use part1::*;
pub use part2::*;
