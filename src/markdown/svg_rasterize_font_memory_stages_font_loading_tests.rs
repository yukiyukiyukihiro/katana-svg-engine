use super::*;

pub(super) fn acquire_font_database() -> std::sync::Arc<Database> {
    let database_started = Instant::now();
    let database = super::super::super::super::font::html_font_db_for_text(FAMILY, SAMPLE);
    let database_elapsed_ns = database_started.elapsed().as_nanos();
    emit_stage(
        "font-database",
        database_elapsed_ns,
        json!({"total_faces": database.len()}),
    );
    let snapshot_started = Instant::now();
    let memory = html_font_memory_snapshot(&database);
    emit_stage(
        "font-database-memory-snapshot",
        snapshot_started.elapsed().as_nanos(),
        json!({
            "owned_font_bytes": memory.owned_font_bytes,
            "system_font_file_faces": memory.system_font_file_faces,
            "total_faces": memory.total_faces,
        }),
    );
    database
}

pub(super) fn profile_selected_font(database: &Database) -> Result<(), Box<dyn std::error::Error>> {
    let source_started = Instant::now();
    let source = selected_physical_font(database)?;
    emit_source_stage(&source, source_started.elapsed().as_nanos());
    let (_manager, typeface) = load_selected_typeface(&source)?;
    let proof_started = Instant::now();
    assert_typeface_source(&typeface, &source)?;
    emit_stage(
        "physical-source-proof",
        proof_started.elapsed().as_nanos(),
        json!({
            "typeface_unique_id": typeface.unique_id(),
            "postscript_name": typeface.post_script_name(),
        }),
    );
    let draw = draw_first_glyph(&typeface)?;
    emit_stage(
        "first-glyph-draw",
        draw.elapsed_ns,
        json!({"glyph_ids": draw.glyph_ids, "pixel_sha256": draw.pixel_sha256}),
    );
    Ok(())
}

pub(super) fn load_selected_typeface(
    source: &PhysicalFont,
) -> Result<(FontMgr, skia_safe::Typeface), Box<dyn std::error::Error>> {
    let manager_started = Instant::now();
    let manager = FontMgr::default();
    emit_stage(
        "skia-font-manager-default",
        manager_started.elapsed().as_nanos(),
        json!({}),
    );
    let data_started = Instant::now();
    let data = Data::new_copy(&source.bytes);
    emit_stage(
        "skia-data-copy",
        data_started.elapsed().as_nanos(),
        json!({"bytes": source.bytes.len()}),
    );
    let typeface = create_physical_typeface(&manager, data, source.index)?;
    Ok((manager, typeface))
}

fn create_physical_typeface(
    manager: &FontMgr,
    data: Data,
    index: u32,
) -> Result<skia_safe::Typeface, Box<dyn std::error::Error>> {
    let typeface_started = Instant::now();
    let typeface = manager
        .new_from_data(data, Some(index))
        .ok_or("Skia could not load selected physical font")?;
    emit_stage(
        "skia-new-from-data",
        typeface_started.elapsed().as_nanos(),
        json!({
            "unique_id": typeface.unique_id(),
            "postscript_name": typeface.post_script_name(),
        }),
    );
    Ok(typeface)
}
