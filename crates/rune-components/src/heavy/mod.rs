//! Heavy and editor components: code editor, rich text editor, kanban, event calendar, gantt,
//! node graph, timeline editor, media viewer, diff view and ANSI log.

use std::cell::Cell;
use std::rc::Rc;

use rune::shape::Shape;
use rune::{Block, Color, DragHandler, El, Icon, Key, KeyEvent, Mark, Phase, RichStyle, Span, StateAccess, TextEdit, Transition, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{Radius, Theme, Tone};

use crate::display::highlight_spans;
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{fill_template, glyph, key_slug};
use crate::{CalendarState, Date, TimeValue, encode_qr};

mod core;
mod part1;
mod part2;
mod part3;
mod part4;
mod part5;
mod part6;
mod part7;
mod part8;
mod part9;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
pub use part4::*;
pub use part5::*;
pub use part6::*;
pub use part7::*;
pub use part8::*;
