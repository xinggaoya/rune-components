//! Display helpers: avatars, statistics, results, descriptions, timelines, key caps, images and
//! virtualized lists.

use std::rc::Rc;

use rune::{Color, El, Icon, Pixels, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::{Radius, Theme, Tone};

use crate::display::empty::Empty;
use crate::display::skeleton::Skeleton;
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{fill_template, glyph, key_slug};

// ============================================================================================
// Avatar
// ============================================================================================

mod core;
mod part1;
mod part2;
mod part3;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
