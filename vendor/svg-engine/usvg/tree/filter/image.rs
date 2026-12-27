/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::Group;

/// An image filter primitive.
///
/// `feImage` element in the SVG.
#[derive(Clone, Debug)]
pub struct Image {
    pub(crate) root: Group,
}

impl Image {
    pub(crate) fn first_child(&self) -> &super::super::Node {
        /* WHY: 外部画像は恒等変換のrootへ子を追加し、内部参照も空rootを拒否する。 */
        &self.root.children[0]
    }

    /// `feImage` children.
    pub fn root(&self) -> &Group {
        &self.root
    }
}
