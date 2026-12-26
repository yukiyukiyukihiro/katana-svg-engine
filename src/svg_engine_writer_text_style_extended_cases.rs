use super::{
    ALPHA_CHANNEL, RGBA_CHANNELS, assert_pixels_equal, assert_serialized_attribute,
    assert_text_model, parse_writer_svg, style_input, usvg,
};
use rstest::rstest;

#[rstest]
#[case::monospace("font-family", "monospace", "font-family", "monospace")]
#[case::serif("font-family", "serif", "font-family", "serif")]
#[case::sans_serif("font-family", "sans-serif", "font-family", "sans-serif")]
#[case::cursive("font-family", "cursive", "font-family", "cursive")]
#[case::fantasy("font-family", "fantasy", "font-family", "fantasy")]
#[case::italic("font-style", "italic", "font-style", "italic")]
#[case::oblique("font-style", "oblique", "font-style", "oblique")]
#[case::condensed("font-stretch", "condensed", "font-stretch", "condensed")]
#[case::extra_condensed("font-stretch", "extra-condensed", "font-stretch", "extra-condensed")]
#[case::ultra_condensed("font-stretch", "ultra-condensed", "font-stretch", "ultra-condensed")]
#[case::semi_condensed("font-stretch", "semi-condensed", "font-stretch", "semi-condensed")]
#[case::expanded("font-stretch", "expanded", "font-stretch", "expanded")]
#[case::semi_expanded("font-stretch", "semi-expanded", "font-stretch", "semi-expanded")]
#[case::extra_expanded("font-stretch", "extra-expanded", "font-stretch", "extra-expanded")]
#[case::ultra_expanded("font-stretch", "ultra-expanded", "font-stretch", "ultra-expanded")]
#[case::letter_spacing("letter-spacing", "2", "letter-spacing", "2")]
#[case::word_spacing("word-spacing", "3", "word-spacing", "3")]
#[case::small_caps("font-variant", "small-caps", "font-variant", "small-caps")]
#[case::baseline_shift_number("baseline-shift", "3", "baseline-shift", "3")]
#[case::baseline_shift_subscript("baseline-shift", "sub", "baseline-shift", "sub")]
#[case::no_kerning("font-kerning", "none", "style", "font-kerning:none")]
#[case::paint_order("paint-order", "stroke fill", "paint-order", "stroke fill")]
#[case::writing_mode("writing-mode", "tb", "writing-mode", "tb")]
#[case::anchor_middle("text-anchor", "middle", "text-anchor", "middle")]
#[case::anchor_end("text-anchor", "end", "text-anchor", "end")]
#[case::render_speed("text-rendering", "optimizeSpeed", "text-rendering", "optimizeSpeed")]
#[case::render_precision(
    "text-rendering",
    "geometricPrecision",
    "text-rendering",
    "geometricPrecision"
)]
#[case::dominant_before(
    "dominant-baseline",
    "text-before-edge",
    "dominant-baseline",
    "text-before-edge"
)]
#[case::dominant_after(
    "dominant-baseline",
    "text-after-edge",
    "dominant-baseline",
    "text-after-edge"
)]
#[case::dominant_ideographic(
    "dominant-baseline",
    "ideographic",
    "dominant-baseline",
    "ideographic"
)]
#[case::dominant_use_script("dominant-baseline", "use-script", "dominant-baseline", "use-script")]
#[case::dominant_reset_size("dominant-baseline", "reset-size", "dominant-baseline", "reset-size")]
#[case::dominant_alphabetic("dominant-baseline", "alphabetic", "dominant-baseline", "alphabetic")]
#[case::alignment_before(
    "alignment-baseline",
    "text-before-edge",
    "alignment-baseline",
    "text-before-edge"
)]
#[case::alignment_central("alignment-baseline", "central", "alignment-baseline", "central")]
#[case::alignment_middle("alignment-baseline", "middle", "alignment-baseline", "middle")]
#[case::alignment_after(
    "alignment-baseline",
    "text-after-edge",
    "alignment-baseline",
    "text-after-edge"
)]
#[case::alignment_hanging("alignment-baseline", "hanging", "alignment-baseline", "hanging")]
#[case::alignment_math(
    "alignment-baseline",
    "mathematical",
    "alignment-baseline",
    "mathematical"
)]
fn text_style_survives_preserving_writer(
    #[case] property: &str,
    #[case] value: &str,
    #[case] output_attribute: &str,
    #[case] output_value: &str,
) -> Result<(), String> {
    let input = style_input(property, value);
    let original = parse_writer_svg(&input, property)?;
    let options = usvg::WriteOptions {
        preserve_text: true,
        ..usvg::WriteOptions::default()
    };
    let serialized = original.to_string(&options);
    assert_serialized_attribute(&serialized, output_attribute, output_value)?;
    let reparsed = parse_writer_svg(&serialized, property)?;
    assert_text_model(&original, &reparsed)?;
    let rendered = assert_pixels_equal(&original, &reparsed, property)?;
    assert!(
        rendered
            .data()
            .as_chunks::<RGBA_CHANNELS>()
            .0
            .iter()
            .any(|pixel| pixel[ALPHA_CHANNEL] != 0)
    );
    Ok(())
}
