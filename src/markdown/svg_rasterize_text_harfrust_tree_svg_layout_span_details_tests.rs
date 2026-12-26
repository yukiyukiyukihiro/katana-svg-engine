use super::*;

pub(super) fn collect_font_ids(group: &Group, ids: &mut Vec<ID>) {
    for node in group.children() {
        match node {
            Node::Group(group) => collect_font_ids(group, ids),
            Node::Text(text) => add_text_font_ids(text, ids),
            Node::Path(_) | Node::Image(_) => {}
        }
    }
}

fn add_text_font_ids(text: &usvg::Text, ids: &mut Vec<ID>) {
    for glyph in text
        .layouted()
        .iter()
        .flat_map(|span| &span.positioned_glyphs)
    {
        if !ids.contains(&glyph.font) {
            ids.push(glyph.font);
        }
    }
}

pub(super) fn face_record(database: &Database, id: ID) -> Result<JsonValue> {
    let face = database.face(id).ok_or("glyph fontdb face is missing")?;
    let source = match &face.source {
        Source::File(path) => path.display().to_string(),
        Source::SharedFile(path, _) => path.display().to_string(),
        Source::Binary(_) => "binary font data".to_string(),
    };
    let (bytes_sha256, data_index) = database
        .with_face_data(id, |bytes, index| (digest_hex(bytes), index))
        .ok_or("glyph fontdb face data is unavailable")?;
    Ok(json!({
        "fontdb_id": format!("{id:?}"),
        "source": source,
        "post_script_name": face.post_script_name,
        "families": face.families.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        "weight": face.weight.0,
        "face_index": face.index,
        "face_data_index": data_index,
        "face_data_sha256": bytes_sha256,
    }))
}

pub(super) fn collect_texts(group: &Group, path: &str, records: &mut Vec<JsonValue>) {
    for (index, node) in group.children().iter().enumerate() {
        let node_path = format!("{path}/{index}");
        match node {
            Node::Group(group) => collect_texts(group, &node_path, records),
            Node::Text(text) => records.push(text_record(text, &node_path)),
            Node::Path(_) | Node::Image(_) => {}
        }
    }
}

fn text_record(text: &usvg::Text, node_path: &str) -> JsonValue {
    let source_text = text
        .chunks()
        .iter()
        .map(|chunk| chunk.text())
        .collect::<String>();
    let spans = text
        .layouted()
        .iter()
        .enumerate()
        .map(|(index, span)| span_record(index, span))
        .collect::<Vec<_>>();
    json!({
        "node_path": node_path,
        "id": text.id(),
        "text": source_text,
        "text_transform": transform_record(text.abs_transform()),
        "bounding_box": bounding_box_record(text),
        "chunks": chunk_records(text),
        "layouted_spans": spans,
    })
}

fn bounding_box_record(text: &usvg::Text) -> JsonValue {
    let bounds = text.bounding_box();
    json!({"x":bounds.x(), "y":bounds.y(), "width":bounds.width(), "height":bounds.height()})
}

fn chunk_records(text: &usvg::Text) -> Vec<JsonValue> {
    text.chunks().iter().enumerate().map(chunk_record).collect()
}

fn chunk_record((index, chunk): (usize, &usvg::TextChunk)) -> JsonValue {
    json!({
        "index": index,
        "text": chunk.text(),
        "x": chunk.x(),
        "y": chunk.y(),
        "anchor": format!("{:?}", chunk.anchor()),
        "flow": format!("{:?}", chunk.text_flow()),
    })
}

fn span_record(index: usize, span: &usvg::layout::Span) -> JsonValue {
    let glyphs = span
        .positioned_glyphs
        .iter()
        .map(|glyph| {
            json!({
                "glyph_id": glyph.id.0,
                "text": glyph.text,
                "font_id": format!("{:?}", glyph.font),
                "font_size": glyph.font_size(),
                "transform": transform_record(glyph.transform()),
            })
        })
        .collect::<Vec<_>>();
    json!({"index": index, "font_size": span.font_size.get(), "glyphs": glyphs})
}

fn transform_record(transform: usvg::Transform) -> JsonValue {
    json!({
        "sx": transform.sx,
        "sy": transform.sy,
        "kx": transform.kx,
        "ky": transform.ky,
        "tx": transform.tx,
        "ty": transform.ty,
    })
}
