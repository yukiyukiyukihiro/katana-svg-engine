/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{Error, FilterContext, FilterResult, Image, IntRect, PixmapExt};
use std::rc::Rc;

pub(super) fn apply_inner(
    filter: &crate::svg_engine::usvg::filter::Filter,
    ts: crate::svg_engine::usvg::Transform,
    source: &tiny_skia::Pixmap,
) -> Result<(Image, IntRect), Error> {
    let (region, source_rect) = filter_region(filter, ts, source)?;
    let cropped_source = if region != source_rect {
        Some(source.copy_region(region)?)
    } else {
        None
    };
    let source = cropped_source.as_ref().unwrap_or(source);
    let output_region = region;
    let ts = ts.post_translate(-region.x() as f32, -region.y() as f32);
    let region = region.translate_to(0, 0).ok_or(Error::InvalidRegion)?;
    let image = apply_primitives(filter, ts, source, region)?;
    Ok((image, output_region))
}

fn filter_region(
    filter: &crate::svg_engine::usvg::filter::Filter,
    ts: crate::svg_engine::usvg::Transform,
    source: &tiny_skia::Pixmap,
) -> Result<(IntRect, IntRect), Error> {
    let region = filter
        .rect()
        .transform(ts)
        .map(|r| r.to_int_rect())
        .ok_or(Error::InvalidRegion)?;
    let source_rect =
        IntRect::from_xywh(0, 0, source.width(), source.height()).ok_or(Error::InvalidRegion)?;
    let region = crate::svg_engine::resvg::geom::fit_to_rect(region, source_rect)
        .ok_or(Error::InvalidRegion)?;
    Ok((region, source_rect))
}

pub(super) fn apply_primitives(
    filter: &crate::svg_engine::usvg::filter::Filter,
    ts: crate::svg_engine::usvg::Transform,
    source: &tiny_skia::Pixmap,
    region: IntRect,
) -> Result<Image, Error> {
    let mut results: Vec<FilterResult> = Vec::new();
    for primitive in filter.primitives() {
        apply_primitive(primitive, ts, source, region, &mut results)?;
    }
    results
        .pop()
        .map(|result| result.image)
        .ok_or(Error::NoResults)
}

fn apply_primitive(
    primitive: &crate::svg_engine::usvg::filter::Primitive,
    ts: crate::svg_engine::usvg::Transform,
    source: &tiny_skia::Pixmap,
    region: IntRect,
    results: &mut Vec<FilterResult>,
) -> Result<(), Error> {
    let subregion = primitive_subregion(primitive, ts, results)?;
    let context = FilterContext {
        region,
        subregion,
        ts,
        source,
        results,
        color_space: primitive.color_interpolation(),
    };
    let result = context.apply(primitive.kind())?;
    let result = if region != subregion {
        crop_primitive(result, primitive.kind(), region, subregion)?
    } else {
        result
    };
    results.push(FilterResult {
        name: primitive.result().to_string(),
        image: result,
    });
    Ok(())
}

pub(super) fn primitive_subregion(
    primitive: &crate::svg_engine::usvg::filter::Primitive,
    ts: crate::svg_engine::usvg::Transform,
    results: &[FilterResult],
) -> Result<IntRect, Error> {
    let mut subregion = primitive
        .rect()
        .transform(ts)
        .map(|r| r.to_int_rect())
        .ok_or(Error::InvalidRegion)?;
    if let crate::svg_engine::usvg::filter::Kind::Offset(fe) = primitive.kind() {
        if let crate::svg_engine::usvg::filter::Input::Reference(name) = fe.input() {
            if let Some(res) = results.iter().rev().find(|v| v.name == *name) {
                subregion = res.image.region;
            }
        }
    }
    Ok(subregion)
}

fn crop_primitive(
    result: Image,
    kind: &crate::svg_engine::usvg::filter::Kind,
    region: IntRect,
    subregion: IntRect,
) -> Result<Image, Error> {
    let subregion2 = if let crate::svg_engine::usvg::filter::Kind::Offset(..) = kind {
        region.translate_to(0, 0)
    } else {
        subregion.translate(-region.x(), -region.y())
    }
    .unwrap();
    let color_space = result.color_space;
    let pixmap = clear_outside_subregion(result, subregion2)?;
    Ok(Image {
        image: Rc::new(pixmap),
        region: subregion,
        color_space,
    })
}

pub(super) fn clear_outside_subregion(
    result: Image,
    subregion: IntRect,
) -> Result<tiny_skia::Pixmap, Error> {
    let mut paint = tiny_skia::Paint::default();
    paint.set_color(tiny_skia::Color::BLACK);
    paint.blend_mode = tiny_skia::BlendMode::Clear;
    let mut pixmap = result.take()?;
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    let edges = [
        (0.0, 0.0, w, subregion.y() as f32),
        (0.0, 0.0, subregion.x() as f32, h),
        (subregion.right() as f32, 0.0, w, h),
        (0.0, subregion.bottom() as f32, w, h),
    ];
    for (x, y, width, height) in edges {
        if let Some(rect) = tiny_skia::Rect::from_xywh(x, y, width, height) {
            pixmap.fill_rect(rect, &paint, tiny_skia::Transform::identity(), None);
        }
    }
    Ok(pixmap)
}
