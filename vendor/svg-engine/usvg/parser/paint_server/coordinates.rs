/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::path_paint::{process_fill_and_stroke, process_path_paint, process_text_decoration};
use super::update_paint_servers;
use crate::svg_engine::usvg::parser::converter::Cache;
use crate::svg_engine::usvg::{ImageKind, Node, Rect, Text, Transform};

/* WHY: 文字の境界矩形は解析途中で決まらないため、ツリー構築後にグラデーションとパターンを利用者座標へ変換する。 */
pub(super) fn node_to_user_coordinates(
    node: &mut Node,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    text_bbox: Option<Rect>,
    cache: &mut Cache,
) {
    match node {
        Node::Group(g) => {
            update_paint_servers(g, context_transform, context_bbox, text_bbox, cache);
        }
        Node::Path(path) => {
            /* WHY: アウトライン化した文字のパスは文字全体の境界を共有する。 */
            let bbox = text_bbox.unwrap_or(path.bounding_box);
            let path_transform = path.abs_transform;
            process_path_paint(
                path,
                path_transform,
                context_transform,
                context_bbox,
                bbox,
                cache,
            );
        }
        Node::Image(image) => {
            if let ImageKind::SVG(tree) = &mut image.kind {
                update_paint_servers(&mut tree.root, context_transform, context_bbox, None, cache);
            }
        }
        Node::Text(text) => {
            update_text_paint(text, context_transform, context_bbox, cache);
        }
    }
}

fn update_text_paint(
    text: &mut Text,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    cache: &mut Cache,
) {
    /* WHY: tspan には固有の境界矩形がないため text の矩形を使う。 */
    let bbox = text.bounding_box;

    /* WHY: 元の文字、配置済みの文字、アウトラインの各表現に同じ変換を反映する。 */

    process_original_text_paint(text, context_transform, context_bbox, bbox, cache);
    process_layouted_text_paint(text, context_transform, context_bbox, bbox, cache);
    update_paint_servers(
        &mut text.flattened,
        context_transform,
        context_bbox,
        Some(bbox),
        cache,
    );
}

fn process_original_text_paint(
    text: &mut Text,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    bbox: Rect,
    cache: &mut Cache,
) {
    for chunk in &mut text.chunks {
        for span in &mut chunk.spans {
            process_fill_and_stroke(
                &mut span.fill,
                &mut span.stroke,
                text.abs_transform,
                context_transform,
                context_bbox,
                bbox,
                cache,
            );
            process_text_decoration(&mut span.decoration.underline, bbox, cache);
            process_text_decoration(&mut span.decoration.overline, bbox, cache);
            process_text_decoration(&mut span.decoration.line_through, bbox, cache);
        }
    }
}

fn process_layouted_text_paint(
    text: &mut Text,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    bbox: Rect,
    cache: &mut Cache,
) {
    for span in &mut text.layouted {
        process_fill_and_stroke(
            &mut span.fill,
            &mut span.stroke,
            text.abs_transform,
            context_transform,
            context_bbox,
            bbox,
            cache,
        );

        for path in [
            &mut span.overline,
            &mut span.underline,
            &mut span.line_through,
        ]
        .into_iter()
        .flatten()
        {
            process_path_paint(
                path,
                text.abs_transform,
                context_transform,
                context_bbox,
                bbox,
                cache,
            );
        }
    }
}
