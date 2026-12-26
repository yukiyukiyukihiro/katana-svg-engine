use super::{
    MAX_OUTPUT_BYTES, SourceEdit, apply_source_edits, collect_ids, collect_style_edits,
    collect_style_text_edits, normalize_marker_selectors, remaining_source_output_budget,
};
use resvg::usvg::roxmltree::{Document, Error};

#[test]
fn malformed_marker_xml_preserves_original_source() -> Result<(), String> {
    let source = "<svg><style>[id$='end']{fill:red}</svg>";
    assert_eq!(normalize_marker_selectors(source.to_owned()), source);
    let error = Document::parse(source)
        .err()
        .ok_or("malformed XML was accepted")?;
    let expected = error.to_string();
    assert!(!expected.is_empty());
    assert_eq!(test_error(error), expected);
    Ok(())
}

#[test]
fn duplicate_document_ids_are_collected_once() -> Result<(), String> {
    let source = "<svg><g id='end'/><g id='end'/></svg>";
    let document = Document::parse(source).map_err(test_error)?;
    assert_eq!(collect_ids(&document), Some(vec!["end".to_owned()]));
    Ok(())
}

#[test]
fn style_node_with_unrelated_source_does_not_create_an_edit() -> Result<(), String> {
    let document = Document::parse("<style>[id$='end']{fill:red}</style>").map_err(test_error)?;
    let mut edits = Vec::new();
    assert!(collect_style_edits(
        document.root_element(),
        "",
        &[],
        &mut edits
    ));
    assert!(edits.is_empty());
    Ok(())
}

#[test]
fn exhausted_source_budget_rejects_style_edit_without_partial_mutation() -> Result<(), String> {
    let source = "<style>[id$='end']{fill:red}</style>";
    let document = Document::parse(source).map_err(test_error)?;
    let mut edits = vec![SourceEdit {
        range: 0..1,
        replacement: "x".repeat(MAX_OUTPUT_BYTES + 1),
    }];
    assert!(remaining_source_output_budget(source, &edits, 1).is_none());
    assert!(!collect_style_text_edits(
        document.root_element(),
        source,
        &[],
        &mut edits
    ));
    assert_eq!(edits.len(), 1);
    Ok(())
}

#[test]
fn invalid_and_overlapping_source_edits_preserve_original_bytes() {
    let invalid = vec![SourceEdit {
        range: 0..1,
        replacement: "x".to_owned(),
    }];
    assert_eq!(apply_source_edits("é".to_owned(), invalid), "é");
    let overlapping = vec![
        SourceEdit {
            range: 0..2,
            replacement: "x".to_owned(),
        },
        SourceEdit {
            range: 1..3,
            replacement: "y".to_owned(),
        },
    ];
    assert_eq!(apply_source_edits("abc".to_owned(), overlapping), "abc");
}

#[test]
fn oversized_source_edit_preserves_original_bytes() {
    let edits = vec![SourceEdit {
        range: 0..1,
        replacement: "x".repeat(MAX_OUTPUT_BYTES + 1),
    }];
    assert_eq!(apply_source_edits("a".to_owned(), edits), "a");
}
fn test_error(error: Error) -> String {
    error.to_string()
}
