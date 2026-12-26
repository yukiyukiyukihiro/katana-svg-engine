use super::{PublicErrorKind, PublicInput, center_pixel, parse_with_languages, sample_path, usvg};
use rstest::rstest;

#[test]
fn flood_filter_replaces_source_color_in_the_filtered_shape() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8">
      <defs><filter id="green" x="0" y="0" width="8" height="8">
        <feFlood flood-color="#00ff00"/></filter></defs>
      <rect width="8" height="8" fill="#ff0000" filter="url(#green)"/></svg>"##;

    assert_eq!(center_pixel(source, &[])?, [0, 255, 0, 255]);
    Ok(())
}

#[test]
fn linked_linear_gradient_inherits_stops_coordinates_and_spread_method() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg"
      xmlns:xlink="http://www.w3.org/1999/xlink" width="8" height="8">
      <defs><linearGradient id="base" x1="10%" x2="80%" spreadMethod="reflect">
      <stop offset="0" stop-color="#123456"/><stop offset="1" stop-color="#abcdef"/>
      </linearGradient><linearGradient id="alias" xlink:href="#base"/></defs>
      <rect id="sample" width="8" height="8" fill="url(#alias)"/></svg>"##;
    let tree = parse_with_languages(source, &[])?;
    let fill = sample_path(&tree)?
        .fill()
        .ok_or("sample path has no fill")?;
    let gradient = match fill.paint() {
        usvg::Paint::LinearGradient(gradient) => gradient,
        _ => return Err("linked fill is not a linear gradient".to_owned()),
    };
    assert!((gradient.x1() - 0.1).abs() < f32::EPSILON);
    assert!((gradient.x2() - 0.8).abs() < f32::EPSILON);
    assert_eq!(gradient.spread_method(), usvg::SpreadMethod::Reflect);
    assert_eq!(gradient.stops().len(), 2);
    Ok(())
}

#[test]
fn single_stop_current_color_gradient_resolves_to_its_stop_color_and_opacity() -> Result<(), String>
{
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8">
      <defs><linearGradient id="single" color="#123456">
      <stop stop-color="currentColor" stop-opacity="0.5"/></linearGradient></defs>
      <rect id="sample" width="8" height="8" fill="url(#single)"/></svg>"##;
    let tree = parse_with_languages(source, &[])?;
    let fill = sample_path(&tree)?
        .fill()
        .ok_or("sample path has no fill")?;
    match fill.paint() {
        usvg::Paint::Color(color) => assert_eq!((color.red, color.green, color.blue), (18, 52, 86)),
        _ => return Err("single-stop gradient was not reduced to a color".to_owned()),
    }
    assert!((fill.opacity().get() - 0.5).abs() < f32::EPSILON);
    Ok(())
}

#[test]
fn linked_pattern_keeps_referenced_children_through_public_tree_parse() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg"
      xmlns:xlink="http://www.w3.org/1999/xlink" width="8" height="8">
      <defs><pattern id="base" width="4" height="4" patternUnits="userSpaceOnUse">
      <rect width="4" height="4" fill="#123456"/></pattern>
      <pattern id="alias" xlink:href="#base"/></defs>
      <rect id="sample" width="8" height="8" fill="url(#alias)"/></svg>"##;
    let tree = parse_with_languages(source, &[])?;
    let fill = sample_path(&tree)?
        .fill()
        .ok_or("sample path has no fill")?;
    match fill.paint() {
        usvg::Paint::Pattern(pattern) => assert!(pattern.root().has_children()),
        _ => return Err("linked fill is not a pattern".to_owned()),
    }
    Ok(())
}

#[rstest]
#[case::invalid_utf8(
    "invalid UTF-8 bytes",
    PublicInput::Bytes(&[0xff]),
    PublicErrorKind::InvalidUtf8
)]
#[case::malformed_gzip(
    "truncated gzip header",
    PublicInput::Bytes(&[0x1f, 0x8b, 0x08, 0x00]),
    PublicErrorKind::MalformedGzip
)]
#[case::malformed_xml(
    "mismatched XML tags",
    PublicInput::Text("<svg><g></svg>"),
    PublicErrorKind::ParsingFailed
)]
#[case::non_svg_root(
    "well-formed non-SVG root",
    PublicInput::Text("<g xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"/>"),
    PublicErrorKind::ParsingFailed
)]
#[case::foreign_namespace_root(
    "foreign namespace SVG root",
    PublicInput::Text("<svg xmlns=\"urn:foreign\" width=\"8\" height=\"8\"/>"),
    PublicErrorKind::ParsingFailed
)]
#[case::zero_width(
    "zero SVG width",
    PublicInput::Text("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"0\" height=\"8\"/>"),
    PublicErrorKind::InvalidSize
)]
fn public_parser_returns_expected_error_for_invalid_inputs(
    #[case] label: &str,
    #[case] input: PublicInput,
    #[case] expected: PublicErrorKind,
) -> Result<(), String> {
    let error = match input {
        PublicInput::Bytes(bytes) => usvg::Tree::from_data(bytes, &usvg::Options::default()),
        PublicInput::Text(text) => usvg::Tree::from_str(text, &usvg::Options::default()),
    }
    .err()
    .ok_or_else(|| format!("{label}: invalid input was accepted"))?;
    error_kind_matches(expected, &error)
        .then_some(())
        .ok_or_else(|| format!("{label}: unexpected parser error: {error}"))
}

fn error_kind_matches(expected: PublicErrorKind, error: &usvg::Error) -> bool {
    match expected {
        PublicErrorKind::InvalidUtf8 => matches!(error, usvg::Error::NotAnUtf8Str),
        PublicErrorKind::MalformedGzip => {
            matches!(error, usvg::Error::MalformedGZip)
                && error.to_string() == "provided data has a malformed GZip content"
        }
        PublicErrorKind::ParsingFailed => matches!(error, usvg::Error::ParsingFailed(_)),
        PublicErrorKind::InvalidSize => {
            matches!(error, usvg::Error::InvalidSize)
                && error.to_string() == "SVG has an invalid size"
        }
    }
}
