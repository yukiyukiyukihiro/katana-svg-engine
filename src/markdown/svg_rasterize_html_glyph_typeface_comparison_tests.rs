use super::*;

pub(super) fn compare_typefaces(
    database: &Database,
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
    file: &skia_safe::Typeface,
    system: &skia_safe::Typeface,
    family: &str,
    weight: Weight,
) -> Result<(), String> {
    let file_source =
        physical_source(database, rasterizer, id, file)?.ok_or("file typeface data unavailable")?;
    let system_source = physical_source(database, rasterizer, id, system)?;
    if !file_source.bytes_equal || !file_source.index_equal {
        return Err("file typeface differs from its physical fontdb source".to_string());
    }
    let metrics = combined_typeface_metrics(database, id, file, system, family, weight)?;
    let face = database
        .face(id)
        .ok_or_else(|| "fontdb face disappeared".to_string())?;
    report_typeface(
        face,
        file,
        system,
        file_source,
        system_source,
        &metrics,
        weight,
    );
    Ok(())
}

pub(super) fn combined_typeface_metrics(
    database: &Database,
    id: ID,
    file: &skia_safe::Typeface,
    system: &skia_safe::Typeface,
    family: &str,
    weight: Weight,
) -> Result<TypefaceMetrics, String> {
    let mut metrics = typeface_metrics(file, system)?;
    let upem = file
        .units_per_em()
        .ok_or("file typeface units-per-em unavailable")? as f32;
    metrics.pixel_delta = glyph_pixel_delta(database, id, file, system, family, weight, upem)?;
    Ok(metrics)
}

fn glyph_pixel_delta(
    database: &Database,
    id: ID,
    file: &skia_safe::Typeface,
    system: &skia_safe::Typeface,
    family: &str,
    weight: Weight,
    upem: f32,
) -> Result<(usize, u8), String> {
    let tree = parse_pixel_tree(database, family, weight)?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("pixel fixture text missing".to_string());
    };
    let prepared = prepare_pixel_span(text, id, upem, file)?;
    let file_pixels = draw_pixels(&prepared, file)?;
    let system_pixels = draw_pixels(&prepared, system)?;
    Ok(pixel_difference(&file_pixels, &system_pixels))
}
fn typeface_metrics(
    file: &skia_safe::Typeface,
    system: &skia_safe::Typeface,
) -> Result<TypefaceMetrics, String> {
    let file_font = Font::new(file.clone(), SAMPLE_FONT_SIZE);
    let system_font = Font::new(system.clone(), SAMPLE_FONT_SIZE);
    let file_glyphs = file_font.text_to_glyphs_vec(SAMPLE);
    let system_glyphs = system_font.text_to_glyphs_vec(SAMPLE);
    if file_glyphs.is_empty() || system_glyphs.is_empty() {
        return Err("typeface produced no glyphs".to_string());
    }
    if file_glyphs.contains(&0) || system_glyphs.contains(&0) {
        return Err("typeface produced a missing glyph".to_string());
    }
    if file_glyphs.len() != system_glyphs.len() {
        return Err("typefaces produced different glyph counts".to_string());
    }
    let file_width = file_font.measure_text(SAMPLE, None).0;
    let system_width = system_font.measure_text(SAMPLE, None).0;
    Ok(TypefaceMetrics {
        file_glyph_count: file_glyphs.len(),
        system_glyph_count: system_glyphs.len(),
        width_delta: file_width - system_width,
        pixel_delta: (0, 0),
    })
}
