use super::{AId, parse_document, raw_attribute};
use crate::svg_engine::usvg::{self, ImageRendering, Node};

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const DPI: f32 = 96.0;
const PARENT_FONT_SIZE: f32 = 16.0;
const FLOAT_TOLERANCE: f32 = 0.0001;
const OVER_LIMIT_SVG_CHILD_COUNT: usize = 1_000_001;

#[test]
fn svg_node_limit_rejects_wide_documents() -> Result<(), String> {
    let children = "<g/>".repeat(OVER_LIMIT_SVG_CHILD_COUNT);
    let source = format!(r#"<svg xmlns="{SVG_NS}">{children}</svg>"#);
    let xml = roxmltree::Document::parse(&source).map_err(|error| error.to_string())?;
    assert!(matches!(
        super::Document::parse_tree(&xml, None),
        Err(roxmltree::Error::NodesLimitReached)
    ));
    Ok(())
}

#[test]
fn recursive_use_children_do_not_expand_or_remove_valid_siblings() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg">
      <defs>
        <g id="parent"><use href="#parent"/><rect width="9" height="9"/></g>
        <g id="indirect"><use href="#indirect-instance"/><rect width="9" height="9"/></g>
        <rect id="target" width="4" height="4"/>
      </defs>
      <use id="parent-instance" href="#parent"/>
      <use id="indirect-instance" href="#indirect"/>
      <use id="valid-instance" href="#target"/>
      <rect id="after" width="8" height="8" fill="green"/>
      </svg>"##;
    let document = parse_document(source, None)?;
    for id in ["parent-instance", "indirect-instance"] {
        let node = document.element_by_id(id).ok_or("use element missing")?;
        assert!(node.children().next().is_none(), "{id}");
    }
    let valid = document
        .element_by_id("valid-instance")
        .and_then(|node| node.children().next())
        .ok_or("valid use did not expand")?;
    assert_eq!(valid.attribute::<&str>(AId::Width), Some("4"));
    assert_eq!(raw_attribute(&document, "after", AId::Fill)?, "green");
    Ok(())
}

#[test]
fn deep_use_reference_chain_returns_the_public_depth_limit_error() {
    let mut source = format!("<svg xmlns='{SVG_NS}'><defs>");
    for index in 0..520 {
        source.push_str(&format!("<use id='u{index}' href='#u{}'/>", index + 1));
    }
    source.push_str("<rect id='u520' width='4' height='4'/></defs><use href='#u0'/></svg>");
    assert!(matches!(
        usvg::Tree::from_str(&source, &usvg::Options::default()),
        Err(usvg::Error::ParsingFailed(
            roxmltree::Error::NodesLimitReached
        ))
    ));
}

const INITIAL_VALUES: [(AId, &str); 18] = [
    (AId::Fill, "black"),
    (AId::FillOpacity, "1"),
    (AId::FillRule, "nonzero"),
    (AId::Stroke, "none"),
    (AId::StrokeWidth, "1"),
    (AId::StrokeLinecap, "butt"),
    (AId::StrokeLinejoin, "miter"),
    (AId::StrokeMiterlimit, "4"),
    (AId::StrokeDashoffset, "0"),
    (AId::Visibility, "visible"),
    (AId::FontSize, "medium"),
    (AId::BaselineShift, "baseline"),
    (AId::ColorInterpolationFilters, "linearRGB"),
    (AId::Direction, "ltr"),
    (AId::Display, "inline"),
    (AId::Overflow, "visible"),
    (AId::TextAnchor, "start"),
    (AId::WritingMode, "lr-tb"),
];

const IMAGE_RENDERING_VALUES: [(&str, Option<ImageRendering>); 8] = [
    ("auto", Some(ImageRendering::OptimizeQuality)),
    ("optimizeSpeed", Some(ImageRendering::OptimizeSpeed)),
    ("optimizeQuality", Some(ImageRendering::OptimizeQuality)),
    ("smooth", Some(ImageRendering::Smooth)),
    ("high-quality", Some(ImageRendering::HighQuality)),
    ("crisp-edges", Some(ImageRendering::CrispEdges)),
    ("pixelated", Some(ImageRendering::Pixelated)),
    ("unsupported", None),
];

#[test]
fn explicit_inherit_without_authored_ancestor_uses_svg_initial_values() -> Result<(), String> {
    let inherit_attributes = INITIAL_VALUES
        .iter()
        .map(|(aid, _)| format!(" {}=\"inherit\"", aid.to_str()))
        .collect::<String>();
    let source =
        format!("<svg xmlns=\"{SVG_NS}\"><g><rect id=\"target\"{inherit_attributes}/></g></svg>");
    let document = parse_document(&source, None)?;
    for (aid, expected) in INITIAL_VALUES {
        assert_eq!(raw_attribute(&document, "target", aid)?, expected);
    }
    Ok(())
}

#[test]
fn inherited_dash_offset_matches_public_stroke_values() -> Result<(), String> {
    let source = format!(
        "<svg xmlns=\"{SVG_NS}\" width=\"40\" height=\"20\"><rect id=\"default\" width=\"10\" height=\"10\" stroke=\"black\" stroke-dasharray=\"2 3\" stroke-dashoffset=\"inherit\"/><g stroke-dashoffset=\"3\"><rect id=\"inherited\" x=\"10\" width=\"10\" height=\"10\" stroke=\"black\" stroke-dasharray=\"2 3\" stroke-dashoffset=\"inherit\"/></g><rect id=\"explicit\" x=\"20\" width=\"10\" height=\"10\" stroke=\"black\" stroke-dasharray=\"2 3\" stroke-dashoffset=\"3\"/></svg>"
    );
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    for (id, expected) in [("default", 0.0), ("inherited", 3.0), ("explicit", 3.0)] {
        let Some(Node::Path(path)) = tree.node_by_id(id) else {
            return Err(format!("{id} rectangle missing"));
        };
        let stroke = path.stroke().ok_or("stroke missing")?;
        assert_eq!(stroke.dashoffset(), expected, "{id}");
        assert_eq!(stroke.dasharray(), Some(&[2.0, 3.0][..]), "{id}");
    }
    Ok(())
}

#[test]
fn image_rendering_values_agree_between_presentation_attributes_and_css() -> Result<(), String> {
    for (value, expected) in IMAGE_RENDERING_VALUES {
        assert_image_rendering_equivalence(value, expected)?;
    }
    Ok(())
}

fn assert_image_rendering_equivalence(
    value: &str,
    expected: Option<ImageRendering>,
) -> Result<(), String> {
    let source = format!(
        "<svg xmlns=\"{SVG_NS}\"><image id=\"attribute\" image-rendering=\"{value}\"/><image id=\"style\" style=\"image-rendering: {value}\"/></svg>"
    );
    let document = parse_document(&source, None)?;
    let attribute = document
        .element_by_id("attribute")
        .ok_or_else(|| "presentation image missing".to_owned())?;
    let styled = document
        .element_by_id("style")
        .ok_or_else(|| "styled image missing".to_owned())?;
    assert_eq!(
        attribute.try_attribute::<ImageRendering>(AId::ImageRendering),
        expected
    );
    assert_eq!(
        styled.try_attribute::<ImageRendering>(AId::ImageRendering),
        expected
    );
    Ok(())
}

#[path = "svg_engine_svgtree_parse_regression_lengths_tests.rs"]
mod lengths;
