use super::{
    Builder, CUBIC_CONTROL_X0, CUBIC_CONTROL_X1, CUBIC_CONTROL_Y0, CUBIC_CONTROL_Y1, CUBIC_END_X,
    CUBIC_END_Y, ColorPainter, EXPECTED_CONTROL_POINT_BOUNDS, EXPECTED_OUTLINE_PATH, GlyphId,
    MOVE_X, MOVE_Y, QUAD_CONTROL_X, QUAD_CONTROL_Y, QUAD_END_X, QUAD_END_Y, VALID_OUTLINE_GLYPH,
    assert_missing_glyph_clip, finish, painter, solid_brush, truncated_outline_fixture,
};
use skrifa::{MetadataProvider, outline::OutlinePen};

#[test]
fn malformed_glyf_outline_produces_an_empty_colr_clip() -> Result<(), String> {
    let bytes = truncated_outline_fixture::FONT;
    let original = super::super::FONT_BYTES;
    assert_eq!(original.len(), bytes.len());
    assert_eq!(&original[2278..2282], &[0x37, 0x11, 0x21, 0x11]);
    assert_eq!(&bytes[2278..2282], &[0, 0, 0, 0]);
    assert_eq!(&original[..2278], &bytes[..2278]);
    assert_eq!(&original[2282..], &bytes[2282..]);
    let font = skrifa::FontRef::new(bytes).map_err(|error| error.to_string())?;
    let glyph = GlyphId::new(VALID_OUTLINE_GLYPH);
    let mut svg = super::super::writer();
    let mut path = String::new();
    assert_malformed_outline_draw(&font, glyph, &mut path)?;
    let mut painter = painter(&font, &mut svg, &mut path);
    painter.push_clip_glyph(glyph);
    assert_missing_glyph_clip(&painter)?;
    painter.fill(solid_brush());
    painter.pop_clip();
    assert!(!finish(svg).contains("fill=\"rgb(17, 34, 51)\""));
    Ok(())
}

fn assert_malformed_outline_draw(
    font: &skrifa::FontRef<'_>,
    glyph: GlyphId,
    path: &mut String,
) -> Result<(), String> {
    use skrifa::{
        instance::{LocationRef, Size},
        outline::DrawSettings,
    };
    let outline = font
        .outline_glyphs()
        .get(glyph)
        .ok_or("outline metadata missing")?;
    assert!(
        outline
            .draw(
                DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                &mut Builder::new(path)
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn empty_outline_builder_has_no_bounds_and_finish_is_noop() -> Result<(), String> {
    let mut path = String::new();
    let bounds = {
        let mut builder = Builder::new(&mut path);
        let bounds = builder.bounds();
        builder.finish();
        bounds
    };
    if bounds.is_some() {
        return Err("empty outline builder must not have bounds".to_owned());
    }
    if !path.is_empty() {
        return Err("finishing an empty outline must leave its path empty".to_owned());
    }
    Ok(())
}

#[test]
fn outline_builder_keeps_control_points_in_path_and_conservative_bounds() -> Result<(), String> {
    let mut path = String::new();
    let bounds = control_point_outline(&mut path)
        .ok_or_else(|| "outline commands must produce bounds".to_owned())?;
    assert_control_point_bounds(bounds)?;
    if path != EXPECTED_OUTLINE_PATH {
        return Err(format!("outline command sequence mismatch: {path}"));
    }
    Ok(())
}

fn control_point_outline(path: &mut String) -> Option<tiny_skia_path::Rect> {
    let mut builder = Builder::new(path);
    builder.move_to(MOVE_X, MOVE_Y);
    builder.quad_to(QUAD_CONTROL_X, QUAD_CONTROL_Y, QUAD_END_X, QUAD_END_Y);
    builder.curve_to(
        CUBIC_CONTROL_X0,
        CUBIC_CONTROL_Y0,
        CUBIC_CONTROL_X1,
        CUBIC_CONTROL_Y1,
        CUBIC_END_X,
        CUBIC_END_Y,
    );
    builder.close();
    builder.finish();
    builder.bounds()
}

fn assert_control_point_bounds(bounds: tiny_skia_path::Rect) -> Result<(), String> {
    if (bounds.left(), bounds.top(), bounds.right(), bounds.bottom())
        != EXPECTED_CONTROL_POINT_BOUNDS
    {
        return Err(format!("control-point bounds mismatch: {bounds:?}"));
    }
    Ok(())
}
