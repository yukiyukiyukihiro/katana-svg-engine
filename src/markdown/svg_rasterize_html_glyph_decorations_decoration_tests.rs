use super::*;

#[test]
fn solid_stroke_and_underline_are_both_drawn_with_fill() -> Result<(), String> {
    let plain = render("", Transform::identity())?;
    let stroke = render(STROKE, Transform::identity())?;
    let underline = render(UNDERLINE, Transform::identity())?;
    let both = render(&format!("{STROKE} {UNDERLINE}"), Transform::identity())?;
    assert_ne!(plain.data(), stroke.data());
    assert_ne!(plain.data(), underline.data());
    assert_ne!(both.data(), stroke.data());
    assert_ne!(both.data(), underline.data());
    let middle = render(
        &format!("{STROKE} {UNDERLINE} text-anchor='middle'"),
        Transform::identity(),
    )?;
    assert_ne!(both.data(), middle.data());
    Ok(())
}

#[test]
fn stroke_extents_survive_crop_and_translate_with_text() -> Result<(), String> {
    let plain = render("", Transform::identity())?;
    let stroke = render(STROKE, Transform::identity())?;
    let moved = render(STROKE, Transform::from_translate(TRANSLATION_X, 0.0))?;
    let plain_bounds = alpha_bounds(&plain).ok_or("plain glyph bounds missing")?;
    let bounds = alpha_bounds(&stroke).ok_or("stroke bounds missing")?;
    let moved_bounds = alpha_bounds(&moved).ok_or("translated stroke bounds missing")?;
    assert!(bounds.0 < plain_bounds.0 && bounds.1 > plain_bounds.1);
    assert_eq!(
        moved_bounds,
        (
            bounds.0 + TRANSLATION_X as u32,
            bounds.1 + TRANSLATION_X as u32
        )
    );
    Ok(())
}

fn alpha_bounds(pixmap: &Pixmap) -> Option<(u32, u32)> {
    let mut min = WIDTH;
    let mut max = 0;
    for (index, pixel) in pixmap
        .data()
        .as_chunks::<RGBA_CHANNELS>()
        .0
        .iter()
        .enumerate()
    {
        if pixel[ALPHA_CHANNEL] != 0 {
            let x = index as u32 % pixmap.width();
            min = min.min(x);
            max = max.max(x);
        }
    }
    (min <= max).then_some((min, max))
}

#[test]
fn unsupported_effects_leave_existing_pixels_unchanged() -> Result<(), String> {
    for (style, content) in [
        ("stroke='url(#grad)'", CONTENT),
        ("stroke='#ccc' stroke-dasharray='2 2'", CONTENT),
        ("stroke='#ccc'", "<tspan>Li</tspan><tspan>nks</tspan>"),
    ] {
        assert_rejected(style, content)?;
    }
    Ok(())
}

#[test]
fn underline_with_multiple_layout_spans_is_rejected_without_painting() -> Result<(), String> {
    let content = "<tspan font-size='20'>Li</tspan><tspan font-size='28'>nks</tspan>";
    let (tree, _fixture) = fixture(UNDERLINE, content)?;
    let text = text(&tree)?;
    assert_eq!(text.layouted().len(), 2);
    assert!(
        text.layouted()
            .iter()
            .any(super::super::decorations::has_effects)
    );
    assert_tree_rejected(&tree)
}

#[test]
fn decorated_nonzero_baseline_is_rejected_without_painting() -> Result<(), String> {
    let style = "text-decoration='underline' dominant-baseline='central'";
    let (tree, _fixture) = fixture(style, CONTENT)?;
    let text = text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    assert_nonzero_effect_span_prepares(&rasterizer, text)?;
    assert!(matches!(
        rasterizer.prepare(text)?,
        super::super::Prepared::Unsupported
    ));
    assert_tree_rejected(&tree)
}

fn assert_nonzero_effect_span_prepares(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    text: &resvg::usvg::Text,
) -> Result<(), String> {
    let [span] = text.layouted() else {
        return Err("baseline guard requires one layout span".to_owned());
    };
    if !super::super::decorations::has_effects(span) || span.positioned_glyphs.is_empty() {
        return Err("baseline guard requires an effected glyph span".to_owned());
    }
    let policy = super::super::baseline::resolved_policy(rasterizer, text)?
        .ok_or("central baseline policy missing")?;
    let mut prepared = Vec::new();
    if !rasterizer.prepare_span(span, Some(policy), &mut prepared)? {
        return Err("baseline guard span was rejected before preparation".to_owned());
    }
    if prepared.len() != 1 || prepared[0].baseline_shift == 0.0 {
        return Err("baseline guard requires one shifted prepared span".to_owned());
    }
    Ok(())
}
