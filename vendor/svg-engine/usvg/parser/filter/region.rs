/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::converter;
use super::super::svgtree::{AId, EId, SvgNode};
use crate::svg_engine::usvg::{NonZeroRect, Units};

pub(super) fn resolve_primitive_region(
    fe: SvgNode,
    kind: EId,
    units: Units,
    state: &converter::State,
    bbox: Option<NonZeroRect>,
    filter_region: NonZeroRect,
) -> Option<NonZeroRect> {
    let x = fe.try_convert_length(AId::X, units, state);
    let y = fe.try_convert_length(AId::Y, units, state);
    let width = fe.try_convert_length(AId::Width, units, state);
    let height = fe.try_convert_length(AId::Height, units, state);

    /* WHY: feImage はオブジェクトの境界を使う。 */
    if matches!(kind, EId::FeFlood | EId::FeImage) && units == Units::ObjectBoundingBox {
        let bbox = bbox?;
        /* WHY: この近似は変換後の境界を考慮していない。 */
        let r = normalized_region(x, y, width, height)?;
        return Some(r.bbox_transform(bbox));
    }

    /* WHY: 回転とスキューはこの近似に含まれない。 */
    if units == Units::ObjectBoundingBox {
        let subregion_bbox = normalized_region(x, y, width, height)?;

        Some(filter_region.bbox_transform(subregion_bbox))
    } else {
        user_region(x, y, width, height, filter_region)
    }
}

fn user_region(
    x: Option<f32>,
    y: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    region: NonZeroRect,
) -> Option<NonZeroRect> {
    NonZeroRect::from_xywh(
        x.unwrap_or(region.x()),
        y.unwrap_or(region.y()),
        width.unwrap_or(region.width()),
        height.unwrap_or(region.height()),
    )
}

fn normalized_region(
    x: Option<f32>,
    y: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
) -> Option<NonZeroRect> {
    NonZeroRect::from_xywh(
        x.unwrap_or(0.0),
        y.unwrap_or(0.0),
        width.unwrap_or(1.0),
        height.unwrap_or(1.0),
    )
}
