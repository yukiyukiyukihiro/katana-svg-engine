/* Copyright 2023 the Resvg Authors
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use super::usvg;
use super::{assert_filter_visible, render_tree, upstream_writer_font_database, writer_options};
use rstest::rstest;
use std::path::{Path, PathBuf};

pub(super) fn first_text(group: &usvg::Group) -> Option<&usvg::Text> {
    group.children().iter().find_map(|node| match node {
        usvg::Node::Text(text) => Some(text.as_ref()),
        usvg::Node::Group(group) => first_text(group),
        _ => None,
    })
}
pub(super) const WRITER_FONT_DIRECTORY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/fonts"
);

#[rstest]
fn upstream_usvg_writer_matches_reference(
    #[files("tests/svg-engine-fixtures/upstream/usvg/tests/files/*.svg")]
    #[exclude("-expected\\.svg$")]
    input_path: PathBuf,
) -> Result<(), String> {
    let case_name = input_path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| {
            format!(
                "upstream writer fixture filename must be UTF-8: {}",
                input_path.display()
            )
        })?;
    let expected_path = input_path.with_file_name(format!("{case_name}-expected.svg"));
    let tree = parse_upstream_writer_fixture(&input_path, case_name)?;
    let actual = tree.to_string(&writer_options(case_name));
    let expected = std::fs::read_to_string(&expected_path).map_err(|error| {
        format!(
            "failed reading upstream writer expectation {}: {error}",
            expected_path.display()
        )
    })?;

    assert_eq!(actual, expected, "upstream writer case {case_name}");
    assert_render_determinism(&tree, &actual, &expected, case_name)?;
    Ok(())
}

fn parse_upstream_writer_fixture(input_path: &Path, case_name: &str) -> Result<usvg::Tree, String> {
    let input = std::fs::read_to_string(input_path).map_err(|error| {
        format!(
            "failed reading upstream writer input {}: {error}",
            input_path.display()
        )
    })?;
    parse_writer_svg(&input, case_name)
}

pub(super) fn parse_writer_svg(input: &str, case_name: &str) -> Result<usvg::Tree, String> {
    let options = usvg::Options {
        fontdb: upstream_writer_font_database()?,
        ..usvg::Options::default()
    };
    usvg::Tree::from_str(input, &options)
        .map_err(|error| format!("failed parsing upstream writer fixture {case_name}: {error}"))
}

fn assert_render_determinism(
    tree: &usvg::Tree,
    actual: &str,
    expected: &str,
    case_name: &str,
) -> Result<(), String> {
    let parsed_actual = parse_writer_svg(actual, case_name)?;
    let parsed_expected = parse_writer_svg(expected, case_name)?;
    assert_eq!(
        tree.size(),
        parsed_actual.size(),
        "viewport for {case_name}"
    );
    assert_eq!(
        parsed_actual.size(),
        parsed_expected.size(),
        "reference viewport for {case_name}"
    );
    let original = render_tree(tree)?;
    let actual_image = render_tree(&parsed_actual)?;
    let expected_image = render_tree(&parsed_expected)?;
    assert_filter_visible(case_name, &original);
    assert_filter_visible(case_name, &actual_image);
    assert!(
        actual_image.data() == expected_image.data(),
        "pixels for {case_name}"
    );
    Ok(())
}
