use super::{inspect_next_token, parse_id_attribute, record_exact_id, rewrite_member};
use cssparser::Parser;

#[test]
fn exact_selector_rejects_colon_tokens_and_unclosed_attributes() {
    let mut parser = Parser::new(":hover");
    assert!(inspect_next_token(":hover", &mut parser, &mut 0, &mut None).is_none());
    assert!(rewrite_member(r#"[id="a\26""#, usize::MAX).is_none());
}

#[test]
fn exact_attribute_parser_rejects_non_attributes_and_numeric_names() {
    assert!(parse_id_attribute("rect").is_none());
    assert!(parse_id_attribute("[7]").is_none());
}

#[test]
fn plain_exact_id_does_not_schedule_a_replacement() -> Result<(), String> {
    let value = parse_id_attribute("[id='plain']")
        .flatten()
        .ok_or("plain quoted ID did not parse")?;
    let mut count = 0;
    let mut edit = None;
    assert_eq!(record_exact_id(value, 0, &mut count, &mut edit), Some(()));
    assert_eq!(count, 1);
    assert!(edit.is_none());
    Ok(())
}
#[test]
fn escaped_trailing_comment_preserves_bytes_within_budget() {
    let source = r"rect/* \26 */";
    assert_eq!(
        rewrite_member(source, source.len()),
        Some(source.to_owned())
    );
    assert!(rewrite_member(source, 0).is_none());
}
