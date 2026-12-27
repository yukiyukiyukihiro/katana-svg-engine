/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

pub(in crate::svg_engine::resvg) fn convert_blend_mode(
    mode: crate::svg_engine::usvg::BlendMode,
) -> tiny_skia::BlendMode {
    match mode {
        crate::svg_engine::usvg::BlendMode::Normal => tiny_skia::BlendMode::SourceOver,
        crate::svg_engine::usvg::BlendMode::Multiply => tiny_skia::BlendMode::Multiply,
        crate::svg_engine::usvg::BlendMode::Screen => tiny_skia::BlendMode::Screen,
        crate::svg_engine::usvg::BlendMode::Overlay => tiny_skia::BlendMode::Overlay,
        crate::svg_engine::usvg::BlendMode::Darken => tiny_skia::BlendMode::Darken,
        crate::svg_engine::usvg::BlendMode::Lighten => tiny_skia::BlendMode::Lighten,
        crate::svg_engine::usvg::BlendMode::ColorDodge => tiny_skia::BlendMode::ColorDodge,
        crate::svg_engine::usvg::BlendMode::ColorBurn => tiny_skia::BlendMode::ColorBurn,
        crate::svg_engine::usvg::BlendMode::HardLight => tiny_skia::BlendMode::HardLight,
        crate::svg_engine::usvg::BlendMode::SoftLight => tiny_skia::BlendMode::SoftLight,
        crate::svg_engine::usvg::BlendMode::Difference => tiny_skia::BlendMode::Difference,
        crate::svg_engine::usvg::BlendMode::Exclusion => tiny_skia::BlendMode::Exclusion,
        crate::svg_engine::usvg::BlendMode::Hue => tiny_skia::BlendMode::Hue,
        crate::svg_engine::usvg::BlendMode::Saturation => tiny_skia::BlendMode::Saturation,
        crate::svg_engine::usvg::BlendMode::Color => tiny_skia::BlendMode::Color,
        crate::svg_engine::usvg::BlendMode::Luminosity => tiny_skia::BlendMode::Luminosity,
        crate::svg_engine::usvg::BlendMode::PlusLighter => tiny_skia::BlendMode::Plus,
    }
}
