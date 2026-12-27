use super::super::super::{HtmlGlyphRasterizer, Prepared, PreparedSpan};
use super::super::layout;
use super::{TITLE, assert_run_layout_metrics, text, tree};
use std::collections::HashSet;

#[test]
fn fallback_anchor_rejects_invalid_advances_before_positioning() {
    use super::super::anchors;
    use resvg::usvg::TextAnchor;

    let mut layouts = [];
    for advance in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(anchors::apply(TextAnchor::Middle, advance, &mut layouts).is_none());
    }
    assert_eq!(
        anchors::apply(TextAnchor::Middle, 12.0, &mut layouts),
        Some(())
    );
}

#[cfg(target_os = "macos")]
#[test]
fn single_source_span_fallback_runs_use_each_face_and_quantized_metrics() -> Result<(), String> {
    let tree = tree(TITLE, "")?;
    let text = text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(prepared) = rasterizer.prepare(text)? else {
        return Err("mixed fallback title was not prepared".to_owned());
    };
    assert_fallback_title_preconditions(text, &prepared);
    let layouts =
        layout(tree.fontdb(), text, &prepared)?.ok_or("fallback run layout was rejected")?;
    assert_eq!(layouts.len(), prepared.len());
    assert_run_layout_metrics(tree.fontdb(), text, &prepared, &layouts)?;
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn mixed_fallback_runs_preserve_start_middle_and_end_anchor_positions() -> Result<(), String> {
    let start_only =
        std::env::var("KRR_HTML_FEATURE_START_ONLY_FALLBACK_RUNS").as_deref() == Ok("1");
    let mut start_case = None;
    let mut middle_case = None;
    for anchor in ["start", "middle", "end"] {
        let (faces, positions, advance) = anchor_layout_snapshot(anchor)?;
        if anchor == "start" {
            start_case = Some((faces, positions, advance.ok_or("start metrics missing")?));
            continue;
        }
        let (start_faces, start_positions, advance) =
            start_case.as_ref().ok_or("start anchor case is missing")?;
        assert_eq!(&faces, start_faces);
        if start_only {
            assert!(positions.is_empty(), "{anchor} anchor should stay disabled");
            continue;
        }
        assert_eq!(start_positions.len(), faces.len());
        if anchor == "middle" {
            assert_middle_absolute(&positions, *advance)?;
            middle_case = Some(positions);
        } else {
            assert_end_positions(&positions, &middle_case, *advance)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn assert_end_positions(
    positions: &[Vec<tiny_skia::Point>],
    middle: &Option<Vec<Vec<tiny_skia::Point>>>,
    advance: f64,
) -> Result<(), String> {
    let middle = middle.as_deref().ok_or("middle anchor case is missing")?;
    let shift = (super::super::super::chunk::ceil_layout_unit(advance)
        * super::super::super::anchor::MIDDLE_ANCHOR_FACTOR) as f32;
    assert_anchored_positions("end", positions, middle, shift);
    Ok(())
}

#[cfg(target_os = "macos")]
fn assert_middle_absolute(positions: &[Vec<tiny_skia::Point>], advance: f64) -> Result<(), String> {
    let tree = tree(TITLE, "text-anchor='middle'")?;
    let text = text(&tree)?;
    let spans = prepare_anchor_title(tree.fontdb(), text)?;
    let span = spans.first().ok_or("middle span missing")?;
    let glyph = span.glyphs.first().ok_or("middle glyph missing")?;
    let scale = super::super::super::anchor::uniform_css_scale(text.abs_transform())
        .ok_or("middle scale missing")?;
    let chunk = text.chunks().first().ok_or("middle chunk missing")?;
    assert_eq!(chunk.x(), Some(216.0));
    let shift = (super::super::super::chunk::ceil_layout_unit(advance)
        * super::super::super::anchor::MIDDLE_ANCHOR_FACTOR) as f32;
    let first = positions
        .first()
        .and_then(|run| run.first())
        .ok_or("middle position missing")?;
    assert_eq!(first.x, 216.0 * scale + shift);
    assert_eq!(
        first.y,
        (glyph.transform().ty + span.baseline_shift) * scale
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_glyph_fallback_anchor_layout.rs"]
mod anchor_layout;
#[cfg(target_os = "macos")]
use anchor_layout::{
    anchor_layout_snapshot, assert_anchored_positions, assert_fallback_title_preconditions,
    prepare_anchor_title,
};
