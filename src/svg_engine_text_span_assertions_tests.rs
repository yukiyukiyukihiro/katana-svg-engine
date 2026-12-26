use super::{
    AlignmentBaseline, BaselineShift, Color, DominantBaseline, EXPECTED_FONT_SIZE,
    EXPECTED_FONT_WEIGHT, EXPECTED_LETTER_SPACING, EXPECTED_SPAN_END_BYTE,
    EXPECTED_SPAN_START_BYTE, EXPECTED_STROKE_WIDTH, EXPECTED_TEXT_LENGTH, EXPECTED_WORD_SPACING,
    FontOpticalSizing, FontStretch, FontStyle, LengthAdjust, LineCap, LineJoin, Paint, PaintOrder,
    TextSpan, expected_fill_color, expected_stroke_color, span_fixture,
};

fn assert_color(paint: &Paint, expected: Color) {
    assert!(matches!(paint, Paint::Color(actual) if *actual == expected));
}

fn assert_paint_getters(span: &TextSpan) -> Result<(), String> {
    let fill = span.fill().ok_or_else(|| "span fill missing".to_owned())?;
    assert_color(fill.paint(), expected_fill_color());
    let stroke = span
        .stroke()
        .ok_or_else(|| "span stroke missing".to_owned())?;
    assert_color(stroke.paint(), expected_stroke_color());
    assert_eq!(stroke.width().get(), EXPECTED_STROKE_WIDTH);
    assert_eq!(stroke.linecap(), LineCap::Round);
    assert_eq!(stroke.linejoin(), LineJoin::Bevel);
    Ok(())
}

fn assert_decoration_getters(span: &TextSpan) -> Result<(), String> {
    let decoration = span
        .decoration()
        .underline()
        .ok_or_else(|| "underline missing".to_owned())?;
    assert_color(
        decoration
            .fill()
            .ok_or_else(|| "underline fill missing".to_owned())?
            .paint(),
        expected_fill_color(),
    );
    let stroke = decoration
        .stroke()
        .ok_or_else(|| "underline stroke missing".to_owned())?;
    assert_color(stroke.paint(), expected_stroke_color());
    assert!(span.decoration().overline().is_none());
    assert!(span.decoration().line_through().is_none());
    Ok(())
}

fn assert_font_getters(span: &TextSpan) {
    assert_eq!(span.font().families(), &[super::super::FontFamily::Serif]);
    assert_eq!(span.font().style(), FontStyle::Italic);
    assert_eq!(span.font().stretch(), FontStretch::Expanded);
    assert_eq!(span.font().weight(), EXPECTED_FONT_WEIGHT);
    assert_eq!(span.font_size().get(), EXPECTED_FONT_SIZE);
    assert!(span.small_caps());
    assert!(!span.apply_kerning());
    assert_eq!(span.font_optical_sizing(), FontOpticalSizing::None);
}

fn assert_span_range_and_order(span: &TextSpan) {
    assert_eq!(
        (span.start(), span.end()),
        (EXPECTED_SPAN_START_BYTE, EXPECTED_SPAN_END_BYTE)
    );
    assert_eq!(span.paint_order(), PaintOrder::StrokeAndFill);
}

fn assert_span_baselines(span: &TextSpan) {
    assert_eq!(span.dominant_baseline(), DominantBaseline::Hanging);
    assert_eq!(span.alignment_baseline(), AlignmentBaseline::Middle);
    assert_eq!(
        span.baseline_shift(),
        &[BaselineShift::Subscript, BaselineShift::Number(2.0)]
    );
}

fn assert_span_spacing(span: &TextSpan) {
    assert!(!span.is_visible());
    assert_eq!(span.letter_spacing(), EXPECTED_LETTER_SPACING);
    assert_eq!(span.word_spacing(), EXPECTED_WORD_SPACING);
    assert_eq!(span.text_length(), Some(EXPECTED_TEXT_LENGTH));
    assert_eq!(span.length_adjust(), LengthAdjust::SpacingAndGlyphs);
}

#[test]
fn text_span_and_decoration_getters_preserve_authored_model_values() -> Result<(), String> {
    let span = span_fixture()?;
    assert_paint_getters(&span)?;
    assert_decoration_getters(&span)?;
    assert_font_getters(&span);
    assert_span_range_and_order(&span);
    assert_span_baselines(&span);
    assert_span_spacing(&span);
    Ok(())
}
