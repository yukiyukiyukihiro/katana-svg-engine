use super::*;

#[test]
fn shadow_bounds_reject_unsupported_and_overflowing_transforms() -> Result<(), String> {
    let bounds = Bounds {
        left: SOURCE_X,
        top: SOURCE_X,
        right: SOURCE_X + SOURCE_SIZE,
        bottom: SOURCE_X + SOURCE_SIZE,
    };
    let identity = FilterTransform::new(Transform::identity()).ok_or("identity rejected")?;
    assert!(map_bounds(bounds, identity).is_ok());
    assert!(FilterTransform::new(Transform::from_rotate(30.0)).is_none());
    let large = FilterTransform::new(Transform::from_scale(f32::MAX, UNIT_SCALE))
        .ok_or("finite scale rejected")?;
    assert_eq!(
        map_bounds(bounds, large).err().as_deref(),
        Some("drop-shadow transformed bounds are non-finite")
    );
    Ok(())
}

#[test]
fn skia_shadow_bounds_reject_empty_and_nonfinite_geometry() -> Result<(), String> {
    use super::super::surface::skia_bounds;
    use skia_safe::Rect;

    let valid = skia_bounds(Rect::from_ltrb(-2.0, -1.0, 3.0, 4.0))?;
    assert_eq!(
        [valid.left, valid.top, valid.right, valid.bottom],
        [-2.0, -1.0, 3.0, 4.0]
    );
    for invalid in [
        Rect::from_ltrb(-2.0, 4.0, 3.0, 4.0),
        Rect::from_ltrb(3.0, -1.0, -2.0, 4.0),
        Rect::from_ltrb(f32::NEG_INFINITY, -1.0, 3.0, 4.0),
    ] {
        assert_eq!(
            skia_bounds(invalid).err().as_deref(),
            Some("drop-shadow filter bounds are invalid")
        );
    }
    Ok(())
}

#[test]
fn bounded_crop_rejects_outside_without_mutating_target() -> Result<(), String> {
    let mut target = Pixmap::new(CROP_TARGET_SIZE, CROP_TARGET_SIZE)
        .ok_or_else(|| "test target allocation".to_owned())?;
    target.fill(color(CROP_FILL));
    let before = target.data().to_vec();
    let crop = bounded_crop(
        Bounds {
            left: CROP_LEFT_OUTSIDE,
            top: ZERO_TRANSLATION,
            right: CROP_EDGE,
            bottom: CROP_EDGE,
        },
        &target.as_mut(),
    );
    assert!(crop.is_none());
    assert_eq!(target.data(), before.as_slice());
    Ok(())
}

#[test]
fn parsed_shadow_supports_fast_bounds_with_blur_and_transparent_color() -> Result<(), String> {
    for (deviation, opacity) in [("0", "1"), ("3", "1"), ("3", "0")] {
        let svg = SRGB_SVG
            .replace(
                "stdDeviation=\"0\"",
                &format!("stdDeviation=\"{deviation}\""),
            )
            .replace(
                "flood-opacity=\"1\"",
                &format!("flood-opacity=\"{opacity}\""),
            );
        let tree = parse_shadow_svg(&svg)?;
        let spec = super::super::geometry::shadow_spec(find_group(&tree)?)?
            .ok_or("authored drop shadow not recognized")?;
        let filter = super::super::surface::make_skia_filter(spec, Transform::identity(), None)?;
        assert!(filter.can_compute_fast_bounds(), "{deviation}, {opacity}");
    }
    Ok(())
}

#[test]
fn parsed_srgb_shadow_renders_source_and_shadow_at_scale() -> Result<(), String> {
    let (target, calls) = render_shadow_fixture(SRGB_SVG, Transform::from_scale(2.0, 2.0))?;
    assert_eq!(calls, 1);
    assert_eq!(
        pixel(&target, SOURCE_SAMPLE_X, SOURCE_SAMPLE_X)?,
        SOURCE_BLUE
    );
    assert_eq!(
        pixel(&target, SHADOW_SAMPLE_X, SOURCE_SAMPLE_X)?,
        SHADOW_RED
    );
    assert_eq!(
        pixel(&target, OUTSIDE_SAMPLE, OUTSIDE_SAMPLE)?,
        BACKGROUND_GRAY
    );
    Ok(())
}

#[test]
fn authored_translation_renders_source_and_shadow_at_transformed_coordinates() -> Result<(), String>
{
    let svg = SRGB_SVG.replace("<g filter=", "<g transform=\"translate(10 5)\" filter=");
    let (target, calls) = render_shadow_fixture(&svg, Transform::from_translate(10.0, 5.0))?;
    assert_eq!(calls, 1);
    assert_eq!(pixel(&target, 35, 25)?, SOURCE_BLUE);
    assert_eq!(pixel(&target, 42, 25)?, SHADOW_RED);
    Ok(())
}
