use super::*;

#[test]
fn marker_selector_suffix_and_exact_attribute_render_identical_pixels() {
    let suffix = marker_svg(r#"[id$="extensionEnd"]"#);
    let exact = marker_svg(r#"[id="actual-extensionEnd"]"#);
    assert_equal_visible_pixels(&suffix, &exact, [255, 0, 0]);
}

#[test]
fn marker_selector_xml_escaped_id_suffix_matches_exact_attribute() {
    let suffix = escaped_id_svg(r#"[id$="end"]"#);
    let exact = escaped_id_svg(r#"[id="actual&amp;end"]"#);
    let normalized = normalize_marker_selectors(suffix.clone());
    assert!(
        normalized.contains(r#"[id="actual&amp;end"]"#),
        "{normalized}"
    );
    assert_equal_visible_pixels(&suffix, &exact, [255, 0, 0]);
}

#[test]
fn marker_selector_plain_exact_with_suffix_keeps_original_bytes() {
    let source = marker_svg(r#"[id$="extensionEnd"], [id="actual-extensionEnd"]"#);
    assert_eq!(normalize_marker_selectors(source.clone()), source);
}

#[test]
fn marker_selector_unsupported_escaped_exact_keeps_original_bytes() {
    for selector in [
        r#"[id$="extensionEnd"], [id="actual\22 quote"]"#,
        r#"[id$="extensionEnd"], [id="actual\5C slash"]"#,
        r#"[id$="extensionEnd"], [id="actual\A newline"]"#,
        r#"[id$="extensionEnd"], [id="one\3C two"][id="other"]"#,
    ] {
        let source = marker_svg(selector);
        assert_eq!(normalize_marker_selectors(source.clone()), source);
    }
}

#[test]
fn marker_selector_css_hex_escaped_exact_angle_id_matches_entity_pixels() {
    let escaped = angle_escaped_id_svg(r#"[id="actual\3C angle\3E end"]"#);
    let entity = angle_escaped_id_svg(r#"[id="actual&lt;angle&gt;end"]"#);
    assert_equal_visible_pixels(&escaped, &entity, [255, 0, 0]);
}

#[test]
fn marker_selector_css_hex_escaped_exact_ampersand_id_matches_entity_pixels() {
    let escaped = escaped_id_svg(r#"[id="actual\26 end"]"#);
    let entity = escaped_id_svg(r#"[id="actual&amp;end"]"#);
    assert_equal_visible_pixels(&escaped, &entity, [255, 0, 0]);
}

#[test]
fn marker_selector_css_hex_escaped_group_keeps_exact_branch_pixels() {
    let group = angle_escaped_id_svg(r#"[id$="no-suffix-hit"], [id="actual\3C angle\3E end"]"#);
    let exact = angle_escaped_id_svg(r#"[id="actual&lt;angle&gt;end"]"#);
    assert_equal_visible_pixels(&group, &exact, [255, 0, 0]);
}

#[test]
fn marker_selector_css_hex_escaped_wrong_exact_id_stays_unmatched() {
    let wrong = angle_escaped_id_svg(r#"[id$="no-suffix-hit"], [id="actual\3C missing\3E end"]"#);
    let control = angle_escaped_id_svg(".never");
    assert_equal_visible_pixels(&wrong, &control, [255, 255, 255]);
}

#[test]
fn marker_selector_xml_escaped_angle_id_suffix_matches_exact_attribute_pixels() {
    let suffix = angle_escaped_id_svg(r#"[id$="\3C angle>end"]"#);
    let exact = angle_escaped_id_svg(r#"[id="actual&lt;angle&gt;end"]"#);
    let normalized = normalize_marker_selectors(suffix.clone());
    assert!(
        normalized.contains("actual&lt;angle&gt;end"),
        "{normalized}"
    );
    assert_equal_visible_pixels(&suffix, &exact, [255, 0, 0]);
}

#[test]
fn marker_selector_dollar_outside_style_keeps_fastpath_and_public_pixels() {
    let source = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16"><rect id="price$end" width="24" height="16" fill="#ff0000"/></svg>"##,
    );
    let pointer = source.as_ptr();
    let capacity = source.capacity();
    let normalized = normalize_marker_selectors(source);
    assert_eq!(
        normalized,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16"><rect id="price$end" width="24" height="16" fill="#ff0000"/></svg>"##
    );
    assert_eq!(normalized.as_ptr(), pointer);
    assert_eq!(normalized.capacity(), capacity);
    assert_public_raster(&normalized, 24, 16, [255, 0, 0]);
}

#[test]
fn marker_selector_zero_and_empty_matches_keep_sibling_branch_pixels() {
    let class_only = rect_svg(".extension { fill: #ff0000 !important; }");
    let zero_hit = rect_svg(r#"[id$="missing"], .extension { fill: #ff0000 !important; }"#);
    let empty = rect_svg(r#"[id$=""], .extension { fill: #ff0000 !important; }"#);
    assert_equal_visible_pixels(&class_only, &zero_hit, [255, 0, 0]);
    assert_equal_visible_pixels(&class_only, &empty, [255, 0, 0]);
}

#[test]
fn marker_selector_suffix_preserves_attribute_specificity() {
    let suffix = rect_svg(r#"[id$="end"] { fill: #ff0000; } .extension { fill: #0000ff; }"#);
    let exact = rect_svg(r#"[id="actual-end"] { fill: #ff0000; } .extension { fill: #0000ff; }"#);
    assert_equal_visible_pixels(&suffix, &exact, [0, 0, 255]);
}

#[test]
fn marker_selector_unsupported_preludes_remain_byte_identical() {
    for prelude in [
        r#"[id$="end" i]"#,
        r#":is([id$="end"]), .extension"#,
        r#":is(.a), [id$="end"]"#,
        r#"[id$="foo"][id$="bar"]"#,
        r#"[ns|id$="end"]"#,
        r#"[id$=end"#,
    ] {
        let source = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg"><style>{prelude} {{ fill: red; }}</style></svg>"#
        );
        assert_eq!(normalize_marker_selectors(source.clone()), source);
    }
}

#[test]
fn marker_selector_candidate_free_svg_keeps_owned_string_allocation() {
    let source = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.extension { fill: red; }</style></svg>"#,
    );
    let pointer = source.as_ptr();
    let capacity = source.capacity();
    let normalized = normalize_marker_selectors(source);
    assert_eq!(normalized.as_ptr(), pointer);
    assert_eq!(normalized.capacity(), capacity);
}

#[test]
fn marker_selector_entity_and_cdata_styles_remain_byte_identical() {
    let entity = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>[id$="en&#100;"] { fill: red; }</style></svg>"#;
    let cdata = r#"<svg xmlns="http://www.w3.org/2000/svg"><style><![CDATA[[id$="end"] { fill: red; }]]></style></svg>"#;
    assert_eq!(normalize_marker_selectors(entity.to_owned()), entity);
    assert_eq!(normalize_marker_selectors(cdata.to_owned()), cdata);
}

#[test]
fn marker_selector_only_rewrites_svg_or_unqualified_style_elements() {
    let unqualified = r#"<svg id="root"><style>#root [id$="end"] { fill: red; }</style><rect id="actual-end"/></svg>"#;
    let foreign = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:html="http://www.w3.org/1999/xhtml"><html:style>[id$="end"] { fill: red; }</html:style><rect id="actual-end"/></svg>"#;
    let rewritten = normalize_marker_selectors(unqualified.to_owned());
    assert!(rewritten.contains(r#"[id="actual-end"]"#));
    assert_eq!(normalize_marker_selectors(foreign.to_owned()), foreign);
}
