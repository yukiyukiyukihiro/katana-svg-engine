use super::*;

pub(super) fn fixture(
    first_anchor: &str,
    second_anchor: &str,
    row_position: &str,
    inner_attributes: &str,
    second_text: &str,
) -> Result<Tree, String> {
    let content = format!(
        "<tspan x='216' y='20' text-anchor='{first_anchor}'><tspan>[Component:</tspan><tspan> MVC</tspan><tspan> REST</tspan></tspan><tspan {row_position} text-anchor='{second_anchor}'><tspan {inner_attributes}>{second_text}</tspan></tspan>"
    );
    tree(&content, "xml:space='preserve'")
}

pub(super) fn assert_fixture(text: &Text, prepared: &[PreparedSpan]) {
    assert_eq!(text.chunks().len(), ROW_COUNT);
    assert_eq!(text.chunks()[0].spans().len(), FIRST_ROW_RUNS);
    assert_eq!(text.chunks()[1].spans().len(), 1);
    assert_eq!(text.layouted().len(), SPAN_COUNT);
    assert_eq!(prepared.len(), RUN_COUNT);
    assert_ne!(prepared[0].font, prepared[FIRST_ROW_RUNS].font);
    for (span, expected) in prepared.iter().zip(RUN_TEXT) {
        let actual = span
            .glyphs
            .iter()
            .map(|glyph| glyph.text.as_str())
            .collect::<String>();
        assert_eq!(actual, expected);
        assert_eq!(span.glyph_ids.len(), expected.chars().count());
    }
}

pub(super) fn assert_row(
    tree: &Tree,
    text: &Text,
    prepared: &[PreparedSpan],
    layouts: &[RunLayout],
    row: usize,
) -> Result<(), String> {
    let source = &text.chunks()[row];
    let css_scale = anchor::uniform_css_scale(text.abs_transform()).ok_or("scale missing")?;
    let metrics = row_metrics(tree, source, prepared, layouts)?;
    let width = metrics
        .iter()
        .flatten()
        .map(|(advance, _)| f64::from(*advance))
        .sum();
    let factor = match source.anchor() {
        resvg::usvg::TextAnchor::Start => 0.0,
        resvg::usvg::TextAnchor::Middle => anchor::MIDDLE_ANCHOR_FACTOR,
        resvg::usvg::TextAnchor::End => -1.0,
    };
    let origin = source.x().unwrap_or(0.0) * css_scale;
    let shift = (chunk::ceil_layout_unit(width) * factor) as f32;
    assert_positions(prepared, layouts, &metrics, origin, shift)
}

fn row_metrics(
    tree: &Tree,
    chunk: &resvg::usvg::TextChunk,
    prepared: &[PreparedSpan],
    layouts: &[RunLayout],
) -> Result<Vec<CharacterMetrics>, String> {
    let font = chunk.spans().first().ok_or("missing source span")?.font();
    prepared
        .iter()
        .zip(layouts)
        .map(|(span, layout)| {
            let content = span
                .glyphs
                .iter()
                .map(|glyph| glyph.text.as_str())
                .collect::<String>();
            let shape = FontShape::new(layout.paint_css_size, font.weight(), false);
            shape_run_character_metrics_with_trim(tree.fontdb(), span.font, &content, shape, None)
                .ok_or_else(|| format!("metrics missing for {content}"))
        })
        .collect()
}

fn assert_positions(
    prepared: &[PreparedSpan],
    layouts: &[RunLayout],
    metrics: &[CharacterMetrics],
    origin: f32,
    shift: f32,
) -> Result<(), String> {
    let mut cursor = 0.0_f64;
    for ((span, layout), metrics) in prepared.iter().zip(layouts).zip(metrics) {
        assert_eq!(layout.css_positions.len(), span.glyphs.len());
        assert_eq!(metrics.len(), span.glyphs.len());
        for ((glyph, point), (advance, offset)) in
            span.glyphs.iter().zip(&layout.css_positions).zip(metrics)
        {
            let x = expected_x(cursor, *offset, origin, shift)?;
            assert_eq!(point.x, x);
            assert_eq!(
                point.y,
                (glyph.transform().ty + span.baseline_shift) * layout.css_scale
            );
            cursor += f64::from(*advance);
        }
    }
    Ok(())
}

fn expected_x(cursor: f64, offset: f32, origin: f32, shift: f32) -> Result<f32, String> {
    let value = (cursor + f64::from(offset)) as f32;
    let snapped = anchor::trunc_layout_unit(value).ok_or("cursor out of range")?;
    let float = std::env::var("KRR_HTML_FEATURE_FLOAT_FALLBACK_ADVANCES").as_deref() == Ok("1");
    Ok(origin + if float { value } else { snapped } + shift)
}
