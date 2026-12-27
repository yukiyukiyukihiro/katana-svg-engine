use super::*;

#[test]
fn glyph_font_evidence_caps_unique_loaded_font_faces() -> Result<(), String> {
    let mut database = Database::new();
    let shared_font_bytes = Arc::new(FONT_BYTES.to_vec());
    let mut ids = Vec::new();
    for _ in 0..=super::super::MAX_FINAL_GLYPH_RECORDS {
        let loaded = database.load_font_source(Source::Binary(shared_font_bytes.clone()));
        if loaded.len() != 1 {
            return Err("bundled font did not load as exactly one real font face".into());
        }
        ids.push(loaded[0]);
    }

    let mut evidence = super::super::TreeEvidence::default();
    for id in &ids {
        super::super::record_glyph_font(*id, &mut evidence);
    }
    assert_eq!(evidence.faces.len(), super::super::MAX_FINAL_GLYPH_RECORDS);
    assert_eq!(evidence.dropped, 1);

    super::super::record_glyph_font(ids[0], &mut evidence);
    assert_eq!(evidence.faces.get(&ids[0]), Some(&2));
    assert_eq!(evidence.dropped, 1);
    Ok(())
}

pub(super) fn svg_inputs() -> (String, String) {
    use base64::Engine;

    let embedded = r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="24"><text x="1" y="18" font-family="Arial" font-size="16">nested</text></svg>"#;
    let encoded = base64::engine::general_purpose::STANDARD.encode(embedded);
    let first = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="28"><text x="1" y="20" font-family="Arial" font-size="16">first</text></svg>"#.to_owned();
    let second = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="32"><text x="1" y="20" font-family="Arial" font-size="16">second</text><image x="30" y="1" width="64" height="24" href="data:image/svg+xml;base64,{encoded}"/></svg>"#
    );
    (first, second)
}

pub(super) fn assert_svg_tree_rows(
    audit: &serde_json::Value,
    first: &str,
    second: &str,
) -> Result<(), String> {
    let trees = audit["finalGlyphTrees"]
        .as_array()
        .ok_or_else(|| "final glyph tree evidence is absent".to_owned())?;
    assert_eq!(audit["finalGlyphPaintCalls"], 2);
    for (call, source) in [(1, first), (2, second)] {
        assert_tree_row(
            trees,
            call,
            "root",
            super::super::output::ProbeIo::sha256(source.as_bytes()),
        );
        assert_glyph_layout(trees, call)?;
    }
    assert!(trees.iter().any(|tree| {
        tree["paintCall"] == 2
            && tree["treePath"]
                .as_str()
                .is_some_and(|path| path.contains("image-svg@root/"))
            && tree["sourceSvg"].is_null()
            && tree["resolvedSvg"].is_null()
            && tree["resolvedTextSvg"].is_null()
            && tree["resolvedTextSvgSha256"].is_null()
    }));
    Ok(())
}

fn assert_glyph_layout(trees: &[serde_json::Value], call: u64) -> Result<(), String> {
    let tree = trees
        .iter()
        .find(|tree| tree["paintCall"] == call && tree["treePath"] == "root")
        .ok_or("root glyph tree row is absent")?;
    assert_eq!(tree["glyphLayoutDropped"], 0);
    assert_eq!(tree["glyphLayoutErrors"], serde_json::json!([]));
    let spans = tree["textSpans"]
        .as_array()
        .ok_or("text spans are absent")?;
    for span in spans {
        assert!(span["textPath"].is_string());
        assert_finite_transform(span, "textAbsTransform")?;
        let faces = span["faces"].as_array().ok_or("span faces are absent")?;
        for face in faces {
            assert!(face["faceId"].is_string());
            assert!(face["glyphCount"].as_u64().is_some_and(|count| count > 0));
            assert!(face["effectiveVariations"].is_array());
            assert!(face["normalizedCoords"].as_array().is_some_and(|coords| {
                coords
                    .iter()
                    .all(|coord| coord.as_f64().is_some_and(f64::is_finite))
            }));
        }
        assert_span_glyphs(span)?;
    }
    Ok(())
}

fn assert_span_glyphs(span: &serde_json::Value) -> Result<(), String> {
    let glyphs = span["glyphLayout"]
        .as_array()
        .ok_or("glyph layout is absent")?;
    for glyph in glyphs {
        assert!(glyph["id"].is_u64());
        assert!(glyph["text"].is_string());
        assert!(glyph["fontId"].is_string());
        assert!(glyph["fontSize"].as_f64().is_some_and(f64::is_finite));
        assert_finite_transform(glyph, "transform")?;
        assert_finite_transform(glyph, "outlineTransform")?;
    }
    Ok(())
}

fn assert_finite_transform(glyph: &serde_json::Value, key: &str) -> Result<(), String> {
    let values = glyph[key].as_array().ok_or("transform is absent")?;
    assert_eq!(values.len(), super::super::output::TRANSFORM_COMPONENTS);
    assert!(
        values
            .iter()
            .all(|value| value.as_f64().is_some_and(f64::is_finite))
    );
    Ok(())
}

fn assert_tree_row(trees: &[serde_json::Value], call: u64, path: &str, sha: String) {
    assert!(trees.iter().any(|tree| {
        tree["paintCall"] == call
            && tree["treePath"] == path
            && tree["sourceSvgSha256"] == sha
            && tree["sourceSvg"].as_str().is_some_and(|source| {
                super::super::output::ProbeIo::sha256(source.as_bytes()) == sha
            })
            && tree["resolvedSvg"].is_string()
            && tree["resolvedSvg"].as_str().is_some_and(|resolved| {
                tree["resolvedSvgSha256"]
                    == super::super::output::ProbeIo::sha256(resolved.as_bytes())
            })
            && tree["resolvedTextSvg"].is_string()
            && tree["resolvedTextSvg"].as_str().is_some_and(|resolved| {
                tree["resolvedTextSvgSha256"]
                    == super::super::output::ProbeIo::sha256(resolved.as_bytes())
                    && resolved.contains("<text")
            })
            && tree["resolvedSvg"]
                .as_str()
                .is_some_and(|resolved| resolved.contains("<path"))
    }));
}
