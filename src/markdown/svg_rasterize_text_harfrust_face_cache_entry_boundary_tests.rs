use super::{Arc, AtomicBool, Database, Font, FontHandle, Ordering};

#[test]
fn poisoned_handle_rejects_clean_and_fresh_handle_accepts_it() -> Result<(), String> {
    let mut database = Database::new();
    let bytes = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
    database.load_font_data(bytes.to_vec());
    let face = database.faces().next().ok_or("real font face missing")?.id;
    let font = Font::new(bytes.to_vec(), 0).ok_or("real font missing")?;
    let poisoned = Arc::new(AtomicBool::new(false));
    let handle = FontHandle {
        font,
        key: None,
        poisoned: Some(Arc::clone(&poisoned)),
        retained_source_bytes: bytes.len(),
    };
    assert!(handle.clean(&database, face));
    poisoned.store(true, Ordering::Release);
    assert!(!handle.clean(&database, face));
    Ok(())
}
