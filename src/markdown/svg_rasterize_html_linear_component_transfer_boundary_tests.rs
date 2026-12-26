use super::super as transfer;
use super::super::super::tests::{FailingTextRasterizer, TEXT_RASTERIZER_FAILURE};
use crate::markdown::svg_rasterize::html_glyph::HtmlGlyphRasterizer;
use resvg::usvg::{Group, Node, Tree, filter::TransferFunction};
use tiny_skia::{Pixmap, Transform};

#[test]
fn component_transfer_declines_unsupported_and_off_canvas_transforms() -> Result<(), String> {
    let svg =
        super::component_transfer_svg(super::LINEAR_FUNCTIONS, super::FILTER_REGION, "", "", "");
    let tree = parse(&svg)?;
    let group = filtered_group(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let mut target = Pixmap::new(super::SIZE, super::SIZE).ok_or("transfer canvas missing")?;
    for transform in [
        Transform::from_rotate(30.0),
        Transform::from_translate(1024.0, 1024.0),
    ] {
        assert!(!transfer::render(
            group,
            transform,
            &mut target.as_mut(),
            &super::AuthoredClipInfo::default(),
            &rasterizer,
        )?);
    }
    assert!(target.data().iter().all(|byte| *byte == 0));
    Ok(())
}

fn filtered_svg(primitive: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="40" height="40" color-interpolation-filters="sRGB">{primitive}</filter></defs><g filter="url(#f)"><rect width="20" height="20"/></g></svg>"#
    )
}

fn parse(svg: &str) -> Result<Tree, String> {
    let options = super::super::super::super::rasterizer_options();
    Tree::from_str(svg, &options).map_err(|error| error.to_string())
}

fn filtered_group(tree: &Tree) -> Result<&Group, String> {
    fn find(group: &Group) -> Option<&Group> {
        if !group.filters().is_empty() {
            return Some(group);
        }
        group.children().iter().find_map(|node| match node {
            Node::Group(child) => find(child),
            _ => None,
        })
    }
    find(tree.root()).ok_or_else(|| "filtered fixture group is missing".to_owned())
}

#[test]
fn disjoint_filter_and_primitive_regions_decline_transfer_without_drawing() -> Result<(), String> {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><filter id="f" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="10" height="10" color-interpolation-filters="sRGB"><feComponentTransfer x="20" y="20" width="5" height="5">{}</feComponentTransfer></filter></defs><g filter="url(#f)"><rect width="30" height="30"/></g></svg>"#,
        super::LINEAR_FUNCTIONS
    );
    let tree = parse(&svg)?;
    let group = filtered_group(&tree)?;
    let filter = transfer::supported_filter(group).ok_or("filter missing")?;
    let [primitive] = filter.primitives() else {
        return Err("expected one component-transfer primitive".into());
    };
    assert!(filter.rect().right() < primitive.rect().x());
    assert!(filter.rect().bottom() < primitive.rect().y());
    assert!(identity_transfer_spec(group)?.is_none());
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let mut target = Pixmap::new(super::SIZE, super::SIZE).ok_or("transfer canvas missing")?;
    let before = target.data().to_vec();
    assert!(!transfer::render(
        group,
        Transform::identity(),
        &mut target.as_mut(),
        &super::AuthoredClipInfo::default(),
        &rasterizer,
    )?);
    assert_eq!(target.data(), before);
    Ok(())
}

#[test]
fn component_transfer_rejects_overflow_in_either_region_without_painting() -> Result<(), String> {
    let cases = [("40", "0", "1", true), ("1", "4", "5", false)];
    for (filter_width, primitive_x, primitive_width, filter_overflows) in cases {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><filter id="f" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="{filter_width}" height="10" color-interpolation-filters="sRGB"><feComponentTransfer x="{primitive_x}" y="0" width="{primitive_width}" height="5">{}</feComponentTransfer></filter></defs><g filter="url(#f)"><rect width="30" height="30"/></g></svg>"#,
            super::LINEAR_FUNCTIONS
        );
        assert_transfer_region_overflow(&parse(&svg)?, filter_overflows)?;
    }
    Ok(())
}

fn assert_transfer_region_overflow(tree: &Tree, filter_overflows: bool) -> Result<(), String> {
    let group = filtered_group(tree)?;
    let filter = transfer::supported_filter(group).ok_or("filter missing")?;
    let (primitive, _) = transfer::supported_primitive(filter).ok_or("primitive missing")?;
    let transform = Transform::from_scale(f32::MAX, 1.0);
    let filter_transform = transfer::FilterTransform::new(transform).ok_or("invalid scale")?;
    let map_rect = super::super::super::super::html_shadow::map_rect;
    assert_eq!(
        map_rect(filter.rect().to_rect(), filter_transform).is_err(),
        filter_overflows
    );
    assert_eq!(
        map_rect(primitive.rect().to_rect(), filter_transform).is_err(),
        !filter_overflows
    );
    let mut target = Pixmap::new(super::SIZE, super::SIZE).ok_or("transfer canvas missing")?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let result = transfer::render(
        group,
        transform,
        &mut target.as_mut(),
        &super::AuthoredClipInfo::default(),
        &rasterizer,
    );
    const ERROR: &str = "drop-shadow transformed bounds are non-finite";
    assert_eq!(result.err().as_deref(), Some(ERROR));
    assert!(target.data().iter().all(|byte| *byte == 0));
    Ok(())
}

#[path = "svg_rasterize_html_linear_component_transfer_boundary_failure_tests.rs"]
mod failure_tests;
use failure_tests::identity_transfer_spec;
