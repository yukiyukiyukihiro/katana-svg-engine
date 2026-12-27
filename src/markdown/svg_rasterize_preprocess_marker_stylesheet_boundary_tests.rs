use super::{Edit, MarkerStylesheetParser, apply_edits, rewrite};
use cssparser::{Parser, QualifiedRuleParser};

#[test]
fn stylesheet_budget_rejects_source_before_rewriting() {
    assert!(rewrite("g{fill:red}", &[], 0).is_none());
}

#[test]
fn stylesheet_edits_reject_overlap_and_oversized_output() {
    let overlapping = vec![
        Edit {
            range: 0..2,
            replacement: "x".to_owned(),
        },
        Edit {
            range: 1..3,
            replacement: "y".to_owned(),
        },
    ];
    assert!(apply_edits("abc", overlapping, usize::MAX).is_none());
    let oversized = vec![Edit {
        range: 0..1,
        replacement: "xx".to_owned(),
    }];
    assert!(apply_edits("a", oversized, 1).is_none());
    let valid = vec![Edit {
        range: 0..1,
        replacement: "x".to_owned(),
    }];
    assert_eq!(apply_edits("a", valid, 1), Some("x".to_owned()));
}

#[test]
fn stylesheet_prelude_rejects_unrelated_source_and_exhausted_budget() {
    let source = "[id$='end']";
    for backing in ["", source] {
        let mut input = Parser::new(source);
        let mut parser = MarkerStylesheetParser {
            source: backing,
            ids: &[],
            max_output_bytes: 0,
            edits: Vec::new(),
        };
        assert!(parser.parse_prelude(&mut input).is_err());
        assert!(parser.edits.is_empty());
    }
}
