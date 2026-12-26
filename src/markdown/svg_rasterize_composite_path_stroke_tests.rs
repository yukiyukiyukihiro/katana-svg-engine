use super::*;

#[test]
fn stroke_then_fill_order_changes_the_overlap_pixel() -> Result<(), String> {
    let fill_then_stroke = render_path(
        SQUARE_PATH,
        "fill=\"#ff0000\" stroke=\"#0000ff\" stroke-width=\"12\" paint-order=\"fill stroke\"",
        Transform::identity(),
    )?;
    let stroke_then_fill = render_path(
        SQUARE_PATH,
        "fill=\"#ff0000\" stroke=\"#0000ff\" stroke-width=\"12\" paint-order=\"stroke fill\"",
        Transform::identity(),
    )?;
    let first = fill_then_stroke
        .pixel(14, 20)
        .ok_or("missing first overlap pixel")?;
    let second = stroke_then_fill
        .pixel(14, 20)
        .ok_or("missing second overlap pixel")?;
    assert!(first.blue() > first.red());
    assert!(second.red() > second.blue());
    Ok(())
}

#[test]
fn stroke_caps_keep_their_distinct_geometry() -> Result<(), String> {
    for (cap, outer_visible, near_visible) in [
        ("square", true, true),
        ("round", false, true),
        ("butt", false, false),
    ] {
        let rendered = render_path(
            "M16 20H48",
            &format!(
                "fill=\"none\" stroke=\"#ffffff\" stroke-width=\"8\" stroke-linecap=\"{cap}\" shape-rendering=\"crispEdges\""
            ),
            Transform::identity(),
        )?;
        assert_eq!(is_visible(&rendered, 12, 16), outer_visible);
        assert_eq!(is_visible(&rendered, 13, 20), near_visible);
    }
    Ok(())
}

#[test]
fn stroke_joins_and_miter_limit_keep_their_distinct_geometry() -> Result<(), String> {
    for (join, miter_limit, tip_visible, shoulder_visible) in [
        ("miter", "3", true, true),
        ("miter", "1", false, false),
        ("round", "3", false, true),
        ("bevel", "3", false, false),
    ] {
        let rendered = render_path(
            "M16 48L32 16L48 48",
            &format!(
                "fill=\"none\" stroke=\"#ffffff\" stroke-width=\"8\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{miter_limit}\""
            ),
            Transform::identity(),
        )?;
        assert_eq!(is_visible(&rendered, 32, 9), tip_visible);
        assert_eq!(is_visible(&rendered, 32, 13), shoulder_visible);
    }
    Ok(())
}

#[test]
fn unsupported_styles_keep_the_existing_resvg_pixels() -> Result<(), String> {
    for attributes in [
        "fill=\"url(#g)\"",
        "fill=\"none\" stroke=\"#00ff00\" stroke-width=\"12\" stroke-linejoin=\"miter-clip\"",
        "fill=\"#ff0000\" fill-opacity=\"0.5\" stroke=\"url(#g)\" stroke-width=\"4\"",
        "fill=\"url(#g)\" stroke=\"#00ff00\" stroke-width=\"4\"",
        "fill=\"none\" stroke=\"none\"",
        "fill=\"#ff0000\" fill-opacity=\"0.5\" stroke=\"#0000ff\" stroke-width=\"4\"",
        "fill=\"#ff0000\" stroke=\"#0000ff\" stroke-opacity=\"0.5\" stroke-width=\"4\"",
    ] {
        assert_matches_existing_resvg("M5 5H58V58H5Z", attributes)?;
    }
    Ok(())
}
