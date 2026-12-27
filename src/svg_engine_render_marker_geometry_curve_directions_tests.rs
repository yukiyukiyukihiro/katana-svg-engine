use super::{
    CUBIC_TO_LINE_INCOMING, CUBIC_TO_LINE_OUTGOING, CURVE_END_MARKER_INDEX,
    CURVE_LINE_MARKER_COUNT, CURVE_LINE_MID_ANCHOR, CURVE_MID_MARKER_INDEX,
    CURVE_START_MARKER_INDEX, DEGENERATE_CURVE_END, DEGENERATE_CURVE_END_VECTOR,
    DEGENERATE_CURVE_MID, DEGENERATE_CURVE_START, DEGENERATE_CURVE_START_VECTOR,
    DEGENERATE_INCOMING_NEXT_VECTOR, DEGENERATE_INCOMING_VECTOR,
    DEGENERATE_OUTGOING_PREVIOUS_VECTOR, DEGENERATE_OUTGOING_VECTOR, DIAGONAL_UP_BASIS,
    FIRST_SUBPATH_MID_ANCHOR, FIRST_SUBPATH_MID_INDEX, LINE_TO_CUBIC_INCOMING,
    LINE_TO_CUBIC_OUTGOING, LINE_TO_MOVE_BASIS, Point, SECOND_SUBPATH_MID_ANCHOR,
    SECOND_SUBPATH_MID_INDEX, SUBPATH_MARKER_COUNT, Transform, assert_marker_basis,
    marker_path_transforms, parse_fixture_at_viewbox_size, point_from_xy, unit_vector,
    unit_vector_bisector,
};

#[test]
fn cubic_auto_markers_follow_independent_tangents() -> Result<(), String> {
    let tree = parse_fixture_at_viewbox_size("orient=auto-on-M-C-C-1")?;
    let transforms = marker_path_transforms(&tree);
    assert_eq!(transforms.len(), 3);
    assert_marker_basis(transforms[0], (40.0, 155.0), (0.0, -1.0));
    assert_marker_basis(transforms[1], (100.0, 40.0), (1.0, 0.0));
    assert_marker_basis(transforms[2], (160.0, 160.0), (0.0, 1.0));
    Ok(())
}

#[test]
fn cubic_to_line_marker_uses_the_incoming_and_outgoing_tangent_bisector() -> Result<(), String> {
    assert_curve_line_mid_tangent(
        "orient=auto-on-M-C-L",
        point_from_xy(CUBIC_TO_LINE_INCOMING),
        point_from_xy(CUBIC_TO_LINE_OUTGOING),
    )
}

#[test]
fn line_to_cubic_marker_uses_the_incoming_and_outgoing_tangent_bisector() -> Result<(), String> {
    assert_curve_line_mid_tangent(
        "orient=auto-on-M-L-C",
        point_from_xy(LINE_TO_CUBIC_INCOMING),
        point_from_xy(LINE_TO_CUBIC_OUTGOING),
    )
}

#[test]
fn line_to_move_and_move_to_cubic_markers_use_the_adjacent_subpath_tangents() -> Result<(), String>
{
    assert_subpath_mid_tangents(
        "orient=auto-on-M-L-M-C",
        LINE_TO_MOVE_BASIS,
        DIAGONAL_UP_BASIS,
    )
}

#[test]
fn cubic_to_move_and_move_to_line_markers_use_the_adjacent_subpath_tangents() -> Result<(), String>
{
    assert_subpath_mid_tangents(
        "orient=auto-on-M-C-M-L",
        DIAGONAL_UP_BASIS,
        LINE_TO_MOVE_BASIS,
    )
}

fn assert_subpath_mid_tangents(
    fixture_name: &str,
    first_mid_basis: (f32, f32),
    second_mid_basis: (f32, f32),
) -> Result<(), String> {
    let tree = parse_fixture_at_viewbox_size(fixture_name)?;
    let transforms = marker_path_transforms(&tree);
    assert_eq!(transforms.len(), SUBPATH_MARKER_COUNT, "{fixture_name}");
    assert_marker_basis(
        transforms[FIRST_SUBPATH_MID_INDEX],
        FIRST_SUBPATH_MID_ANCHOR,
        first_mid_basis,
    );
    assert_marker_basis(
        transforms[SECOND_SUBPATH_MID_INDEX],
        SECOND_SUBPATH_MID_ANCHOR,
        second_mid_basis,
    );
    Ok(())
}

#[test]
fn degenerate_cubic_start_and_incoming_midpoint_use_fallback_tangents() -> Result<(), String> {
    let tree = parse_fixture_at_viewbox_size("orient=auto-on-M-C-C-6")?;
    let transforms = marker_path_transforms(&tree);
    assert_eq!(transforms.len(), CURVE_LINE_MARKER_COUNT);
    assert_marker_basis(
        transforms[CURVE_START_MARKER_INDEX],
        DEGENERATE_CURVE_START,
        unit_direction(DEGENERATE_CURVE_START_VECTOR),
    );
    assert_degenerate_midpoint(
        transforms[CURVE_MID_MARKER_INDEX],
        DEGENERATE_CURVE_MID,
        DEGENERATE_INCOMING_VECTOR,
        DEGENERATE_INCOMING_NEXT_VECTOR,
    );
    Ok(())
}

#[test]
fn degenerate_cubic_end_and_outgoing_midpoint_use_fallback_tangents() -> Result<(), String> {
    let tree = parse_fixture_at_viewbox_size("orient=auto-on-M-C-C-7")?;
    let transforms = marker_path_transforms(&tree);
    assert_eq!(transforms.len(), CURVE_LINE_MARKER_COUNT);
    assert_marker_basis(
        transforms[CURVE_END_MARKER_INDEX],
        DEGENERATE_CURVE_END,
        unit_direction(DEGENERATE_CURVE_END_VECTOR),
    );
    assert_degenerate_midpoint(
        transforms[CURVE_MID_MARKER_INDEX],
        DEGENERATE_CURVE_MID,
        DEGENERATE_OUTGOING_PREVIOUS_VECTOR,
        DEGENERATE_OUTGOING_VECTOR,
    );
    Ok(())
}

fn assert_degenerate_midpoint(
    transform: Transform,
    anchor: (f32, f32),
    incoming: (f32, f32),
    outgoing: (f32, f32),
) {
    assert_marker_basis(
        transform,
        anchor,
        unit_vector_bisector(point_from_xy(incoming), point_from_xy(outgoing)),
    );
}

fn unit_direction(vector: (f32, f32)) -> (f32, f32) {
    let vector = unit_vector(point_from_xy(vector));
    (vector.x, vector.y)
}

fn assert_curve_line_mid_tangent(
    fixture_name: &str,
    incoming: Point,
    outgoing: Point,
) -> Result<(), String> {
    let tree = parse_fixture_at_viewbox_size(fixture_name)?;
    let transforms = marker_path_transforms(&tree);
    assert_eq!(transforms.len(), CURVE_LINE_MARKER_COUNT, "{fixture_name}");
    assert_marker_basis(
        transforms[1],
        CURVE_LINE_MID_ANCHOR,
        unit_vector_bisector(incoming, outgoing),
    );
    Ok(())
}
