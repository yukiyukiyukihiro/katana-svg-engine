use super::test_support::{
    audit_svg, root_tree, svg_with_many_text_spans, svg_with_repeated_glyph_text,
};
use crate::markdown::svg_rasterize::SvgRasterizeOps;
use crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES;
use resvg::usvg::fontdb::{Database, Source};
use std::sync::Arc;

#[path = "svg_rasterize_html_font_lazy_final_glyph_validation_tests.rs"]
mod validation_tests;

#[test]
fn actual_raster_route_retains_each_top_and_embedded_svg_tree() -> Result<(), String> {
    let (first, second) = svg_inputs();
    let (renders, audit) = SvgRasterizeOps::with_actual_font_source_audit(|| {
        SvgRasterizeOps::rasterize_html_svg(&first, 1.0)?;
        SvgRasterizeOps::rasterize_html_svg(&second, 1.0)
    })
    .map_err(|error| error.to_string())?;
    renders.map_err(|error| error.to_string())?;
    assert_svg_tree_rows(&audit, &first, &second)?;
    assert_eq!(audit["finalGlyphDropped"], 0);
    Ok(())
}

#[test]
fn actual_raster_route_bounds_glyph_layout_sidecar() -> Result<(), String> {
    const EXTRA_GLYPHS: usize = 32;
    let text = "A".repeat(super::MAX_FINAL_GLYPH_RECORDS / 2 + EXTRA_GLYPHS);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="4096" height="32"><text x="1" y="20" font-family="Arial" font-size="16"><tspan>{text}</tspan><tspan x="2048">{text}</tspan></text></svg>"#
    );
    let (renders, audit) = SvgRasterizeOps::with_actual_font_source_audit(|| {
        SvgRasterizeOps::rasterize_html_svg(&svg, 1.0)
    })
    .map_err(|error| error.to_string())?;
    renders.map_err(|error| error.to_string())?;
    let trees = audit["finalGlyphTrees"]
        .as_array()
        .ok_or("glyph tree evidence is absent")?;
    let tree = trees
        .iter()
        .find(|tree| tree["treePath"] == "root")
        .ok_or("root glyph tree evidence is absent")?;
    assert_glyph_cap(tree)?;
    assert_eq!(audit["finalGlyphDropped"], 0);
    Ok(())
}

#[test]
fn actual_raster_route_bounds_layout_text_spans() -> Result<(), String> {
    let svg = svg_with_many_text_spans();
    let audit = audit_svg(&svg)?;
    let tree = root_tree(&audit)?;
    assert_eq!(
        tree["textSpans"].as_array().map(Vec::len),
        Some(super::MAX_FINAL_GLYPH_RECORDS)
    );
    /* 要求spanとlayout spanは別記録なので、上限超過した各1件を数える。 */
    assert_eq!(audit["finalGlyphDropped"], 2);
    Ok(())
}

#[test]
fn repeated_glyph_text_keeps_ambiguous_source_span_attribution() -> Result<(), String> {
    let svg = svg_with_repeated_glyph_text();
    let audit = audit_svg(&svg)?;
    let tree = root_tree(&audit)?;
    let spans = tree["textSpans"]
        .as_array()
        .ok_or("text span evidence is absent")?;
    assert_eq!(spans.len(), 2);
    for span in spans {
        assert_eq!(span["requestAssociation"], "ambiguous_text_match");
        assert!(span["requested"].is_null());
        assert_eq!(span["requestCandidateIndices"], serde_json::json!([0, 1]));
    }
    Ok(())
}

#[test]
fn invalid_svg_dimensions_fail_glyph_audit_and_allow_next_render() -> Result<(), String> {
    let invalid = r#"<svg xmlns="http://www.w3.org/2000/svg" width="0" height="24"><text x="1" y="20">A</text></svg>"#;
    let expected = format!("Failed to parse SVG: {}", resvg::usvg::Error::InvalidSize);
    let error = audit_svg(invalid)
        .err()
        .ok_or("zero-width SVG unexpectedly produced glyph evidence")?;
    assert_eq!(error, expected);
    let audit = audit_svg(&svg_with_repeated_glyph_text())?;
    assert_eq!(
        root_tree(&audit)?["textSpans"].as_array().map(Vec::len),
        Some(2)
    );
    Ok(())
}

fn assert_glyph_cap(tree: &serde_json::Value) -> Result<(), String> {
    let spans = tree["textSpans"]
        .as_array()
        .ok_or("text span evidence is absent")?
        .as_slice();
    let recorded = spans
        .iter()
        .map(|span| span["glyphLayout"].as_array().map_or(0, Vec::len))
        .sum::<usize>();
    let total = spans
        .iter()
        .map(|span| {
            span["glyphCount"]
                .as_u64()
                .ok_or("glyph count evidence is absent")
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|count| count as usize)
        .sum::<usize>();
    assert_eq!(tree["glyphLayoutErrors"], serde_json::json!([]));
    assert!(total > super::MAX_FINAL_GLYPH_RECORDS);
    assert_eq!(recorded, super::MAX_FINAL_GLYPH_RECORDS);
    assert_eq!(tree["glyphLayoutDropped"], total - recorded);
    Ok(())
}

#[test]
fn glyph_layout_rejects_non_finite_values() -> Result<(), String> {
    let finite = [0.0; super::output::TRANSFORM_COMPONENTS];
    let mut invalid = Vec::new();
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut transform = finite;
        transform[0] = value;
        invalid.push(("transform", 16.0, transform, finite));
        let mut outline = finite;
        outline[0] = value;
        invalid.push(("outlineTransform", 16.0, finite, outline));
        invalid.push(("fontSize", value, finite, finite));
    }
    for (field, font_size, transform, outline_transform) in invalid {
        match super::output::ensure_finite_layout(7, font_size, transform, outline_transform) {
            Ok(()) => return Err(format!("{field} was accepted")),
            Err(error) => assert!(error.contains("non-finite glyph layout")),
        }
    }
    Ok(())
}

#[path = "svg_rasterize_html_font_lazy_final_glyph_face_limits_tests.rs"]
mod face_limits_tests;
use face_limits_tests::{assert_svg_tree_rows, svg_inputs};
