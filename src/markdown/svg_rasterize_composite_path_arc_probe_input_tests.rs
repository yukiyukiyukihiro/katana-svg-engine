use super::Request;
use resvg::usvg;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub(super) fn read_request() -> Result<Request, String> {
    let path = std::env::var_os("KRR_ISOLATED_ARC_PROBE_REQUEST")
        .map(PathBuf::from)
        .ok_or("diagnostic request path is required")?;
    if !path.is_absolute() {
        return Err("diagnostic request path must be absolute".to_owned());
    }
    read_request_at(&path)
}

pub(super) fn read_request_at(path: &std::path::Path) -> Result<Request, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let request: Request = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if !request.svg.is_absolute()
        || !request.path_data.is_absolute()
        || !request.output.is_absolute()
    {
        return Err("input and output paths must be absolute".to_owned());
    }
    Ok(request)
}

pub(super) fn read_pinned(path: &std::path::Path, expected: &str) -> Result<String, String> {
    let data = std::fs::read(path).map_err(|error| error.to_string())?;
    if sha256(&data) != expected {
        return Err("diagnostic input SHA256 mismatch".to_owned());
    }
    String::from_utf8(data).map_err(|error| error.to_string())
}

pub(super) fn parse(svg: &str) -> Result<usvg::Tree, String> {
    usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|error| error.to_string())
}

pub(super) fn only_path(group: &usvg::Group) -> Result<&usvg::Path, String> {
    let mut path = None;
    collect_path(group, &mut path)?;
    path.ok_or("drawable path is missing".to_owned())
}

fn collect_path<'a>(
    group: &'a usvg::Group,
    path: &mut Option<&'a usvg::Path>,
) -> Result<(), String> {
    for node in group.children() {
        match node {
            usvg::Node::Group(group) => collect_path(group, path)?,
            usvg::Node::Path(found) if path.is_none() => *path = Some(found),
            _ => return Err("input must contain exactly one drawable path".to_owned()),
        }
    }
    Ok(())
}

pub(super) fn validate_path_data(node: &usvg::Path, data: &str) -> Result<(), String> {
    let data = data.trim();
    if data.contains(['"', '<', '&', '\0']) {
        return Err("invalid path data characters".to_owned());
    }
    let source = format!(r#"<svg xmlns="http://www.w3.org/2000/svg"><path d="{data}"/></svg>"#);
    let tree = parse(&source)?;
    let parsed = only_path(tree.root())?;
    if !node.data().segments().eq(parsed.data().segments()) {
        return Err("path data does not match drawable geometry".to_owned());
    }
    Ok(())
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
