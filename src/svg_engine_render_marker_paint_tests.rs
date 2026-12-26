use super::{
    LEFT_END, Pixmap, RIGHT_START, START_SAMPLE_X, START_SAMPLE_Y, blue_pixels, fixture,
    render_source, rstest,
};

#[test]
fn auto_start_reverse_changes_start_and_preserves_end() -> Result<(), String> {
    let source = fixture("orient=auto-start-reverse")?;
    let normal = source.replace("orient=\"auto-start-reverse\"", "orient=\"auto\"");
    assert_ne!(source, normal);
    let reverse = render_source(&source)?;
    let forward = render_source(&normal)?;
    assert!(regions_differ(&reverse, &forward, 0, LEFT_END));
    assert!(!regions_differ(
        &reverse,
        &forward,
        RIGHT_START,
        reverse.width()
    ));
    Ok(())
}

fn regions_differ(left: &Pixmap, right: &Pixmap, start: u32, end: u32) -> bool {
    (0..left.height()).any(|y| (start..end).any(|x| left.pixel(x, y) != right.pixel(x, y)))
}

#[test]
fn start_marker_renders_at_its_first_vertex() -> Result<(), String> {
    let source = fixture("only-marker-start")?;
    let no_marker = source.replace("marker-start=\"url(#marker1)\"", "");
    assert_ne!(source, no_marker);
    let with = render_source(&source)?;
    let without = render_source(&no_marker)?;
    let marker = with
        .pixel(START_SAMPLE_X, START_SAMPLE_Y)
        .ok_or("marker sample missing")?;
    let bare = without
        .pixel(START_SAMPLE_X, START_SAMPLE_Y)
        .ok_or("bare sample missing")?;
    assert!(marker.blue() > marker.red() && marker.blue() > marker.green());
    assert_eq!(bare.alpha(), 0);
    Ok(())
}

#[test]
fn marker_default_overflow_matches_hidden_and_clips_oversized_children() -> Result<(), String> {
    let source = fixture("default-clip")?;
    let image = |overflow| {
        let configured = source.replace(
            "markerHeight=\"20\">",
            &format!("markerHeight=\"20\" overflow=\"{overflow}\">"),
        );
        assert_ne!(source, configured);
        render_source(&configured)
    };
    let default_image = render_source(&source)?;
    let hidden_image = image("hidden")?;
    let visible_image = image("visible")?;
    let scroll_image = image("scroll")?;
    assert_eq!(default_image.data(), hidden_image.data());
    assert_eq!(scroll_image.data(), hidden_image.data());
    assert!(blue_pixels(&visible_image) > blue_pixels(&default_image));
    Ok(())
}

#[rstest]
#[case::start("marker-start")]
#[case::mid("marker-mid")]
#[case::end("marker-end")]
fn non_marker_reference_renders_only_the_original_path(
    #[case] property: &str,
) -> Result<(), String> {
    const PLAIN: &str = "<svg xmlns='http://www.w3.org/2000/svg' width='80' height='40'><path d='M10 20 L30 20 L50 20' fill='none' stroke='black'/></svg>";
    let input = |id: &str| {
        format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='80' height='40'><defs><rect id='wrong' width='8' height='8'/><marker id='valid' markerUnits='userSpaceOnUse' markerWidth='8' markerHeight='8' overflow='visible'><path d='M0 0 L8 4 L0 8 Z' fill='red'/></marker></defs><path d='M10 20 L30 20 L50 20' fill='none' stroke='black' {property}='url(#{id})'/></svg>"
        )
    };
    let invalid = render_source(&input("wrong"))?;
    let plain = render_source(PLAIN)?;
    let valid = render_source(&input("valid"))?;
    assert!(plain.pixels().iter().any(|pixel| pixel.alpha() != 0));
    assert_eq!(invalid.data(), plain.data());
    assert!(
        valid
            .pixels()
            .iter()
            .any(|pixel| pixel.red() > pixel.green())
    );
    assert_ne!(valid.data(), plain.data());
    Ok(())
}

#[test]
fn empty_marker_definition_adds_no_rendered_content() -> Result<(), String> {
    let source = fixture("empty")?;
    let without_marker = source.replace(
        "<marker id=\"marker1\" refX=\"16\" refY=\"16\" markerWidth=\"32\" markerHeight=\"32\"/>",
        "",
    );
    assert_ne!(source, without_marker);
    let with_marker = render_source(&source)?;
    let bare_path = render_source(&without_marker)?;
    assert_eq!(with_marker.data(), bare_path.data());
    Ok(())
}

#[test]
fn marker_on_shape_inside_clip_path_does_not_change_the_clip() -> Result<(), String> {
    const SOURCE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="24">
      <defs><marker id="m" markerWidth="12" markerHeight="12"><path d="M0 0L12 6L0 12Z" fill="red"/></marker>
      <clipPath id="c"><path d="M4 4H36V20H4Z" marker-start="url(#m)"/></clipPath></defs>
      <rect width="40" height="24" fill="blue" clip-path="url(#c)"/></svg>"##;
    let without_marker = SOURCE.replace(" marker-start=\"url(#m)\"", "");
    assert_ne!(SOURCE, without_marker);
    let marked = render_source(SOURCE)?;
    let plain_clip = render_source(&without_marker)?;
    assert_eq!(marked.data(), plain_clip.data());
    assert!(blue_pixels(&marked) > 0);
    Ok(())
}
