use super::{near, parse, text, usvg};

#[path = "svg_engine_text_layout_spacing_behavior_tests.rs"]
mod spacing_behavior_tests;
#[path = "svg_engine_text_layout_text_length_tests.rs"]
mod text_length_tests;

fn pair(
    tree: &usvg::Tree,
) -> Result<
    (
        &usvg::layout::PositionedGlyph,
        &usvg::layout::PositionedGlyph,
    ),
    String,
> {
    let span = text(tree)?.layouted().first().ok_or("span missing")?;
    match span.positioned_glyphs.as_slice() {
        [first, second] => Ok((first, second)),
        _ => Err("expected two glyphs".to_owned()),
    }
}

fn positioned_glyphs(tree: &usvg::Tree) -> Result<&[usvg::layout::PositionedGlyph], String> {
    text(tree)?
        .layouted()
        .first()
        .map(|span| span.positioned_glyphs.as_slice())
        .ok_or_else(|| "span missing".to_owned())
}
