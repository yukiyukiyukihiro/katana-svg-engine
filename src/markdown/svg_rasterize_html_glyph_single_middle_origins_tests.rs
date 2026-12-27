use super::*;

#[test]
fn single_middle_origins_match_all_five_observed_chrome_runs() -> Result<(), String> {
    for case in CASES {
        let source = tree(&case, "middle", "")?;
        let spans = prepared(&source)?;
        let [span] = spans.as_slice() else {
            return Err("single middle span count mismatch".to_owned());
        };
        let glyph = span
            .glyphs
            .first()
            .ok_or("single middle glyph is missing")?;
        assert!(span.x_alignment.is_none());
        assert!(span.chunk_alignment.is_some());
        for device_ratio in [1.0, 2.0] {
            let actual = paint::normalized_transform(span, glyph, CSS_SCALE * device_ratio);
            assert_eq!(
                f64::from(actual.tx / device_ratio),
                case.expected_x,
                "{}",
                case.text
            );
        }
    }
    Ok(())
}

#[test]
fn start_end_and_one_glyph_keep_the_previous_alignment_lane() -> Result<(), String> {
    for anchor in ["start", "end"] {
        let source = tree(&CASES[0], anchor, "")?;
        let spans = prepared(&source)?;
        assert!(
            spans
                .iter()
                .all(|span| span.chunk_alignment.is_none() && span.x_alignment.is_some())
        );
    }
    let one = Case {
        text: "A",
        ..CASES[0]
    };
    let source = tree(&one, "middle", "")?;
    let spans = prepared(&source)?;
    assert!(spans.iter().all(|span| {
        span.chunk_alignment.is_none()
            && span
                .x_alignment
                .is_some_and(|alignment| alignment.layout.is_some())
    }));
    Ok(())
}

#[test]
fn shifted_source_anchor_rejects_the_forward_origin_contract() -> Result<(), String> {
    let source = tree(&CASES[0], "middle", "")?;
    let mut spans = prepared(&source)?;
    assert_eq!(spans.len(), 1);
    let span = &mut spans[0];
    span.chunk_alignment = None;
    assert!(super::super::eligibility::single_middle_input(text(&source)?, span).is_some());
    let shifted = Case {
        anchor_x: CASES[0].anchor_x + 1.0,
        ..CASES[0]
    };
    let shifted_source = tree(&shifted, "middle", "")?;
    assert!(super::super::eligibility::single_middle_input(text(&shifted_source)?, span).is_none());
    Ok(())
}

#[test]
fn single_middle_rejects_y_origin_beyond_layout_unit_range() -> Result<(), String> {
    let source = tree(&CASES[0], "middle", "dy='40000000'")?;
    let text = text(&source)?;
    assert_eq!(text.dy().first(), Some(&40_000_000.0));
    let result = HtmlGlyphRasterizer::new(source.fontdb()).prepare(text);
    assert!(matches!(result, Err(error) if error == "chunk Y origin exceeds LayoutUnit"));
    Ok(())
}

#[test]
fn single_middle_rejects_x_origin_beyond_layout_unit_range() -> Result<(), String> {
    let case = Case {
        anchor_x: -40_000_000.0,
        ..CASES[0]
    };
    let source = tree(&case, "middle", "")?;
    let text = text(&source)?;
    assert_eq!(text.chunks()[0].x(), Some(case.anchor_x));
    let result = HtmlGlyphRasterizer::new(source.fontdb()).prepare(text);
    assert!(matches!(result, Err(error) if error == "chunk X origin exceeds LayoutUnit"));
    Ok(())
}

#[test]
fn explicit_offsets_spacing_and_nonstandard_features_remain_ineligible() -> Result<(), String> {
    for attributes in [
        "dx='1'",
        "dy='0 1'",
        "rotate='3'",
        "letter-spacing='1'",
        "word-spacing='1'",
        "textLength='180'",
        "style='font-kerning:none'",
        "font-variation-settings=\"'wght' 600\"",
    ] {
        let source = tree(&CASES[0], "middle", attributes)?;
        if let Prepared::Ready(spans) = prepare_tree(&source)? {
            assert!(
                spans.iter().all(|span| span.chunk_alignment.is_none()),
                "{attributes}"
            );
        }
    }
    Ok(())
}
