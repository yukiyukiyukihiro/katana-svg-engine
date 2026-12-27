use super::{ResolvedFont, shaping_variations};
use crate::svg_engine::usvg::{FontOpticalSizing, FontVariation};
use std::num::NonZeroU16;

fn resolved_font(has_optical_sizing_axis: bool) -> ResolvedFont {
    /* WHY: 軸の選択だけを検査し、文字の配置に使う寸法には依存しない。 */
    ResolvedFont {
        id: fontdb::ID::dummy(),
        units_per_em: NonZeroU16::MIN,
        has_optical_sizing_axis,
        ascent: 0,
        descent: 0,
        x_height: NonZeroU16::MIN,
        underline_position: 0,
        underline_thickness: NonZeroU16::MIN,
        line_through_position: 0,
        subscript_offset: 0,
        superscript_offset: 0,
    }
}

#[test]
fn auto_adds_opsz_from_font_size_when_the_axis_exists() {
    let variations = shaping_variations(&[], &resolved_font(true), 18.0, FontOpticalSizing::Auto);
    assert_eq!(
        variations,
        vec![(harfrust::Tag::from_be_bytes(*b"opsz"), 18.0)]
    );
}

#[test]
fn explicit_opsz_is_preserved_when_auto_sizing_is_enabled() {
    let input = [FontVariation::new(*b"opsz", 12.0)];
    let variations =
        shaping_variations(&input, &resolved_font(true), 18.0, FontOpticalSizing::Auto);
    assert_eq!(
        variations,
        vec![(harfrust::Tag::from_be_bytes(*b"opsz"), 12.0)]
    );
}

#[test]
fn none_and_axisless_fonts_do_not_add_opsz() {
    let explicit_none =
        shaping_variations(&[], &resolved_font(true), 18.0, FontOpticalSizing::None);
    let axisless_auto =
        shaping_variations(&[], &resolved_font(false), 18.0, FontOpticalSizing::Auto);
    assert!(explicit_none.is_empty());
    assert!(axisless_auto.is_empty());
}
