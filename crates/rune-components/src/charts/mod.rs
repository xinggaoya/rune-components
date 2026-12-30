//! Vector charts drawn with `Shape` geometry: line/area, bar, pie/donut, scatter, radar, heatmap,
//! gauge and sparkline.

use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

use rune::shape::Shape;
use rune::{Color, El, Live, col, el, row, text};
use rune_tokens::{ElevationLevel, Radius, Theme, Tone};


mod core;
mod part1;
mod part2;
mod part3;
mod part4;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part4::*;
