use super::*;

#[test]
fn original_arc_prefix_seal_load_and_recapture_invalidate_binding() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let (mut proof, mut database) = fixture.load()?;
    assert!(proof.seal_original(&database));
    proof.capture_prefix(&database);
    assert!(!proof.original_matches(&database));
    assert!(proof.current(&database));
    assert!(proof.seal_original(&database));
    let another_absent = fixture.root.join("also-absent.ttf");
    proof.load(
        Arc::make_mut(&mut database),
        &[another_absent.to_str().ok_or("fixture path is not UTF-8")?],
    );
    assert!(!proof.original_matches(&database));
    assert!(proof.current(&database));
    assert!(proof.seal_original(&database));
    assert!(proof.original_matches(&database));
    fixture.cleanup()?;
    Ok(())
}

pub(super) fn assert_same_local_ids(first: &Database, second: &Database) {
    assert_eq!(first.len(), second.len());
    assert_eq!(
        first.faces().map(|face| face.id).collect::<Vec<_>>(),
        second.faces().map(|face| face.id).collect::<Vec<_>>()
    );
}

pub(super) fn assert_seal_released(proof: &CreationProof) -> Result<(), String> {
    assert!(
        proof
            .original_database
            .get()
            .ok_or("seal missing")?
            .upgrade()
            .is_none()
    );
    Ok(())
}

pub(super) fn mutate_face_weight(other: &mut Arc<Database>) -> Result<(), String> {
    let id = other.faces().next().ok_or("real face missing")?.id;
    let mut face = other.face(id).ok_or("real face missing")?.clone();
    const BLACK_WEIGHT: u16 = 900;
    face.weight = resvg::usvg::fontdb::Weight(BLACK_WEIGHT);
    Arc::make_mut(other).remove_face(id);
    Arc::make_mut(other).push_face_info(face);
    Ok(())
}

pub(super) fn check_first_generation_attempt(
    fixture: &Fixture,
    proof: &CreationProof,
    database: &Arc<Database>,
    present: bool,
) -> Result<(), String> {
    assert!(text_shaping::known_memo_usable());
    assert!(proof.original_matches(database));
    assert!(proof.current(database));
    assert!(proof.selected_current(database));
    if present {
        let replacement = fixture.root.join("replacement.ttf");
        std::fs::write(&replacement, font::BUNDLED_SANS_SERIF_FONT)
            .map_err(|error| error.to_string())?;
        std::fs::rename(replacement, &fixture.present).map_err(|error| error.to_string())?;
    } else {
        std::fs::write(&fixture.absent, font::BUNDLED_SANS_SERIF_FONT)
            .map_err(|error| error.to_string())?;
        assert!(!proof.current(database));
    }
    assert!(proof.original_matches(database));
    assert!(!proof.selected_current(database));
    Ok(())
}

pub(super) fn assert_original_repeatedly(proof: &CreationProof, database: &Arc<Database>) {
    let strong = Arc::strong_count(database);
    const RECHECKS: usize = 3;
    for _ in 0..RECHECKS {
        assert!(proof.original_matches(database));
        assert!(proof.current(database));
        assert_eq!(Arc::strong_count(database), strong);
    }
}

pub(super) fn disassociate_original(
    proof: &CreationProof,
    database: &mut Arc<Database>,
    old: &std::sync::Weak<Database>,
) {
    assert!(Arc::get_mut(database).is_none());
    let _ = Arc::make_mut(database);
    assert!(old.upgrade().is_none());
    assert!(!proof.original_matches(database));
    assert!(proof.current(database));
}
