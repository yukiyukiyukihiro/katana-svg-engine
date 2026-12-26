use super::*;

#[test]
fn registered_variable_faces_reuse_skia_without_retaining_the_session_mapping()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::markdown::svg_rasterize::text_shaping::{
        immutable_font_mappings, stamp_path_uncached,
    };

    let path = PathBuf::from("/System/Library/Fonts/SFNS.ttf").canonicalize()?;
    let stamp = stamp_path_uncached(&path).map_err(|_| "system font stamp unavailable")?;
    let bytes = immutable_font_mappings::acquire(&path, &stamp, stamp.file_length())
        .ok_or("registered system font mapping unavailable")?;
    let mapping = Arc::downgrade(&bytes);
    let tree = variable_tree_with_source(REGULAR_AND_BOLD_SVG, Source::SharedFile(path, bytes))?;
    let regular = text(&tree, "regular")?;
    let first_rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let first = prepared(&first_rasterizer, regular)?;
    assert_native_single_face_variable(&first_rasterizer, first.font)?;
    let second_rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let second = prepared(&second_rasterizer, regular)?;
    assert_native_single_face_variable(&second_rasterizer, second.font)?;
    assert_eq!(
        first.typeface.as_skia().unique_id(),
        second.typeface.as_skia().unique_id()
    );
    assert_instance_readback(&second, REGULAR_WEIGHT)?;
    drop((first, second, first_rasterizer, second_rasterizer));
    drop(tree);
    assert!(mapping.upgrade().is_none());
    Ok(())
}

#[test]
fn unrelated_variable_path_uses_the_original_file_fallback() -> Result<(), String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/svg-engine-fixtures/upstream/resvg/tests/fonts/RobotoFlex.subset.ttf");
    let tree = variable_tree_with_source(REGULAR_AND_BOLD_SVG, Source::File(path))?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let regular = prepared(&rasterizer, text(&tree, "regular")?)?;
    let base = rasterizer
        .variable_faces
        .borrow()
        .bases
        .get(&regular.font)
        .cloned()
        .ok_or("unrelated variable base was not cached")?;
    assert!(!matches!(base, CachedTypeface::NativeSingleFaceVariable(_)));
    Ok(())
}

#[test]
fn variable_regular_and_bold_share_physical_face_without_changing_layout() -> Result<(), String> {
    let tree = variable_tree(REGULAR_AND_BOLD_SVG)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let mut font_ids = Vec::new();
    for (id, weight) in [("regular", 400.0), ("bold", 700.0)] {
        let text = text(&tree, id)?;
        let span = prepared(&rasterizer, text)?;
        assert_preserved_layout(&span, text);
        assert_instance_readback(&span, weight)?;
        font_ids.push(span.font);
    }
    assert_eq!(font_ids[0], font_ids[1]);
    assert_eq!(rasterizer.variable_faces.borrow().bases.len(), 1);
    assert_eq!(rasterizer.variable_faces.borrow().instances.len(), 2);
    Ok(())
}

fn assert_preserved_layout(span: &PreparedSpan, text: &usvg::Text) {
    let original = &text.layouted()[0].positioned_glyphs;
    assert_eq!(span.glyphs.len(), original.len());
    for (actual, original) in span.glyphs.iter().zip(original) {
        assert_eq!(actual.id, original.id);
        assert_eq!(actual.transform(), original.transform());
    }
}

#[test]
fn variable_instance_keys_reject_invalid_axes() {
    let id = ID::default();
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(InstanceKey::new(id, &[FontVariation::new(*b"wght", value)]).is_err());
    }
    assert!(InstanceKey::new(id, &[FontVariation::new(*b"wght", REGULAR_WEIGHT); 2]).is_err());
}

#[test]
fn variable_instance_key_normalizes_axis_order_and_signed_zero() -> Result<(), String> {
    let font = ID::default();
    let weight = FontVariation::new(*b"wght", REGULAR_WEIGHT);
    let positive = FontVariation::new(*b"opsz", 0.0);
    let negative = FontVariation::new(*b"opsz", -0.0);
    let first = InstanceKey::new(font, &[weight, positive])?;
    assert_eq!(first, InstanceKey::new(font, &[negative, weight])?);
    assert_ne!(
        first,
        InstanceKey::new(font, &[FontVariation::new(*b"wght", BOLD_WEIGHT), positive])?
    );
    Ok(())
}

#[test]
fn primary_variable_face_requires_one_applied_instance_across_runs() -> Result<(), String> {
    let tree = variable_tree(
        r#"<text id="regular" x="10" y="30">Tea Shop</text><text id="mixed" x="10" y="60"><tspan font-weight="400">Tea</tspan><tspan font-weight="700"> Shop</tspan></text>"#,
    )?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let regular = text(&tree, "regular")?;
    let id = regular.layouted()[0].positioned_glyphs[0].font;
    assert!(rasterizer.primary_variable_face(regular, id)?.is_some());
    let mixed = text(&tree, "mixed")?;
    assert!(mixed.layouted().len() > 1);
    assert!(rasterizer.primary_variable_face(mixed, id)?.is_none());
    Ok(())
}
