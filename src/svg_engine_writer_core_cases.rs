/* Copyright 2023 the Resvg Authors
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use super::{has_visible_pixels, parse_writer_svg, usvg, writer_coverage_tests};

use rstest::rstest;

#[rstest]
#[case::linear("<text x='10' y='35' font-family='Noto Sans' font-size='18' ROTATE>Text</text>")]
#[case::path(
    "<defs><path id='curve' d='M10 35 H110'/></defs><text font-family='Noto Sans' font-size='18' ROTATE><textPath href='#curve'>Text</textPath></text>"
)]
fn explicit_zero_rotation_preserves_text_pixels(#[case] body: &str) -> Result<(), String> {
    let wrap = |attribute: &str| {
        format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='120' height='60'>{}</svg>",
            body.replace("ROTATE", attribute)
        )
    };
    let rotated = parse_writer_svg(&wrap("rotate='0'"), "zero-rotation")?;
    let reference = parse_writer_svg(&wrap(""), "implicit-rotation")?;
    let rendered =
        writer_coverage_tests::assert_pixels_equal(&rotated, &reference, "zero rotation")?;
    assert!(has_visible_pixels(&rendered));
    Ok(())
}

#[test]
fn explicit_default_text_styles_are_omitted_from_preserved_svg() -> Result<(), String> {
    let implicit = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><text x="50" y="50" font-family="Noto Sans" font-size="18">Edge Text</text></svg>"#;
    let explicit = implicit.replace(
        "<text ",
        r#"<text style="font-stretch:normal;dominant-baseline:auto;alignment-baseline:auto" "#,
    );
    let options = usvg::WriteOptions {
        preserve_text: true,
        ..usvg::WriteOptions::default()
    };
    let serialized = parse_writer_svg(&explicit, "explicit defaults")?.to_string(&options);
    let default_svg = parse_writer_svg(implicit, "implicit defaults")?.to_string(&options);
    assert_eq!(serialized, default_svg);
    for attribute in ["font-stretch=", "dominant-baseline=", "alignment-baseline="] {
        assert!(
            !serialized.contains(attribute),
            "writer emitted {attribute}"
        );
    }
    Ok(())
}
