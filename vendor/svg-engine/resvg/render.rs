/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod blend;
mod dispatch;
mod layer;

pub(super) use blend::convert_blend_mode;
pub(super) use dispatch::{render_node, render_nodes};
use layer::render_group;
#[cfg(test)]
use layer::{layer_bbox, render_layer};

pub struct Context {
    pub max_bbox: tiny_skia::IntRect,
}

#[cfg(test)]
mod tests {

    #[test]
    fn oversized_isolated_layer_leaves_the_destination_unchanged()
    -> Result<(), Box<dyn std::error::Error>> {
        use tiny_skia::{IntRect, Transform};

        let tree = oversized_layer_tree()?;
        let group = fixture_group(&tree, "oversized").ok_or("isolated group missing")?;
        let context = super::Context {
            max_bbox: IntRect::from_xywh(0, 0, 600_000_000, 8).ok_or("invalid test bounds")?,
        };
        let mut image = blue_layer_fixture().ok_or("pixmap unavailable")?;
        let expected = image.data().to_vec();
        /* WHY: tiny-skiaは行のバイト数をi32で表せない領域を、確保前に拒否する。 */
        let transform = Transform::from_scale(75_000_000.0, 1.0);
        let bounds = group
            .layer_bounding_box()
            .transform(transform)
            .and_then(|bbox| super::layer_bbox(group, &context, bbox))
            .ok_or("invalid integer layer bbox")?;
        assert!(bounds.width() > i32::MAX as u32 / 4);
        assert!(super::render_layer(group, &context, transform).is_none());
        assert!(super::render_group(group, &context, transform, &mut image.as_mut()).is_none());
        super::render_nodes(tree.root(), &context, transform, &mut image.as_mut());
        assert_eq!(image.data(), expected);
        Ok(())
    }

    #[test]
    fn isolated_layer_fixture_requires_a_group() -> Result<(), crate::svg_engine::usvg::Error> {
        let tree = oversized_layer_tree()?;
        assert!(matches!(
            tree.node_by_id("shape"),
            Some(crate::svg_engine::usvg::Node::Path(_))
        ));
        assert!(fixture_group(&tree, "shape").is_none());
        Ok(())
    }

    fn fixture_group<'a>(
        tree: &'a crate::svg_engine::usvg::Tree,
        id: &str,
    ) -> Option<&'a crate::svg_engine::usvg::Group> {
        tree.node_by_id(id).and_then(|node| match node {
            crate::svg_engine::usvg::Node::Group(group) => Some(group.as_ref()),
            _ => None,
        })
    }

    fn oversized_layer_tree()
    -> Result<crate::svg_engine::usvg::Tree, crate::svg_engine::usvg::Error> {
        let svg = "<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'><g id='oversized' opacity='.5'><rect id='shape' width='8' height='8'/></g></svg>";
        crate::svg_engine::usvg::Tree::from_str(svg, &crate::svg_engine::usvg::Options::default())
    }

    fn blue_layer_fixture() -> Option<tiny_skia::Pixmap> {
        let mut image = tiny_skia::Pixmap::new(8, 8)?;
        image.fill(tiny_skia::Color::from_rgba8(0, 0, 255, 255));
        Some(image)
    }

    /* WHY: 回帰Issueの入力でpanicしないことだけを確認する。 */
    #[test]
    fn filter_bbox_outside_int_rect() {
        let svg = r#"<svg filter="url(#f)"><filter id="f" x="2em"><feFlood/></filter><path d="M0 0H1e8V1"/></svg>"#;
        let tree = crate::svg_engine::usvg::Tree::from_str(
            svg,
            &crate::svg_engine::usvg::Options::default(),
        )
        .unwrap();
        let mut pixmap = tiny_skia::Pixmap::new(1, 1).unwrap();

        crate::svg_engine::resvg::render(
            &tree,
            tiny_skia::Transform::identity(),
            &mut pixmap.as_mut(),
        );
    }
}
