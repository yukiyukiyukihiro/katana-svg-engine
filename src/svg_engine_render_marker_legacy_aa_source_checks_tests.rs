use super::{Digest, Path, Sha256, usvg};

pub(super) fn assert_sha(data: &[u8], expected: &str) -> Result<(), String> {
    let actual = Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if actual != expected {
        return Err("fixture SHA differs".into());
    }
    Ok(())
}

pub(super) fn assert_source(root: &Path, bytes: &[u8], expected: &str) -> Result<(), String> {
    assert_sha(bytes, expected)?;
    let source = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let lower = source.to_ascii_lowercase();
    if ["clippath", "clip-path", "shape-rendering"]
        .iter()
        .any(|value| lower.contains(value))
    {
        return Err("explicit clip or shape rendering is unsupported".into());
    }
    let document = usvg::roxmltree::Document::parse(source).map_err(|error| error.to_string())?;
    for node in document.descendants().filter(|node| node.is_element()) {
        for attr in node.attributes().filter(|attr| attr.name() == "href") {
            if !attr.value().starts_with('#') && attr.value() != "../../../resources/image.svg" {
                return Err("unrecognized external resource".into());
            }
        }
    }
    if lower.contains("<image") {
        assert_external_image(root)?;
    }
    Ok(())
}

fn assert_external_image(root: &Path) -> Result<(), String> {
    let bytes =
        std::fs::read(root.join("resources/image.svg")).map_err(|error| error.to_string())?;
    if bytes
        != include_bytes!("../tests/svg-engine-fixtures/upstream/resvg/tests/resources/image.svg")
    {
        return Err("external image source changed".into());
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|error| error.to_string())?
        .to_ascii_lowercase();
    if ["clippath", "clip-path", "shape-rendering", "href="]
        .iter()
        .any(|value| text.contains(value))
    {
        return Err("external image has unsupported nested content".into());
    }
    Ok(())
}
