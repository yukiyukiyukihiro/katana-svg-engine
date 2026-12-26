use super::super::Policy;
use crate::markdown::svg_rasterize::{
    font::html_font_db_for_text, html_glyph::HtmlGlyphRasterizer,
};
use resvg::usvg::{Node, Options, Tree};

pub(super) enum MiddlePolicyCase {
    BinaryOnlyFace,
    MixedRequestedFonts,
}

pub(super) fn assert_rejected_middle_policy(
    tree: &Tree,
    missing_message: &str,
    case: MiddlePolicyCase,
) -> Result<(), String> {
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err(missing_message.to_owned());
    };
    if matches!(case, MiddlePolicyCase::MixedRequestedFonts) {
        assert!(text.chunks()[0].spans().len() > 1);
    }
    assert!(super::super::super::uniform_policy(text).is_some());
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    assert!(super::super::super::resolved_policy(&rasterizer, text)?.is_none());
    Ok(())
}

#[cfg(target_os = "macos")]
pub(super) fn prepared_architecture_origin()
-> Result<(Policy, super::super::super::super::PreparedSpan), String> {
    let tree = architecture_origin_tree()?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("middle origin text missing".to_owned());
    };
    if text.chunks().len() != 1 || text.chunks()[0].spans().len() != 1 {
        return Err("middle origin must use one source span".to_owned());
    }
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let policy = super::super::super::resolved_policy(&rasterizer, text)?
        .ok_or("middle origin policy rejected".to_owned())?;
    let super::super::super::super::Prepared::Ready(mut spans) = rasterizer.prepare(text)? else {
        return Err("middle origin text was not prepared".to_owned());
    };
    let span = spans.pop().ok_or("middle origin span missing")?;
    if !spans.is_empty() {
        return Err("middle origin prepared multiple spans".to_owned());
    }
    let primary_shift = policy
        .primary_shift
        .ok_or("middle origin policy omitted primary correction")?;
    assert_eq!(span.baseline_shift, primary_shift);
    Ok((policy, span))
}

#[cfg(target_os = "macos")]
pub(super) fn middle_fixture_tree(
    source: &str,
    font_families: &str,
    sample: &str,
) -> Result<Tree, String> {
    let database = html_font_db_for_text(font_families, sample);
    Tree::from_str(
        source,
        &Options {
            fontdb: database,
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
pub(super) fn architecture_cache_tree() -> Result<Tree, String> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><text id="run" x="0" y="20" dy="1" dominant-baseline="middle"><tspan font-family="Trebuchet MS" font-size="{size}">SVG</tspan><tspan font-family="Trebuchet MS" font-size="{size}"> cache</tspan></text></svg>"#,
        size = super::ARCHITECTURE_CACHE_SPAN_FONT_SIZE,
    );
    middle_fixture_tree(&source, "Trebuchet MS", "SVG cache")
}

#[cfg(target_os = "macos")]
pub(super) fn architecture_origin_tree() -> Result<Tree, String> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><text id="run" y="{text_y}" transform="scale({scale})" dominant-baseline="middle"><tspan x="0" y="{tspan_y}em" dy="{tspan_dy}em" font-family="Trebuchet MS" font-size="{font_size}">Markdown</tspan></text></svg>"#,
        text_y = super::ARCHITECTURE_TEXT_Y,
        scale = super::ARCHITECTURE_CSS_SCALE,
        tspan_y = super::ARCHITECTURE_TSPAN_Y_EM,
        tspan_dy = super::ARCHITECTURE_TSPAN_DY_EM,
        font_size = super::ARCHITECTURE_SOURCE_FONT_SIZE,
    );
    middle_fixture_tree(&source, "Trebuchet MS", "Markdown")
}
