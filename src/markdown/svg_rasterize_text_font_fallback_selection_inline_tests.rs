use super::*;

#[test]
fn styled_cjk_fallback_prefers_the_exact_style_and_weight_face() {
    let styled = fallback_attribute_score(
        Style::Italic,
        Weight::BOLD,
        Stretch::Normal,
        Style::Italic,
        Weight::BOLD,
        Stretch::Normal,
    );
    let regular = fallback_attribute_score(
        Style::Normal,
        Weight::NORMAL,
        Stretch::Normal,
        Style::Italic,
        Weight::BOLD,
        Stretch::Normal,
    );

    assert!(styled < regular);
}

#[test]
fn non_exact_weight_uses_css_directional_matching() {
    let bold = fallback_attribute_score(
        Style::Normal,
        Weight::BOLD,
        Stretch::Normal,
        Style::Normal,
        Weight(600),
        Stretch::Normal,
    );
    let regular = fallback_attribute_score(
        Style::Normal,
        Weight::NORMAL,
        Stretch::Normal,
        Style::Normal,
        Weight(600),
        Stretch::Normal,
    );

    assert!(bold < regular);
}

#[test]
fn css_weight_matching_prefers_four_hundred_for_a_five_hundred_request() {
    let bold = fallback_attribute_score(
        Style::Normal,
        Weight::BOLD,
        Stretch::Normal,
        Style::Normal,
        Weight(500),
        Stretch::Normal,
    );
    let regular = fallback_attribute_score(
        Style::Normal,
        Weight::NORMAL,
        Stretch::Normal,
        Style::Normal,
        Weight(500),
        Stretch::Normal,
    );

    assert!(regular < bold);
}

#[test]
fn non_exact_stretch_uses_css_directional_matching() {
    assert!(
        css_stretch_match_rank(Stretch::SemiCondensed, Stretch::Normal)
            < css_stretch_match_rank(Stretch::SemiExpanded, Stretch::Normal)
    );
    assert!(
        css_stretch_match_rank(Stretch::Expanded, Stretch::SemiExpanded)
            < css_stretch_match_rank(Stretch::Normal, Stretch::SemiExpanded)
    );
}

#[test]
fn css_font_matching_covers_stretch_extremes_and_style_fallback() {
    for stretch in [
        Stretch::UltraCondensed,
        Stretch::ExtraCondensed,
        Stretch::Condensed,
        Stretch::SemiCondensed,
        Stretch::Normal,
        Stretch::SemiExpanded,
        Stretch::Expanded,
        Stretch::ExtraExpanded,
        Stretch::UltraExpanded,
    ] {
        let _ = css_stretch_match_rank(stretch, Stretch::Normal);
    }
    assert_eq!(css_style_match_rank(Style::Oblique, Style::Oblique), 0);
    assert_eq!(css_style_match_rank(Style::Italic, Style::Oblique), 1);
    assert_eq!(css_style_match_rank(Style::Oblique, Style::Normal), 3);
    assert_eq!(css_style_match_rank(Style::Normal, Style::Oblique), 2);
}

#[test]
fn italic_request_prefers_oblique_before_normal() {
    assert!(
        css_style_match_rank(Style::Oblique, Style::Italic)
            < css_style_match_rank(Style::Normal, Style::Italic)
    );
}

#[test]
fn fallback_matching_prefers_normal_stretch_regular_over_condensed_bold() {
    let regular = fallback_attribute_score(
        Style::Normal,
        Weight::NORMAL,
        Stretch::Normal,
        Style::Normal,
        Weight::BOLD,
        Stretch::Normal,
    );
    let condensed_bold = fallback_attribute_score(
        Style::Normal,
        Weight::BOLD,
        Stretch::Condensed,
        Style::Normal,
        Weight::BOLD,
        Stretch::Normal,
    );

    assert!(regular < condensed_bold);
}
