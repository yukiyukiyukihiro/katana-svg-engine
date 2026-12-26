use super::*;

#[test]
fn component_transfer_uses_text_hook_and_identity_is_pixel_stable() -> Result<(), String> {
    let filtered = render_svg(&component_transfer_svg(
        IDENTITY_FUNCTIONS,
        FILTER_REGION,
        "",
        "",
        "",
    ))?;
    let plain = render_svg(&plain_svg(""))?;
    assert_eq!(filtered.0, plain.0);
    assert!(filtered.1 > 0);
    Ok(())
}

#[test]
fn component_transfer_changes_rgb() -> Result<(), String> {
    let text_attributes = " fill=\"#804020\" fill-opacity=\"0.5\"";
    let (linear, calls) = render_svg(&component_transfer_svg(
        LINEAR_FUNCTIONS,
        FILTER_REGION,
        "",
        "",
        text_attributes,
    ))?;
    let (plain, _) = render_svg(&plain_svg(text_attributes))?;
    assert!(calls > 0);
    assert_linear_rgb_transform(&linear, &plain);
    Ok(())
}

#[test]
fn component_transfer_applies_normalized_intercepts() -> Result<(), String> {
    let text_attributes = " fill=\"#804020\" fill-opacity=\"0.5\"";
    let (filtered, calls) = render_svg(&component_transfer_svg(
        OFFSET_FUNCTIONS,
        FILTER_REGION,
        "",
        "",
        text_attributes,
    ))?;
    let (source, _) = render_svg(&plain_svg(text_attributes))?;
    assert!(calls > 0);
    assert_linear_rgb_offset(&filtered, &source);
    Ok(())
}

#[test]
fn unsupported_component_transfer_falls_back() -> Result<(), String> {
    let unsupported = [
        (LINEAR_FUNCTIONS, LINEAR_RGB_REGION, "", ""),
        (ALPHA_FUNCTIONS, FILTER_REGION, "", ""),
        (TABLE_FUNCTIONS, FILTER_REGION, "", ""),
        (GAMMA_FUNCTIONS, FILTER_REGION, "", ""),
        (
            LINEAR_FUNCTIONS,
            FILTER_REGION,
            "<clipPath id=\"c\"><rect width=\"30\" height=\"30\"/></clipPath>",
            " clip-path=\"url(#c)\"",
        ),
    ];
    for (functions, filter_attributes, definitions, group_attributes) in unsupported {
        let svg = component_transfer_svg(
            functions,
            filter_attributes,
            definitions,
            group_attributes,
            "",
        );
        let (_, calls) = render_svg(&svg)?;
        assert_eq!(calls, 0);
    }
    Ok(())
}

#[test]
fn component_transfer_preserves_supported_transform_and_region_boundary() -> Result<(), String> {
    let svg = component_transfer_svg(
        LINEAR_FUNCTIONS,
        TRANSFORM_FILTER_REGION,
        "",
        " transform=\"translate(4 5)\"",
        "",
    );
    let expected = transformed_text_bounds(&svg)?;
    let (pixels, calls) = render_svg(&svg)?;
    assert!(calls > 0);
    let bounds = alpha_bounds(&pixels);
    assert!(bounds.2 > bounds.0 && bounds.3 > bounds.1);
    assert!(bounds.0 >= expected.0.max(EXPECTED_LEFT));
    assert!(bounds.1 >= expected.1.max(EXPECTED_TOP));
    assert!(bounds.2 <= expected.2.min(EXPECTED_RIGHT));
    assert!(bounds.3 <= expected.3.min(EXPECTED_BOTTOM));
    Ok(())
}
