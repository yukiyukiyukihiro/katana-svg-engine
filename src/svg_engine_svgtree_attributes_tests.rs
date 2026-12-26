use super::{
    AId, DASH_ARRAY_SIZE, EXPECTED_QUARTER_OPACITY, Opacity, SVG_NS, ShapeRendering, SvgNode,
    TextRendering, node_by_id, parse_document,
};

#[test]
fn typed_attributes_parse_valid_units_aliases_and_paints() -> Result<(), String> {
    let source = format!(
        "<svg xmlns=\"{SVG_NS}\"><g id=\"values\" opacity=\"25%\" enable-background=\"accumulate\" fill=\"none\" stroke=\"none\" stroke-dasharray=\"2 3px 50%\" visibility=\"collapse\" shape-rendering=\"auto\" text-rendering=\"auto\" image-rendering=\"optimizeSpeed\"/><g id=\"paint\" fill=\"red\"/></svg>"
    );
    let document = parse_document(&source)?;
    let values = node_by_id(&document, "values")?;
    assert_valid_value_attributes(values);
    assert_valid_rendering_attributes(values);
    assert!(
        node_by_id(&document, "paint")?
            .try_attribute::<svgtypes::Paint<'_>>(AId::Fill)
            .is_some()
    );
    Ok(())
}

fn assert_valid_value_attributes(values: SvgNode<'_, '_>) {
    assert_eq!(
        values
            .try_attribute::<Opacity>(AId::Opacity)
            .map(Opacity::get),
        Some(EXPECTED_QUARTER_OPACITY)
    );
    assert!(
        values
            .try_attribute::<svgtypes::EnableBackground>(AId::EnableBackground)
            .is_some()
    );
    assert!(
        values
            .try_attribute::<svgtypes::Paint<'_>>(AId::Fill)
            .is_some()
    );
    assert!(
        values
            .attribute::<svgtypes::Paint<'_>>(AId::Stroke)
            .is_none()
    );
    assert_eq!(
        values
            .try_attribute::<Vec<svgtypes::Length>>(AId::StrokeDasharray)
            .map(|lengths| lengths.len()),
        Some(DASH_ARRAY_SIZE)
    );
}

fn assert_valid_rendering_attributes(values: SvgNode<'_, '_>) {
    assert_eq!(
        values.try_attribute::<super::super::Visibility>(AId::Visibility),
        Some(super::super::Visibility::Collapse)
    );
    assert_eq!(
        values.try_attribute::<ShapeRendering>(AId::ShapeRendering),
        Some(ShapeRendering::GeometricPrecision)
    );
    assert_eq!(
        values.try_attribute::<TextRendering>(AId::TextRendering),
        Some(TextRendering::OptimizeLegibility)
    );
    assert_eq!(
        values.try_attribute::<super::super::ImageRendering>(AId::ImageRendering),
        Some(super::super::ImageRendering::OptimizeSpeed)
    );
}

#[test]
fn typed_attributes_reject_invalid_units_and_enum_values() -> Result<(), String> {
    let source = format!(
        "<svg xmlns=\"{SVG_NS}\"><g id=\"bad\" opacity=\"5px\" enable-background=\"unknown\" fill=\"not-a-paint\" stroke-dasharray=\"2 bad\" visibility=\"unknown\" shape-rendering=\"unknown\" text-rendering=\"unknown\" image-rendering=\"unknown\"/></svg>"
    );
    let document = parse_document(&source)?;
    let node = node_by_id(&document, "bad")?;
    assert_invalid_value_attributes(node);
    assert_invalid_rendering_attributes(node);
    Ok(())
}

fn assert_invalid_value_attributes(node: SvgNode<'_, '_>) {
    assert!(node.try_attribute::<Opacity>(AId::Opacity).is_none());
    assert!(
        node.try_attribute::<svgtypes::EnableBackground>(AId::EnableBackground)
            .is_none()
    );
    assert!(
        node.try_attribute::<svgtypes::Paint<'_>>(AId::Fill)
            .is_none()
    );
    assert!(
        node.try_attribute::<Vec<svgtypes::Length>>(AId::StrokeDasharray)
            .is_none()
    );
}

fn assert_invalid_rendering_attributes(node: SvgNode<'_, '_>) {
    assert!(
        node.try_attribute::<super::super::Visibility>(AId::Visibility)
            .is_none()
    );
    assert!(
        node.try_attribute::<ShapeRendering>(AId::ShapeRendering)
            .is_none()
    );
    assert!(
        node.try_attribute::<TextRendering>(AId::TextRendering)
            .is_none()
    );
    assert!(
        node.try_attribute::<super::super::ImageRendering>(AId::ImageRendering)
            .is_none()
    );
}
