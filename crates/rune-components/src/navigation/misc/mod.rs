//! Navigation helpers: breadcrumbs, pagination, steps and sidebars.

use std::rc::Rc;

use rune::{Color, El, Icon, Tx, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::{ControlSize, Radius, Theme};

use crate::button::{IconButton, IconButtonVariant};
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{glyph, key_slug};

mod core;
mod part1;
mod part2;
mod part3;
mod part4;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
