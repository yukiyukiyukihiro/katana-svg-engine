use super::super::font_file_fixture;
use super::{
    HEAD_CHECKSUM_RANGE, create_physical_typeface, repack_face, table_bytes_equal, verify_face,
};
use skia_safe::{Data, FontMgr};
use write_fonts::types::Tag;

#[test]
fn rejects_invalid_face_index() {
    assert!(repack_face(font_file_fixture::FONT_BYTES, u32::MAX).is_err());
}

#[test]
fn rejects_corrupt_source() {
    let mut bytes = font_file_fixture::FONT_BYTES.to_vec();
    bytes[0] ^= 0xff;
    assert!(repack_face(&bytes, 0).is_err());
}

#[test]
fn missing_primary_face_returns_none() {
    let data = Data::new_copy(b"not a font");
    assert!(matches!(
        create_physical_typeface(&data, 0, &FontMgr::default()),
        Ok(None)
    ));
}

#[test]
fn missing_collection_face_reports_repack_error() {
    let data = Data::new_copy(b"not a font");
    let result = create_physical_typeface(&data, 1, &FontMgr::default());
    assert!(matches!(result, Err(error) if error.contains("TTC face 1 cannot be read")));
}

#[test]
fn rejects_corrupt_repacked_output() {
    let result = verify_face(font_file_fixture::FONT_BYTES, 0, b"not a font");
    assert!(matches!(result, Err(error) if error.contains("repacked SFNT verification failed")));
}

#[test]
fn rejects_non_head_table_mismatch() {
    let tag = Tag::new(b"cmap");
    assert!(!table_bytes_equal(tag, &[1, 2], &[1, 3]));
}

#[test]
fn permits_head_checksum_repacking_difference() {
    let tag = Tag::new(b"head");
    let mut source = [0u8; HEAD_CHECKSUM_RANGE.end];
    let mut output = source;
    output[HEAD_CHECKSUM_RANGE.start] = 1;
    assert!(table_bytes_equal(tag, &source, &output));
    source[0] = 1;
    assert!(!table_bytes_equal(tag, &source, &output));
}
