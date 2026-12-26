/* Copyright 2024 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use skrifa::color::Transform;
use skrifa::instance::LocationRef;
use svgtypes::Color;

#[cfg(test)]
use builder::{Builder, XmlWriterExt};

mod brush;
mod builder;
mod color_painter;
mod geometry;
mod gradient;
mod outline;

/* WHY: COLR と SVG では表現できる描画が異なるため、対応する機能を変換する。 */
pub(crate) struct GlyphPainter<'a> {
    pub(crate) font: &'a skrifa::FontRef<'a>,
    /// The variation location to draw outlines at.
    pub(crate) location: LocationRef<'a>,
    pub(crate) svg: &'a mut xmlwriter::XmlWriter,
    pub(crate) path_buf: &'a mut String,
    pub(crate) gradient_index: usize,
    pub(crate) clip_path_index: usize,
    pub(crate) foreground_color: Color,
    pub(crate) transform: Transform,
    pub(crate) outline_transform: Transform,
    pub(crate) transforms_stack: Vec<Transform>,
    /// The bounding box of every active clip, in the root coordinate space.
    /// `None` means the clip is empty (or its bounds are unknown).
    pub(crate) clip_stack: Vec<Option<tiny_skia_path::Rect>>,
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!("../../../../src/svg_engine_colr_model_tests.rs");
