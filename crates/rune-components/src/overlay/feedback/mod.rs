//! Feedback overlays: hover cards, confirmation dialogs, drawers, sheets, popconfirms,
//! notifications, tours and loading overlays.

use std::rc::Rc;
use std::time::Duration;

use rune::{Align, BoolHandler, Drag, DragHandler, Edge, El, HasPopup, Icon, Phase, Side, StateAccess, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Dialog as HeadlessDialog, Placement, Popover as HeadlessPopover};
use rune_tokens::{ControlSize, ElevationLevel, Radius, Theme, Tone};

use crate::button::{Button, ButtonVariant, IconButton, IconButtonVariant};
use crate::display::Spinner;
use crate::overlay::dialog::{Dialog, DialogRole};
use crate::primitives::ScrollArea;
use crate::style::{glyph, key_slug};

mod core;
mod part1;
mod part2;
mod part3;
mod part4;
mod part5;
pub use core::*;
pub use part1::*;
pub use part2::*;
pub use part3::*;
pub use part4::*;
