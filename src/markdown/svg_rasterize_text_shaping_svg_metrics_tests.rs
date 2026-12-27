use super::layout_ascent::{chromium_legacy_ascent_adjustment, is_legacy_blink_family_name};
use super::{
    include_layout_ascent, translate_ink_bounds, union_ink_bounds, validated_svg_run_metrics,
};
use crate::markdown::svg_rasterize::text_shaping::SvgTextRunMetrics;
use crate::markdown::svg_rasterize::text_shaping::{
    html_font_db_for_measured_text, matching_font_face,
};

#[cfg(not(target_os = "macos"))]
use super::svg_dom_layout_ascent;

#[path = "svg_rasterize_text_shaping_svg_metrics_fallback_tests.rs"]
mod fallback_tests;

#[test]
fn shaped_svg_text_distinguishes_empty_zero_size_and_measurable_runs() -> Result<(), &'static str> {
    for (text, size) in [("", 16.0), ("A", 0.0)] {
        let metrics = super::shaped_svg_text_metrics(text, "Noto Sans", size, 400, false)
            .ok_or("empty or zero-size text must have valid metrics")?;
        assert_eq!(metrics.advance, 0.0);
        assert_eq!(metrics.ink_bounds, None);
    }
    assert!(super::shaped_svg_text_metrics("A\0", "Noto Sans", 16.0, 400, false).is_none());
    assert!(super::shaped_svg_text_metrics("A", "Noto Sans", f32::MAX, 400, false).is_none());
    let measured = super::shaped_svg_text_metrics("A", "Noto Sans", 16.0, 400, false)
        .ok_or("bundled font should give real SVG metrics")?;
    assert!(measured.advance > 0.0);
    assert!(measured.ink_bounds.is_some());
    assert_eq!(super::union_ink_bounds(None, None), None);
    Ok(())
}

#[test]
fn measured_svg_runs_keep_the_largest_available_layout_ascent() {
    let mut ascent = None;
    super::include_layout_ascent(&mut ascent, Some(12.0));
    super::include_layout_ascent(&mut ascent, Some(10.0));
    assert_eq!(ascent, Some(12.0));

    super::include_layout_ascent(&mut ascent, Some(16.0));
    super::include_layout_ascent(&mut ascent, None);
    assert_eq!(ascent, Some(16.0));
}

#[test]
fn svg_shaping_rejects_unrepresentable_font_sizes() {
    for size in [f32::NAN, -1.0, f32::MAX, 32_768.0, f32::MIN_POSITIVE] {
        assert!(
            super::validated_svg_font_shape(size, 400, false).is_none(),
            "{size}"
        );
    }
    assert!(super::validated_svg_font_shape(16.0, 400, false).is_some());
}

#[test]
fn unused_svg_primary_strut_does_not_open_an_unavailable_face() {
    let database = resvg::usvg::fontdb::Database::new();
    let missing = resvg::usvg::fontdb::ID::dummy();
    let font = super::FontShape::new(16.0, 400, false);
    let mut unmeasured = super::empty_svg_text_metrics(f32::NEG_INFINITY, f32::NEG_INFINITY);
    assert_eq!(
        super::include_svg_primary_strut(&database, missing, font, false, &mut unmeasured),
        Some(())
    );
    assert_eq!(unmeasured.ascent, f32::NEG_INFINITY);

    let mut measured = super::empty_svg_text_metrics(12.0, 4.0);
    assert_eq!(
        super::include_svg_primary_strut(&database, missing, font, true, &mut measured),
        Some(())
    );
    assert_eq!((measured.ascent, measured.descent), (12.0, 4.0));
}

#[path = "svg_rasterize_text_shaping_svg_metrics_family_tests.rs"]
mod family_tests;
