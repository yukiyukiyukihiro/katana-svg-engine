use super::{GeneratedHtmlTextProvenance, HtmlTextRouting, tree_ids};
use resvg::usvg::{Options, Tree};
use std::{collections::HashSet, sync::Arc};

#[cfg(target_os = "macos")]
#[test]
fn cjk_raster_routing_preserves_other_verified_text() {
    let svg = wrap(
        r#"<text id="latin">Label</text><text id="cjk">予約</text><text id="mixed">A予約</text><text id="nested"><tspan>予約</tspan></text><text id="authored">予約</text>"#,
    );
    let document = resvg::usvg::roxmltree::Document::parse(&svg);
    let mut routing = HtmlTextRouting {
        ids: ["latin", "cjk", "mixed", "nested"]
            .map(str::to_owned)
            .into(),
        all_text_verified: true,
    };
    routing.prefer_skia_for_cjk(&document);
    assert!(!routing.all_text_verified);
    assert_eq!(routing.ids, HashSet::from(["latin".to_owned()]));
}

fn parse(svg: &str) -> Result<Tree, String> {
    let font_bytes = crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES.to_vec();
    let mut fontdb = resvg::usvg::fontdb::Database::new();
    fontdb.load_font_data(font_bytes);
    fontdb.set_sans_serif_family("Noto Sans");
    let options = Options {
        font_family: "Noto Sans".to_string(),
        fontdb: Arc::new(fontdb),
        ..Options::default()
    };
    Tree::from_str(svg, &options).map_err(|error| error.to_string())
}

fn recorded_markup(provenance: &mut GeneratedHtmlTextProvenance) -> String {
    provenance.record(
        r#"<text x="1" y="12" font-family="Noto Sans" fill="black">Label</text>"#.to_string(),
    )
}

fn wrap(markup: &str) -> String {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="24">{markup}</svg>"#)
}

#[cfg(target_os = "macos")]
#[test]
fn selected_font_diagnostic_forces_verified_text_to_skia() -> Result<(), String> {
    use crate::markdown::svg_rasterize::{
        GeneratedClipProvenance, GlyphPaintDiagnostic, SvgRasterizeOps,
    };

    let mut provenance = GeneratedHtmlTextProvenance::default();
    let svg = wrap(&recorded_markup(&mut provenance));
    let tree = parse(&svg)?;
    let document = resvg::usvg::roxmltree::Document::parse(&svg);
    let id = document
        .as_ref()
        .map_err(|error| error.to_string())?
        .descendants()
        .find(|node| node.has_tag_name("text"))
        .and_then(|node| node.attribute("id"))
        .ok_or("generated text id missing")?;
    assert!(routing(&provenance, &svg)?.ids.contains(id));
    let diagnostic = GlyphPaintDiagnostic::for_svg_font("Label", id, "Noto Sans");
    SvgRasterizeOps::render_html_tree_with_text_provenance(
        &tree,
        1.0,
        &svg,
        &GeneratedClipProvenance::default(),
        &provenance,
        &document,
    )
    .map_err(|error| error.to_string())?;
    assert_forced_skia_routes(&diagnostic.route_projection());
    Ok(())
}

#[cfg(target_os = "macos")]
fn assert_forced_skia_routes(routes: &serde_json::Value) {
    assert_eq!(routes[0]["outcome"], "tree-force-skia");
    assert_eq!(routes[0]["removedResvgTextCount"], 1);
    assert_eq!(routes[1]["allTextVerified"], false);
    assert_eq!(routes[1]["targetInResvgIds"], false);
}

fn validated(
    provenance: &GeneratedHtmlTextProvenance,
    svg: &str,
) -> Result<HashSet<String>, String> {
    routing(provenance, svg).map(|routing| routing.ids)
}

fn routing(provenance: &GeneratedHtmlTextProvenance, svg: &str) -> Result<HtmlTextRouting, String> {
    let tree = parse(svg)?;
    let document = resvg::usvg::roxmltree::Document::parse(svg);
    let shared = provenance
        .validated_routing_with_document(&document, &tree)
        .map_err(|error| error.to_string())?;
    let original = provenance
        .validated_routing(svg, &tree)
        .map_err(|error| error.to_string())?;
    assert_eq!(shared.ids, original.ids);
    assert_eq!(shared.all_text_verified, original.all_text_verified);
    Ok(shared)
}

fn embedded_text_image(id: Option<&str>) -> String {
    let id_attribute = id.map_or_else(String::new, |value| format!("id='{value}'%20"));
    format!(
        r#"<image id="embedded" width="1" height="1" href="data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20width='1'%20height='1'%3E%3Ctext%20{id_attribute}font-family='Noto%20Sans'%20x='0'%20y='1'%3EX%3C/text%3E%3C/svg%3E"/>"#
    )
}

#[test]
fn exact_generated_text_markup_is_registered() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let svg = wrap(&markup);
    assert!(markup.starts_with("<text x=\"1\""));
    assert_eq!(
        validated(&provenance, &svg)?,
        HashSet::from(["krr-html-text-1".to_string()])
    );
    assert!(routing(&provenance, &svg)?.all_text_verified);
    Ok(())
}

#[test]
fn provenance_keeps_non_text_and_malformed_markup_unchanged() {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    assert_eq!(provenance.record("<path/>".to_string()), "<path/>");
    assert_eq!(provenance.record("<text".to_string()), "<text");
    assert_eq!(
        provenance.record("<text id=\"existing\">Label</text>".to_string()),
        "<text id=\"existing\">Label</text>"
    );
}

#[path = "svg_rasterize_html_text_provenance_xml_rejection_tests.rs"]
mod xml_rejection_tests;

#[test]
fn text_markup_digest_uses_lowercase_with_leading_zeroes() {
    assert_eq!(
        super::sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
