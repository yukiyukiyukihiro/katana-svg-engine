use super::*;

#[test]
fn nested_multi_span_rows_use_paint_size_for_each_relative_advance() -> Result<(), String> {
    let fixture = font_fixture("nested-rows")?;
    let tree = nested_rows_tree(&fixture, "", "")?;
    let text = fixture_text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("nested rows were not prepared".into());
    };
    assert!(
        spans.iter().all(|span| span.chunk_alignment.is_some()),
        "{}",
        super::super::super::chunk::row_diagnostic(text, &spans)
    );
    assert!(text.chunks().len() > 1);
    assert!(text.chunks().iter().any(|chunk| chunk.spans().len() > 1));
    assert!(spans.len() > text.chunks().len());
    let css_scale =
        anchor::uniform_css_scale(text.abs_transform()).ok_or("nested row CSS scale missing")?;
    let mut checked = 0;
    for span in &spans {
        checked += usize::from(assert_relative_advance(span, css_scale)?);
    }
    assert!(checked > 1, "multiple nonempty source runs must be checked");
    Ok(())
}

fn assert_relative_advance(span: &PreparedSpan, css_scale: f32) -> Result<bool, String> {
    let (Some(first), Some(last)) = (span.glyphs.first(), span.glyphs.last()) else {
        return Ok(false);
    };
    let source_advance = last.transform().tx - first.transform().tx;
    if source_advance == 0.0 {
        return Ok(false);
    }
    let paint_size = anchor::paint_size(span.font_size, css_scale, css_scale)
        .ok_or("nested row paint size missing")?;
    assert!(paint_size < span.font_size * css_scale);
    let expected = source_advance * paint_size / span.font_size;
    let first_paint = paint::normalized_transform(span, first, css_scale);
    let last_paint = paint::normalized_transform(span, last, css_scale);
    assert_close(
        f64::from(last_paint.tx - first_paint.tx),
        f64::from(expected),
    );
    Ok(true)
}

#[test]
fn nested_rows_with_letter_spacing_do_not_enter_alignment() -> Result<(), String> {
    let fixture = font_fixture("nested-rows-exclusion")?;
    let tree = nested_rows_tree(&fixture, "letter-spacing='1'", "")?;
    let text = fixture_text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    if let Prepared::Ready(spans) = rasterizer.prepare(text)? {
        assert!(!spans.is_empty());
        assert!(
            spans
                .iter()
                .all(|span| span.x_alignment.is_none() && span.chunk_alignment.is_none())
        );
    }
    Ok(())
}
#[test]
fn nested_rows_keep_center_and_span_boundaries_from_span_metrics() -> Result<(), String> {
    let fixture = font_fixture("nested-row-centers")?;
    let tree = nested_rows_tree(&fixture, "", "")?;
    let text = fixture_text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("nested row centers were not prepared".into());
    };
    assert_row_metrics(&tree, text, &spans)
}

#[test]
fn adjacent_span_boundary_keeps_kerning_within_each_span() -> Result<(), String> {
    let fixture = font_fixture("nested-span-kerning")?;
    let tree = nested_rows_tree(&fixture, "", "")?;
    let text = fixture_text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("kerning fixture was not prepared".into());
    };
    assert_boundary_kerning(&tree, text, &spans)?;
    assert_row_metrics(&tree, text, &spans)
}
