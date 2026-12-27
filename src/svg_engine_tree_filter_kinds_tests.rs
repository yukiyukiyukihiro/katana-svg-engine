use super::{BlendMode, Color, Group, Opacity, f, positive};

pub(super) fn geometry_kinds(input: &f::Input) -> Result<Vec<f::Kind>, String> {
    let p = positive()?;
    Ok(vec![
        f::Kind::Morphology(f::Morphology {
            input: input.clone(),
            operator: f::MorphologyOperator::Erode,
            radius_x: p,
            radius_y: p,
        }),
        f::Kind::Offset(f::Offset {
            input: input.clone(),
            dx: 0.0,
            dy: 0.0,
        }),
        f::Kind::Tile(f::Tile {
            input: input.clone(),
        }),
    ])
}

pub(super) fn two_input_kinds(first: &f::Input, second: &f::Input) -> Vec<f::Kind> {
    vec![
        f::Kind::Blend(f::Blend {
            input1: first.clone(),
            input2: second.clone(),
            mode: BlendMode::Normal,
        }),
        f::Kind::Composite(f::Composite {
            input1: first.clone(),
            input2: second.clone(),
            operator: f::CompositeOperator::Over,
        }),
        f::Kind::DisplacementMap(f::DisplacementMap {
            input1: first.clone(),
            input2: second.clone(),
            scale: 1.0,
            x_channel_selector: f::ColorChannel::R,
            y_channel_selector: f::ColorChannel::G,
        }),
    ]
}

pub(super) fn inputless_kinds() -> Result<Vec<f::Kind>, String> {
    let p = positive()?;
    Ok(vec![
        f::Kind::Flood(f::Flood {
            color: Color::black(),
            opacity: Opacity::ONE,
        }),
        f::Kind::Image(f::Image {
            root: Group::empty(),
        }),
        f::Kind::Turbulence(f::Turbulence {
            base_frequency_x: p,
            base_frequency_y: p,
            num_octaves: 1,
            seed: 0,
            stitch_tiles: false,
            kind: f::TurbulenceKind::Turbulence,
        }),
    ])
}

#[test]
fn convolve_matrix_data_preserves_order_and_rejects_invalid_dimensions() -> Result<(), String> {
    let matrix = f::ConvolveMatrixData::new(1, 0, 2, 2, vec![1.0, 2.0, 3.0, 4.0])
        .ok_or("valid matrix rejected")?;
    assert_eq!(matrix.data(), &[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(matrix.get(1, 1), 4.0);
    assert!(f::ConvolveMatrixData::new(0, 0, 2, 2, vec![1.0]).is_none());
    assert!(f::ConvolveMatrixData::new(2, 0, 2, 2, vec![1.0; 4]).is_none());
    assert!(f::ConvolveMatrixData::new(0, 2, 2, 2, vec![1.0; 4]).is_none());
    Ok(())
}
