/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{Group, Node, PaintOrder, PaintOrderKind, Path};

pub(super) fn append_ordered_path(
    path: Path,
    raw_paint_order: svgtypes::PaintOrder,
    marker: Option<Group>,
    parent: &mut Group,
) {
    match (raw_paint_order.order, marker) {
        ([PaintOrderKind::Markers, _, _], Some(markers_node)) => {
            parent.children.push(Node::Group(Box::new(markers_node)));
            parent.children.push(Node::Path(Box::new(path.clone())));
        }
        ([first, PaintOrderKind::Markers, _], Some(markers_node)) => {
            /* WHY: svgtypesの解析結果ではfill、stroke、markersが1回ずつ現れる。 */
            let stroke_first = matches!(first, PaintOrderKind::Stroke);
            append_single_paint_path(stroke_first, &path, parent);
            parent.children.push(Node::Group(Box::new(markers_node)));
            append_single_paint_path(!stroke_first, &path, parent);
        }
        ([_, _, PaintOrderKind::Markers], Some(markers_node)) => {
            parent.children.push(Node::Path(Box::new(path.clone())));
            parent.children.push(Node::Group(Box::new(markers_node)));
        }
        _ => parent.children.push(Node::Path(Box::new(path.clone()))),
    }
}

fn append_single_paint_path(stroke_only: bool, path: &Path, parent: &mut Group) {
    let paint_exists = if stroke_only {
        path.stroke.is_some()
    } else {
        path.fill.is_some()
    };
    if !paint_exists {
        return;
    }
    let mut single_paint_path = path.clone();
    if stroke_only {
        single_paint_path.fill = None;
    } else {
        single_paint_path.stroke = None;
    }
    single_paint_path.id = String::new();
    parent
        .children
        .push(Node::Path(Box::new(single_paint_path)));
}
