use super::{
    AUTHORED_RED_SLOPE, IDENTITY_HUE_ROTATION, IDENTITY_SATURATION, UNSUPPORTED_CHILD_SLOPE,
    ZERO_INTERCEPT, parse_filter, rstest, usvg,
};

#[rstest]
#[case::omitted_interpolation("")]
#[case::invalid_interpolation("color-interpolation-filters='invalid'")]
fn empty_saturate_values_use_the_identity_default(
    #[case] interpolation: &str,
) -> Result<(), String> {
    let tree = parse_filter(&format!(
        "<feColorMatrix type='saturate' values='' {interpolation}/>"
    ))?;
    let (kind, color_interpolation) = color_matrix(&tree)?;
    let usvg::filter::ColorMatrixKind::Saturate(amount) = kind else {
        return Err("saturate matrix missing".to_owned());
    };
    assert_eq!(amount.get(), IDENTITY_SATURATION);
    assert_eq!(
        color_interpolation,
        usvg::filter::ColorInterpolation::LinearRGB
    );
    Ok(())
}

#[test]
fn empty_hue_rotate_values_use_zero_and_linear_rgb_defaults() -> Result<(), String> {
    let tree = parse_filter("<feColorMatrix type='hueRotate' values='' />")?;
    let (kind, color_interpolation) = color_matrix(&tree)?;
    let usvg::filter::ColorMatrixKind::HueRotate(angle) = kind else {
        return Err("hue-rotate matrix missing".to_owned());
    };
    assert_eq!(*angle, IDENTITY_HUE_ROTATION);
    assert_eq!(
        color_interpolation,
        usvg::filter::ColorInterpolation::LinearRGB
    );
    Ok(())
}

#[test]
fn component_transfer_ignores_non_function_children() -> Result<(), String> {
    let tree = parse_filter(&format!(
        "<feComponentTransfer><feFuncR type='linear' slope='{AUTHORED_RED_SLOPE}'/><rect type='linear' slope='{UNSUPPORTED_CHILD_SLOPE}'/></feComponentTransfer>"
    ))?;
    let transfer = component_transfer(&tree)?;
    assert_linear(transfer.func_r(), AUTHORED_RED_SLOPE)?;
    assert_identity(transfer.func_g())?;
    assert_identity(transfer.func_b())?;
    assert_identity(transfer.func_a())
}

#[rstest]
#[case::single("0.125", 0.125, 0.125)]
#[case::paired("0.125 0.25", 0.125, 0.25)]
#[case::too_many_values("0.125 0.25 0.5", 0.0, 0.0)]
fn turbulence_frequency_preserves_one_or_two_svg_values(
    #[case] frequency: &str,
    #[case] expected_x: f32,
    #[case] expected_y: f32,
) -> Result<(), String> {
    let tree = parse_filter(&format!("<feTurbulence baseFrequency='{frequency}'/>"))?;
    let primitive = tree
        .filters()
        .first()
        .and_then(|filter| filter.primitives().first())
        .ok_or("turbulence primitive missing")?;
    let usvg::filter::Kind::Turbulence(turbulence) = primitive.kind() else {
        return Err("turbulence kind differs".to_owned());
    };
    assert_eq!(turbulence.base_frequency_x().get(), expected_x);
    assert_eq!(turbulence.base_frequency_y().get(), expected_y);
    Ok(())
}

#[rstest]
#[case::zero_seed("0", "1")]
#[case::upper_seed("2147483647", "2147483646")]
#[case::ordinary_seed("17", "17")]
fn stitched_turbulence_seed_boundaries_preserve_rendered_pixels(
    #[case] seed: &str,
    #[case] normalized_seed: &str,
) -> Result<(), String> {
    let render = |seed: &str| {
        super::super::fixture(&format!(
            "<feTurbulence type='fractalNoise' baseFrequency='1' numOctaves='1' seed='{seed}' stitchTiles='stitch'/>",
        ))
        .and_then(|tree| super::super::render(&tree))
    };
    let actual = render(seed)?;
    let expected = render(normalized_seed)?;

    assert_eq!(actual.data(), expected.data());
    assert!(actual.pixels().iter().any(|pixel| pixel.alpha() > 0));
    Ok(())
}

#[test]
fn stitched_turbulence_rounds_fractional_frequency_to_one_tile_cycle() -> Result<(), String> {
    let render_frequency = |frequency: &str| {
        super::super::fixture(&format!(
            "<feTurbulence type='fractalNoise' baseFrequency='{frequency} 0' numOctaves='2' seed='17' stitchTiles='stitch'/>"
        ))
        .and_then(|tree| super::super::render(&tree))
    };
    let fractional = render_frequency("0.05")?;
    let one_cycle = render_frequency("0.0625")?;
    assert!(one_cycle.pixels().iter().any(|pixel| pixel.alpha() > 0));
    assert_eq!(fractional.data(), one_cycle.data());
    Ok(())
}

fn color_matrix(
    tree: &usvg::Tree,
) -> Result<
    (
        &usvg::filter::ColorMatrixKind,
        usvg::filter::ColorInterpolation,
    ),
    String,
> {
    let primitive = tree
        .filters()
        .first()
        .and_then(|filter| filter.primitives().first())
        .ok_or("color matrix missing")?;
    let usvg::filter::Kind::ColorMatrix(matrix) = primitive.kind() else {
        return Err("color matrix kind missing".to_owned());
    };
    Ok((matrix.kind(), primitive.color_interpolation()))
}

fn component_transfer(tree: &usvg::Tree) -> Result<&usvg::filter::ComponentTransfer, String> {
    let primitive = tree
        .filters()
        .first()
        .and_then(|filter| filter.primitives().first())
        .ok_or("component transfer missing")?;
    let usvg::filter::Kind::ComponentTransfer(transfer) = primitive.kind() else {
        return Err("component transfer kind missing".to_owned());
    };
    Ok(transfer)
}

fn assert_linear(
    function: &usvg::filter::TransferFunction,
    expected_slope: f32,
) -> Result<(), String> {
    match function {
        usvg::filter::TransferFunction::Linear { slope, intercept } => {
            assert_eq!(*slope, expected_slope);
            assert_eq!(*intercept, ZERO_INTERCEPT);
            Ok(())
        }
        _ => Err("linear transfer missing".to_owned()),
    }
}

fn assert_identity(function: &usvg::filter::TransferFunction) -> Result<(), String> {
    match function {
        usvg::filter::TransferFunction::Identity => Ok(()),
        _ => Err("identity transfer changed by non-function child".to_owned()),
    }
}
