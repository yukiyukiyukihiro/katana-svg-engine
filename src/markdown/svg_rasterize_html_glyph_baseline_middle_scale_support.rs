use super::super::super::super::super::HtmlGlyphRasterizer;
use super::super::super::super::{Policy, PolicyKind};
use super::super::super::{MiddlePolicy, shift};
use crate::markdown::svg_rasterize::font_file_fixture;
use resvg::usvg::Node;

const FONT_SIZE: f32 = 16.0;

pub(super) fn middle_policy(css_scale: Option<f32>) -> Policy {
    Policy {
        kind: PolicyKind::Middle,
        font_size: FONT_SIZE,
        css_scale,
        primary_shift: None,
    }
}

pub(super) fn noto_file_fixture(
    directory: &tempfile::TempDir,
) -> Result<font_file_fixture::FontFileFixture, String> {
    font_file_fixture::create(
        directory.path().join("NotoSans-Regular.ttf"),
        font_file_fixture::FONT_BYTES,
    )
    .map_err(|error| error.to_string())
}

pub(super) fn middle_shift_for_svg_scale(
    fixture: &font_file_fixture::FontFileFixture,
    scale: f32,
) -> Result<Option<f32>, String> {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="run" x="0" y="20" dy="1" font-family="Noto Sans" font-size="{FONT_SIZE}" dominant-baseline="middle" transform="scale({scale})">AB</text></svg>"#
    );
    let tree = fixture.parse_svg(&svg).map_err(|error| error.to_string())?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("small-scale text missing".into());
    };
    let policy = super::super::super::super::uniform_policy(text).ok_or("middle policy missing")?;
    assert_eq!(policy.css_scale, Some(scale));
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let metadata = rasterizer.face_metadata(fixture.face_id)?;
    let policy = MiddlePolicy::from_policy(policy).ok_or("middle policy rejected")?;
    shift(&rasterizer, fixture.face_id, &metadata, policy, None)
}

#[cfg(target_os = "macos")]
pub(super) fn variable_middle_tree() -> Result<(resvg::usvg::Tree, resvg::usvg::fontdb::ID), String>
{
    use resvg::usvg::fontdb::{Database, Source};
    use std::{path::PathBuf, sync::Arc};
    let mut database = Database::new();
    let id = *database
        .load_font_source(Source::File(PathBuf::from(
            "/System/Library/Fonts/SFNS.ttf",
        )))
        .first()
        .ok_or("SFNS variable face unavailable")?;
    let family = &database
        .face(id)
        .and_then(|face| face.families.first())
        .ok_or("SFNS family missing")?
        .0;
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="run" x="0" y="20" dy="1" font-family="{family}" font-size="20" font-weight="700" dominant-baseline="middle">AB</text></svg>"#
    );
    let options = resvg::usvg::Options {
        fontdb: Arc::new(database),
        ..resvg::usvg::Options::default()
    };
    let tree = resvg::usvg::Tree::from_str(&svg, &options).map_err(|error| error.to_string())?;
    Ok((tree, id))
}

#[cfg(target_os = "macos")]
pub(super) fn cjk_middle_tree(
    fixture: &font_file_fixture::FontFileFixture,
) -> Result<resvg::usvg::Tree, String> {
    let family = &fixture
        .database
        .face(fixture.face_id)
        .and_then(|face| face.families.first())
        .ok_or("CJK family missing")?
        .0;
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="run" x="0" y="20" dy="1" font-family="{family}" font-size="{FONT_SIZE}" dominant-baseline="middle">あ</text></svg>"#
    );
    fixture
        .parse_svg(&source)
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
pub(super) fn assert_middle_font_without_x(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: resvg::usvg::fontdb::ID,
) -> Result<(), String> {
    let metadata = rasterizer.face_metadata(id)?;
    assert!(!metadata.unsupported && super::super::super::raw_x_height(&metadata).is_some());
    let face = rasterizer.ensure_face(id)?.ok_or("CJK face missing")?;
    let typeface = face.typeface.as_skia();
    let font = super::super::super::super::super::paint::font_for_face(typeface, FONT_SIZE);
    assert_ne!(font.unichar_to_glyph('あ' as i32), 0);
    assert_eq!(font.unichar_to_glyph('x' as i32), 0);
    assert!(super::super::super::glyph_x_height(&font).is_none());
    Ok(())
}
