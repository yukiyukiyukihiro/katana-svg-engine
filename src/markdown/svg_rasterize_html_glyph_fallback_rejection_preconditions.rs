use super::*;

pub(super) fn assert_case_preconditions(
    tree: &Tree,
    text: &resvg::usvg::Text,
    prepared: &[PreparedSpan],
    case: &RejectionCase,
) -> Result<(), String> {
    if case.content == "office日本" {
        assert_ligature_fixture(text, case.content);
    }
    if case.content.contains("אבג") {
        assert_rtl_fixture(tree, prepared)?;
    }
    assert_attribute_preconditions(text, case)?;
    Ok(())
}

pub(super) fn assert_ligature_fixture(text: &resvg::usvg::Text, content: &str) {
    let source_glyphs = text
        .layouted()
        .iter()
        .flat_map(|span| &span.positioned_glyphs)
        .count();
    assert!(
        source_glyphs < content.chars().count(),
        "ligature fixture did not reduce source glyph count"
    );
    assert!(
        super::super::super::super::anchor::first_ordered_scalar_glyph(
            content,
            &text.layouted()[0].positioned_glyphs,
        )
        .is_none(),
        "ligature fixture did not form a multi-scalar glyph"
    );
}

fn assert_rtl_fixture(tree: &Tree, prepared: &[PreparedSpan]) -> Result<(), String> {
    assert!(
        prepared.iter().any(|span| rtl_metrics_rejected(tree, span)),
        "RTL fixture did not expose a run rejected by the LTR metrics helper"
    );
    Ok(())
}

fn rtl_metrics_rejected(tree: &Tree, span: &PreparedSpan) -> bool {
    let run_text = span
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect::<String>();
    if !run_text
        .chars()
        .any(|character| matches!(character, '\u{0590}'..='\u{05ff}'))
    {
        return false;
    }
    let fragment = ScriptFragment {
        glyph_range: 0..span.glyphs.len(),
        text: run_text,
    };
    metrics::measure_fragment(
        tree.fontdb(),
        span,
        &fragment,
        &span.glyphs,
        FontShape::new(span.font_size, NORMAL_FONT_WEIGHT, false),
    )
    .is_none()
}

fn assert_attribute_preconditions(
    text: &resvg::usvg::Text,
    case: &RejectionCase,
) -> Result<(), String> {
    if case.attributes.contains("word-spacing=") {
        assert!(
            !super::super::super::super::alignment_source_span_supported(
                text.chunks()[0]
                    .spans()
                    .first()
                    .ok_or("source span is missing")?
            )
        );
    }
    if case.attributes.contains("scale(") && case.attributes.contains(" 1)") {
        assert!(
            super::super::super::super::anchor::uniform_css_scale(text.abs_transform()).is_none()
        );
    }
    Ok(())
}
