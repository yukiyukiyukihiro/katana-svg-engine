use super::*;

#[test]
fn variable_paint_rejects_another_instance_of_the_same_font() -> Result<(), String> {
    use super::super::super::super::paint::{PaintCaptureScope, draw_span};

    let tree = variable_tree(REGULAR_AND_BOLD_SVG)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let regular = prepared(&rasterizer, text(&tree, "regular")?)?;
    let bold = prepared(&rasterizer, text(&tree, "bold")?)?;
    assert_eq!(regular.font, bold.font);
    let regular_face = instance(&regular)?.face.typeface.as_skia();
    let bold_face = instance(&bold)?.face.typeface.as_skia();
    assert_ne!(regular_face.unique_id(), bold_face.unique_id());

    let mut surface = skia_safe::surfaces::raster_n32_premul((WIDTH as i32, HEIGHT as i32))
        .ok_or("variable paint surface unavailable")?;
    let capture = PaintCaptureScope::enter();
    let result = draw_span(surface.canvas(), &regular, bold_face, 1.0);
    assert_eq!(
        result,
        Err("variable paint typeface differs from the measured instance".into())
    );
    assert!(capture.snapshot().events.is_empty());
    draw_span(surface.canvas(), &regular, regular_face, 1.0)?;
    assert_eq!(capture.snapshot().events.len(), 1);
    Ok(())
}

#[test]
fn static_font_without_axes_skips_variable_instance() -> Result<(), String> {
    let tree = fixture_tree(STATIC_FONT, None, 'A')?;
    let (text, span, id) = target_span(&tree)?;
    let (_, design) = html_glyph_variations::resolve_design(
        tree.fontdb(),
        id,
        &span.variations,
        span.font_optical_sizing,
        FONT_SIZE,
    )?;
    assert!(design.is_empty());
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    assert!(rasterizer.face_file(id)?.is_some());
    assert!(rasterizer.variable_instance(span, id, FONT_SIZE)?.is_none());
    assert!(rasterizer.primary_variable_face(text, id)?.is_none());
    Ok(())
}

#[test]
fn variation_resolution_rejects_invalid_size_and_missing_face() -> Result<(), String> {
    let tree = fixture_tree(STATIC_FONT, None, 'A')?;
    let (_, span, id) = target_span(&tree)?;
    let expected_size = format!("invalid variation font size for face {id:?}");
    for size in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let error = html_glyph_variations::resolve_design(
            tree.fontdb(),
            id,
            &span.variations,
            span.font_optical_sizing,
            size,
        )
        .err();
        assert_eq!(error.as_deref(), Some(expected_size.as_str()), "{size}");
    }
    let empty = Database::new();
    let error = html_glyph_variations::resolve_design(
        &empty,
        id,
        &span.variations,
        span.font_optical_sizing,
        FONT_SIZE,
    )
    .err();
    assert_eq!(
        error,
        Some(format!("font face data unavailable for {id:?}"))
    );
    Ok(())
}

#[test]
fn variation_resolution_rejects_duplicate_and_nonfinite_axes() -> Result<(), String> {
    let tree = fixture_tree(STATIC_FONT, None, 'A')?;
    let (_, span, id) = target_span(&tree)?;
    let duplicate = [FontVariation::new(*b"wght", 400.0); 2];
    let nonfinite = [FontVariation::new(*b"wght", f32::INFINITY)];
    for (variations, message) in [
        (duplicate.as_slice(), "duplicate variation axis"),
        (nonfinite.as_slice(), "non-finite variation value"),
    ] {
        let result = html_glyph_variations::resolve_design(
            tree.fontdb(),
            id,
            variations,
            span.font_optical_sizing,
            FONT_SIZE,
        );
        assert!(result.is_err_and(|error| error.contains(message)));
    }
    Ok(())
}

#[test]
fn variation_resolution_rejects_a_corrupted_file_and_recovers() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let fixture = create(directory.path().join("fixture.ttf"), FONT_BYTES)
        .map_err(|error| error.to_string())?;
    let resolve = || {
        html_glyph_variations::resolve_design(
            &fixture.database,
            fixture.face_id,
            &[],
            usvg::FontOpticalSizing::None,
            FONT_SIZE,
        )
    };
    let expected = resolve()?;
    let normalized =
        || html_glyph_variations::normalized_coords(&fixture.database, fixture.face_id, &[]);
    let expected_normalized = normalized()?;
    let corrupt = b"bad font";
    let parse_error = FontRef::new(corrupt).err().ok_or("invalid font parsed")?;
    std::fs::write(&fixture.path, corrupt).map_err(|error| error.to_string())?;
    assert_eq!(resolve().err(), Some(parse_error.to_string()));
    assert_eq!(normalized().err(), Some(parse_error.to_string()));
    std::fs::write(&fixture.path, FONT_BYTES).map_err(|error| error.to_string())?;
    assert_eq!(resolve()?, expected);
    assert_eq!(normalized()?, expected_normalized);
    Ok(())
}
