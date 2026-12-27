use super::*;

pub(super) fn overflow_database(database: &Database, id: ID) -> Result<Arc<Database>, String> {
    let mut face = database.face(id).ok_or("actual face missing")?.clone();
    face.families
        .first_mut()
        .ok_or("actual family missing")?
        .0
        .push('x');
    let mut overflow = Database::new();
    assert_eq!(overflow.push_face_info(face), id);
    Ok(Arc::new(overflow))
}

pub(super) fn assert_overflow_event_size(
    accepted: &serde_json::Value,
    database: &Database,
    id: ID,
) -> Result<(), String> {
    let face = database.face(id).ok_or("overflow face missing")?;
    let family = &face.families.first().ok_or("overflow family missing")?.0;
    let mut enlarged = accepted.clone();
    /* WHY: 実 admission の JSON を基に、実 DB の差分一文字だけを対照する。 */
    enlarged["expectedFace"]["families"][0] = family.clone().into();
    assert_eq!(
        enlarged.to_string().len(),
        super::super::MAX_EVENT_JSON_BYTES + 1
    );
    assert_eq!(enlarged["expectedFace"]["sourceKind"], "Binary");
    assert_eq!(
        database.with_face_data(id, |data, _| data == BUNDLED_SANS_SERIF_FONT),
        Some(true)
    );
    Ok(())
}

pub(super) fn assert_nested_json_boundary(
    observer: &Scope,
    database: &Database,
    overflow: &Database,
    id: ID,
) {
    let outer = observer.snapshot();
    let inner = Scope::enter();
    admission_result(overflow, Some(id), Some(id));
    assert!(inner.snapshot().events.is_empty());
    assert_eq!(inner.snapshot().dropped, 1);
    admission_result(database, Some(id), Some(id));
    assert_eq!(inner.snapshot().events.len(), 1);
    assert_eq!(inner.snapshot().dropped, 1);
    drop(inner);
    assert_eq!(observer.snapshot().events, outer.events);
    assert_eq!(observer.snapshot().dropped, outer.dropped);
}

#[test]
fn event_serialization_records_parse_and_admission_boundary_events() -> Result<(), String> {
    let observer = Scope::enter();
    let valid = std::sync::atomic::AtomicBool::new(true);
    let selected = std::sync::atomic::AtomicBool::new(false);
    let timing = TreeParseTiming::default();

    known_result(false, &valid, &selected, &timing);
    eager_reparse(&valid, &selected);
    known_attempt();
    eager_attempt();
    known_return();
    eager_result(true);
    prepare_unavailable();
    prepare_ascii_unavailable();
    prepare_known_unavailable();
    prepare_ready();
    reject_family();
    reject_stretch();
    reject_style();

    let events = observer.snapshot().events;
    assert_eq!(events.len(), 13);
    assert_eq!(events[0]["stage"], "known_parse_result");
    assert_eq!(events[1]["route"], "eager_reparse");
    assert_eq!(events[5]["success"], true);
    assert_eq!(events[12]["reason"], "style_not_normal_or_italic");
    Ok(())
}

#[test]
fn raster_observer_records_real_known_fallback_and_eager_fallback() -> Result<(), String> {
    let (mut database, id, _bytes) = real_database()?;
    let observer = Scope::enter();
    known_fallback('A', &[id], &database, None);

    let mut options = resvg::usvg::Options::default();
    install_eager(&mut options);
    let _ = (options.font_resolver.select_fallback)('A', &[id], &mut database);

    let events = observer.snapshot().events;
    assert_eq!(events.len(), 2);
    assert_eq!(events[0]["route"], "known_probe");
    assert_eq!(events[1]["route"], "eager");
    Ok(())
}
