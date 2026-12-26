use std::{fs, path::Path, sync::Arc};

use super::{render_tree, usvg, writer_options};
use rstest::rstest;
use serde_json::Value;
use sha2::{Digest, Sha256};
use skrifa::{FontRef, MetadataProvider};

#[path = "svg_engine_colr_fixture_cases.rs"]
mod svg_engine_colr_fixture_cases;

const FIXTURE_DIRECTORY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/colr-public-fonts"
);
const FIXTURE_MANIFEST: &str = "provenance.json";
const RGBA_CHANNELS: usize = 4;
const ALPHA_CHANNEL: usize = 3;
const STATIC_FONT: &str = "colr_1.ttf";
const VARIABLE_FONT: &str = "colr_1_variable.ttf";
const LINEAR_GLYPH_ID: u32 = 9;
const RADIAL_GLYPH_ID: u32 = 93;
const LINEAR_GRADIENT: &str = "linearGradient";
const RADIAL_GRADIENT: &str = "radialGradient";

#[rstest]
#[case(
    STATIC_FONT,
    "linear-gradient-repeat-clip",
    LINEAR_GLYPH_ID,
    LINEAR_GRADIENT,
    true
)]
#[case(
    STATIC_FONT,
    "radial-gradient",
    RADIAL_GLYPH_ID,
    RADIAL_GRADIENT,
    false
)]
#[case(
    VARIABLE_FONT,
    "linear-gradient-repeat-clip",
    LINEAR_GLYPH_ID,
    LINEAR_GRADIENT,
    true
)]
#[case(
    VARIABLE_FONT,
    "radial-gradient",
    RADIAL_GLYPH_ID,
    RADIAL_GRADIENT,
    false
)]
fn public_colr_glyphs_preserve_supported_paint_semantics_through_writer(
    #[case] font_name: &str,
    #[case] case: &str,
    #[case] glyph_id: u32,
    #[case] semantic: &str,
    #[case] clipped: bool,
) -> Result<(), String> {
    let manifest = read_and_verify_manifest()?;
    verify_glyph_roundtrip(&manifest, font_name, case, glyph_id, semantic, clipped)
}

fn verify_glyph_roundtrip(
    manifest: &Value,
    font_name: &str,
    case: &str,
    glyph_id: u32,
    semantic: &str,
    clipped: bool,
) -> Result<(), String> {
    let font_path = fixture_path(font_name);
    verify_manifest_file(manifest, font_name)?;
    let bytes = fs::read(&font_path).map_err(|error| error.to_string())?;
    let character = unicode_for_glyph(&bytes, glyph_id)?;
    let database = fixture_font_database(&font_path)?;
    let named_case = format!("{font_name}-{case}");
    let svg = glyph_svg(&database, character, &named_case)?;
    let tree = parse_fixture_svg(&svg, database.clone(), &named_case)?;
    assert_tree_semantic(&tree, semantic, clipped, &named_case)?;
    let serialized = tree.to_string(&writer_options(case));
    assert_svg_semantic(&serialized, semantic, clipped, &named_case)?;
    let reparsed = parse_fixture_svg(&serialized, database, &named_case)?;
    assert_tree_semantic(&reparsed, semantic, clipped, &named_case)?;
    assert_render_roundtrip(&tree, &reparsed, &named_case)
}

fn unicode_for_glyph(bytes: &[u8], target: u32) -> Result<char, String> {
    let font = FontRef::new(bytes).map_err(|error| format!("invalid COLR font: {error}"))?;
    font.charmap()
        .mappings()
        .find_map(|(codepoint, glyph)| {
            (glyph.to_u32() == target)
                .then(|| char::from_u32(codepoint))
                .flatten()
        })
        .ok_or_else(|| format!("COLR glyph {target} has no Unicode mapping"))
}

fn fixture_font_database(path: &Path) -> Result<Arc<usvg::fontdb::Database>, String> {
    let mut database = usvg::fontdb::Database::new();
    database
        .load_font_file(path)
        .map_err(|error| format!("failed loading COLR fixture font: {error}"))?;
    if database.faces().next().is_none() {
        return Err("COLR fixture font database has no face".to_owned());
    }
    Ok(Arc::new(database))
}

fn glyph_svg(
    database: &usvg::fontdb::Database,
    character: char,
    case: &str,
) -> Result<String, String> {
    let family = database
        .faces()
        .next()
        .and_then(|face| face.families.first())
        .map(|(name, _)| name)
        .ok_or("COLR fixture font family is missing")?;
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"512\" height=\"512\"><text x=\"8\" y=\"440\" font-family=\"{family}\" font-size=\"500\">{character}</text></svg><!-- {case} -->"
    ))
}

fn parse_fixture_svg(
    svg: &str,
    database: Arc<usvg::fontdb::Database>,
    case: &str,
) -> Result<usvg::Tree, String> {
    let options = usvg::Options {
        fontdb: database,
        ..usvg::Options::default()
    };
    usvg::Tree::from_str(svg, &options)
        .map_err(|error| format!("failed parsing COLR fixture {case}: {error}"))
}

fn assert_tree_semantic(
    tree: &usvg::Tree,
    semantic: &str,
    clipped: bool,
    case: &str,
) -> Result<(), String> {
    let serialized = tree.to_string(&writer_options(case));
    assert_svg_semantic(&serialized, semantic, clipped, case)
}

fn assert_svg_semantic(svg: &str, semantic: &str, clipped: bool, case: &str) -> Result<(), String> {
    if !svg.contains(semantic) {
        return Err(format!("{case} lost COLR paint semantic {semantic}"));
    }
    if clipped && (!svg.contains("spreadMethod=\"repeat\"") || !svg.contains("clipPath")) {
        return Err("COLR linear gradient lost repeat or clipping semantics".to_owned());
    }
    Ok(())
}

fn assert_render_roundtrip(
    original: &usvg::Tree,
    reparsed: &usvg::Tree,
    case: &str,
) -> Result<(), String> {
    let before = render_tree(original)?;
    let after = render_tree(reparsed)?;
    assert!(
        has_opaque_pixels(before.data()),
        "empty COLR render for {case}"
    );
    assert!(
        before.data() == after.data(),
        "COLR writer pixels differ for {case}"
    );
    Ok(())
}

fn has_opaque_pixels(data: &[u8]) -> bool {
    data.as_chunks::<RGBA_CHANNELS>()
        .0
        .iter()
        .any(|pixel| pixel[ALPHA_CHANNEL] != 0)
}

#[path = "svg_engine_colr_fixture_manifest_tests.rs"]
mod manifest;
use manifest::{fixture_path, read_and_verify_manifest, verify_manifest_file};
