use super::{IDENTITY, fixture, render, rstest, usvg};

#[rstest]
#[case::zero("0")]
#[case::zero_pair("0 0")]
#[case::negative("-1")]
#[case::negative_axis("0 -1")]
fn nonpositive_morphology_radius_preserves_the_filter_input(
    #[case] radius: &str,
) -> Result<(), String> {
    let candidate = fixture(&format!(
        "<feMorphology in='SourceGraphic' operator='erode' radius='{radius}'/>"
    ))?;
    let reference = fixture(IDENTITY)?;
    let actual = render(&candidate)?;
    let expected = render(&reference)?;
    assert!(expected.data().iter().any(|channel| *channel != 0));
    assert_eq!(actual.data(), expected.data(), "radius={radius}");
    Ok(())
}

#[test]
fn omitted_morphology_radius_preserves_the_filter_input() -> Result<(), String> {
    let actual = render(&fixture(
        "<feMorphology in='SourceGraphic' operator='erode'/>",
    )?)?;
    let expected = render(&fixture(IDENTITY)?)?;
    assert_eq!(actual.data(), expected.data());
    Ok(())
}

#[rstest]
#[case::vertical("0 1", (4, 3), (3, 5))]
#[case::horizontal("1 0", (3, 5), (5, 3))]
fn zero_axis_erodes_only_along_the_other_axis(
    #[case] radius: &str,
    #[case] removed: (u32, u32),
    #[case] preserved: (u32, u32),
) -> Result<(), String> {
    let primitive =
        format!("<feMorphology in='SourceGraphic' operator='erode' radius='{radius}'/>");
    let image = render(&fixture(&primitive)?)?;
    assert_eq!(
        image
            .pixel(removed.0, removed.1)
            .ok_or("missing pixel")?
            .alpha(),
        0
    );
    assert!(
        image
            .pixel(preserved.0, preserved.1)
            .ok_or("missing pixel")?
            .alpha()
            > 0
    );
    Ok(())
}

#[rstest]
#[case::erode("erode", "1 1")]
#[case::dilate("dilate", "1 1")]
#[case::vertical("erode", "0 1")]
#[case::horizontal("dilate", "1 0")]
#[case::identity("erode", "0 0")]
fn morphology_writer_roundtrip_preserves_the_result(
    #[case] operator: &str,
    #[case] radius: &str,
) -> Result<(), String> {
    let primitive =
        format!("<feMorphology in='SourceGraphic' operator='{operator}' radius='{radius}'/>");
    let tree = fixture(&primitive)?;
    let xml = tree.to_string(&usvg::WriteOptions::default());
    let reparsed =
        usvg::Tree::from_str(&xml, &usvg::Options::default()).map_err(|error| error.to_string())?;
    assert_eq!(render(&tree)?.data(), render(&reparsed)?.data());
    if radius != "0 0" {
        assert_ne!(render(&tree)?.data(), render(&fixture(IDENTITY)?)?.data());
    }
    Ok(())
}
