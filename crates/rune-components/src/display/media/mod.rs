//! Media and text display: carousel, watermark, syntax-highlighted code blocks and markdown.

use std::rc::Rc;

use rune::{Color, El, Key, KeyEvent, KeyHandler, Span, StateAccess, TextStyle, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::{Radius, Theme};

use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{fill_template, glyph};

// ============================================================================================
// Carousel
// ============================================================================================

mod core;
mod part1;
mod part2;
mod part3;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
