use super::*;

#[test]
fn measured_routes_record_the_stage_for_the_selected_font_source() -> Result<(), String> {
    let file = AuditFile::new()?;
    let (database, proof, _) = file.input()?;
    for (route, expected_stage) in [
        (SourceRoute::File, "file_cached_db_proof"),
        (SourceRoute::SharedFile, "shared_transient_proof"),
    ] {
        let (selection, capture) = FontSourceCapture::with_route(route, Mode::Measure, || {
            super::super::super::select_database(&database, Arc::clone(&proof))
        });
        let (selected, selected_proof) = selection.ok_or("font route setup failed")?;
        assert!(selected_proof.current(&selected));
        assert_eq!(
            capture
                .stages
                .iter()
                .map(|stage| stage.0)
                .collect::<Vec<_>>(),
            [expected_stage]
        );
        assert!(capture.errors.is_empty());
    }
    Ok(())
}

#[test]
fn lazy_audit_records_real_file_digest_and_ignores_missing_local_id() -> Result<(), String> {
    let file = AuditFile::new()?;
    let (database, proof, id) = file.input()?;
    let owner = Arc::downgrade(&database);
    assert!(!active());
    let (selected, capture) = FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, || {
        audited_selection(&database, &proof, id)
    });
    let selected = selected?;
    assert!(!active());
    assert_file_audit_records(&capture, &file, &database, id)?;
    assert_file_audit_owners(&capture, &owner);
    drop(selected);
    assert_eq!(Arc::strong_count(&database), 1);
    drop(database);
    assert!(owner.upgrade().is_none());
    assert!(
        capture
            .database_owners
            .iter()
            .chain(&capture.selected_database_owners)
            .all(|retained| retained.upgrade().is_none())
    );
    Ok(())
}

#[test]
fn lazy_audit_stale_file_rejects_route_before_setup() -> Result<(), String> {
    let file = AuditFile::new()?;
    let (database, proof, _) = file.input()?;
    let owner = Arc::downgrade(&database);
    /* WHY: 実ファイルの世代を直列に変え、raceや架空stampで失効を模擬しない。 */
    std::fs::write(&file.0, b"invalid font generation").map_err(|error| error.to_string())?;
    assert!(!proof.current(&database));
    let (selected, capture) = FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, || {
        super::super::super::select_database(&database, proof)
    });
    assert!(selected.is_none());
    assert_eq!(capture.errors, ["CreationProof invalid before route setup"]);
    assert_no_captured_records(&capture);
    assert!(!active());
    assert_eq!(Arc::strong_count(&database), 1);
    drop(database);
    assert!(owner.upgrade().is_none());
    Ok(())
}

#[test]
fn lazy_audit_does_not_record_a_selection_that_became_stale() -> Result<(), String> {
    let file = AuditFile::new()?;
    let (database, proof, _) = file.input()?;
    assert!(proof.current(&database));
    std::fs::write(&file.0, b"replacement after selection").map_err(|error| error.to_string())?;

    let (selected, capture) = FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, || {
        super::super::super::routes::record_database_selection((database, proof))
    });
    assert!(selected.is_none());
    assert_eq!(capture.errors, ["CreationProof invalid after route setup"]);
    assert_no_captured_records(&capture);
    Ok(())
}

#[test]
fn diagnostic_file_fixture_rejects_replaced_font_without_retaining_database() -> Result<(), String>
{
    let file = AuditFile::new()?;
    let (database, proof, _) = file.input()?;
    let validate = super::super::super::routes::validate_file_fixture_database;
    let owner = Arc::downgrade(&database);
    let valid = validate(Arc::clone(&database), Arc::clone(&proof))
        .ok_or("unchanged diagnostic database rejected")?;
    assert!(Arc::ptr_eq(&valid.database, &database));
    drop(valid);
    std::fs::write(&file.0, b"replaced font").map_err(|error| error.to_string())?;
    assert!(validate(database, proof).is_none());
    assert!(owner.upgrade().is_none());
    Ok(())
}

#[test]
fn lazy_audit_rejects_a_file_removed_after_route_selection() -> Result<(), String> {
    let file = AuditFile::new()?;
    let (database, proof, id) = file.input()?;
    let (selected, capture) = FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, || {
        let (selected, _) = super::super::super::select_database(&database, proof)
            .ok_or("valid File audit route rejected")?;
        std::fs::remove_file(&file.0).map_err(|error| error.to_string())?;
        record_selected_face(&selected, Some(id));
        Ok::<_, String>(selected)
    });
    assert!(Arc::ptr_eq(&selected?, &database));
    assert_eq!(
        capture.errors,
        ["selected font source could not be audited"]
    );
    assert_eq!(capture.database_owners.len(), 1);
    assert!(capture.faces.is_empty());
    assert!(capture.selected_database_owners.is_empty());
    assert!(capture.shared_byte_owners.is_empty());
    assert_eq!(capture.dropped, 0);
    assert!(!active());
    Ok(())
}
