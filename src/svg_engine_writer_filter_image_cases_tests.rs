use super::{
    LINKED_IMAGE_CENTER, OPAQUE_CHANNEL, assert_filter_subregion, assert_image_reference,
    assert_pixels_equal, assert_rendered_pixels, parse_writer_svg, render_tree, writer_options,
};

#[test]
fn linked_image_preserves_group_and_child_ids() -> Result<(), String> {
    let input = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80">
      <defs><g id="parent"><rect id="child" width="40" height="40" fill="#00ff00"/></g>
      <filter id="filter"><feImage href="#parent"/></filter></defs>
      <rect width="40" height="40" filter="url(#filter)"/></svg>"##;
    let original = parse_writer_svg(input, "linked-ids")?;
    let options = writer_options("linked-ids");
    let output = original.to_string(&options);
    assert_image_reference(&original, &output)?;
    assert!(output.contains("id=\"parent\""));
    assert!(output.contains("id=\"child\""));
    let parsed = parse_writer_svg(&output, "linked-ids")?;
    let serialized_again = parsed.to_string(&options);
    assert_image_reference(&parsed, &serialized_again)?;
    assert!(serialized_again.contains("id=\"parent\""));
    assert!(serialized_again.contains("id=\"child\""));
    let before = render_tree(&original)?;
    let after = render_tree(&parsed)?;
    assert_eq!(before.data(), after.data());
    let pixel = after
        .pixel(LINKED_IMAGE_CENTER, LINKED_IMAGE_CENTER)
        .ok_or("missing interior pixel")?;
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (0, OPAQUE_CHANNEL, 0, OPAQUE_CHANNEL)
    );
    Ok(())
}

#[test]
fn repeated_fe_image_target_is_defined_once_and_keeps_both_references() -> Result<(), String> {
    let input = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200">
      <defs><g id="target"><rect width="100" height="100" fill="lime"/></g>
        <filter id="twice"><feImage href="#target"/><feImage href="#target"/></filter>
      </defs><rect width="140" height="140" filter="url(#twice)"/></svg>"##;
    let original = parse_writer_svg(input, "repeated-fe-image-target")?;
    let options = writer_options("repeated-fe-image-target");
    let serialized = original.to_string(&options);
    assert_eq!(serialized.matches("id=\"target\"").count(), 1);
    assert_eq!(serialized.matches("xlink:href=\"#target\"").count(), 2);
    let reparsed = parse_writer_svg(&serialized, "repeated-fe-image-target")?;
    assert_eq!(reparsed.filters().len(), original.filters().len());
    assert_rendered_pixels(&original, &reparsed, "repeated-fe-image-target")
}

#[test]
fn primitive_subregion_and_source_alpha_survive_writer_roundtrip() -> Result<(), String> {
    let input = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40">
      <defs><filter id="subregion" x="0" y="0" width="80" height="40">
        <feOffset in="SourceAlpha" dx="3" dy="4" x="11" y="12" width="13" height="14"/>
      </filter></defs>
      <rect width="30" height="30" fill="red" filter="url(#subregion)"/>
    </svg>"##;
    let original = parse_writer_svg(input, "filter-primitive-subregion")?;
    let options = writer_options("filter-primitive-subregion");
    let serialized = original.to_string(&options);
    assert_filter_subregion(&serialized)?;
    let reparsed = parse_writer_svg(&serialized, "filter-primitive-subregion")?;
    assert_filter_subregion(&reparsed.to_string(&options))?;
    assert_pixels_equal(&original, &reparsed, "filter-primitive-subregion")?;
    Ok(())
}
