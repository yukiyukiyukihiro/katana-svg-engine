use super::super::super::{PreparedSpan, anchor, chunk};
use super::super::{RunLayout, layout};
use super::{prepare, text, tree};
use crate::markdown::svg_rasterize::text_shaping::{
    FontShape, shape_run_character_metrics_with_trim,
};
use resvg::usvg::{Text, Tree};

const ROW_COUNT: usize = 2;
const SPAN_COUNT: usize = 4;
const RUN_COUNT: usize = 5;
const FIRST_ROW_RUNS: usize = 3;
const RUN_TEXT: [&str; RUN_COUNT] = ["[Component:", " MVC", " REST", "コントローラー", "]"];
type CharacterMetrics = Vec<(f32, f32)>;

#[test]
fn multiple_chunks_keep_independent_origins_anchors_and_source_shaping() -> Result<(), String> {
    for row_position in ["x='173' y='42'", "x='0' dy='22'"] {
        for (first_anchor, second_anchor) in [("start", "start"), ("middle", "end")] {
            assert_multi_chunk_layout(first_anchor, second_anchor, row_position)?;
        }
    }
    Ok(())
}

fn assert_multi_chunk_layout(
    first_anchor: &str,
    second_anchor: &str,
    row_position: &str,
) -> Result<(), String> {
    let tree = fixture(
        first_anchor,
        second_anchor,
        row_position,
        "",
        "コントローラー]",
    )?;
    let text = text(&tree)?;
    let prepared = prepare(&tree, text)?;
    assert_fixture(text, &prepared);
    if row_position.contains("dy=") {
        let offset = text.chunks()[0].text().chars().count();
        assert_ne!(text.dy()[offset], 0.0);
    }
    let layouts = layout(tree.fontdb(), text, &prepared)?;
    if std::env::var("KRR_HTML_FEATURE_START_ONLY_FALLBACK_RUNS").as_deref() == Ok("1")
        && first_anchor != "start"
    {
        assert!(layouts.is_none());
        return Ok(());
    }
    let layouts = layouts.ok_or("multi-chunk layout was rejected")?;
    assert_eq!(layouts.len(), RUN_COUNT);
    assert_both_rows(&tree, text, &prepared, &layouts)
}

fn assert_both_rows(
    tree: &Tree,
    text: &Text,
    prepared: &[PreparedSpan],
    layouts: &[RunLayout],
) -> Result<(), String> {
    assert_row(
        tree,
        text,
        &prepared[..FIRST_ROW_RUNS],
        &layouts[..FIRST_ROW_RUNS],
        0,
    )?;
    assert_row(
        tree,
        text,
        &prepared[FIRST_ROW_RUNS..],
        &layouts[FIRST_ROW_RUNS..],
        1,
    )
}

#[test]
fn multiple_chunks_without_fallback_do_not_use_fallback_layout() -> Result<(), String> {
    let tree = fixture("start", "start", "x='173' y='42'", "", "controller]")?;
    let text = text(&tree)?;
    let prepared = prepare(&tree, text)?;
    assert_eq!(text.chunks().len(), ROW_COUNT);
    let first = prepared.first().ok_or("no prepared run")?.font;
    assert!(prepared.iter().all(|span| span.font == first));
    assert!(layout(tree.fontdb(), text, &prepared)?.is_none());
    Ok(())
}

#[test]
fn later_chunk_without_x_is_rejected_even_with_font_fallback() -> Result<(), String> {
    let tree = tree("<tspan>AB</tspan><tspan y='40'>A日本</tspan>", "")?;
    let text = text(&tree)?;
    let prepared = prepare(&tree, text)?;
    assert_eq!(text.chunks().len(), ROW_COUNT);
    assert!(text.chunks()[0].x().is_some());
    assert!(text.chunks()[1].x().is_none());
    assert_eq!(text.chunks()[1].text(), "A日本");
    assert_eq!(text.layouted().len(), ROW_COUNT);
    let glyphs = &text.layouted()[1].positioned_glyphs;
    let first = glyphs.first().ok_or("later chunk has no glyphs")?;
    assert!(glyphs.iter().any(|glyph| glyph.font != first.font));
    assert!(layout(tree.fontdb(), text, &prepared)?.is_none());
    Ok(())
}

#[test]
fn nonzero_dy_inside_row_is_rejected() -> Result<(), String> {
    let tree = fixture(
        "start",
        "start",
        "x='0' dy='22'",
        "dy='0 1'",
        "コントローラー]",
    )?;
    let text = text(&tree)?;
    let prepared = prepare(&tree, text)?;
    let offset = text.chunks()[0].text().chars().count();
    assert_ne!(text.dy()[offset + 1], 0.0);
    assert!(layout(tree.fontdb(), text, &prepared)?.is_none());
    Ok(())
}

#[path = "svg_rasterize_html_glyph_fallback_row_fixture.rs"]
mod row_fixture;
use row_fixture::{assert_fixture, assert_row, fixture};
