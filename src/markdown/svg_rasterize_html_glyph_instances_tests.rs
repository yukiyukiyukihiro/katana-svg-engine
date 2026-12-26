use super::{CachedTypeface, HtmlGlyphRasterizer, InstanceKey, VariableInstance};
use crate::markdown::svg_rasterize::html_glyph::{Prepared, PreparedSpan, TextRasterizer};
use resvg::usvg::{
    self, FontVariation, Node, Options, Tree,
    fontdb::{Database, ID, Source},
};
use skrifa::{FontRef, MetadataProvider, Tag};
use std::{path::PathBuf, rc::Rc, sync::Arc};
use tiny_skia::{Pixmap, Transform};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 100;
const FONT_SIZE: f32 = 20.0;
const REGULAR_WEIGHT: f32 = 400.0;
const BOLD_WEIGHT: f32 = 700.0;
const WEIGHT_AXIS: Tag = Tag::from_be_bytes(*b"wght");
const OPTICAL_AXIS: Tag = Tag::from_be_bytes(*b"opsz");
const REGULAR_AND_BOLD_SVG: &str = r#"<text id="regular" x="10" y="30" font-weight="400">Tea Shop</text><text id="bold" x="10" y="60" font-weight="700">Tea Shop</text>"#;

#[path = "svg_rasterize_html_glyph_tracking_tests.rs"]
mod tracking;

#[path = "svg_rasterize_html_glyph_instances_fixture_tests.rs"]
mod fixture_tests;

fn variable_tree(content: &str) -> Result<Tree, String> {
    variable_tree_with_source(
        content,
        Source::File(PathBuf::from("/System/Library/Fonts/SFNS.ttf")),
    )
}

fn variable_tree_with_source(content: &str, source: Source) -> Result<Tree, String> {
    let mut database = Database::new();
    let ids = database.load_font_source(source);
    let id = *ids.first().ok_or("SFNS variable face unavailable")?;
    let face = database.face(id).ok_or("SFNS face missing")?;
    let family = &face.families.first().ok_or("SFNS family missing")?.0;
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}"><g font-family="{family}" font-size="{FONT_SIZE}">{content}</g></svg>"#,
    );
    Tree::from_str(
        &svg,
        &Options {
            fontdb: Arc::new(database),
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())
}

fn text<'a>(tree: &'a Tree, id: &str) -> Result<&'a usvg::Text, String> {
    let Some(Node::Text(text)) = tree.node_by_id(id) else {
        return Err(format!("variable fixture text {id} missing"));
    };
    Ok(text)
}

fn prepared(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    text: &usvg::Text,
) -> Result<PreparedSpan, String> {
    let Prepared::Ready(mut spans) = rasterizer.prepare(text)? else {
        return Err("variable text fell back from Skia".into());
    };
    if spans.len() != 1 {
        return Err("variable fixture did not yield one prepared span".into());
    }
    spans.pop().ok_or("prepared variable span missing".into())
}

fn instance(span: &PreparedSpan) -> Result<&Rc<VariableInstance>, String> {
    span.variable_instance
        .as_ref()
        .ok_or("variable instance missing".into())
}

fn axis(instance: &VariableInstance, tag: Tag) -> Result<f32, String> {
    instance
        .applied_axes
        .iter()
        .find(|axis| axis.tag == tag.to_be_bytes())
        .map(|axis| axis.value)
        .ok_or_else(|| format!("applied axis {tag:?} missing"))
}

#[test]
fn immutable_variable_faces_reuse_their_skia_id_across_rasterizers() -> Result<(), String> {
    const CHILD_CASE: &str = "KRR_IMMUTABLE_VARIABLE_FACE_REUSE_CHILD";
    const CASE_NAME: &str = "markdown::svg_rasterize::html_glyph::instances::tests::immutable_variable_faces_reuse_their_skia_id_across_rasterizers";
    /* WHY: 並列テストによる共有キャッシュの追い出しを分離し、保持中の書体の再利用を検証する。 */
    if !katana_render_support::process::ProcessService::enter_isolated_test_child(
        CHILD_CASE, CASE_NAME,
    )
    .map_err(|error| error.to_string())?
    {
        return Ok(());
    }
    let tree = variable_tree(REGULAR_AND_BOLD_SVG)?;
    let first = HtmlGlyphRasterizer::new(tree.fontdb());
    let second = HtmlGlyphRasterizer::new(tree.fontdb());
    let regular = text(&tree, "regular")?;
    let bold = text(&tree, "bold")?;
    let first_regular = prepared(&first, regular)?;
    let second_regular = prepared(&second, regular)?;
    let second_bold = prepared(&second, bold)?;
    assert_native_single_face_variable(&first, first_regular.font)?;
    let id = first_regular.typeface.as_skia().unique_id();
    assert_eq!(id, second_regular.typeface.as_skia().unique_id());
    assert_ne!(id, second_bold.typeface.as_skia().unique_id());
    assert_instance_readback(&second_regular, REGULAR_WEIGHT)?;
    assert_instance_readback(&second_bold, BOLD_WEIGHT)
}

fn assert_native_single_face_variable(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
) -> Result<(), String> {
    match rasterizer.variable_faces.borrow().bases.get(&id) {
        Some(CachedTypeface::NativeSingleFaceVariable(_)) => Ok(()),
        Some(_) => Err("SFNS variable base did not use the native single face".into()),
        None => Err("SFNS variable base was not cached".into()),
    }
}

fn assert_instance_readback(span: &PreparedSpan, weight: f32) -> Result<(), String> {
    let instance = instance(span)?;
    assert_eq!(axis(instance, WEIGHT_AXIS)?, weight);
    let typeface = instance.face.typeface.as_skia();
    let readback = typeface
        .variation_design_position()
        .ok_or("readback missing")?;
    let actual = readback
        .iter()
        .map(|axis| FontVariation::new((*axis.axis).to_be_bytes(), axis.value))
        .collect::<Vec<_>>();
    assert_eq!(
        InstanceKey::new(span.font, &actual)?,
        InstanceKey::new(span.font, &instance.applied_axes)?
    );
    Ok(())
}

#[test]
fn variable_base_is_unavailable_for_binary_only_face_data() -> Result<(), String> {
    let (tree, id) = binary_variable_tree()?;
    let text = text(&tree, "binary")?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let span = text
        .layouted()
        .first()
        .ok_or("binary variable span missing")?;
    assert_eq!(span.positioned_glyphs[0].font, id);
    assert!(rasterizer.face_file(id)?.is_none());
    assert!(rasterizer.variable_instance(span, id, FONT_SIZE)?.is_none());
    Ok(())
}

fn binary_variable_tree() -> Result<(Tree, ID), String> {
    let bytes = std::fs::read("/System/Library/Fonts/SFNS.ttf")
        .map_err(|error| format!("SFNS variable fixture could not be read: {error}"))?;
    let mut database = Database::new();
    let ids = database.load_font_source(Source::Binary(Arc::new(bytes)));
    let id = *ids.first().ok_or("SFNS binary variable face unavailable")?;
    let family = &database
        .face(id)
        .and_then(|face| face.families.first())
        .ok_or("SFNS binary family unavailable")?
        .0;
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="binary" font-family="{family}" font-size="{FONT_SIZE}">Tea</text></svg>"#
    );
    let tree = Tree::from_str(
        &svg,
        &Options {
            fontdb: Arc::new(database),
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())?;
    Ok((tree, id))
}

#[path = "svg_rasterize_html_glyph_instances_variable_layout_tests.rs"]
mod variable_layout_tests;

#[path = "svg_rasterize_html_glyph_instances_optical_capture_tests.rs"]
mod optical_capture_tests;
