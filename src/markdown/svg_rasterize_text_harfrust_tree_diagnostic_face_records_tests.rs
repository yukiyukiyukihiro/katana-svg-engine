use super::*;

pub(super) fn observe_tree_case(tree: &usvg::Tree, text: &str, weight: u16) -> Result<Value> {
    let node = tree.node_by_id("run").ok_or("diagnostic text missing")?;
    let usvg::Node::Text(text_node) = node else {
        return Err("diagnostic node is not text".into());
    };
    let span = text_node
        .layouted()
        .first()
        .ok_or("diagnostic span missing")?;
    let face_id = span
        .positioned_glyphs
        .first()
        .ok_or("diagnostic glyph missing")?
        .font;
    let (harfrust, usvg_glyphs, metrics) = collect_case_metrics(tree, span, face_id, text, weight)?;
    let face = tree.fontdb().face(face_id).map(face_record);
    Ok(json!({
        "text": text,
        "weight": weight,
        "face_id": format!("{:?}", face_id),
        "face": face,
        "harfrust": harfrust,
        "usvg": usvg_glyphs,
        "usvg_metrics": metrics,
        "glyph_count_equal": harfrust.len() == span.positioned_glyphs.len(),
    }))
}

fn collect_case_metrics(
    tree: &usvg::Tree,
    span: &usvg::layout::Span,
    face_id: usvg::fontdb::ID,
    text: &str,
    weight: u16,
) -> Result<GlyphMetricRecords> {
    let face = face_cache::font_for_face(tree.fontdb(), face_id)
        .ok_or("Trebuchet face bytes unavailable")?;
    let shape = FontShape::new(DIAGNOSTIC_FONT_SIZE, weight, false);
    let buffer = shape_font(&face, text, shape, None).ok_or("Harfrust shaping failed")?;
    let harfrust = harfrust_records(&buffer);
    let usvg = usvg_records(span);
    assert_glyph_positions(&harfrust, &span.positioned_glyphs, text)?;
    Ok((
        harfrust,
        usvg,
        metrics_record(tree.fontdb(), face_id, text, shape)?,
    ))
}

fn face_record(face: &usvg::fontdb::FaceInfo) -> Value {
    json!({
        "families": face.families.iter().map(|(family, _)| family).collect::<Vec<_>>(),
        "weight": face.weight.0,
    })
}

pub(super) fn harfrust_records(buffer: &harfrust::Buffer) -> Vec<Value> {
    buffer
        .glyph_infos()
        .iter()
        .zip(buffer.glyph_positions())
        .map(|(info, position)| {
            json!({
                "glyph_id": info.glyph_id,
                "x_advance": position.x_advance as f32 / HARFRUST_SCALE,
                "y_advance": position.y_advance as f32 / HARFRUST_SCALE,
                "x_offset": position.x_offset as f32 / HARFRUST_SCALE,
                "y_offset": position.y_offset as f32 / HARFRUST_SCALE,
            })
        })
        .collect()
}

fn usvg_records(span: &usvg::layout::Span) -> Vec<Value> {
    span.positioned_glyphs
        .iter()
        .map(|glyph| {
            let transform = glyph.transform();
            json!({
                "glyph_id": glyph.id.0,
                "font_id": format!("{:?}", glyph.font),
                "text": glyph.text,
                "tx": transform.tx,
                "ty": transform.ty,
            })
        })
        .collect()
}

fn metrics_record(
    database: &usvg::fontdb::Database,
    face_id: usvg::fontdb::ID,
    text: &str,
    shape: FontShape,
) -> Result<Value> {
    let (metrics, ink) = shape_svg_run_metrics_with_face(database, face_id, text, shape, true)
        .ok_or("usvg run metrics failed")?;
    Ok(json!({
        "advance": metrics.advance,
        "ascent": metrics.ascent,
        "descent": metrics.descent,
        "layout_ascent": metrics.layout_ascent,
        "ink_bounds": metrics.ink_bounds,
        "ink_diagnostic": ink.map(|value| json!({
            "bounds": value.bounds,
            "glyphs_without_extents": value.glyphs_without_extents,
        })),
    }))
}

fn assert_glyph_positions(
    harfrust: &[Value],
    usvg: &[usvg::layout::PositionedGlyph],
    text: &str,
) -> Result<()> {
    if harfrust.len() != usvg.len() {
        return Err(format!("glyph count mismatch for {text}").into());
    }
    let mut x = 0.0_f32;
    for (harfrust, usvg) in harfrust.iter().zip(usvg) {
        let glyph_id = harfrust["glyph_id"].as_u64().ok_or("glyph ID missing")?;
        let advance = harfrust["x_advance"].as_f64().ok_or("advance missing")? as f32;
        let offset = harfrust["x_offset"].as_f64().ok_or("offset missing")? as f32;
        let positioned_x = x + offset;
        if glyph_id != u64::from(usvg.id.0)
            || (positioned_x - usvg.transform().tx).abs() > GLYPH_POSITION_TOLERANCE
        {
            return Err(format!(
                "glyph position mismatch for {text}: id {glyph_id}/{} x {positioned_x}/{}",
                usvg.id.0,
                usvg.transform().tx
            )
            .into());
        }
        x += advance;
    }
    Ok(())
}
