use super::super::face::physical_cache::native_ttc;
use super::HtmlGlyphRasterizer;
use resvg::usvg::fontdb::{Database, FaceInfo};
use skia_safe::{Font, Typeface};
use std::path::Path;

const FONT_SIZE: f32 = 16.0;

#[test]
fn native_ttc_rejects_invalid_index_name_and_bytes() {
    let path = Path::new("/nonexistent/krr-font.ttc");
    let bytes = crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES;
    assert!(native_ttc::typeface(path, 0, ".HiraKakuInterface-W3", bytes).is_none());
    assert!(native_ttc::typeface(path, 1, "HiraginoSans-W3", bytes).is_none());
    assert!(native_ttc::typeface(path, 1, ".HiraKakuInterface-W3", b"invalid").is_none());
}

const HIRAGINO_W3_PATH: &str = "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc";
const HIRAGINO_INTERFACE_W3: &str = ".HiraKakuInterface-W3";
const SECOND_FACE: u32 = 1;
const FIRST_TTC_FACE_OFFSET: usize = 12;
const SECOND_TTC_FACE_OFFSET: usize = FIRST_TTC_FACE_OFFSET + size_of::<u32>();
const SFNT_TABLE_COUNT_OFFSET: usize = 4;
const SFNT_DIRECTORY_OFFSET: usize = 12;
const SFNT_TABLE_RECORD_SIZE: usize = 16;
const TAG_BYTES: usize = size_of::<[u8; 4]>();

fn sort_table_records(bytes: &mut [u8], offset: usize) -> Result<(), String> {
    let count_offset = offset + SFNT_TABLE_COUNT_OFFSET;
    let count = u16::from_be_bytes(
        bytes
            .get(count_offset..count_offset + size_of::<u16>())
            .ok_or("missing count")?
            .try_into()
            .map_err(|_| "invalid count")?,
    ) as usize;
    let directory = bytes
        .get_mut(
            offset + SFNT_DIRECTORY_OFFSET
                ..offset + SFNT_DIRECTORY_OFFSET + count * SFNT_TABLE_RECORD_SIZE,
        )
        .ok_or("missing table directory")?;
    let (directory_records, _) = directory.as_chunks_mut::<SFNT_TABLE_RECORD_SIZE>();
    let mut records = directory_records.to_vec();
    records.sort_by(|a, b| a[..TAG_BYTES].cmp(&b[..TAG_BYTES]));
    directory_records.copy_from_slice(&records);
    Ok(())
}

fn name_table_record(bytes: &[u8], offset: usize) -> Result<usize, String> {
    let count = u16::from_be_bytes(
        bytes
            .get(
                offset + SFNT_TABLE_COUNT_OFFSET
                    ..offset + SFNT_TABLE_COUNT_OFFSET + size_of::<u16>(),
            )
            .ok_or("missing count")?
            .try_into()
            .map_err(|_| "invalid count")?,
    ) as usize;
    (0..count)
        .map(|index| offset + SFNT_DIRECTORY_OFFSET + index * SFNT_TABLE_RECORD_SIZE)
        .find(|&at| bytes.get(at..at + TAG_BYTES) == Some(b"name".as_slice()))
        .ok_or_else(|| "name table missing before mutation".to_owned())
}

#[test]
fn native_hiragino_ttc_probe_compares_registered_and_repacked_faces() -> Result<(), String> {
    let root = Path::new("/System/Library/Fonts");
    let mut database = Database::new();
    for name in ["ヒラギノ角ゴシック W3.ttc", "ヒラギノ角ゴシック W6.ttc"] {
        database
            .load_font_file(root.join(name))
            .map_err(|error| error.to_string())?;
    }
    let rasterizer = HtmlGlyphRasterizer::new(&database);
    for face in database
        .faces()
        .filter(|face| face.post_script_name.starts_with(".HiraKakuInterface-") && face.index != 0)
    {
        compare_native_face(&database, &rasterizer, face)?;
    }
    if !database
        .faces()
        .any(|face| face.post_script_name.starts_with(".HiraKakuInterface-") && face.index != 0)
    {
        return Err("Hiragino TTC did not supply a nonzero face".to_owned());
    }
    Ok(())
}

fn compare_native_face(
    database: &Database,
    rasterizer: &HtmlGlyphRasterizer<'_>,
    face: &FaceInfo,
) -> Result<(), String> {
    let (path, _) = rasterizer.face_file(face.id)?.ok_or("TTC path missing")?;
    let path = path.canonicalize().map_err(|error| error.to_string())?;
    let (bytes, index) = database
        .with_face_data(face.id, |bytes, index| (bytes.to_vec(), index))
        .ok_or("TTC entry missing")?;
    let native = native_ttc::typeface(&path, index, &face.post_script_name, &bytes)
        .ok_or("CoreText rejected the selected physical face")?;
    let old = super::super::ttc::repack_face(&bytes, index)?;
    let reference = skia_safe::FontMgr::default()
        .new_from_data(skia_safe::Data::new_with_owner(old), Some(0))
        .ok_or("repacked TTC face missing")?;
    assert!(
        same_glyphs(&reference, &native),
        "{}",
        face.post_script_name
    );
    assert!(native_ttc::typeface(&path, index, "wrong-name", &bytes).is_none());
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let alias = directory.path().join("font.ttc");
    std::os::unix::fs::symlink(&path, &alias).map_err(|error| error.to_string())?;
    assert!(native_ttc::typeface(&alias, index, &face.post_script_name, &bytes).is_none());
    Ok(())
}

fn same_glyphs(reference: &Typeface, native: &Typeface) -> bool {
    if reference.count_glyphs() != native.count_glyphs()
        || reference.units_per_em() != native.units_per_em()
    {
        return false;
    }
    let before = Font::from_typeface(reference.clone(), FONT_SIZE);
    let after = Font::from_typeface(native.clone(), FONT_SIZE);
    let glyphs = before.str_to_glyphs_vec("日本語あア漢字 AV");
    if glyphs != after.str_to_glyphs_vec("日本語あア漢字 AV") {
        return false;
    }
    glyphs
        .iter()
        .all(|&glyph| before.get_path(glyph) == after.get_path(glyph))
}

#[path = "svg_rasterize_html_glyph_native_ttc_probe_collection_tests.rs"]
mod collection_tests;
