/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod document;
pub mod filter;
mod geom;
mod group_bounds;
mod group_collections;
mod group_model;
mod group_properties;
mod image;
mod image_kind;
mod node_dispatch;
mod paint_clip_mask;
mod paint_fill;
mod paint_gradients;
mod paint_pattern;
mod path;
mod path_methods;
mod path_paint_order;
mod style_compositing;
mod style_rendering;
mod style_stroke;
mod style_values;
mod text;

pub use strict_num::{self, ApproxEqUlps, NonZeroPositiveF32, NormalizedF32, PositiveF32};
pub use tiny_skia_path;

pub use self::document::Tree;
pub use self::geom::*;
pub use self::group_model::Group;
pub use self::image::Image;
pub use self::image_kind::ImageKind;
pub use self::node_dispatch::Node;
pub use self::paint_clip_mask::{ClipPath, Mask, MaskType};
pub(crate) use self::paint_fill::ContextElement;
pub use self::paint_fill::{Color, Fill, FillRule, Paint};
pub use self::paint_gradients::{BaseGradient, LinearGradient, RadialGradient, Stop, StopOffset};
pub use self::paint_pattern::Pattern;
pub use self::path::Path;
pub use self::path_paint_order::PaintOrder;
pub use self::style_compositing::{BlendMode, SpreadMethod};
pub use self::style_rendering::{ImageRendering, ShapeRendering, TextRendering};
pub use self::style_stroke::{LineCap, LineJoin, Stroke, StrokeMiterlimit, StrokeWidth};
pub(crate) use self::style_values::{NonEmptyString, Units, Visibility};
pub use self::style_values::{NonZeroF32, Opacity};
pub use self::text::*;

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!("../../../../src/svg_engine_tree_model_tests.rs");
