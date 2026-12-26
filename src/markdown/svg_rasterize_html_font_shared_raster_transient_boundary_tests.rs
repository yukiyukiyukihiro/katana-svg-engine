use super::*;

type ProvenShared = (Arc<Database>, Arc<CreationProof>);
type MappingWeak = std::sync::Weak<dyn AsRef<[u8]> + Send + Sync>;
const REGULAR_FONT_WEIGHT: u16 = 400;

fn positive_no_route_shared(
    original: &Arc<Database>,
    proof: CreationProof,
) -> Result<ProvenShared, String> {
    assert!(!super::super::super::lazy_diagnostic::active());
    let proof = Arc::new(proof);
    let (shared, shared_proof) =
        super::super::super::lazy_diagnostic::select_database(original, Arc::clone(&proof))
            .ok_or("no-route actual File transient failed")?;
    assert!(!Arc::ptr_eq(original, &shared));
    assert_eq!(shared.len(), original.len());
    assert_style(
        original,
        &proof,
        &shared,
        &shared_proof,
        REGULAR_FONT_WEIGHT,
        false,
    )?;
    for (left, right) in original.faces().zip(shared.faces()) {
        assert_transient_source_metadata(left, right)?;
    }
    assert_generic_families_preserved(original, &shared);
    assert!(shared_proof.selected_current(&shared));
    Ok((shared, shared_proof))
}

fn assert_transient_source_metadata(left: &FaceInfo, right: &FaceInfo) -> Result<(), String> {
    match &left.source {
        Source::File(_) => assert_same_metadata_and_source(left, right),
        Source::Binary(_) => {
            let mut expected = left.clone();
            expected.id = right.id;
            assert!(super::super::super::proof::same_face(&expected, right));
            Ok(())
        }
        Source::SharedFile(_, _) => Err("original positive source is already SharedFile".into()),
    }
}

fn assert_generic_families_preserved(original: &Database, shared: &Database) {
    use resvg::usvg::fontdb::Family;
    for family in [
        Family::Serif,
        Family::SansSerif,
        Family::Cursive,
        Family::Fantasy,
        Family::Monospace,
    ] {
        assert_eq!(original.family_name(&family), shared.family_name(&family));
    }
}

fn shared_mapping_owners(database: &Database) -> Result<Vec<MappingWeak>, String> {
    let owners: Vec<_> = database
        .faces()
        .filter_map(|face| match &face.source {
            Source::SharedFile(_, data) => Some(Arc::downgrade(data)),
            _ => None,
        })
        .collect();
    if owners.is_empty() {
        return Err("positive actual SharedFile mapping missing".into());
    }
    assert!(owners.iter().all(|owner| owner.upgrade().is_some()));
    Ok(owners)
}

fn assert_second_shared_transient_rejected(shared: &Arc<Database>, proof: &Arc<CreationProof>) {
    let before: Vec<_> = shared.faces().cloned().collect();
    let namespace = Arc::downgrade(shared);
    assert!(proof.selected_current(shared));
    assert!(!super::super::super::lazy_diagnostic::active());
    assert!(
        super::super::super::lazy_diagnostic::select_database(shared, Arc::clone(proof)).is_none()
    );
    assert!(proof.selected_current(shared));
    assert!(std::sync::Weak::ptr_eq(&namespace, &Arc::downgrade(shared)));
    assert_eq!(before.len(), shared.len());
    assert!(
        before
            .iter()
            .zip(shared.faces())
            .all(|(left, right)| { super::super::super::proof::same_face(left, right) })
    );
}

fn release_accepted_shared_mapping(
    shared: Arc<Database>,
    proof: Arc<CreationProof>,
) -> Result<(), String> {
    let owners = shared_mapping_owners(&shared)?;
    let database_owner = Arc::downgrade(&shared);
    drop(shared);
    assert!(database_owner.upgrade().is_none());
    /* WHY: accepted proofのprefixが最後のmapping ownerなのでDB解放だけでは失効しない。 */
    assert!(owners.iter().all(|owner| owner.upgrade().is_some()));
    drop(proof);
    assert!(owners.iter().all(|owner| owner.upgrade().is_none()));
    Ok(())
}

#[test]
fn transient_rejects_sharedfile_origin_without_leaking_existing_library_mapping()
-> Result<(), String> {
    SvgRasterizeOps::with_html_font_render_scope(|| -> Result<(), String> {
        let (original, proof) = original();
        let original_owner = Arc::downgrade(&original);
        let (shared, shared_proof) = positive_no_route_shared(&original, proof)?;
        assert_second_shared_transient_rejected(&shared, &shared_proof);
        release_accepted_shared_mapping(shared, shared_proof)?;
        drop(original);
        assert!(original_owner.upgrade().is_none());
        assert!(!super::super::super::lazy_diagnostic::active());
        Ok(())
    })
}
