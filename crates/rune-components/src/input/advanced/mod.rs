//! Advanced inputs: OTP, month/year pickers, shortcut recorder, find bar and upload.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use rune::{Color, El, Icon, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{ControlSize, Radius, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::display::Progress;
use crate::style::{fill_template, glyph, key_slug};

mod core;
mod part1;
mod part2;
mod part3;
mod part4;
mod part5;
mod part6;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
pub use part4::*;
pub use part5::*;
