use super::*;

#[test]
fn clipped_nonisolating_blend_uses_the_existing_backdrop() -> Result<(), String> {
    let pixmap = render_svg(SVG, 40, 40, tiny_skia::Transform::identity())?;
    let pixels = pixmap.data();
    let offset = (15 * 40 + 15) * 4;
    assert_eq!(&pixels[offset..offset + 4], &[224, 224, 224, 255]);
    let outside = (5 * 40 + 5) * 4;
    assert_eq!(&pixels[outside..outside + 4], &[32, 32, 32, 255]);
    Ok(())
}

#[test]
fn generated_viewport_clip_blends_against_the_existing_backdrop() -> Result<(), String> {
    let pixmap = render_svg(VIEWPORT_SVG, 40, 40, tiny_skia::Transform::identity())?;
    let offset = (15 * 40 + 15) * 4;
    assert_eq!(&pixmap.data()[offset..offset + 4], &[28, 28, 28, 255]);
    let outside = (2 * 40 + 2) * 4;
    assert_eq!(&pixmap.data()[outside..outside + 4], &[32, 32, 32, 255]);
    Ok(())
}

#[test]
fn generated_viewport_clip_limits_overflowing_blend_children() -> Result<(), String> {
    let pixmap = render_svg(
        VIEWPORT_OVERFLOW_SVG,
        40,
        40,
        tiny_skia::Transform::identity(),
    )?;
    let inside = (15 * 40 + 15) * 4;
    assert_eq!(&pixmap.data()[inside..inside + 4], &[28, 28, 28, 255]);
    let outside = (15 * 40 + 35) * 4;
    assert_eq!(&pixmap.data()[outside..outside + 4], &[32, 32, 32, 255]);
    Ok(())
}

#[test]
fn generated_viewport_crop_is_bounded_inside_the_canvas() -> Result<(), String> {
    let (tree, mut pixmap) = parse_svg_pixmap(VIEWPORT_SVG, 40, 40)?;
    let group = tree
        .root()
        .children()
        .iter()
        .find_map(|node| match node {
            resvg::usvg::Node::Group(group) if group.clip_path().is_some() => Some(group),
            _ => None,
        })
        .ok_or_else(|| "generated viewport group missing".to_string())?;
    let crop =
        layers::clipped_group_rect(group, tiny_skia::Transform::identity(), &pixmap.as_mut())?
            .ok_or_else(|| "generated viewport crop missing".to_string())?;
    assert!(crop.width() < pixmap.width());
    assert!(crop.height() < pixmap.height());
    Ok(())
}

#[test]
fn generated_viewport_without_blend_matches_existing_resvg_boundary() -> Result<(), String> {
    assert_matches_existing_resvg(VIEWPORT_NORMAL_SVG)
}

#[test]
fn generated_viewport_with_explicit_clip_keeps_authored_clip_isolated() -> Result<(), String> {
    let pixmap = render_svg(
        VIEWPORT_EXPLICIT_CLIP_SVG,
        40,
        40,
        tiny_skia::Transform::identity(),
    )?;
    let offset = (15 * 40 + 15) * 4;
    assert_eq!(&pixmap.data()[offset..offset + 4], &[224, 224, 224, 255]);
    Ok(())
}

#[test]
fn authored_object_bounding_box_clip_stays_on_existing_resvg_path() -> Result<(), String> {
    assert_matches_existing_resvg(OBJECT_BOUNDING_BOX_CLIP_SVG)
}

#[test]
fn reused_object_bounding_box_clip_stays_on_existing_resvg_path() -> Result<(), String> {
    assert_matches_existing_resvg(REUSED_OBJECT_BOUNDING_BOX_CLIP_SVG)
}

#[test]
fn generated_viewport_blend_preserves_parent_transform_and_dpr() -> Result<(), String> {
    for (scale, width, height) in [(1.0, 40, 40), (2.0, 80, 80)] {
        let pixmap = render_svg(
            VIEWPORT_SVG,
            width,
            height,
            tiny_skia::Transform::from_scale(scale, scale),
        )?;
        assert!(
            pixmap
                .data()
                .as_chunks::<4>()
                .0
                .contains(&[28, 28, 28, 255]),
            "nested clip blend missing at scale {scale}"
        );
        assert!(
            pixmap
                .data()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| { pixel[3] == 255 && (29..32).contains(&pixel[0]) }),
            "fractional opaque clip coverage missing at scale {scale}"
        );
    }
    Ok(())
}

#[test]
fn authored_nested_clip_stays_on_existing_resvg_path_at_each_dpr() -> Result<(), String> {
    for (scale, width, height) in [(1.0, 40, 40), (2.0, 80, 80)] {
        let actual = render_svg(
            NESTED_CLIP_SVG,
            width,
            height,
            tiny_skia::Transform::from_scale(scale, scale),
        )?;
        let expected = render_existing_svg(
            NESTED_CLIP_SVG,
            width,
            height,
            tiny_skia::Transform::from_scale(scale, scale),
        )?;
        assert_eq!(actual.data(), expected.data());
    }
    Ok(())
}
