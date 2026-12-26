/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;

use crate::svg_engine::usvg::text::GlyphOutlineFallbackFn;
use crate::svg_engine::usvg::{FontVariation, GlyphId};
use fontdb::Database;
use fontdb::ID;
use svgtypes::{Length, LengthUnit as Unit, PaintOrderKind, TransformOrigin};

use super::svgtree::{self, AId, EId, FromValue, SvgNode};
use super::units::{self, convert_length};
use super::{Error, Options, marker};
use crate::svg_engine::usvg::flatten::BitmapImage;
use crate::svg_engine::usvg::parser::paint_server::process_paint;
use crate::svg_engine::usvg::text::flatten::{DatabaseExt, GlyphCapabilities};
use crate::svg_engine::usvg::*;

mod cache;
mod group;
mod node;
mod paint_order;
mod path;
mod root_finish;
mod root_init;
mod routing;
mod state;
mod transform;

pub use cache::Cache;
pub(super) use group::convert_group;
pub use node::SvgColorExt;
use node::string_hash;
use paint_order::append_ordered_path;
use path::convert_path;
pub(super) use root_finish::convert_children;
use root_finish::{convert_svg_root, finish_svg_tree, resolve_svg_size};
#[cfg(test)]
use root_init::collect_source_ids;
pub(super) use root_init::convert_doc;
use root_init::root_state;
pub(super) use routing::{convert_clip_path_elements, convert_element};
pub use state::State;
pub(super) use transform::svg_paint_order_to_usvg;

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../src/svg_engine_converter_id_collision_tests.rs"
);
