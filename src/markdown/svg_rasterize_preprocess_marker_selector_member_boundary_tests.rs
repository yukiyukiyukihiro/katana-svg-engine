use super::{MAX_EXPANSION, parse_suffix_attribute, parse_suffix_contents, rewrite_member};
use cssparser::Parser;

#[test]
fn suffix_expansion_over_limit_rejects_the_complete_member() {
    let ids = (0..=MAX_EXPANSION)
        .map(|index| format!("{index}-end"))
        .collect::<Vec<_>>();
    assert!(rewrite_member("[id$='end']", &ids, usize::MAX).is_none());
}

#[test]
fn escaped_class_member_is_preserved_and_escaped_id_is_normalized() {
    let class = r".plain\26 class";
    assert!(super::super::exact::rewrite_member(class, usize::MAX).is_none());
    assert_eq!(
        rewrite_member(class, &[], usize::MAX),
        Some(class.to_owned())
    );
    assert!(rewrite_member(class, &[], class.len() - 1).is_none());
    assert_eq!(
        rewrite_member(r#"[id="a\26-end"].other"#, &[], usize::MAX),
        Some(r#"[id="a&amp;-end"].other"#.to_owned()),
    );
}

#[test]
fn unsupported_plain_id_attribute_is_not_partially_rewritten() {
    let plain = "[id='plain'][class='other']";
    assert!(rewrite_member(plain, &[], usize::MAX).is_none());
    assert!(super::super::rewrite_selector_list(plain, &[], usize::MAX).is_none());
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><style>{plain} {{ fill: red }}</style></svg>"#,
    );
    assert_eq!(
        super::super::super::normalize_marker_selectors(svg.clone()),
        svg
    );
}

#[test]
fn suffix_parser_rejects_non_attribute_and_ignores_numeric_name() {
    assert!(parse_suffix_attribute("rect", &mut false).is_none());
    let mut parser = Parser::new("7");
    assert!(parse_suffix_contents(&mut parser, &mut false).is_ok_and(|value| value.is_none()));
}

#[test]
fn numeric_attribute_tokens_preserve_original_invalid_css() {
    let raw = "[7]";
    assert!(parse_suffix_attribute(raw, &mut false).is_some_and(|value| value.is_none()));
    assert_eq!(rewrite_member(raw, &[], usize::MAX), Some(raw.to_owned()));
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><style>{raw} {{ fill: red }}</style></svg>"#,
    );
    assert_eq!(
        super::super::super::normalize_marker_selectors(svg.clone()),
        svg
    );
}

#[test]
fn unsupported_attribute_tokens_reject_without_rewriting_svg() {
    for raw in [r#"["$"]"#, r#"[class="other"]"#] {
        assert!(rewrite_member(raw, &[], usize::MAX).is_none());
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg"><style>{raw} {{ fill: red }}</style></svg>"#,
        );
        assert_eq!(
            super::super::super::normalize_marker_selectors(svg.clone()),
            svg
        );
    }
}
