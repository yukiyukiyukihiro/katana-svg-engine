/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{Fill, NonZeroRect, PaintOrder, Rect, ShapeRendering, Stroke, Transform};
use std::sync::Arc;

/// A path element.
#[derive(Clone, Debug)]
pub struct Path {
    pub(crate) id: String,
    pub(crate) visible: bool,
    pub(crate) fill: Option<Fill>,
    pub(crate) stroke: Option<Stroke>,
    pub(crate) paint_order: PaintOrder,
    pub(crate) rendering_mode: ShapeRendering,
    pub(crate) data: Arc<tiny_skia_path::Path>,
    pub(crate) abs_transform: Transform,
    pub(crate) bounding_box: Rect,
    pub(crate) abs_bounding_box: Rect,
    pub(crate) stroke_bounding_box: Rect,
    pub(crate) abs_stroke_bounding_box: Rect,
}

fn path_absolute_bounds(
    data: &tiny_skia_path::Path,
    stroke: Option<&Stroke>,
    transform: Transform,
    bounding_box: Rect,
    stroke_bounding_box: Rect,
) -> Option<(Rect, Rect)> {
    if transform.has_skew() {
        let path = data.clone().transform(transform)?;
        let bounds = path.compute_tight_bounds()?;
        let stroke_bounds = Path::calculate_stroke_bbox(stroke, &path).unwrap_or(bounds);
        Some((bounds, stroke_bounds))
    } else {
        Some((
            bounding_box.transform(transform)?,
            stroke_bounding_box.transform(transform)?,
        ))
    }
}

impl Path {
    pub(crate) fn from_rect(bounds: NonZeroRect) -> Self {
        /* WHY: 変換と線のない矩形では、確定済みの境界をすべての境界計算に使える。 */
        let bounds = bounds.to_rect();
        Self {
            id: String::new(),
            visible: true,
            fill: None,
            stroke: None,
            paint_order: PaintOrder::default(),
            rendering_mode: ShapeRendering::default(),
            data: Arc::new(tiny_skia_path::PathBuilder::from_rect(bounds)),
            abs_transform: Transform::default(),
            bounding_box: bounds,
            abs_bounding_box: bounds,
            stroke_bounding_box: bounds,
            abs_stroke_bounding_box: bounds,
        }
    }

    pub(crate) fn new(
        id: String,
        visible: bool,
        fill: Option<Fill>,
        stroke: Option<Stroke>,
        paint_order: PaintOrder,
        rendering_mode: ShapeRendering,
        data: Arc<tiny_skia_path::Path>,
        abs_transform: Transform,
    ) -> Option<Self> {
        let bounding_box = data.compute_tight_bounds()?;
        let stroke_bounding_box =
            Path::calculate_stroke_bbox(stroke.as_ref(), &data).unwrap_or(bounding_box);

        let (abs_bounding_box, abs_stroke_bounding_box) = path_absolute_bounds(
            &data,
            stroke.as_ref(),
            abs_transform,
            bounding_box,
            stroke_bounding_box,
        )?;

        Some(Path {
            id,
            visible,
            fill,
            stroke,
            paint_order,
            rendering_mode,
            data,
            abs_transform,
            bounding_box,
            abs_bounding_box,
            stroke_bounding_box,
            abs_stroke_bounding_box,
        })
    }
}
