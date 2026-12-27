use super::*;

#[test]
fn public_bbox_probe_runs_in_normal_lane() -> TestResult<()> {
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let output = directory.file("bbox.json");
    run_probe(
        "bbox_probe::records_library_bbox_for_live_font_declaration",
        &[("KRR_TEXT_BBOX_PROBE_OUTPUT", &output)],
    )?;
    let record = read_record(&output, "usvg-text-bbox-probe-r1")?;
    validate_rows(&record, false)?;
    assert_eq!(record["actual_live_font_proven"], false);
    assert_eq!(record["score_accepted"], false);
    Ok(())
}

#[test]
fn public_recursive_probe_runs_in_normal_lane() -> TestResult<()> {
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let input = fixture("recursive-latin-crsv-normal.ttf")?;
    let output = directory.file("recursive.json");
    let (suffix, input_key, output_key) = RECURSIVE_PROBE;
    run_probe(suffix, &[(input_key, &input), (output_key, &output)])?;
    let record = read_record(&output, "isolated-public-recursive-probe-r1")?;
    assert_eq!(
        record["sfnt_sha256"],
        "f0b8414e5c903579bfd9dbca230a49f9063d92c6d622c6700f121a50a61e06ba"
    );
    validate_rows(&record, true)?;
    assert_eq!(record["production_font_database_modified"], false);
    Ok(())
}

#[test]
fn public_native_svg_probe_runs_in_normal_lane() -> TestResult<()> {
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let input = fixture("native-class-ja-probe.svg")?;
    let output = directory.file("native.png");
    let (suffix, input_key, output_key) = HTML_PNG_PROBE;
    run_probe(suffix, &[(input_key, &input), (output_key, &output)])?;
    let svg = std::fs::read_to_string(input)?;
    assert!(svg.contains("<text") && !svg.contains("<foreignObject"));
    let pixels = image::load_from_memory(&std::fs::read(output)?)?.to_rgba8();
    assert!(pixels.width() > 0 && pixels.height() > 0);
    assert!(pixels.pixels().any(|pixel| pixel[3] != 0));
    assert!(
        pixels
            .pixels()
            .any(|pixel| pixel.0 != pixels.get_pixel(0, 0).0)
    );
    Ok(())
}

#[test]
fn public_font_and_svg_probes_reject_relative_input_without_output() -> TestResult<()> {
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let input = PathBuf::from("relative-probe-input");
    let destination = directory.file("must-not-be-created");
    for (suffix, input_key, output_key) in [RECURSIVE_PROBE, HTML_PNG_PROBE] {
        assert_probe_rejected(
            suffix,
            &[(input_key, &input), (output_key, &destination)],
            "absolute probe path required",
        )?;
        assert!(!destination.exists(), "{suffix}");
    }
    Ok(())
}

#[test]
fn public_recursive_probe_rejects_missing_font_and_existing_output() -> TestResult<()> {
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let missing = directory.file("missing.ttf");
    let output = directory.file("recursive.json");
    let (suffix, input_key, output_key) = RECURSIVE_PROBE;
    assert_probe_rejected(
        suffix,
        &[(input_key, &missing), (output_key, &output)],
        "NotFound",
    )?;
    assert!(!output.exists());

    let font = fixture("recursive-latin-crsv-normal.ttf")?;
    let previous = b"previous observation";
    std::fs::write(&output, previous)?;
    assert_probe_rejected(
        suffix,
        &[(input_key, &font), (output_key, &output)],
        "AlreadyExists",
    )?;
    assert_eq!(std::fs::read(output)?, previous);
    Ok(())
}

#[test]
fn public_font_and_svg_probes_require_both_paths() -> TestResult<()> {
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    for ((suffix, input_key, output_key), input_name, output_name) in [
        (
            RECURSIVE_PROBE,
            "recursive-latin-crsv-normal.ttf",
            "recursive.json",
        ),
        (HTML_PNG_PROBE, "native-class-ja-probe.svg", "native.png"),
    ] {
        let input = fixture(input_name)?;
        let output = directory.file(output_name);
        for provided_path in [(input_key, &input), (output_key, &output)] {
            assert_probe_rejected(suffix, &[provided_path], "probe path missing")?;
            assert!(!output.exists());
        }
    }
    Ok(())
}
