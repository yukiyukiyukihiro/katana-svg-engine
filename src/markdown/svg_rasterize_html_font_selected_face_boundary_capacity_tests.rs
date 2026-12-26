use super::*;

fn assert_capacity_metadata(original: &Database, before: &FaceSnapshot, after: &Database) {
    use resvg::usvg::fontdb::Family;
    assert_eq!(before.len(), after.len());
    assert!(before.iter().zip(after.faces()).all(|(left, right)| {
        crate::markdown::svg_rasterize::font::html::proof::same_face(left, right)
    }));
    for family in [
        Family::Serif,
        Family::SansSerif,
        Family::Cursive,
        Family::Fantasy,
        Family::Monospace,
    ] {
        assert_eq!(original.family_name(&family), after.family_name(&family));
    }
}

fn assert_single_capacity_alias(
    context: &Context,
    database: &Arc<Database>,
    alias: ID,
) -> Result<(), String> {
    let locked = context.state.lock().map_err(|_| "state poisoned")?;
    let state = locked.as_ref().ok_or("capacity state missing")?;
    assert_eq!(state.aliases.len(), 1);
    let retained = state.aliases.first().ok_or("capacity alias missing")?;
    assert_eq!(retained.face.id, alias);
    assert!(retained.in_database(database));
    assert!(seal::database_current(
        &context.original,
        database,
        &state.aliases
    ));
    assert!(context.proof.current(&context.original));
    Ok(())
}

fn assert_capacity_shared_face(
    context: &Context,
    database: &Database,
    origin: ID,
    alias: ID,
) -> Result<fixture::WeakBytes, String> {
    let original = context
        .original
        .face(origin)
        .ok_or("capacity original missing")?;
    let actual = database
        .face(alias)
        .ok_or("capacity mapped alias missing")?;
    let Source::SharedFile(path, data) = &actual.source else {
        return Err("capacity append did not use SharedFile".into());
    };
    assert!(matches!(&original.source, Source::File(original_path) if path == original_path));
    let mut expected = original.clone();
    expected.id = alias;
    expected.source = actual.source.clone();
    assert!(crate::markdown::svg_rasterize::font::html::proof::same_face(&expected, actual));
    assert_ne!(origin, alias);
    Ok(Arc::downgrade(data))
}

fn reject_append_and_reuse(
    context: &Context,
    database: &mut Arc<Database>,
    origin: ID,
    alias: ID,
) -> Result<(), String> {
    let mut origins = context.original.faces();
    assert_eq!(origins.next().ok_or("first origin missing")?.id, origin);
    let next = origins.next().ok_or("next origin missing")?.id;
    let before: FaceSnapshot = database.faces().cloned().collect();
    let namespace = Arc::downgrade(database);
    assert_eq!(context.render_face(database, next, None), None);
    assert!(std::sync::Weak::ptr_eq(
        &namespace,
        &Arc::downgrade(database)
    ));
    assert_eq!(database.len(), MAX_REGISTERED_FACES);
    assert_capacity_metadata(&context.original, &before, database);
    assert_single_capacity_alias(context, database, alias)?;
    assert_eq!(context.render_face(database, origin, None), Some(alias));
    assert_capacity_metadata(&context.original, &before, database);
    assert_single_capacity_alias(context, database, alias)?;
    assert!(context.finish(database));
    Ok(())
}

fn capacity_mapping_lifetime(context: &Context, origin: ID) -> Result<(), String> {
    let attempt = context.begin().ok_or("capacity File attempt missing")?;
    let mut database = Arc::new(context.original.as_ref().clone());
    assert_eq!(database.len(), MAX_REGISTERED_FACES - 1);
    let prefix: FaceSnapshot = database.faces().cloned().collect();
    let alias = context
        .render_face(&mut database, origin, None)
        .ok_or("capacity append rejected")?;
    assert_eq!(database.len(), MAX_REGISTERED_FACES);
    assert!(prefix.iter().zip(database.faces()).all(|(left, right)| {
        crate::markdown::svg_rasterize::font::html::proof::same_face(left, right)
    }));
    let weak = assert_capacity_shared_face(context, &database, origin, alias)?;
    reject_append_and_reuse(context, &mut database, origin, alias)?;
    drop(database);
    assert!(weak.upgrade().is_some());
    drop(attempt);
    assert!(weak.upgrade().is_none());
    assert!(!context.finish(&context.original));
    assert_state_empty(context)?;
    Ok(())
}

#[test]
fn selected_file_alias_at_capacity_rejects_append_but_preserves_reuse_and_drop()
-> Result<(), String> {
    /* WHY: 実ファイルは検証scopeの終了まで保持し、fixture消去によるretryを混ぜない。 */
    let fixture = Fixture::new()?;
    let (database, proof, origin) = file_capacity_context(&fixture)?;
    let weak = Arc::downgrade(&database);
    let context =
        Context::new(database, proof, "AB".into()).ok_or("File capacity context missing")?;
    SvgRasterizeOps::with_html_font_render_scope(|| capacity_mapping_lifetime(&context, origin))?;
    assert_state_empty(&context)?;
    drop(context);
    assert!(weak.upgrade().is_none());
    Ok(())
}
