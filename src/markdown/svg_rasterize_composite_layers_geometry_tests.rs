use super::*;

#[test]
fn invalid_layer_dimensions_are_rejected_before_painting() {
    let mut called = false;
    let result = super::super::render_layer((0, SIZE), "invalid SVG layer dimensions", &mut |_| {
        called = true;
        Ok(())
    });
    assert_eq!(
        result.err().as_deref(),
        Some("invalid SVG layer dimensions")
    );
    assert!(!called);
}

#[test]
fn nested_authored_clip_masks_intersect_in_the_real_render_path() -> Result<(), String> {
    let tree = parse(NESTED_CLIP)?;
    let group = layer(&tree)?;
    let mut pixmap = canvas()?;
    super::super::render_clipped_group(
        group,
        Transform::identity(),
        &mut pixmap.as_mut(),
        &AuthoredClipInfo::default(),
        None,
    )?;
    assert_eq!(pixmap.pixel(6, 6).map(|pixel| pixel.alpha()), Some(255));
    for (x, y) in [(2, 2), (20, 20)] {
        assert_eq!(pixmap.pixel(x, y).map(|pixel| pixel.alpha()), Some(0));
    }
    Ok(())
}

#[test]
fn clipped_group_rejects_empty_transforms_and_off_canvas_layers() -> Result<(), String> {
    let tree = parse(NESTED_CLIP)?;
    let mut pixmap = canvas()?;
    for transform in [
        Transform::from_scale(0.0, 0.0),
        Transform::from_translate(1024.0, 1024.0),
    ] {
        assert!(super::super::crop_context(layer(&tree)?, transform, &pixmap.as_mut())?.is_none());
        super::super::render_clipped_group(
            layer(&tree)?,
            transform,
            &mut pixmap.as_mut(),
            &AuthoredClipInfo::default(),
            None,
        )?;
    }
    assert!(pixmap.data().iter().all(|byte| *byte == 0));
    Ok(())
}

#[test]
fn clipped_group_rejects_tile_origin_overflow_without_painting() -> Result<(), String> {
    let tree = parse(NESTED_CLIP)?;
    let group = layer(&tree)?;
    let clip = group.clip_path().ok_or("nested clip fixture is missing")?;
    let transform = Transform::from_translate(8.0, 9.0);
    let mut pixmap = canvas()?;
    let before = pixmap.data().to_vec();
    for origin in [(i32::MAX, 0), (0, i32::MAX)] {
        let result = super::super::render_group_with_viewport_clip(
            group,
            (Some(clip), transform),
            &mut pixmap.as_mut(),
            &AuthoredClipInfo::default(),
            None,
            Some(super::super::super::TileContext {
                origin,
                frame: (SIZE as i32, SIZE),
                scratch: &std::cell::RefCell::default(),
            }),
        );
        assert_eq!(result.err().as_deref(), Some("SVG crop origin overflow"));
        assert_eq!(pixmap.data(), before);
    }
    Ok(())
}

#[test]
fn clip_layer_integer_boundaries_fail_before_allocation() -> Result<(), String> {
    /* WHY: i32端でもf32の矩形幅を保ち、整数paddingのoverflowをallocation前に検証する。 */
    let oversized = u32::MAX as f32 / 4096.0;
    assert_invalid_clip_bounds_cases(&[
        (
            Transform::from_translate(i32::MIN as f32, 0.0),
            "x coordinate overflow",
        ),
        (
            Transform::from_translate(0.0, i32::MIN as f32),
            "y coordinate overflow",
        ),
        (Transform::from_scale(oversized, 1.0), "width overflow"),
        (Transform::from_scale(1.0, oversized), "height overflow"),
    ])
}
