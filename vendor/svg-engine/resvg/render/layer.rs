/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::resvg::OptionLog;

use super::Context;

const LAYER_BBOX_EXPANSION: i32 = 2;
const LAYER_BBOX_PADDING: u32 = 4;

pub(super) fn render_group(
    group: &crate::svg_engine::usvg::Group,
    ctx: &Context,
    transform: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) -> Option<()> {
    let transform = transform.pre_concat(group.transform());

    if !group.should_isolate() {
        super::render_nodes(group, ctx, transform, pixmap);
        return Some(());
    }

    let rest = layer_transform(group, transform);
    let inv_rest = rest.invert()?;

    let max_bbox = ctx.max_bbox.to_rect().transform(inv_rest)?.round_out()?;
    let (layer, ibbox) =
        render_layer(group, &Context { max_bbox }, inv_rest.pre_concat(transform))?;
    composite_layer(group, &layer, ibbox, rest, pixmap);
    Some(())
}

fn composite_layer(
    group: &crate::svg_engine::usvg::Group,
    layer: &tiny_skia::Pixmap,
    ibbox: tiny_skia::IntRect,
    rest: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) {
    let paint = tiny_skia::Paint {
        shader: tiny_skia::Pattern::new(
            layer.as_ref(),
            tiny_skia::SpreadMode::Pad,
            tiny_skia::FilterQuality::Bilinear,
            group.opacity().get(),
            tiny_skia::Transform::from_translate(ibbox.x() as f32, ibbox.y() as f32),
        ),
        blend_mode: super::convert_blend_mode(group.blend_mode()),
        anti_alias: true,
        ..tiny_skia::Paint::default()
    };
    let path = tiny_skia::PathBuilder::from_rect(ibbox.to_rect());
    pixmap.fill_path(&path, &paint, tiny_skia::FillRule::Winding, rest, None);
}

fn layer_transform(
    group: &crate::svg_engine::usvg::Group,
    transform: tiny_skia::Transform,
) -> tiny_skia::Transform {
    if group.filters().is_empty() {
        tiny_skia::Transform::identity()
    } else {
        let sx = transform.sx.hypot(transform.ky);
        let sy = transform.kx.hypot(transform.sy);
        tiny_skia::Transform::from_row(
            transform.sx / sx,
            transform.ky / sx,
            transform.kx / sy,
            transform.sy / sy,
            0.0,
            0.0,
        )
    }
}

/// Renders an isolated group into a new layer, returning it and its position.
pub(super) fn render_layer(
    group: &crate::svg_engine::usvg::Group,
    ctx: &Context,
    transform: tiny_skia::Transform,
) -> Option<(tiny_skia::Pixmap, tiny_skia::IntRect)> {
    let bbox = group.layer_bounding_box().transform(transform)?;
    let ibbox = layer_bbox(group, ctx, bbox)?;

    let shift_ts = {
        /* WHY: 元のbbox位置を基準にし、subpixel配置分を整数layer位置へ補正する。 */
        let mut dx = bbox.x();
        let mut dy = bbox.y();

        dx -= bbox.x() - ibbox.x() as f32;
        dy -= bbox.y() - ibbox.y() as f32;

        tiny_skia::Transform::from_translate(-dx, -dy)
    };

    let transform = shift_ts.pre_concat(transform);

    let mut sub_pixmap = tiny_skia::Pixmap::new(ibbox.width(), ibbox.height())
        .log_none(|| log::warn!("Failed to allocate a group layer for: {:?}.", ibbox))?;

    super::render_nodes(group, ctx, transform, &mut sub_pixmap.as_mut());
    apply_layer_effects(group, ctx, transform, &mut sub_pixmap);
    Some((sub_pixmap, ibbox))
}

pub(super) fn layer_bbox(
    group: &crate::svg_engine::usvg::Group,
    ctx: &Context,
    bbox: tiny_skia::NonZeroRect,
) -> Option<tiny_skia::IntRect> {
    let mut ibbox = if group.filters().is_empty() {
        /* WHY: anti-aliased pixelがclipされないよう、整数bboxの各辺を外側へ拡張する。 */
        tiny_skia::IntRect::from_xywh(
            (bbox.x().floor() as i32).checked_sub(LAYER_BBOX_EXPANSION)?,
            (bbox.y().floor() as i32).checked_sub(LAYER_BBOX_EXPANSION)?,
            (bbox.width().ceil() as u32).checked_add(LAYER_BBOX_PADDING)?,
            (bbox.height().ceil() as u32).checked_add(LAYER_BBOX_PADDING)?,
        )?
    } else {
        filtered_layer_bbox(bbox, ctx)?
    };

    /* WHY: filterなしlayerがcanvasの4倍を超えないようfit_to_rectで制限する。 */
    if group.filters().is_empty() {
        ibbox = crate::svg_engine::resvg::geom::fit_to_rect(ibbox, ctx.max_bbox)?;
    }

    Some(ibbox)
}

fn filtered_layer_bbox(bbox: tiny_skia::NonZeroRect, ctx: &Context) -> Option<tiny_skia::IntRect> {
    /* WHY: filter region自身がclipとして働くため、ここでは拡張しない。 */
    let bbox = tiny_skia::IntRect::from_xywh(
        bbox.x().floor() as i32,
        bbox.y().floor() as i32,
        bbox.width().ceil().max(1.0) as u32,
        bbox.height().ceil().max(1.0) as u32,
    )?;
    crate::svg_engine::resvg::geom::fit_to_rect(bbox, ctx.max_bbox)
}

fn apply_layer_effects(
    group: &crate::svg_engine::usvg::Group,
    ctx: &Context,
    transform: tiny_skia::Transform,
    sub_pixmap: &mut tiny_skia::Pixmap,
) {
    if !group.filters().is_empty() {
        for filter in group.filters() {
            crate::svg_engine::resvg::filter::apply(filter, transform, sub_pixmap);
        }
    }

    if let Some(clip_path) = group.clip_path() {
        crate::svg_engine::resvg::clip::apply(clip_path, transform, sub_pixmap);
    }

    if let Some(mask) = group.mask() {
        crate::svg_engine::resvg::mask::apply(mask, ctx, transform, sub_pixmap);
    }
}
