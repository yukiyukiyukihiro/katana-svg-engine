use super::usvg;
use crate::markdown::svg_rasterize::font::platform::{PlatformFontStrategy, font_platform};
use std::ops::ControlFlow;

pub(in crate::markdown::svg_rasterize::text_shaping) fn matching_font_face(
    database: &usvg::fontdb::Database,
    font_family: &str,
    font_weight: u16,
    italic: bool,
) -> Option<usvg::fontdb::ID> {
    matching_font_face_with_platform(database, font_family, font_weight, italic, &font_platform())
}

fn matching_font_face_with_platform(
    database: &usvg::fontdb::Database,
    font_family: &str,
    font_weight: u16,
    italic: bool,
    platform: &impl PlatformFontStrategy,
) -> Option<usvg::fontdb::ID> {
    let mut names = css_font_family_names(font_family);
    if let ControlFlow::Break(selection) =
        platform.face_override(database, font_family, names.clone(), font_weight, italic)
    {
        return selection;
    }
    /* WHY: fontdb と同じ指定順で最初の一致を返す。候補名の複製と未使用の別名解決を省く。 */
    names.find_map(|name| {
        let family = platform_font_family(database, name, platform);
        database.query(&usvg::fontdb::Query {
            families: std::slice::from_ref(&family),
            weight: usvg::fontdb::Weight(font_weight),
            stretch: usvg::fontdb::Stretch::Normal,
            style: if italic {
                usvg::fontdb::Style::Italic
            } else {
                usvg::fontdb::Style::Normal
            },
        })
    })
}

fn platform_font_family<'a>(
    database: &'a usvg::fontdb::Database,
    name: &'a str,
    platform: &impl PlatformFontStrategy,
) -> usvg::fontdb::Family<'a> {
    let system_ui_family = name
        .eq_ignore_ascii_case("system-ui")
        .then(|| platform.installed_system_ui_family())
        .flatten();
    fontdb_family_for_database(
        database,
        name,
        system_ui_family,
        platform.compatible_named_family(name),
    )
}

fn fontdb_family_for_database<'a>(
    database: &'a usvg::fontdb::Database,
    name: &'a str,
    system_ui_family: Option<&str>,
    compatible_family: Option<&str>,
) -> usvg::fontdb::Family<'a> {
    if let Some(actual) = system_ui_family.and_then(|name| family_name_in_database(database, name))
    {
        return usvg::fontdb::Family::Name(actual);
    }
    let family = fontdb_family(name);
    let usvg::fontdb::Family::Name(requested) = family else {
        return family;
    };
    family_name_in_database(database, requested)
        .or_else(|| compatible_family.and_then(|name| family_name_in_database(database, name)))
        .map_or(family, usvg::fontdb::Family::Name)
}

#[cfg(test)]
#[path = "svg_rasterize_text_font_family_tests.rs"]
mod tests;

fn family_name_in_database<'a>(
    database: &'a usvg::fontdb::Database,
    requested: &str,
) -> Option<&'a str> {
    database
        .faces()
        .flat_map(|face| face.families.iter())
        .find(|(actual, _)| actual.eq_ignore_ascii_case(requested))
        .map(|(actual, _)| actual.as_str())
}
pub(in crate::markdown::svg_rasterize::text_shaping) fn css_font_family_names(
    value: &str,
) -> impl Iterator<Item = &str> + Clone {
    value
        .split(',')
        .map(str::trim)
        .map(|name| name.trim_matches(['\'', '"']))
        .filter(|name| !name.is_empty())
}
pub(in crate::markdown::svg_rasterize::text_shaping) fn fontdb_family(
    name: &str,
) -> usvg::fontdb::Family<'_> {
    use usvg::fontdb::Family;
    match name {
        n if n.eq_ignore_ascii_case("serif") => Family::Serif,
        n if n.eq_ignore_ascii_case("sans-serif") => Family::SansSerif,
        n if n.eq_ignore_ascii_case("system-ui")
            || n.eq_ignore_ascii_case("-apple-system")
            || n.eq_ignore_ascii_case("blinkmacsystemfont") =>
        {
            font_platform().system_alias()
        }
        n if n.eq_ignore_ascii_case("cursive") => Family::Cursive,
        n if n.eq_ignore_ascii_case("fantasy") => Family::Fantasy,
        n if n.eq_ignore_ascii_case("monospace") => Family::Monospace,
        _ => Family::Name(name),
    }
}
