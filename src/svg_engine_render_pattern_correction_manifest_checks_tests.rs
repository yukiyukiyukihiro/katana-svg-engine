use super::{CAPTURE_SIZE, MEMBERS, Manifest, Path, UPSTREAM, read_pinned};

pub(super) fn validate_manifest(root: &Path, manifest: &Manifest) -> Result<(), String> {
    validate_metadata(manifest)?;
    read_pinned(root, &manifest.font, &manifest.font_sha256)?;
    if manifest.cases.len() != MEMBERS.len() {
        return Err("incorrect pattern fixture count".into());
    }
    for member in MEMBERS {
        validate_case(root, manifest, member)?;
    }
    Ok(())
}

fn validate_metadata(manifest: &Manifest) -> Result<(), String> {
    if manifest.version != 1
        || manifest.browser_executable
            != "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
        || manifest.browser_version != "158.0.8127.108"
        || manifest.browser_sha256
            != "ba5c0957218608175ae9a97f6641b9ba6228cda4c32145e79b07a4a511ba3065"
        || (
            manifest.width,
            manifest.height,
            manifest.device_scale_factor,
        ) != (CAPTURE_SIZE, CAPTURE_SIZE, 1)
        || manifest.background != "transparent"
        || manifest.font_loading != "base64 embedded; document.fonts.ready awaited"
        || manifest.capture != "SVG element dimensions verified"
        || manifest.font
            != "tests/fixtures/svg-engine/upstream/resvg/tests/fonts/NotoSans-Regular.ttf"
    {
        return Err("invalid browser capture metadata".into());
    }
    Ok(())
}

fn validate_case(root: &Path, manifest: &Manifest, member: &str) -> Result<(), String> {
    let source = format!("{UPSTREAM}{member}");
    let cases: Vec<_> = manifest
        .cases
        .iter()
        .filter(|case| case.source == source)
        .collect();
    if cases.len() != 1 {
        return Err(format!("missing or duplicate fixture: {source}"));
    }
    let case = cases[0];
    let stem = Path::new(member)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid stem")?;
    if case.upstream != source.replace(".svg", ".png")
        || case.browser
            != format!("tests/fixtures/svg-engine/browser-corrections/pattern/{stem}.png")
    {
        return Err(format!("invalid fixture paths: {source}"));
    }
    for (path, sha) in [
        (&case.source, &case.source_sha256),
        (&case.upstream, &case.upstream_sha256),
        (&case.browser, &case.browser_sha256),
    ] {
        read_pinned(root, path, sha)?;
    }
    Ok(())
}
