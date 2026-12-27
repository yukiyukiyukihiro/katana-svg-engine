use super::*;

#[test]
fn tiny_svg_scale_preserves_anchor_when_css_paint_size_rounds_to_zero() -> Result<(), String> {
    let fixture = font_fixture("tiny-css-anchor-boundary")?;
    let tree = fixture_tree_with_content(&fixture, "x='50' y='20' transform='scale(.0005)'", "A")?;
    let text = fixture_text(&tree)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("tiny text was not prepared".into());
    };
    let [span] = spans.as_slice() else {
        return Err("expected one prepared span".into());
    };
    let [glyph] = span.glyphs.as_slice() else {
        return Err("expected one positioned glyph".into());
    };
    let alignment = span.x_alignment.ok_or("text alignment missing")?;
    let layout = alignment.layout.ok_or("layout anchor missing")?;
    let scale = text.abs_transform().sx;
    assert!(span.font_size * scale > 0.0);
    assert_eq!(
        anchor::paint_size(span.font_size, layout.css_scale, scale),
        None
    );
    let transformed = super::super::super::paint::normalized_transform(span, glyph, scale);
    assert_eq!(transformed.tx, alignment.anchor_x * scale);
    assert_eq!(transformed.ty, glyph.transform().ty * scale);
    Ok(())
}

#[test]
fn layout_unit_and_paint_size_reject_unrepresentable_values() {
    for value in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        33_554_432.0,
        -33_554_432.0,
    ] {
        assert_eq!(anchor::trunc_layout_unit(value), None);
    }
    for (value, expected) in [(1.02, 1.015625), (-1.02, -1.015625)] {
        assert_eq!(anchor::trunc_layout_unit(value), Some(expected));
    }
    assert_eq!(anchor::paint_size(f32::MAX, 2.0, 2.0), None);
}

#[test]
fn explicit_backward_glyph_position_rejects_the_ordered_anchor_shortcut() -> Result<(), String> {
    let fixture = font_fixture("backward-anchor-boundary")?;
    for (attributes, ordered) in [("x='50' y='20'", true), ("x='50' y='20' dx='0 -40'", false)] {
        let tree = fixture_tree_with_content(&fixture, attributes, "AB")?;
        let text = fixture_text(&tree)?;
        let (chunk, _) = single_source(text)?;
        let [span] = text.layouted() else {
            return Err("expected one shaped glyph span".into());
        };
        let glyphs = &span.positioned_glyphs;
        let [first, second] = glyphs.as_slice() else {
            return Err("expected two positioned glyphs".into());
        };
        assert_eq!((first.text.as_str(), second.text.as_str()), ("A", "B"));
        assert_eq!(first.transform().tx < second.transform().tx, ordered);
        assert_eq!(
            anchor::first_ordered_scalar_glyph(chunk.text(), glyphs).is_some(),
            ordered
        );
    }
    Ok(())
}

#[test]
fn decorated_single_and_multiple_glyph_runs_do_not_use_anchor_shortcuts() -> Result<(), String> {
    let fixture = font_fixture("decorated-anchor-boundary")?;
    for decoration in ["underline", "overline", "line-through"] {
        for content in ["A", "AB"] {
            assert_decorated_case(&fixture, decoration, content)?;
        }
    }
    Ok(())
}
