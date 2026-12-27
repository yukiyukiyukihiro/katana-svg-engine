/* Copyright 2023 the Resvg Authors
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use super::{resvg, usvg};

#[path = "svg_engine_writer_property_tests.rs"]
mod writer_property_tests;

#[path = "svg_engine_writer_coverage_tests.rs"]
mod writer_coverage_tests;

#[path = "svg_engine_writer_font_metrics_tests.rs"]
mod writer_font_metrics_tests;

#[path = "svg_engine_writer_corpus_tests.rs"]
mod writer_corpus_tests;

#[path = "svg_engine_writer_radial_tests.rs"]
mod radial_tests;

#[path = "svg_engine_colr_fixture_tests.rs"]
mod colr_fixture_tests;

#[path = "svg_engine_writer_displacement_tests.rs"]
mod displacement_tests;
#[path = "svg_engine_writer_filter_regression_tests.rs"]
mod filter_regression_tests;
#[path = "svg_engine_writer_fixture_inventory_tests.rs"]
mod fixture_inventory_tests;
#[path = "svg_engine_writer_image_roundtrip_tests.rs"]
mod image_roundtrip_tests;
#[path = "svg_engine_writer_text_style_coverage_tests.rs"]
mod text_style_coverage_tests;

#[path = "svg_engine_writer_core_cases_tests.rs"]
mod core_cases;
#[path = "svg_engine_writer_support_io_tests.rs"]
mod support_io;
#[path = "svg_engine_writer_support_pixels_tests.rs"]
mod support_pixels;

use support_io::{WRITER_FONT_DIRECTORY, first_text, parse_writer_svg};
pub(super) use support_pixels::upstream_writer_font_database;
use support_pixels::{
    ALPHA_CHANNEL, RGBA_CHANNELS, assert_filter_visible, assert_rgba_pixel, has_visible_pixels,
    render_tree, writer_options,
};
