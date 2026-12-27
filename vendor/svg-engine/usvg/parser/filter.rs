/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

//! A collection of SVG filters.

mod children;
mod color;
mod color_matrix;
mod composite;
mod effects;
mod functions;
mod image;
mod input;
mod lighting;
mod primitive;
mod reference;
mod region;
mod spatial;
mod transfer;

#[cfg(test)]
use self::children::{FilterChildContext, FilterResults, append_filter_child, collect_children};
#[cfg(test)]
use self::image::transfer_image_node_id;
#[cfg(test)]
use self::lighting::convert_light_source;
#[cfg(test)]
use self::primitive::convert_lighting_child;
#[cfg(test)]
use super::svgtree::EId;
#[cfg(test)]
use crate::svg_engine::usvg::{Color, Size, Units, filter::LightSource};

use super::converter;
use super::svgtree::{AId, FromValue, SvgNode};
use crate::svg_engine::usvg::NonZeroRect;
use crate::svg_engine::usvg::filter::{self, ColorInterpolation, Filter, Kind, Primitive};
use functions::{FilterOperation, convert_filter_function};
use reference::append_filter_url;
use std::sync::Arc;

const BLUR_REGION_START: f32 = -0.5;
const FUNCTION_REGION_START: f32 = -0.1;
const FUNCTION_REGION_SIZE: f32 = 1.2;

impl<'a, 'input: 'a> FromValue<'a, 'input> for filter::ColorInterpolation {
    fn parse(_: SvgNode, _: AId, value: &str) -> Option<Self> {
        match value {
            "sRGB" => Some(filter::ColorInterpolation::SRGB),
            "linearRGB" => Some(filter::ColorInterpolation::LinearRGB),
            _ => None,
        }
    }
}

pub(super) fn convert(
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    cache: &mut converter::Cache,
) -> Result<Vec<Arc<Filter>>, ()> {
    let value = match node.attribute::<&str>(AId::Filter) {
        Some(v) => v,
        None => return Ok(Vec::new()),
    };

    let mut has_invalid_urls = false;
    let mut filters = Vec::new();

    for func in svgtypes::FilterValueListParser::from(value) {
        let func = match func {
            Ok(v) => v,
            Err(e) => {
                /* WHY: 構文エラーがあれば属性のリスト全体が無効になる。 */
                log::warn!("Failed to parse a filter value cause {}. Skipping.", e);
                return Ok(Vec::new());
            }
        };
        match convert_filter_function(node, state, func) {
            FilterOperation::Url(url) => {
                if !append_filter_url(node, state, object_bbox, cache, &mut filters, url) {
                    has_invalid_urls = true;
                }
            }
            FilterOperation::Primitive(kind) => {
                append_base_filter(node, object_bbox, kind, &mut filters, cache);
            }
        }
    }
    finish_filter_list(filters, has_invalid_urls)
}

fn finish_filter_list(
    filters: Vec<Arc<Filter>>,
    has_invalid_urls: bool,
) -> Result<Vec<Arc<Filter>>, ()> {
    /* WHY: 有効なフィルターがひとつもない場合のみ URL エラーを返す。 */
    if filters.is_empty() && has_invalid_urls {
        return Err(());
    }
    Ok(filters)
}

fn append_base_filter(
    node: SvgNode,
    object_bbox: Option<NonZeroRect>,
    kind: Kind,
    filters: &mut Vec<Arc<Filter>>,
    cache: &mut converter::Cache,
) {
    let Some(rect) = filter_function_region(node, object_bbox, &kind) else {
        return;
    };
    filters.push(Arc::new(Filter {
        id: cache.gen_filter_id(),
        rect,
        primitives: vec![Primitive {
            rect,
            /* WHY: フィルター関数の既定の色空間は sRGB になる。 */
            color_interpolation: ColorInterpolation::SRGB,
            result: "result".to_string(),
            kind,
        }],
    }));
}

fn filter_function_region(
    node: SvgNode,
    object_bbox: Option<NonZeroRect>,
    kind: &Kind,
) -> Option<NonZeroRect> {
    /* WHY: フィルター関数の描画領域は有限の矩形に近似する。ぼかしと影には広い余白を取る。 */

    let mut rect = match kind {
        Kind::DropShadow(_) | Kind::GaussianBlur(_) => {
            NonZeroRect::from_xywh(BLUR_REGION_START, BLUR_REGION_START, 2.0, 2.0).unwrap()
        }
        _ => NonZeroRect::from_xywh(
            FUNCTION_REGION_START,
            FUNCTION_REGION_START,
            FUNCTION_REGION_SIZE,
            FUNCTION_REGION_SIZE,
        )
        .unwrap(),
    };

    let object_bbox = match object_bbox {
        Some(v) => v,
        None => {
            log::warn!(
                "Filter '{}' has an invalid region. Skipped.",
                node.element_id()
            );
            return None;
        }
    };

    rect = rect.bbox_transform(object_bbox);
    Some(rect)
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../src/svg_engine_filter_private_model_tests.rs"
);
