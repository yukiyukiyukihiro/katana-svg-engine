use super::*;

#[test]
fn multiple_horizontal_chunks_quantize_each_run_without_changing_glyph_offsets()
-> Result<(), String> {
    let fixture = font_fixture("origins")?;
    let tree = fixture_tree(&fixture, "")?;
    let text = fixture_text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("multiple-chunk fixture was not prepared".into());
    };
    assert_source_runs(text, &spans);
    for span in &spans {
        let alignment = span.x_alignment.ok_or("run XAlignment is missing")?;
        assert!(alignment.layout.is_none());
        assert_eq!(alignment.origin_snap_css_scale, Some(1.0));
    }
    assert_painted_runs(&rasterizer, &spans)
}

#[test]
fn multiple_chunk_origin_snap_rejects_non_simple_positioning_and_decoration() -> Result<(), String>
{
    let fixture = font_fixture("exclusions")?;
    for attributes in [
        "rotate='12'",
        "dx='1'",
        "text-decoration='underline'",
        "letter-spacing='1'",
        "writing-mode='tb'",
    ] {
        let tree = fixture_tree(&fixture, attributes)?;
        let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
        if let Prepared::Ready(spans) = rasterizer.prepare(fixture_text(&tree)?)? {
            assert!(
                spans.iter().all(|span| span
                    .x_alignment
                    .is_none_or(|alignment| alignment.origin_snap_css_scale.is_none())),
                "unsupported origin snap was admitted: {attributes}"
            );
        }
    }
    Ok(())
}

#[test]
fn multiple_chunk_origin_snap_rejects_a_chunk_with_an_unresolved_span() -> Result<(), String> {
    let fixture = font_fixture("unresolved-span")?;
    let content = "<tspan x='75.02' y='40.503'>A<tspan font-family='KrrMissingFixtureFont'>B</tspan></tspan>\
                   <tspan x='95.02' y='60.503'>North</tspan>";
    let tree = fixture_tree_with_content(&fixture, "", content)?;
    let text = fixture_text(&tree)?;
    let [first, second] = text.chunks() else {
        return Err("fixture must produce two source chunks".into());
    };
    assert_eq!(first.text(), "AB");
    assert_eq!(first.spans().len(), 2);
    assert_eq!(second.text(), "North");
    assert_eq!(text.layouted().len(), CHUNK_COUNT);
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(mut spans) = rasterizer.prepare(text)? else {
        return Err("remaining spans must be renderable".into());
    };
    assert_eq!(spans.len(), CHUNK_COUNT);
    assert!(!super::super::multi_chunk_alignment::apply(
        text, &mut spans
    ));
    assert!(spans.iter().all(|span| span.x_alignment.is_none()));
    Ok(())
}
