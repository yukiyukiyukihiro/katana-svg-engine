#[cfg(target_os = "macos")]
type RealDatabase = (
    std::sync::Arc<resvg::usvg::fontdb::Database>,
    resvg::usvg::fontdb::ID,
    std::sync::Weak<dyn AsRef<[u8]> + Send + Sync>,
);

#[cfg(target_os = "macos")]
pub(super) fn real_database() -> Result<RealDatabase, String> {
    use resvg::usvg::fontdb::{Database, Source};
    use std::sync::Arc;

    let mut database = Database::new();
    let binary: Arc<dyn AsRef<[u8]> + Send + Sync> =
        Arc::new(super::super::BUNDLED_SANS_SERIF_FONT.to_vec());
    let bytes = Arc::downgrade(&binary);
    let ids = database.load_font_source(Source::Binary(binary));
    let id = ids.first().copied().ok_or("real Noto face missing")?;
    assert_eq!(
        database.with_face_data(id, |data, _| {
            data == super::super::BUNDLED_SANS_SERIF_FONT
        }),
        Some(true)
    );
    Ok((Arc::new(database), id, bytes))
}
