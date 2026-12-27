use super::super::SvgRasterizeOps;
use katana_render_support::process::ProcessService;
use std::error::Error;

const CHILD: &str = "KATANA_STANDALONE_FONT_MGR_CHILD";
const COMPLETED: &str = "STANDALONE_FONT_MANAGER_FINISHED";
const CHILD_ENABLED: &str = "1";
const ZERO_POOL_WARNINGS: usize = 0;
const CASE: &str =
    "markdown::svg_rasterize::html_glyph::worker::standalone_text_releases_font_manager_objects";

#[test]
fn standalone_text_releases_font_manager_objects() -> Result<(), Box<dyn Error>> {
    if std::env::var_os(CHILD).is_some() {
        return run_standalone_child();
    }

    run_standalone_parent()
}

fn run_standalone_child() -> Result<(), Box<dyn Error>> {
    for text in ["loaded", "日本語"] {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="32"><text x="2" y="24" font-family="Hiragino Kaku Gothic ProN" font-size="20">{text}</text></svg>"#
        );
        let first = SvgRasterizeOps::rasterize_html_svg(&svg, 1.0)?;
        let again = SvgRasterizeOps::rasterize_html_svg(&svg, 1.0)?;
        let (pixels, remainder) = first.rgba.as_chunks::<{ super::RGBA_CHANNELS }>();
        assert!(remainder.is_empty());
        assert!(pixels.iter().any(|pixel| pixel[super::ALPHA_CHANNEL] != 0));
        assert_eq!(first.rgba, again.rgba);
    }
    println!("{COMPLETED}");
    Ok(())
}

fn run_standalone_parent() -> Result<(), Box<dyn Error>> {
    /* WHY: 初回の列挙を他の描画やGUIの一時オブジェクト管理から切り離す。 */
    let child = ProcessService::create_command(std::env::current_exe()?)
        .args(["--exact", CASE, "--nocapture"])
        .env(CHILD, CHILD_ENABLED)
        .env("OBJC_DEBUG_MISSING_POOLS", "YES")
        .output()?;
    let output = String::from_utf8_lossy(&child.stdout);
    let warnings = String::from_utf8_lossy(&child.stderr)
        .matches("no pool in place")
        .count();
    assert!(
        child.status.success() && output.contains(COMPLETED),
        "{output}"
    );
    assert_eq!(
        warnings, ZERO_POOL_WARNINGS,
        "standalone font manager initialization"
    );
    Ok(())
}
