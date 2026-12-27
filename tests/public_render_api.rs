use katana_svg_engine::markdown::svg_rasterize::escape_xml_attribute;
use katana_svg_engine::{render, render_node, tiny_skia, usvg};

#[test]
fn public_render_entry_points_accept_the_same_tree_and_pixmap()
-> Result<(), Box<dyn std::error::Error>> {
    const INPUT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="2"><rect width="2" height="2" fill="red"/></svg>"#;
    let tree = usvg::Tree::from_str(INPUT, &usvg::Options::default())?;
    let node = tree.root().children().first().ok_or("missing rectangle")?;
    let size = tree.size().to_int_size();
    let mut whole = tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("missing pixmap")?;
    let mut part = whole.clone();
    let transform = tiny_skia::Transform::identity();

    render(&tree, transform, &mut whole.as_mut());
    render_node(node, transform, &mut part.as_mut()).ok_or("empty node")?;

    assert_eq!(whole.data(), part.data());
    assert!(whole.data().iter().any(|&value| value != 0));
    Ok(())
}

#[test]
fn reexported_attribute_encoder_and_decoder_keep_their_signatures() {
    let escape: fn(&str) -> String = escape_xml_attribute;
    assert_eq!(escape(r#"<&>"'"#), "&lt;&amp;&gt;&quot;&apos;");
    type DecodeSvgz = fn(&[u8]) -> Result<Vec<u8>, usvg::Error>;
    let decompress: DecodeSvgz = usvg::decompress_svgz;
    assert!(matches!(
        decompress(b"svg"),
        Err(usvg::Error::MalformedGZip)
    ));
}
