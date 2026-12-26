use super::super::super::composite::TextRasterizer;
use super::super::single_horizontal_alignment;
use super::super::{ALPHA_CHANNEL, HtmlGlyphRasterizer, Prepared, RGBA_CHANNELS};
use resvg::usvg::{self, Node, Options, Tree};
use std::sync::Arc;
use tiny_skia::{Pixmap, Transform};

pub(super) const FIXTURE_WIDTH: u32 = 160;
pub(super) const FIXTURE_HEIGHT: u32 = 80;

pub(super) fn parse_text(
    database: usvg::fontdb::Database,
    family: &str,
    weight: u16,
    stroke: bool,
) -> Result<(Tree, usize), String> {
    parse_text_content(database, family, weight, stroke, "Ag", "")
}

pub(super) fn parse_text_content(
    database: usvg::fontdb::Database,
    family: &str,
    weight: u16,
    stroke: bool,
    content: &str,
    attributes: &str,
) -> Result<(Tree, usize), String> {
    let svg = fixture_svg(family, weight, stroke, content, attributes);
    let options = Options {
        fontdb: Arc::new(database),
        ..Options::default()
    };
    let tree = Tree::from_str(&svg, &options).map_err(|error| error.to_string())?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("fixture text node missing".to_string());
    };
    let ids = text
        .layouted()
        .iter()
        .flat_map(|span| span.positioned_glyphs.iter())
        .map(|glyph| glyph.id.0)
        .collect::<Vec<_>>();
    if ids.is_empty() || ids.contains(&0) {
        return Err(format!("unexpected fixture glyph IDs: {ids:?}"));
    }
    Ok((tree, ids.len()))
}

fn fixture_svg(family: &str, weight: u16, stroke: bool, content: &str, attributes: &str) -> String {
    let stroke = if stroke { r#" stroke="black""# } else { "" };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{FIXTURE_WIDTH}" height="{FIXTURE_HEIGHT}">
          <text id="run" x="0" y="40" font-family="{family}" font-weight="{weight}" font-size="28" fill="black"{stroke}{attributes}>{content}</text>
        </svg>"#
    )
}

pub(super) fn alpha_bounds(pixmap: &Pixmap) -> Option<(u32, u32)> {
    let mut min_x = pixmap.width();
    let mut max_x = 0;
    for (index, pixel) in pixmap
        .data()
        .as_chunks::<RGBA_CHANNELS>()
        .0
        .iter()
        .enumerate()
    {
        if pixel[ALPHA_CHANNEL] == 0 {
            continue;
        }
        let x = index as u32 % pixmap.width();
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    (min_x <= max_x).then_some((min_x, max_x))
}

pub(super) fn render_bounds(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    text: &usvg::Text,
    transform: Transform,
    pixmap: &mut Pixmap,
) -> Result<Option<(u32, u32)>, String> {
    {
        let mut target = pixmap.as_mut();
        assert!(rasterizer.render(text, transform, &mut target)?);
    }
    Ok(alpha_bounds(pixmap))
}

pub(super) fn assert_unsupported(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    text: &usvg::Text,
    pixmap: &mut Pixmap,
) -> Result<(), String> {
    let before = pixmap.data().to_vec();
    {
        let mut target = pixmap.as_mut();
        assert!(!rasterizer.render(text, Transform::identity(), &mut target)?);
    }
    assert_eq!(before, pixmap.data());
    Ok(())
}

pub(super) fn assert_glyph_count(text: &usvg::Text, expected: usize) {
    let actual = text
        .layouted()
        .iter()
        .flat_map(|span| span.positioned_glyphs.iter())
        .count();
    assert_eq!(actual, expected);
    assert!(actual > 0);
}

pub(super) fn assert_alignment_ready(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    text: &usvg::Text,
) -> Result<(), String> {
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("static fixture was not prepared".to_string());
    };
    let [span] = spans.as_slice() else {
        return Err("static fixture did not produce exactly one prepared span".to_string());
    };
    assert_eq!(single_horizontal_alignment(text, span), Some(0.0));
    Ok(())
}
