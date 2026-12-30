//! Declarative table: sortable columns, filter row, grouping, pagination, aggregates and row selection.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{El, TextEdit, Tx, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::choice::Checkbox;
use crate::display::Empty;
use crate::style::{fill_template, glyph, hover_motion, key_slug};

mod core;
mod part1;
mod part2;
mod part3;
use part3::*;
pub use core::*;
pub use part1::*;
pub use part2::*;
