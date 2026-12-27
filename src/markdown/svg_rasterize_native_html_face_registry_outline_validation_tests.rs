use super::*;

#[test]
fn glyph_outline_ignores_an_alias_after_its_native_scope_ends() -> Result<(), String> {
    let database = crate::markdown::svg_rasterize::font::html_font_db_for_text("Helvetica", "A");
    let face = system_face()?;
    let scope = Scope::enter();
    let alias = register(&face, None).ok_or("system face was not registered")?;
    let (aliased_database, aliased_id) = aliased_face(&database, &alias)?;
    assert_no_saved_outline(&aliased_database, aliased_id);
    let (instance, glyph) = real_outline_instance(&face)?;
    assert_eq!(register(&face, Some(instance)), Some(alias));
    let outline = glyph_outline(&aliased_database, aliased_id, glyph, &[])
        .ok_or("registered native glyph outline missing")?;
    assert!(!outline.is_empty());
    drop(scope);
    assert_eq!(
        glyph_outline(&aliased_database, aliased_id, glyph, &[]),
        None
    );
    Ok(())
}

#[test]
fn glyph_outline_rejects_missing_and_nonalias_faces() -> Result<(), String> {
    let database = crate::markdown::svg_rasterize::font::html_font_db_for_text("Helvetica", "A");
    assert_eq!(
        glyph_outline(&database, resvg::usvg::fontdb::ID::dummy(), GlyphId(0), &[]),
        None
    );
    let id = database
        .faces()
        .next()
        .ok_or("font database has no ordinary face")?
        .id;
    assert_eq!(glyph_outline(&database, id, GlyphId(0), &[]), None);
    Ok(())
}

#[test]
fn glyph_outline_rejects_an_alias_with_a_different_source() -> Result<(), String> {
    let database = crate::markdown::svg_rasterize::font::html_font_db_for_text("Helvetica", "A");
    let face = system_face()?;
    let _scope = Scope::enter();
    let alias = register(&face, None).ok_or("system face was not registered")?;
    let (aliased_database, aliased_id) = aliased_face(&database, &alias)?;
    let mut mismatched = aliased_database
        .face(aliased_id)
        .cloned()
        .ok_or("aliased face disappeared")?;
    mismatched.post_script_name.push_str("-mismatch");
    let mut database = resvg::usvg::fontdb::Database::new();
    let id = database.push_face_info(mismatched);
    assert_eq!(glyph_outline(&database, id, GlyphId(0), &[]), None);
    Ok(())
}

#[test]
fn glyph_outline_rejects_an_unrepresentable_glyph_id() -> Result<(), String> {
    let database = crate::markdown::svg_rasterize::font::html_font_db_for_text("Helvetica", "A");
    let face = system_face()?;
    let _scope = Scope::enter();
    let alias = register(&face, None).ok_or("system face was not registered")?;
    let (aliased_database, aliased_id) = aliased_face(&database, &alias)?;
    assert_eq!(
        glyph_outline(
            &aliased_database,
            aliased_id,
            GlyphId(u32::from(u16::MAX) + 1),
            &[],
        ),
        None
    );
    Ok(())
}
