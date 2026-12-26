/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

const ZERO_TOLERANCE_ULPS: i32 = 4;

use std::rc::Rc;

use crate::svg_engine::usvg::{ApproxEqUlps, ApproxZeroUlps};
use rgb::{FromSlice, RGBA8};
use tiny_skia::IntRect;

mod box_blur;
mod color_matrix;
mod component_transfer;
mod composite;
mod convolve_matrix;
mod displacement_map;
mod filter_blend_composite;
mod filter_blur_offset;
mod filter_color_tables;
mod filter_context;
mod filter_displacement_turbulence;
mod filter_flood_tile_image;
mod filter_image_state;
mod filter_input;
mod filter_lighting;
mod filter_output;
mod filter_pipeline;
mod filter_pixel;
mod filter_pixel_effects;
mod filter_shadow;
mod iir_blur;
mod lighting;
mod morphology;
mod turbulence;

use filter_blend_composite::{apply_blend, apply_composite, apply_merge};
use filter_blur_offset::{apply_blur, apply_offset};
use filter_context::FilterContext;
use filter_displacement_turbulence::{apply_displacement_map, apply_turbulence};
use filter_flood_tile_image::{apply_flood, apply_image, apply_tile};
use filter_image_state::{FilterResult, Image};
use filter_input::{PixmapToImageRef, get_input};
use filter_lighting::{apply_diffuse_lighting, apply_specular_lighting};
use filter_output::{apply_to_canvas, resolve_std_dev, scale_coordinates};
use filter_pipeline::apply_inner;
#[cfg(test)]
use filter_pipeline::{apply_primitives, clear_outside_subregion, primitive_subregion};
pub use filter_pixel::{ImageRef, ImageRefMut};
use filter_pixel::{PixmapExt, demultiply_alpha, f32_bound, multiply_alpha};
use filter_pixel_effects::{
    apply_color_matrix, apply_component_transfer, apply_convolve_matrix, apply_morphology,
};
use filter_shadow::apply_drop_shadow;

#[derive(Debug)]
pub(crate) enum Error {
    InvalidRegion,
    NoResults,
}

pub(super) fn apply(
    filter: &crate::svg_engine::usvg::filter::Filter,
    ts: tiny_skia::Transform,
    source: &mut tiny_skia::Pixmap,
) {
    let result = apply_inner(filter, ts, source);
    let result = result.and_then(|(image, region)| apply_to_canvas(image, region, source));

    /* Clear on error. */
    if result.is_err() {
        PixmapExt::clear(source);
    }

    match result {
        Ok(_) => {}
        Err(Error::InvalidRegion) => {
            log::warn!("Filter has an invalid region.");
        }
        Err(Error::NoResults) => {}
    }
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../src/svg_engine_filter_internal_boundary_tests.rs"
);
