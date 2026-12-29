//! Single-line and multi-line text fields.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{El, Icon, TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::style::{copy_button, fill_template, glyph, icon_gap};

mod core;
mod part1;
mod part2;
mod part3;
mod part4;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
