use super::*;

#[test]
fn usvg_inline_duplicate_declarations_respect_priority_then_source_order() -> Result<(), String> {
    for (first_important, second_important, expected_stroke) in INLINE_PRIORITY_CASES {
        let (fill, stroke) = parse_inline_paints(first_important, second_important)?;
        assert_eq!(
            fill,
            Some(UNRELATED_FILL),
            "unrelated fill property must remain intact"
        );
        assert_eq!(
            stroke,
            Some(expected_stroke),
            "first important={first_important}, second important={second_important}"
        );
    }
    Ok(())
}

#[test]
fn usvg_stylesheet_inline_and_presentation_cascade_order_is_preserved() -> Result<(), String> {
    for (content, expected_stroke) in STYLESHEET_CASCADE_CASES {
        let svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='12' height='12'>{content}</svg>"
        );
        assert_eq!(
            parse_usvg_paints(&svg)?.1,
            Some(expected_stroke),
            "{content}"
        );
    }
    Ok(())
}

fn parse_inline_paints(
    first_important: bool,
    second_important: bool,
) -> Result<ParsedPaints, String> {
    let first_priority = if first_important { " !important" } else { "" };
    let second_priority = if second_important { " !important" } else { "" };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><path d="M1 1 H11 V11 Z" style="fill:#667788;stroke:#112233{first_priority};stroke:#334455{second_priority}"/></svg>"##
    );
    parse_usvg_paints(&svg)
}

pub(super) fn parse_usvg_paints(svg: &str) -> Result<ParsedPaints, String> {
    use crate::svg_engine::usvg::{Node, Options, Tree};

    let tree = Tree::from_str(svg, &Options::default()).map_err(|error| error.to_string())?;
    let path = match tree.root().children().first() {
        Some(Node::Path(path)) => path,
        _ => return Err("inline cascade fixture path missing".to_owned()),
    };
    Ok((
        path.fill().and_then(|fill| paint_rgb(fill.paint())),
        path.stroke().and_then(|stroke| paint_rgb(stroke.paint())),
    ))
}

fn paint_rgb(paint: &crate::svg_engine::usvg::Paint) -> Option<Rgb> {
    match paint {
        crate::svg_engine::usvg::Paint::Color(color) => Some((color.red, color.green, color.blue)),
        _ => None,
    }
}

#[test]
fn stylesheet_important_overrides_geometry_attributes() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.round { rx: 12px !important; ry: 11px !important; }</style><rect class="round" rx="5" ry="4"/></svg>"#;
    let actual = preprocess(source);
    assert!(actual.contains("rx=\"12px\""));
    assert!(actual.contains("ry=\"11px\""));
}

#[test]
fn geometry_preprocessing_preserves_malformed_svg_bytes() {
    let source =
        "<svg xmlns='http://www.w3.org/2000/svg'><style>rect{rx:12px}</style><rect rx='5'></svg>";
    assert_eq!(preprocess(source), source);
}

#[test]
fn geometry_preprocessing_ignores_non_css_style_blocks() {
    let source = "<svg xmlns='http://www.w3.org/2000/svg'><style type='text/css'>rect{rx:8px}</style><style type='text/plain'>rect{rx:12px}</style><rect rx='5'/></svg>";
    let actual = preprocess(source);
    assert!(actual.contains("<rect rx='8px'"), "{actual}");
    assert!(actual.contains("<style type='text/plain'>rect{rx:12px}</style>"));
}

#[test]
fn important_stylesheet_beats_normal_inline_and_inline_important_wins_tie() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.shape { rx: 8px !important; ry: 9px !important; }</style><rect class="shape" rx="5" ry="5" style="rx: 10px; ry: 10px !important"/></svg>"#;
    let actual = preprocess(source);
    assert!(actual.contains("rx=\"8px\""));
    assert!(actual.contains("ry=\"10px\""));
}

#[test]
fn later_same_specificity_rule_wins_and_stylesheet_beats_attribute() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.shape { rx: 7px; }.shape { rx: 9px; }</style><rect class="shape" rx="5"/></svg>"#;
    let actual = preprocess(source);
    assert!(actual.contains("rx=\"9px\""));
}

#[test]
fn higher_specificity_wins_even_when_a_lower_specificity_rule_is_later() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>#target { rx: 10px; }.shape { rx: 9px; }</style><rect id="target" class="shape" rx="5"/></svg>"#;
    assert!(preprocess(source).contains("rx=\"10px\""));
}

#[test]
fn malformed_and_negative_declarations_keep_existing_attribute() {
    let malformed = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.shape { rx: not-a-length; }</style><rect class="shape" rx="5"/></svg>"#;
    let negative = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.shape { rx: -2px; }</style><rect class="shape" rx="5"/></svg>"#;
    assert_eq!(preprocess(malformed), malformed);
    assert_eq!(preprocess(negative), negative);
}

#[test]
fn malformed_later_declaration_does_not_hide_valid_geometry_value() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.shape { rx: 12px; rx: bogus; }</style><rect class="shape" rx="5"/></svg>"#;
    assert!(preprocess(source).contains("rx=\"12px\""));
}

#[test]
fn unsupported_complex_values_preserve_existing_attribute() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><style>.shape { rx: calc(10px + 2px); }</style><rect class="shape" rx="5"/></svg>"#;
    assert_eq!(preprocess(source), source);
}
