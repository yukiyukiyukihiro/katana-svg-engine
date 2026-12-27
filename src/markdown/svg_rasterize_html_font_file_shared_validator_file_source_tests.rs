use super::*;
use crate::markdown::svg_rasterize::font::html::proof::CreationProof;
use resvg::usvg::fontdb::{Database, ID};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
type LibraryBytes = Arc<dyn AsRef<[u8]> + Send + Sync>;

fn real_mapping(actual: &Arm) -> Result<LibraryBytes, String> {
    let path = actual
        .capture
        .faces
        .first()
        .and_then(|face| face.path.as_ref())
        .ok_or("actual audited SharedFile path missing")?;
    let source = fontique::SourceInfo::new(
        fontique::SourceId::new(),
        fontique::SourceKind::Path(Arc::from(path.as_path())),
    );
    fontique::SourceCache::default()
        .get(&source)
        .map(|blob| blob.into_raw_parts().0)
        .ok_or_else(|| "actual library mapping unavailable".into())
}

pub(super) fn reject_live_owner_then_accept_drop(actual: &Arm) -> Result<(), String> {
    let data = real_mapping(actual)?;
    let owner = Arc::downgrade(&data);
    let mut changed = cloned_arm(actual);
    *changed
        .capture
        .shared_byte_owners
        .first_mut()
        .ok_or("actual mapping Weak missing")? = owner.clone();
    assert!(owner.upgrade().is_some());
    assert_eq!(
        validate_shared_drop(&changed),
        Err("SharedFile transient database or byte owner missing or survived close/drop".into())
    );
    drop(data);
    assert!(owner.upgrade().is_none());
    validate_shared_drop(&changed)?;
    validate_audit(actual)
}

struct OwnedFile(PathBuf);
impl OwnedFile {
    fn copy_from(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
        let path = std::env::temp_dir().join(format!(
            "krr-validator-source-{}-{}.ttf",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| error.to_string())?;
        let owned = Self(path);
        let written = std::io::Write::write_all(&mut output, &bytes);
        drop(output);
        written.map_err(|error| error.to_string())?;
        Ok(owned)
    }
}
impl Drop for OwnedFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn owned_file_audit(file: &OwnedFile) -> Result<Capture, String> {
    let mut database = Database::new();
    let mut proof = CreationProof::default();
    proof.load(
        &mut database,
        &[file.0.to_str().ok_or("owned path is not UTF-8")?],
    );
    let id: ID = database
        .faces()
        .next()
        .ok_or("owned real File face missing")?
        .id;
    proof.capture_prefix(&database);
    let database = Arc::new(database);
    let (selected, capture) =
        lazy_diagnostic::FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, || {
            let (selected, _) = lazy_diagnostic::select_database(&database, Arc::new(proof))
                .ok_or("owned real File audit route rejected")?;
            lazy_diagnostic::record_selected_face(&selected, Some(id));
            Ok::<_, String>(selected)
        });
    drop(selected?);
    drop(database);
    validate_capture(Mode::Audit, &capture)?;
    let face = capture
        .faces
        .first()
        .ok_or("actual owned File audit missing")?;
    audit::audit_one_source(&capture, face)?;
    Ok(capture)
}

pub(super) fn reject_actual_file_update(actual: &Arm) -> Result<(), String> {
    let path = actual
        .capture
        .faces
        .first()
        .and_then(|face| face.path.as_ref())
        .ok_or("actual audited File path missing")?;
    let file = OwnedFile::copy_from(path)?;
    let capture = owned_file_audit(&file)?;
    let expected = capture
        .faces
        .first()
        .ok_or("actual owned File record missing")?;
    std::fs::write(&file.0, b"changed actual owned font generation")
        .map_err(|error| error.to_string())?;
    assert_eq!(
        audit::audit_file_source(&file.0, expected),
        Err(format!("font stamp changed: {}", file.0.display()))
    );
    let stamp = crate::markdown::svg_rasterize::text_shaping::stamp_path_uncached(&file.0)
        .map_err(|()| "changed owned File stamp unavailable".to_owned())?;
    /* WHY: 新しい実stampと古い実digestの組合せはconsumer負例であり、有効proofにしない。 */
    let mut changed = expected.clone();
    changed.stamp = Some(format!("{stamp:?}"));
    assert_eq!(
        audit::audit_file_source(&file.0, &changed),
        Err(format!("font bytes changed: {}", file.0.display()))
    );
    Ok(())
}

pub(super) fn reject_missing_file_stamp(actual: &Arm) -> Result<(), String> {
    let face = actual.capture.faces.first().ok_or("audited face missing")?;
    let file = OwnedFile::copy_from(face.path.as_deref().ok_or("audited path missing")?)?;
    let capture = owned_file_audit(&file)?;
    let expected = capture.faces.first().ok_or("owned face missing")?;
    std::fs::remove_file(&file.0).map_err(|error| error.to_string())?;
    assert_eq!(
        audit::audit_file_source(&file.0, expected),
        Err("font stamp failed after sample".into())
    );
    Ok(())
}
