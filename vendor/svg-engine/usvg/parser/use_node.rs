/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod children;
mod clip;
mod reference;
mod svg;
mod symbol;

use children::convert_children;
use clip::{clip_element, get_clip_rect};
pub(super) use reference::convert;
pub(super) use svg::convert_svg;
use svg::{use_node_size, viewbox_transform};
use symbol::convert_symbol;
