//! Data grid: typed columns with a client-side filter → sort → aggregate → paginate pipeline.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{Color, Drag, DragHandler, EditLens, El, Key, KeyEvent, Live, Phase, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::choice::Checkbox;
use crate::display::empty::Empty;
use crate::display::table::{SortDirection, TableAggregate, TableAlign, TableSort};
use crate::primitives::Collapse;
use crate::style::{fill_template, glyph, key_slug};

mod core;
mod part1;
mod part1_build;
mod part2;
use part2::*;
mod part3;
pub use core::*;
