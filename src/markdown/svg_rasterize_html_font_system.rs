use resvg::usvg;
use std::{collections::BTreeSet, path::PathBuf};

#[path = "svg_rasterize_html_font_platform.rs"]
pub(in crate::markdown::svg_rasterize) mod platform;
use platform::{PlatformFontStrategy, font_platform};
#[cfg(any(test, target_os = "macos", target_os = "ios"))]
#[path = "svg_rasterize_html_font_native_paths.rs"]
mod native_paths;
#[cfg(test)]
use native_paths::named_font_paths;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use native_paths::native_system_font_paths;
#[cfg(windows)]
#[path = "svg_rasterize_html_font_windows_paths.rs"]
mod windows_paths;
#[cfg(windows)]
use windows_paths::windows_system_font_paths as native_system_font_paths;

/* WHY: 任意のHTMLが大量のfamilyを指定しても、同期したfontconfig探索は描画ごとに1回・有限件にする。 */
const MAX_SYSTEM_FONT_FAMILIES_PER_REQUEST: usize = 16;

pub(super) fn installed_family_requests(
    families: &[String],
    needs_cjk: bool,
) -> impl Iterator<Item = &str> {
    let installed_families = families
        .iter()
        .map(String::as_str)
        .filter(|family| !super::sources::is_generic_font_family(family))
        .flat_map(|family| {
            [
                Some(family),
                font_platform().compatible_named_family(family),
            ]
        })
        .flatten();
    let system_ui = families
        .iter()
        .any(|family| family == "system-ui")
        .then(|| font_platform().installed_system_ui_family())
        .flatten();
    let cjk_fallback = needs_cjk
        .then(|| font_platform().cjk_fallback_family())
        .flatten();
    installed_families.chain(system_ui).chain(cjk_fallback)
}

#[cfg(test)]
pub(super) fn load_requested_system_font_families<'a>(
    database: &mut usvg::fontdb::Database,
    families: impl IntoIterator<Item = &'a str>,
) {
    let mut loaded_paths = BTreeSet::new();
    load_requested_system_font_families_once(database, families, &mut loaded_paths);
}

pub(super) fn load_requested_system_font_families_once<'a>(
    database: &mut usvg::fontdb::Database,
    families: impl IntoIterator<Item = &'a str>,
    loaded_paths: &mut BTreeSet<PathBuf>,
) {
    let families = requested_system_font_families(families);
    if families.is_empty() {
        return;
    }
    load_system_font_paths(
        database,
        requested_system_font_paths(&families),
        loaded_paths,
    );
}

fn load_system_font_paths(
    database: &mut usvg::fontdb::Database,
    paths: impl IntoIterator<Item = PathBuf>,
    loaded_paths: &mut BTreeSet<PathBuf>,
) {
    for path in paths {
        let should_load = match super::sources::canonical_font_source_path(&path) {
            Ok(identity) => loaded_paths.insert(identity),
            Err(error) => {
                log::debug!(
                    "書体の絶対パスを解決できないため元のパスを使います: {}",
                    error.kind()
                );
                true
            }
        };
        if should_load {
            database.load_font_source(usvg::fontdb::Source::File(path));
        }
    }
}

fn requested_system_font_families<'a>(
    families: impl IntoIterator<Item = &'a str>,
) -> BTreeSet<&'a str> {
    let mut requested = BTreeSet::new();
    for family in families {
        if requested.len() == MAX_SYSTEM_FONT_FAMILIES_PER_REQUEST {
            break;
        }
        if !family.is_empty() {
            requested.insert(family);
        }
    }
    requested
}

fn requested_system_font_paths(families: &BTreeSet<&str>) -> BTreeSet<PathBuf> {
    existing_system_font_paths(font_platform().installed_paths(families))
}

fn existing_system_font_paths(paths: impl IntoIterator<Item = PathBuf>) -> BTreeSet<PathBuf> {
    paths.into_iter().filter(|path| path.is_file()).collect()
}

fn fontconfig_font_paths(families: &BTreeSet<&str>) -> BTreeSet<PathBuf> {
    parse_fontconfig_output(
        katana_render_support::process::ProcessService::create_command("fc-list")
            .args(["--format", "%{family}\\t%{file}\\n"])
            .output(),
        families,
    )
}

fn parse_fontconfig_output(
    output: std::io::Result<std::process::Output>,
    families: &BTreeSet<&str>,
) -> BTreeSet<PathBuf> {
    let output = match output {
        Ok(output) if output.status.success() => output,
        _ => return BTreeSet::new(),
    };
    let output = match String::from_utf8(output.stdout) {
        Ok(output) => output,
        Err(_) => return BTreeSet::new(),
    };
    parse_fontconfig_font_paths(&output, families)
}

fn parse_fontconfig_font_paths(
    output: &str,
    requested_families: &BTreeSet<&str>,
) -> BTreeSet<PathBuf> {
    output
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(families, _)| fontconfig_families_include_any(families, requested_families))
        .map(|(_, path)| PathBuf::from(path))
        .collect()
}

fn fontconfig_families_include(families: &str, requested_family: &str) -> bool {
    families
        .split(',')
        .any(|family| family.trim().eq_ignore_ascii_case(requested_family))
}

fn fontconfig_families_include_any(families: &str, requested_families: &BTreeSet<&str>) -> bool {
    requested_families
        .iter()
        .any(|requested_family| fontconfig_families_include(families, requested_family))
}

#[cfg(test)]
#[path = "svg_rasterize_html_font_system_fallback_tests.rs"]
mod fallback_tests;
#[cfg(test)]
#[path = "svg_rasterize_html_font_system_tests.rs"]
mod tests;
