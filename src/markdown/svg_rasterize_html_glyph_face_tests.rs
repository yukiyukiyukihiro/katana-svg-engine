use super::*;
use crate::markdown::svg_rasterize::text_shaping::harfrust::map_immutable_font_data;
use resvg::usvg::fontdb::{Database, Source};

#[test]
fn glyphs_reuse_only_the_registered_immutable_mapping() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("/System/Library/Fonts/ヒラギノ明朝 ProN.ttc").canonicalize()?;
    let MappingFixture {
        database,
        registered,
        unregistered,
        index,
        from_selection,
    } = registered_mapping_fixture(&path)?;

    let rasterizer = HtmlGlyphRasterizer::new(&database);
    let (_, reused) = rasterizer
        .registered_immutable_mapping(registered, &path, index)
        .ok_or("glyphs did not reuse selected font mapping")?;
    assert!(Arc::ptr_eq(&reused, &from_selection));
    assert!(
        rasterizer
            .registered_immutable_mapping(unregistered, &path, index)
            .is_none()
    );
    assert_face_cache_hit(&rasterizer, &database, registered)?;
    let mapping = Arc::downgrade(&reused);
    drop(rasterizer);
    drop(reused);
    drop(from_selection);
    drop(database);
    assert!(mapping.upgrade().is_none());
    Ok(())
}

struct MappingFixture {
    database: Database,
    registered: usvg::fontdb::ID,
    unregistered: usvg::fontdb::ID,
    index: u32,
    from_selection: immutable_font_mappings::MappedFontBytes,
}

fn registered_mapping_fixture(path: &Path) -> Result<MappingFixture, Box<dyn std::error::Error>> {
    let stamp = stamp_path_uncached(path).map_err(|_| "system font stamp unavailable")?;
    let length = stamp.file_length();
    let from_selection = immutable_font_mappings::acquire(path, &stamp, length)
        .ok_or("selected system font mapping unavailable")?;
    let other_mapping = map_immutable_font_data(path, length)?;
    let mut database = Database::new();
    let ids =
        database.load_font_source(Source::SharedFile(path.to_owned(), from_selection.clone()));
    let registered = *ids.first().ok_or("selected font face unavailable")?;
    let index = database
        .face(registered)
        .ok_or("selected font face missing")?
        .index;
    let ids = database.load_font_source(Source::SharedFile(path.to_owned(), other_mapping));
    let unregistered = *ids.first().ok_or("independent font face unavailable")?;
    Ok(MappingFixture {
        database,
        registered,
        unregistered,
        index,
        from_selection,
    })
}

fn assert_face_cache_hit(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    database: &Database,
    registered: usvg::fontdb::ID,
) -> Result<(), Box<dyn std::error::Error>> {
    let first = rasterizer
        .ensure_face(registered)?
        .ok_or("native face missing")?;
    let second = HtmlGlyphRasterizer::new(database)
        .ensure_face(registered)?
        .ok_or("cached native face missing")?;
    assert_eq!(
        first.typeface.as_skia().unique_id(),
        second.typeface.as_skia().unique_id()
    );
    Ok(())
}
