use super::super::font_file_fixture::FONT_BYTES;
use super::{
    ReadFontRef, TableProvider, Tag, repack_face, validate_metrics,
    verification_support::{
        change_name_table, font_with_changed_table_byte, font_with_only, font_with_tables,
        truncated_name_font,
    },
    verify_face,
};

const UNITS_PER_EM_LOW_BYTE: usize = 19;
const NUM_GLYPHS_LOW_BYTE: usize = 5;
const METRIC_CASES: [([u8; 4], usize, &str); 2] = [
    (
        *b"head",
        UNITS_PER_EM_LOW_BYTE,
        "repacked face units-per-em changed",
    ),
    (
        *b"maxp",
        NUM_GLYPHS_LOW_BYTE,
        "repacked face glyph count changed",
    ),
];

#[test]
fn table_byte_mutator_rejects_invalid_inputs() {
    assert!(font_with_changed_table_byte(&[0], Tag::new(b"head"), 0).is_err());
    for (tag, offset, expected) in [
        (Tag::new(b"zzzz"), 0, "source table missing"),
        (Tag::new(b"head"), usize::MAX, "table byte missing"),
    ] {
        assert_eq!(
            font_with_changed_table_byte(FONT_BYTES, tag, offset)
                .err()
                .as_deref(),
            Some(expected)
        );
    }
}

fn assert_metric_changed(
    source: &ReadFontRef<'_>,
    output: &ReadFontRef<'_>,
    tag: Tag,
) -> Result<(), String> {
    if tag == Tag::new(b"head") {
        let before = source.head().map_err(|error| format!("{error:?}"))?;
        let after = output.head().map_err(|error| format!("{error:?}"))?;
        assert_ne!(before.units_per_em(), after.units_per_em());
    } else {
        let before = source.maxp().map_err(|error| format!("{error:?}"))?;
        let after = output.maxp().map_err(|error| format!("{error:?}"))?;
        assert_ne!(before.num_glyphs(), after.num_glyphs());
    }
    Ok(())
}

#[path = "svg_rasterize_html_glyph_ttc_verification_invalid_input_tests.rs"]
mod invalid_input_tests;
