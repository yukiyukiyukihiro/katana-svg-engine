use super::*;

pub(super) fn walk_group(
    group: &Group,
    path: &str,
    fontdb: &Database,
    evidence: &mut TreeEvidence,
) {
    for (index, node) in group.children().iter().enumerate() {
        let node_path = format!("{path}/{index}");
        walk_node(node, &node_path, fontdb, evidence);
    }
}

fn walk_node(node: &Node, path: &str, fontdb: &Database, evidence: &mut TreeEvidence) {
    match node {
        Node::Group(group) => walk_group(group, path, fontdb, evidence),
        Node::Text(text) => record_text_fonts(text, path, fontdb, evidence),
        Node::Image(image) => {
            if let ImageKind::SVG(embedded) = image.kind() {
                evidence
                    .embedded
                    .push((format!("image-svg@{path}"), embedded.clone()));
            }
        }
        Node::Path(_) => {}
    }
    if !matches!(node, Node::Image(image) if matches!(image.kind(), ImageKind::SVG(_))) {
        walk_subroots(node, path, fontdb, evidence);
    }
}

fn record_text_fonts(text: &Text, path: &str, fontdb: &Database, evidence: &mut TreeEvidence) {
    let (requested, source_spans_dropped) = output::requested_text_spans(text);
    evidence.dropped += source_spans_dropped;
    for (layout_span_index, span) in text.layouted().iter().enumerate() {
        let span_faces = span_face_counts(span);
        for glyph in &span.positioned_glyphs {
            record_glyph_font(glyph.font, evidence);
        }
        record_text_span(TextSpanRecord {
            text,
            text_path: path,
            span,
            layout_span_index,
            requested: &requested,
            span_faces,
            fontdb,
            evidence,
        });
    }
}

pub(super) fn span_face_counts(span: &resvg::usvg::layout::Span) -> BTreeMap<ID, u64> {
    let mut faces = BTreeMap::new();
    for glyph in &span.positioned_glyphs {
        *faces.entry(glyph.font).or_default() += 1;
    }
    faces
}

pub(super) fn record_text_span(record: TextSpanRecord<'_>) {
    record.record();
}

impl TextSpanRecord<'_> {
    fn record(mut self) {
        if self.evidence.text_spans.len() >= MAX_FINAL_GLYPH_RECORDS {
            self.evidence.dropped += 1;
            return;
        }
        if !record_text_transform(self.text, self.text_path, self.span, self.evidence) {
            return;
        }
        let row = match text_span_evidence(&mut self) {
            Ok(row) => row,
            Err(error) => {
                self.evidence.glyph_layout_errors.push(error);
                self.evidence.glyph_layout_dropped += self.span.positioned_glyphs.len();
                return;
            }
        };
        self.evidence.text_spans.push(row);
    }
}

fn record_text_transform(
    text: &Text,
    text_path: &str,
    span: &resvg::usvg::layout::Span,
    evidence: &mut TreeEvidence,
) -> bool {
    let transform = output::transform_values(text.abs_transform());
    if output::transform_is_finite(transform) {
        return true;
    }
    evidence
        .glyph_layout_errors
        .push(format!("non-finite text transform at {text_path}"));
    evidence.glyph_layout_dropped += span.positioned_glyphs.len();
    false
}

fn text_span_evidence(
    record: &mut TextSpanRecord<'_>,
) -> Result<output::FinalGlyphTextSpan, String> {
    let span = record.span;
    let candidates = request_candidates(span, record.requested);
    let (association, request) = match candidates.as_slice() {
        [index] => ("unique_text_match", Some(record.requested[*index].clone())),
        [] => ("unmatched_text", None),
        _ => ("ambiguous_text_match", None),
    };
    let faces = span_face_evidence(record.fontdb, span, std::mem::take(&mut record.span_faces))?;
    Ok(output::FinalGlyphTextSpan {
        layout_span_index: record.layout_span_index,
        text_path: record.text_path.to_owned(),
        text_abs_transform: output::transform_values(record.text.abs_transform()),
        request_association: association,
        requested: request,
        request_candidate_indices: candidates,
        layout_variations: output::variation_evidence(&span.variations),
        glyph_count: span.positioned_glyphs.len(),
        faces,
        glyph_layout: record_glyph_layout(span, record.evidence),
    })
}
