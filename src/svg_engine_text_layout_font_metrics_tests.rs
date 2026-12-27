use super::{
    FONT, FONT_FACE_INDEX, TestResult, assert_font_metrics_accepted, assert_font_metrics_rejected,
    database_with_font, near, parse, requested_font, text,
};
use read_fonts::{FontRef, TableProvider};
use rstest::rstest;
use skrifa::MetadataProvider;

const UPM_FIELD_BYTES: usize = 2;
const UPM_ZERO: u16 = 0;
const UPM_BELOW_MINIMUM: u16 = 15;
const UPM_ABOVE_MAXIMUM: u16 = 16_385;

#[test]
fn physical_font_size_units_resolve_to_css_pixels() -> TestResult<()> {
    for unit in ["1in", "2.54cm", "25.4mm", "72pt", "6pc"] {
        let content = format!("<tspan font-size='{unit}'>A</tspan>");
        let tree = parse("", &content)?;
        let span = text(&tree)?
            .chunks()
            .first()
            .and_then(|chunk| chunk.spans().first())
            .ok_or(std::io::Error::other("physical font-size span missing"))?;
        near(span.font_size().get(), 96.0);
    }
    Ok(())
}

#[rstest]
#[case::zero(UPM_ZERO)]
#[case::below_minimum(UPM_BELOW_MINIMUM)]
#[case::above_maximum(UPM_ABOVE_MAXIMUM)]
fn invalid_units_per_em_is_rejected_by_layout_and_font_loading(
    #[case] invalid_upm: u16,
) -> TestResult<()> {
    let requested_font = requested_font()?;
    let (mut valid_database, valid_id) = database_with_font(FONT.to_vec())?;
    assert_font_metrics_accepted(&mut valid_database, valid_id, &requested_font)?;

    let malformed = font_with_units_per_em(invalid_upm)?;
    let (mut malformed_database, malformed_id) = database_with_font(malformed)?;
    assert_font_metrics_rejected(&mut malformed_database, malformed_id, &requested_font);
    Ok(())
}

fn font_with_units_per_em(units_per_em: u16) -> TestResult<Vec<u8>> {
    let mut bytes = FONT.to_vec();
    let field = units_per_em_range(&bytes)?;
    let destination = bytes
        .get_mut(field.clone())
        .ok_or(std::io::Error::other("head.unitsPerEm field missing"))?;
    assert_eq!(destination.len(), UPM_FIELD_BYTES);
    destination.copy_from_slice(&units_per_em.to_be_bytes());
    assert_only_upm_field_changed(&bytes, field);
    assert_skrifa_units_per_em(&bytes, units_per_em)?;
    Ok(bytes)
}

fn assert_skrifa_units_per_em(bytes: &[u8], expected: u16) -> TestResult<()> {
    let font = skrifa::FontRef::from_index(bytes, FONT_FACE_INDEX)?;
    let location = font.axes().location(std::iter::empty::<(&str, f32)>());
    let actual = font
        .metrics(skrifa::prelude::Size::unscaled(), &location)
        .units_per_em;
    assert_eq!(actual, expected);
    Ok(())
}

fn units_per_em_range(bytes: &[u8]) -> TestResult<std::ops::Range<usize>> {
    let font = FontRef::new(bytes)?;
    let head_offset = font
        .table_directory()
        .table_records()
        .iter()
        .find(|record| record.tag() == read_fonts::types::Tag::new(b"head"))
        .map(|record| record.offset() as usize)
        .ok_or(std::io::Error::other("head table missing"))?;
    let field = font.head()?.units_per_em_byte_range();
    Ok((head_offset + field.start)..(head_offset + field.end))
}

fn assert_only_upm_field_changed(bytes: &[u8], field: std::ops::Range<usize>) {
    let changed_positions = bytes
        .iter()
        .zip(FONT)
        .enumerate()
        .filter_map(|(position, (actual, original))| (actual != original).then_some(position))
        .collect::<Vec<_>>();
    assert_eq!(
        changed_positions,
        (field.start..field.end).collect::<Vec<_>>()
    );
}
