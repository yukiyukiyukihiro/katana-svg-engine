use super::*;

#[test]
fn line_metrics_require_a_render_scope_for_both_readers() -> TestResult {
    let database = database(Source::Binary(Arc::new(FONT_BYTES.to_vec())))?;
    let id = database.faces().next().ok_or("source face absent")?.id;
    let readers: [MetricsReader; 2] =
        [cached_face_line_metrics, diagnosed_cached_face_line_metrics];
    for read in readers {
        for size in SIZES {
            assert_eq!(read(&database, id, size), Ok(None));
            let expected = oracle(FONT_BYTES, size);
            assert!(expected.is_some());
            SvgRasterizeOps::with_html_font_render_scope(|| -> TestResult {
                let actual = read(&database, id, size).map_err(|()| "source commit rejected")?;
                assert_bits(actual, expected);
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn static_library_metrics_match_full_face_bits_for_real_sources() -> TestResult {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/NotoSans-Regular.ttf");
    let file_is_durable = file_stamp_durable_reusable(&path);
    for (source, keeps_metrics) in [
        (Source::File(path.clone()), file_is_durable),
        (Source::Binary(Arc::new(FONT_BYTES.to_vec())), true),
        /* WHY: SharedFileの所有済みbytesはパスを再読込せずに測定する。 */
        (
            Source::SharedFile(path, Arc::new(FONT_BYTES.to_vec())),
            true,
        ),
    ] {
        let database = database(source)?;
        let id = database.faces().next().ok_or("source face absent")?.id;
        SvgRasterizeOps::with_html_font_render_scope(|| -> TestResult {
            for (attempt, size) in SIZES.into_iter().enumerate() {
                let expected = oracle(FONT_BYTES, size);
                assert!(expected.is_some());
                assert_bits(static_library_metrics(&font(FONT_BYTES)?, size), expected);
                let actual = cached_face_line_metrics(&database, id, size)
                    .map_err(|()| "source commit rejected")?;
                /* WHY: 非永続ファイルの初回計測値は有効で、同じバッチ内の再利用を止める。 */
                assert_bits(actual, expected.filter(|_| attempt == 0 || keeps_metrics));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn static_library_metrics_preserve_fractional_rounding_and_signed_leading() -> TestResult {
    for gap in [200_i16, -200_i16] {
        let mut bytes = FONT_BYTES.to_vec();
        set_word(&mut bytes, b"OS/2", OS2_FS_SELECTION_OFFSET, 1 << 7)?;
        set_word(&mut bytes, b"OS/2", OS2_TYPO_GAP_OFFSET, gap as u16)?;
        let font = font(&bytes)?;
        for size in SIZES {
            let expected = oracle(&bytes, size);
            assert!(expected.is_some());
            assert_bits(static_library_metrics(&font, size), expected);
        }
    }
    Ok(())
}

#[test]
fn one_sided_zero_and_old_os2_selection_keep_legacy_results() -> TestResult {
    for field in [HHEA_ASCENDER_OFFSET, HHEA_DESCENDER_OFFSET] {
        let mut bytes = FONT_BYTES.to_vec();
        set_word(&mut bytes, b"OS/2", OS2_FS_SELECTION_OFFSET, 0)?;
        set_word(&mut bytes, b"hhea", field, 0)?;
        let font = font(&bytes)?;
        assert!(static_library_metrics(&font, 15.0).is_none());
        assert_bits(metrics_from_font(&font, 15.0), oracle(&bytes, 15.0));
    }
    let mut bytes = FONT_BYTES.to_vec();
    set_word(&mut bytes, b"OS/2", 0, 3)?;
    set_word(&mut bytes, b"OS/2", OS2_FS_SELECTION_OFFSET, 1 << 7)?;
    let font = font(&bytes)?;
    assert!(static_library_metrics(&font, 15.0).is_none());
    assert_bits(metrics_from_font(&font, 15.0), oracle(&bytes, 15.0));
    Ok(())
}

#[test]
fn extreme_hhea_descender_preserves_legacy_line_metrics() -> TestResult {
    for descender in [i16::MIN, i16::MIN + 1] {
        let bytes = extreme_descender_font(descender)?;
        let font = font(&bytes)?;
        let line = font.metrics().h_line().ok_or("line metrics missing")?;
        assert_eq!(line.descender.to_f32(), f32::from(descender));
        let legacy = rustybuzz::ttf_parser::Face::parse(&bytes, 0)
            .map_err(|error| format!("legacy face: {error:?}"))?;
        assert_eq!(legacy.descender(), descender);
        for size in SIZES {
            let expected = oracle(&bytes, size);
            assert!(expected.is_some());
            if descender == i16::MIN {
                assert_eq!(static_library_metrics(&font, size), None);
            } else {
                assert_bits(static_library_metrics(&font, size), expected);
            }
            assert_bits(metrics_from_font(&font, size), expected);
        }
    }
    Ok(())
}

#[test]
fn minimum_descender_at_units_per_em_has_exact_positive_magnitude() -> TestResult {
    let mut bytes = extreme_descender_font(i16::MIN)?;
    set_word(&mut bytes, b"hhea", HHEA_LINE_GAP_OFFSET, 0)?;
    let face = rustybuzz::ttf_parser::Face::parse(&bytes, 0)
        .map_err(|error| format!("legacy face: {error:?}"))?;
    assert_eq!(face.descender(), i16::MIN);
    assert_eq!(face.line_gap(), 0);
    let size = f32::from(face.units_per_em());
    let (_, descent) = metrics_from_font(&font(&bytes)?, size).ok_or("line metrics missing")?;
    assert_eq!(descent, MIN_DESCENDER_MAGNITUDE);
    Ok(())
}
