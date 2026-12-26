use super::{
    Arc, BUNDLED_SANS_SERIF_FONT, CURSIVE_FAMILIES, FANTASY_FAMILIES, bundled_font_db,
    bundled_font_source, configure_generic_families, first_available_family,
};
use resvg::usvg;

#[test]
fn bundled_font_databases_use_the_embedded_bytes_without_copying() {
    let database = bundled_font_db();
    let source = database
        .faces()
        .next()
        .and_then(|face| database.face_source(face.id));
    assert!(matches!(
        (source, bundled_font_source()),
        (Some((usvg::fontdb::Source::Binary(svg), _)), usvg::fontdb::Source::Binary(html))
            if Arc::ptr_eq(&svg, &html)
                && std::ptr::eq(svg.as_ref().as_ref(), BUNDLED_SANS_SERIF_FONT)
    ));
}

#[test]
fn bundled_font_resolves_every_generic_family_without_host_fonts() {
    let mut database = usvg::fontdb::Database::new();
    database.load_font_data(BUNDLED_SANS_SERIF_FONT.to_vec());
    configure_generic_families(&mut database);

    for family in [
        usvg::fontdb::Family::SansSerif,
        usvg::fontdb::Family::Serif,
        usvg::fontdb::Family::Monospace,
        usvg::fontdb::Family::Cursive,
        usvg::fontdb::Family::Fantasy,
    ] {
        assert!(
            database
                .query(&usvg::fontdb::Query {
                    families: &[family],
                    weight: usvg::fontdb::Weight::BOLD,
                    stretch: usvg::fontdb::Stretch::Normal,
                    style: usvg::fontdb::Style::Italic,
                })
                .is_some()
        );
    }
}

#[test]
fn generic_sans_serif_prefers_the_bundled_font() {
    let mut database = usvg::fontdb::Database::new();
    database.load_font_data(BUNDLED_SANS_SERIF_FONT.to_vec());
    configure_generic_families(&mut database);
    let face = database
        .query(&usvg::fontdb::Query {
            families: &[usvg::fontdb::Family::SansSerif],
            weight: usvg::fontdb::Weight::NORMAL,
            stretch: usvg::fontdb::Stretch::Normal,
            style: usvg::fontdb::Style::Normal,
        })
        .and_then(|id| database.face(id));

    assert!(face.is_some_and(|face| {
        face.families.iter().any(|family| family.0 == "Noto Sans")
            && matches!(face.source, usvg::fontdb::Source::Binary(_))
    }));
}

#[test]
fn unavailable_family_list_uses_the_bundled_fallback_name() {
    let database = usvg::fontdb::Database::new();

    assert_eq!(first_available_family(&database, &["Missing"]), "Noto Sans");
}

#[test]
fn fantasy_generic_candidates_include_the_linux_urw_source_family() {
    assert!(FANTASY_FAMILIES.contains(&"D050000L"));
}

#[test]
fn cursive_generic_candidates_include_the_linux_z003_source_family() {
    assert!(CURSIVE_FAMILIES.contains(&"Z003"));
}
