use super::super::additional_middle_layout_supported;
use crate::markdown::svg_rasterize::{
    GeneratedClipProvenance,
    provenance::{self, AuthoredTextContext},
};
use resvg::usvg::{Node, Options, Text, Tree};

pub(super) fn assert_additional_rejected(body: &str, attributes: &str) -> Result<(), String> {
    let tree = fixture(body, attributes)?;
    assert!(
        !additional_middle_layout_supported(text(&tree)?),
        "{body} {attributes}"
    );
    Ok(())
}

#[cfg(target_os = "macos")]
pub(super) fn primary_shift(
    tree: &Tree,
    context: Option<&AuthoredTextContext>,
) -> Result<f32, String> {
    let rasterizer = rasterizer(tree, context);
    super::super::super::resolved_policy(&rasterizer, text(tree)?)?
        .and_then(|policy| policy.primary_shift)
        .ok_or_else(|| "middle primary correction missing".to_owned())
}

#[cfg(target_os = "macos")]
pub(super) fn assert_prepared_line_origins(
    tree: &Tree,
    context: &AuthoredTextContext,
    expected: f32,
    count: usize,
) -> Result<(), String> {
    let rasterizer = rasterizer(tree, Some(context));
    let super::super::super::super::Prepared::Ready(spans) = rasterizer.prepare(text(tree)?)?
    else {
        return Err("middle line fixture was not prepared".to_owned());
    };
    assert_eq!(spans.len(), count);
    let mut origins = Vec::new();
    for span in spans {
        origins.push(prepared_origin(&span, expected)?);
    }
    assert_eq!(origins.len(), count);
    assert_line_gaps(&origins);
    Ok(())
}

#[cfg(target_os = "macos")]
fn prepared_origin(
    span: &super::super::super::super::PreparedSpan,
    expected: f32,
) -> Result<(f32, f32), String> {
    assert_eq!(span.baseline_shift, expected);
    let glyph = span.glyphs.first().ok_or("middle line glyph missing")?;
    let raw_y = glyph.transform().ty;
    let painted = super::super::super::super::paint::normalized_transform(span, glyph, 1.0);
    assert_eq!(painted.ty, raw_y + expected);
    Ok((raw_y, painted.ty))
}

#[cfg(target_os = "macos")]
fn assert_line_gaps(origins: &[(f32, f32)]) {
    for pair in origins.windows(super::MULTILINE_CHUNK_COUNT) {
        let first = pair[0];
        let second = pair[1];
        let raw_gap = second.0 - first.0;
        let painted_gap = second.1 - first.1;
        let rounding_bound = first.1.abs().max(second.1.abs()) * f32::EPSILON;
        assert!((raw_gap - super::LINE_ADVANCE).abs() <= rounding_bound);
        assert!((painted_gap - raw_gap).abs() <= rounding_bound);
    }
}

#[cfg(target_os = "macos")]
pub(super) fn rasterizer<'a>(
    tree: &'a Tree,
    context: Option<&'a AuthoredTextContext>,
) -> super::super::super::super::HtmlGlyphRasterizer<'a> {
    match context {
        Some(context) => {
            super::super::super::super::HtmlGlyphRasterizer::with_resvg_text_and_source_context(
                tree.fontdb(),
                std::collections::HashSet::new(),
                context,
            )
        }
        None => super::super::super::super::HtmlGlyphRasterizer::new(tree.fontdb()),
    }
}

pub(super) fn assert_proven_admission(
    tree: &Tree,
    body: &str,
    attributes: &str,
) -> Result<(), String> {
    let text = text(tree)?;
    assert!(super::super::super::has_nested_middle_candidate(tree));
    assert!(super::super::super::uniform_policy(text).is_none());
    let context = authored_context(body, attributes, super::FONT_FAMILY)?;
    assert!(!context.matches(text));
    assert!(context.matches_additional(text));
    let admitted = super::super::super::policy::uniform_policy_with_context(
        text,
        false,
        context.matches_additional(text),
    );
    assert!(admitted.is_some());
    Ok(())
}

pub(super) fn authored_context(
    body: &str,
    attributes: &str,
    family: &str,
) -> Result<AuthoredTextContext, String> {
    provenance::authored_svg_context(
        &source(body, attributes, family),
        &GeneratedClipProvenance::default(),
        false,
    )
    .map(|context| context.text)
    .map_err(|error| error.to_string())
}

pub(super) fn text(tree: &Tree) -> Result<&Text, String> {
    match tree.node_by_id("run") {
        Some(Node::Text(text)) => Ok(text),
        _ => Err("middle lane text missing".to_owned()),
    }
}

pub(super) fn fixture(body: &str, attributes: &str) -> Result<Tree, String> {
    let mut database = resvg::usvg::fontdb::Database::new();
    database.load_font_data(crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES.to_vec());
    parse(
        body,
        attributes,
        super::FONT_FAMILY,
        std::sync::Arc::new(database),
    )
}

#[cfg(target_os = "macos")]
pub(super) fn file_fixture(body: &str, attributes: &str) -> Result<Tree, String> {
    let database = crate::markdown::svg_rasterize::font::html_font_db_for_text(
        "Trebuchet MS, Hiragino Kaku Gothic ProN",
        "ABCDEF動物",
    );
    parse(body, attributes, super::FILE_FONT_FAMILY, database)
}

fn parse(
    body: &str,
    attributes: &str,
    family: &str,
    database: std::sync::Arc<resvg::usvg::fontdb::Database>,
) -> Result<Tree, String> {
    Tree::from_str(
        &source(body, attributes, family),
        &Options {
            fontdb: database,
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())
}

pub(super) fn source(body: &str, attributes: &str, family: &str) -> String {
    format!(
        "<svg xmlns='http://www.w3.org/2000/svg'><text id='run' x='0' y='{first}' \
         font-family='{family}' font-size='{size}' dominant-baseline='middle' \
         {attributes}>{body}</text></svg>",
        first = super::FIRST_BASELINE,
        size = super::FONT_SIZE,
    )
}
