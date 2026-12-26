use super::{
    AId, Document, assert_attribute_value, assert_one_neutralized_link, assert_recursive_pair,
    parse_document, raw_attribute,
};

#[test]
fn recursive_pattern_child_fill_is_neutralized() -> Result<(), String> {
    assert_attribute_value(
        include_str!(
            "../tests/svg-engine-fixtures/upstream/resvg/tests/tests/paint-servers/pattern/self-recursive-on-child.svg"
        ),
        "rect1",
        AId::Fill,
        "none",
    )?;
    Ok(())
}

#[test]
fn mutually_recursive_pattern_strokes_are_broken_at_one_edge() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg">
      <pattern id="first-pattern"><rect id="first-child" stroke="url(#second-pattern)"/></pattern>
      <pattern id="second-pattern"><rect id="second-child" stroke="url(#first-pattern)"/></pattern>
    </svg>"##;
    let document = parse_document(source, None)?;
    assert_one_neutralized_link(&document, ["first-child", "second-child"], AId::Stroke)?;
    Ok(())
}

#[test]
fn recursive_clip_and_mask_child_links_are_neutralized() -> Result<(), String> {
    assert_recursive_pair(
        include_str!(
            "../tests/svg-engine-fixtures/upstream/resvg/tests/tests/masking/clipPath/recursive-on-child.svg"
        ),
        ["path1", "path2"],
        AId::ClipPath,
    )?;
    assert_recursive_pair(
        include_str!(
            "../tests/svg-engine-fixtures/upstream/resvg/tests/tests/masking/mask/recursive-on-child.svg"
        ),
        ["rect1", "rect2"],
        AId::Mask,
    )?;
    Ok(())
}

#[test]
fn recursive_feimage_filter_link_is_neutralized() -> Result<(), String> {
    assert_attribute_value(
        include_str!(
            "../tests/svg-engine-fixtures/upstream/resvg/tests/tests/filters/feImage/recursive-links-1.svg"
        ),
        "rect3",
        AId::Filter,
        "none",
    )?;
    Ok(())
}

#[test]
fn recursive_feimage_in_filter_list_does_not_change_unrelated_filter() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg"><defs>
      <filter id="other"/><filter id="f"><feImage href="#target"/></filter>
      </defs><g><rect id="target" filter="url(#other) url(#f)"/></g>
      <rect id="unrelated" filter="url(#other)"/></svg>"##;
    let document = parse_document(source, None)?;
    assert_eq!(raw_attribute(&document, "target", AId::Filter)?, "none");
    assert_eq!(
        raw_attribute(&document, "unrelated", AId::Filter)?,
        "url(#other)"
    );
    Ok(())
}

fn nested_svg(group_count: usize) -> String {
    let mut source = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\">");
    for _ in 0..group_count {
        source.push_str("<g>");
    }
    source.push_str("<rect/>");
    for _ in 0..group_count {
        source.push_str("</g>");
    }
    source.push_str("</svg>");
    source
}

#[test]
fn parser_depth_limit_accepts_1024_and_rejects_1025() -> Result<(), String> {
    /* WHY: 深さ境界をテストランナーの既定のスレッドスタック容量と独立に検証する。 */
    std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(check_parser_depth_limit)
        .map_err(|error| error.to_string())?
        .join()
        .map_err(|_| "depth limit test thread panicked".to_owned())?
}

fn check_parser_depth_limit() -> Result<(), String> {
    const DEPTH_LIMIT: usize = 1024;
    let accepted = nested_svg(DEPTH_LIMIT - 1);
    let accepted_xml = roxmltree::Document::parse(&accepted).map_err(|error| error.to_string())?;
    Document::parse_tree(&accepted_xml, None)
        .map_err(|error| format!("depth 1024 rejected: {error}"))?;

    let rejected = nested_svg(DEPTH_LIMIT);
    let rejected_xml = roxmltree::Document::parse(&rejected).map_err(|error| error.to_string())?;
    if !matches!(
        Document::parse_tree(&rejected_xml, None),
        Err(roxmltree::Error::NodesLimitReached)
    ) {
        return Err("depth 1025 did not return NodesLimitReached".to_owned());
    }
    Ok(())
}
