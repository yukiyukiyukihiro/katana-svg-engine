/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use super::{ClipPath, Group, Mask, Node, filter};

fn push_unique_arc<T>(items: &mut Vec<Arc<T>>, candidate: &Arc<T>) {
    if !items.iter().any(|other| Arc::ptr_eq(candidate, other)) {
        items.push(candidate.clone());
    }
}

impl Group {
    pub(crate) fn collect_clip_paths(&self, clip_paths: &mut Vec<Arc<ClipPath>>) {
        for node in self.children() {
            if let Node::Group(g) = node
                && let Some(clip) = &g.clip_path
            {
                push_unique_arc(clip_paths, clip);

                if let Some(sub_clip) = &clip.clip_path {
                    push_unique_arc(clip_paths, sub_clip);
                }
            }

            node.subroots(|subroot| subroot.collect_clip_paths(clip_paths));

            if let Node::Group(g) = node {
                g.collect_clip_paths(clip_paths);
            }
        }
    }

    pub(crate) fn collect_masks(&self, masks: &mut Vec<Arc<Mask>>) {
        for node in self.children() {
            if let Node::Group(g) = node
                && let Some(mask) = &g.mask
            {
                push_unique_arc(masks, mask);

                if let Some(sub_mask) = &mask.mask {
                    push_unique_arc(masks, sub_mask);
                }
            }

            node.subroots(|subroot| subroot.collect_masks(masks));

            if let Node::Group(g) = node {
                g.collect_masks(masks);
            }
        }
    }

    pub(crate) fn collect_filters(&self, filters: &mut Vec<Arc<filter::Filter>>) {
        for node in self.children() {
            if let Node::Group(g) = node {
                for filter in g.filters() {
                    push_unique_arc(filters, filter);
                }
            }

            node.subroots(|subroot| subroot.collect_filters(filters));

            if let Node::Group(g) = node {
                g.collect_filters(filters);
            }
        }
    }
}
