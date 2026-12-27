use super::*;

type AnchorLayoutSnapshot = (
    Vec<resvg::usvg::fontdb::ID>,
    Vec<Vec<tiny_skia::Point>>,
    Option<f64>,
);

pub(super) fn anchor_layout_snapshot(anchor: &str) -> Result<AnchorLayoutSnapshot, String> {
    let tree = tree(TITLE, &format!("text-anchor='{anchor}'"))?;
    let text = text(&tree)?;
    let prepared = prepare_anchor_title(tree.fontdb(), text)?;
    let faces = prepared.iter().map(|span| span.font).collect();
    if std::env::var("KRR_HTML_FEATURE_START_ONLY_FALLBACK_RUNS").as_deref() == Ok("1")
        && anchor != "start"
    {
        assert!(layout(tree.fontdb(), text, &prepared)?.is_none());
        return Ok((faces, Vec::new(), None));
    }
    assert_fallback_title_preconditions(text, &prepared);
    let Some(layouts) = layout(tree.fontdb(), text, &prepared)? else {
        return Ok((faces, Vec::new(), None));
    };
    assert_actual_paint_positions(&prepared, &layouts);
    let advance = start_anchor_advance(anchor, &tree, text, &prepared, &layouts)?;
    let positions = layouts
        .iter()
        .map(|layout| layout.css_positions.clone())
        .collect();
    Ok((faces, positions, advance))
}

fn start_anchor_advance(
    anchor: &str,
    tree: &resvg::usvg::Tree,
    text: &resvg::usvg::Text,
    prepared: &[PreparedSpan],
    layouts: &[super::super::super::RunLayout],
) -> Result<Option<f64>, String> {
    if anchor == "start" {
        Ok(Some(assert_run_layout_metrics(
            tree.fontdb(),
            text,
            prepared,
            layouts,
        )?))
    } else {
        Ok(None)
    }
}

pub(super) fn prepare_anchor_title(
    database: &resvg::usvg::fontdb::Database,
    text: &resvg::usvg::Text,
) -> Result<Vec<PreparedSpan>, String> {
    let rasterizer = HtmlGlyphRasterizer::new(database);
    let Prepared::Ready(prepared) = rasterizer.prepare(text)? else {
        return Err("mixed fallback title was not prepared".to_owned());
    };
    Ok(prepared)
}

pub(super) fn assert_anchored_positions(
    anchor: &str,
    actual: &[Vec<tiny_skia::Point>],
    start: &[Vec<tiny_skia::Point>],
    shift: f32,
) {
    assert_eq!(actual.len(), start.len());
    for (actual_run, start_run) in actual.iter().zip(start) {
        assert_eq!(actual_run.len(), start_run.len());
        for (actual, start) in actual_run.iter().zip(start_run) {
            assert_eq!(actual.x, start.x + shift, "{anchor} anchor x");
            assert_eq!(actual.y, start.y, "{anchor} anchor y");
        }
    }
}

fn assert_actual_paint_positions(
    prepared: &[PreparedSpan],
    layouts: &[super::super::super::RunLayout],
) {
    for (span, layout) in prepared.iter().zip(layouts) {
        assert!(span.fallback_alignment.is_some());
        for (glyph, position) in span.glyphs.iter().zip(&layout.css_positions) {
            let painted = super::super::super::super::paint::normalized_transform(
                span,
                glyph,
                layout.css_scale,
            );
            assert_eq!(painted.tx, position.x);
            assert_eq!(painted.ty, position.y);
        }
    }
}

pub(super) fn assert_fallback_title_preconditions(
    text: &resvg::usvg::Text,
    prepared: &[PreparedSpan],
) {
    assert_eq!(text.chunks().len(), 1);
    assert_eq!(text.chunks()[0].spans().len(), 1);
    assert_eq!(text.layouted().len(), 1);
    let fonts = prepared
        .iter()
        .map(|span| span.font)
        .collect::<HashSet<_>>();
    assert!(
        fonts.len() > 1,
        "title did not resolve to multiple font faces"
    );
    assert!(
        prepared
            .iter()
            .all(|span| span.fallback_alignment.is_some())
    );
}
