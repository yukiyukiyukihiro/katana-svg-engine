use super::super::{FaceMetadata, Policy, PolicyKind, glyph_shift, uniform_policy};
use crate::markdown::svg_rasterize::font::html_font_db_for_text;
use resvg::usvg::{Node, Options, Tree};

const OBSERVED_FONT_SIZE: f32 = 16.0;
const FIXTURE_FONT_SIZE: f32 = 10.0;
const FIXTURE_UNITS_PER_EM: f32 = 1000.0;
const FIXTURE_ASCENT: f32 = 800.0;
const FIXTURE_DESCENT: f32 = -200.0;
#[cfg(target_os = "macos")]
const PAINT_ORIGIN_TOLERANCE: f32 = 0.0001;

#[cfg(target_os = "macos")]
pub(super) fn assert_shift(
    database: &resvg::usvg::fontdb::Database,
    id: resvg::usvg::fontdb::ID,
    face: &super::super::CachedFace,
    kind: PolicyKind,
    expected: f32,
) {
    for css_scale in [Some(1.0), None] {
        let actual = glyph_shift(
            database,
            id,
            face,
            Policy {
                kind,
                font_size: OBSERVED_FONT_SIZE,
                css_scale,
                primary_shift: None,
            },
        );
        assert!(
            (actual - expected).abs() < PAINT_ORIGIN_TOLERANCE,
            "{kind:?} at {css_scale:?}: actual {actual}, expected {expected}"
        );
    }
}

#[cfg(target_os = "macos")]
pub(super) fn find_helvetica_face(
    database: &resvg::usvg::fontdb::Database,
) -> Result<resvg::usvg::fontdb::ID, String> {
    database
        .faces()
        .find(|face| {
            face.weight == resvg::usvg::fontdb::Weight::NORMAL
                && face.families.iter().any(|(name, _)| name == "Helvetica")
        })
        .map(|face| face.id)
        .ok_or_else(|| "Helvetica face missing".to_owned())
}

pub(super) fn mathematical_fixture_tree(
    database: &resvg::usvg::fontdb::Database,
) -> Result<Tree, String> {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="run" x="0" y="20" dy="1" font-family="Noto Sans" dominant-baseline="mathematical">AB</text></svg>"#;
    Tree::from_str(
        source,
        &Options {
            fontdb: std::sync::Arc::new(database.clone()),
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())
}

pub(super) fn fixture_database()
-> Result<(resvg::usvg::fontdb::Database, resvg::usvg::fontdb::ID), String> {
    let mut database = resvg::usvg::fontdb::Database::new();
    database.load_font_data(crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES.to_vec());
    let id = database.faces().next().ok_or("fixture font missing")?.id;
    Ok((database, id))
}

pub(super) fn test_policy(kind: PolicyKind) -> Policy {
    Policy {
        kind,
        font_size: FIXTURE_FONT_SIZE,
        css_scale: Some(1.0),
        primary_shift: None,
    }
}

pub(super) fn test_metadata() -> FaceMetadata {
    FaceMetadata {
        upem: FIXTURE_UNITS_PER_EM,
        unsupported: false,
        ascent: FIXTURE_ASCENT,
        descent: FIXTURE_DESCENT,
        x_height: None,
    }
}

pub(super) fn parse_policy(body: &str) -> Result<Option<Policy>, String> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40" font-family="Helvetica" font-size="16">{body}</svg>"#
    );
    let database = html_font_db_for_text("Helvetica", "AB");
    let tree = Tree::from_str(
        &source,
        &Options {
            fontdb: database,
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("text node missing".to_owned());
    };
    Ok(uniform_policy(text))
}
