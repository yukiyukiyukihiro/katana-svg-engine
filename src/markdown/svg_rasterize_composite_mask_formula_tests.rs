use super::*;

#[test]
fn identical_sources_preserve_every_mask_coverage() -> Result<(), String> {
    let crop = full_canvas_crop()?;
    for color in [FRACTIONAL_BACKDROP, PARTIAL_SOURCE] {
        let source = solid_pixmap(color)?;
        for coverage in 0..=MASK_MAX {
            let mut actual = source.clone();
            composite_crop_with_mask(&mut actual.as_mut(), crop, &source, &mask_for(coverage)?)?;
            assert_pixel(&actual, color, coverage)?;
        }
    }
    Ok(())
}

#[test]
fn distinct_premultiplied_source_matches_single_round_formula() -> Result<(), String> {
    let crop = full_canvas_crop()?;
    let source = solid_pixmap(OPAQUE_SOURCE)?;
    let backdrop = solid_pixmap(OPAQUE_BACKDROP)?;
    for coverage in 0..=MASK_MAX {
        let mut actual = backdrop.clone();
        composite_crop_with_mask(&mut actual.as_mut(), crop, &source, &mask_for(coverage)?)?;
        let expected = expected_pixel(OPAQUE_BACKDROP, OPAQUE_SOURCE, coverage);
        assert_pixel(&actual, expected, coverage)?;
    }
    Ok(())
}

#[test]
fn transparent_premultiplied_source_matches_formula_at_all_coverages() -> Result<(), String> {
    let crop = full_canvas_crop()?;
    let source = solid_pixmap(PARTIAL_SOURCE)?;
    let backdrop = solid_pixmap(PARTIAL_BACKDROP)?;
    for coverage in 0..=MASK_MAX {
        let mut actual = backdrop.clone();
        composite_crop_with_mask(&mut actual.as_mut(), crop, &source, &mask_for(coverage)?)?;
        let expected = expected_pixel(PARTIAL_BACKDROP, PARTIAL_SOURCE, coverage);
        assert_pixel(&actual, expected, coverage)?;
    }
    Ok(())
}

#[test]
fn mismatched_dimensions_are_rejected_without_pixel_changes() -> Result<(), String> {
    let mut backdrop = solid_pixmap(OPAQUE_BACKDROP)?;
    let before = backdrop.data().to_vec();
    let short = tiny_skia::Pixmap::new(WIDTH - 1, HEIGHT).ok_or("failed short pixmap")?;
    let mask = mask_for(MIDPOINT)?;
    if composite_crop_with_mask(&mut backdrop.as_mut(), full_canvas_crop()?, &short, &mask).is_ok()
    {
        return Err("mismatched dimensions unexpectedly accepted".to_string());
    }
    if backdrop.data() != before {
        return Err("dimension error changed backdrop".to_string());
    }
    Ok(())
}
