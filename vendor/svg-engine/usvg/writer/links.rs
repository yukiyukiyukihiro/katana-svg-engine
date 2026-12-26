/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::{Group, Node, TextFlow, filter};

pub(super) fn has_xlink(parent: &Group) -> bool {
    for node in &parent.children {
        match node {
            Node::Group(g) if group_has_xlink(g) => return true,
            Node::Image(_) => {
                return true;
            }
            Node::Text(text) => {
                if text
                    .chunks
                    .iter()
                    .any(|t| matches!(t.text_flow, TextFlow::Path(_)))
                {
                    return true;
                }
            }
            _ => {}
        }

        let mut present = false;
        node.subroots(|root| present |= has_xlink(root));
        if present {
            return true;
        }
    }

    false
}

fn group_has_xlink(group: &Group) -> bool {
    for filter in &group.filters {
        if filter
            .primitives
            .iter()
            .any(|p| matches!(p.kind, filter::Kind::Image(_)))
        {
            return true;
        }
    }
    if let Some(mask) = &group.mask {
        if has_xlink(mask.root()) {
            return true;
        }
        if let Some(sub_mask) = &mask.mask {
            if has_xlink(&sub_mask.root) {
                return true;
            }
        }
    }
    has_xlink(group)
}
