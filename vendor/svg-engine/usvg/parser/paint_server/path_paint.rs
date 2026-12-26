/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::process_paint;
use crate::svg_engine::usvg::parser::converter::Cache;
use crate::svg_engine::usvg::tree::ContextElement;
use crate::svg_engine::usvg::{Fill, Path, Rect, Stroke, TextDecorationStyle, Transform};

pub(super) fn process_path_paint(
    path: &mut Path,
    path_transform: Transform,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    bbox: Rect,
    cache: &mut Cache,
) {
    process_fill_and_stroke(
        &mut path.fill,
        &mut path.stroke,
        path_transform,
        context_transform,
        context_bbox,
        bbox,
        cache,
    );
}

pub(super) fn process_fill_and_stroke(
    fill: &mut Option<Fill>,
    stroke: &mut Option<Stroke>,
    path_transform: Transform,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    bbox: Rect,
    cache: &mut Cache,
) {
    process_fill(
        fill,
        path_transform,
        context_transform,
        context_bbox,
        bbox,
        cache,
    );
    process_stroke(
        stroke,
        path_transform,
        context_transform,
        context_bbox,
        bbox,
        cache,
    );
}

fn process_fill(
    fill: &mut Option<Fill>,
    path_transform: Transform,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    bbox: Rect,
    cache: &mut Cache,
) {
    let mut ok = false;
    if let Some(fill) = fill.as_mut() {
        /* WHY: マーカー要素の文脈は解決済みなので use に由来する塗りだけを処理する。 */
        ok = process_paint(
            &mut fill.paint,
            matches!(fill.context_element, Some(ContextElement::UseNode)),
            context_transform,
            context_bbox,
            path_transform,
            bbox,
            cache,
        );
    }
    if !ok {
        *fill = None;
    }
}

fn process_stroke(
    stroke: &mut Option<Stroke>,
    path_transform: Transform,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    bbox: Rect,
    cache: &mut Cache,
) {
    let mut ok = false;
    if let Some(stroke) = stroke.as_mut() {
        /* WHY: マーカー要素の文脈は解決済みなので use に由来する線だけを処理する。 */
        ok = process_paint(
            &mut stroke.paint,
            matches!(stroke.context_element, Some(ContextElement::UseNode)),
            context_transform,
            context_bbox,
            path_transform,
            bbox,
            cache,
        );
    }
    if !ok {
        *stroke = None;
    }
}

pub(super) fn process_text_decoration(
    style: &mut Option<TextDecorationStyle>,
    bbox: Rect,
    cache: &mut Cache,
) {
    if let Some(style) = style.as_mut() {
        process_fill(
            &mut style.fill,
            Transform::default(),
            Transform::default(),
            None,
            bbox,
            cache,
        );
        process_stroke(
            &mut style.stroke,
            Transform::default(),
            Transform::default(),
            None,
            bbox,
            cache,
        );
    }
}
