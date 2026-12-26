/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

const ARITHMETIC_COEFFICIENTS: usize = 4;

use super::{
    Error, FilterResult, Image, IntRect, PixmapExt, PixmapToImageRef, composite, get_input,
};

pub(super) fn apply_blend(
    fe: &crate::svg_engine::usvg::filter::Blend,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    region: IntRect,
    input1: Image,
    input2: Image,
) -> Result<Image, Error> {
    let input1 = input1.into_color_space(cs)?;
    let input2 = input2.into_color_space(cs)?;

    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    pixmap.draw_pixmap(
        0,
        0,
        input2.as_ref().as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );

    pixmap.draw_pixmap(
        0,
        0,
        input1.as_ref().as_ref(),
        &tiny_skia::PixmapPaint {
            blend_mode: crate::svg_engine::resvg::render::convert_blend_mode(fe.mode()),
            ..tiny_skia::PixmapPaint::default()
        },
        tiny_skia::Transform::identity(),
        None,
    );

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_composite(
    fe: &crate::svg_engine::usvg::filter::Composite,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    region: IntRect,
    input1: Image,
    input2: Image,
) -> Result<Image, Error> {
    use crate::svg_engine::usvg::filter::CompositeOperator as Operator;

    let input1 = input1.into_color_space(cs)?;
    let input2 = input2.into_color_space(cs)?;

    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    let blend_mode = match fe.operator() {
        Operator::Arithmetic { k1, k2, k3, k4 } => {
            composite_arithmetic([k1, k2, k3, k4], input1, input2, &mut pixmap)?;
            return Ok(Image::from_image(pixmap, cs));
        }
        Operator::Over => tiny_skia::BlendMode::SourceOver,
        Operator::In => tiny_skia::BlendMode::SourceIn,
        Operator::Out => tiny_skia::BlendMode::SourceOut,
        Operator::Atop => tiny_skia::BlendMode::SourceAtop,
        Operator::Xor => tiny_skia::BlendMode::Xor,
        Operator::Lighter => tiny_skia::BlendMode::Plus,
    };
    composite_blend(blend_mode, input1, input2, &mut pixmap);
    Ok(Image::from_image(pixmap, cs))
}

fn composite_arithmetic(
    coefficients: [f32; ARITHMETIC_COEFFICIENTS],
    input1: Image,
    input2: Image,
    pixmap: &mut tiny_skia::Pixmap,
) -> Result<(), Error> {
    let [k1, k2, k3, k4] = coefficients;
    let pixmap1 = input1.take()?;
    let pixmap2 = input2.take()?;
    composite::arithmetic(
        k1,
        k2,
        k3,
        k4,
        pixmap1.as_image_ref(),
        pixmap2.as_image_ref(),
        pixmap.as_image_ref_mut(),
    );
    Ok(())
}

fn composite_blend(
    blend_mode: tiny_skia::BlendMode,
    input1: Image,
    input2: Image,
    pixmap: &mut tiny_skia::Pixmap,
) {
    pixmap.draw_pixmap(
        0,
        0,
        input2.as_ref().as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );

    pixmap.draw_pixmap(
        0,
        0,
        input1.as_ref().as_ref(),
        &tiny_skia::PixmapPaint {
            blend_mode,
            ..tiny_skia::PixmapPaint::default()
        },
        tiny_skia::Transform::identity(),
        None,
    );
}

pub(super) fn apply_merge(
    fe: &crate::svg_engine::usvg::filter::Merge,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    region: IntRect,
    source: &tiny_skia::Pixmap,
    results: &[FilterResult],
) -> Result<Image, Error> {
    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    for input in fe.inputs() {
        let input = get_input(input, region, source, results)?;
        let input = input.into_color_space(cs)?;
        pixmap.draw_pixmap(
            0,
            0,
            input.as_ref().as_ref(),
            &tiny_skia::PixmapPaint::default(),
            tiny_skia::Transform::identity(),
            None,
        );
    }

    Ok(Image::from_image(pixmap, cs))
}
