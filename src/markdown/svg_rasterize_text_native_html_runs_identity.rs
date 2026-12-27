use super::{RunFace, native_html_faces};
use resvg::usvg::fontdb::{FaceInfo, Source};
use std::{path::Path, sync::Arc};

pub(super) fn same_run_face(left: &RunFace, right: &RunFace) -> bool {
    match (left, right) {
        (RunFace::Existing(a), RunFace::Existing(b)) => a == b,
        (RunFace::Native(a), RunFace::Native(b)) => {
            a.id == b.id
                && Arc::ptr_eq(&a.database, &b.database)
                && native_html_faces::same_variations(&a.variations, &b.variations)
        }
        _ => false,
    }
}

pub(super) fn source_path(face: &FaceInfo) -> Option<&Path> {
    match &face.source {
        Source::File(path) | Source::SharedFile(path, _) => Some(path),
        Source::Binary(_) => None,
    }
}
