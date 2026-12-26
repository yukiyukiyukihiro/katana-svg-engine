use super::super::{html_font_db_for_text, with_render_scoped_stamp_batch};
use super::{
    MAX_SELECTED_FONT_MEMO_ENTRIES, append_font_run, cached_font_has_char_with_generation,
    family_candidates, family_scope_cache, matching_font_face, resolved_font_runs,
};
use resvg::usvg::fontdb::Source;
use resvg::usvg::fontdb::{Database, ID};
use std::sync::Arc;

const TEST_NORMAL_WEIGHT: u16 = 400;
const LARGE_SCRIPT_START: u32 = 0x0100;
const LARGE_SCRIPT_END: u32 = 0x0240;
const PRIME_TEXT: &str = "A日本";
const KNOWN_AND_NEW_TEXT: &str = "A日本Ж😀";
type FontRuns = Vec<(ID, String)>;
type RunTriplet = (FontRuns, FontRuns, FontRuns);

#[cfg(target_os = "linux")]
#[test]
fn linux_arial_compatibility_preserves_named_family_precedence() -> Result<(), String> {
    let bundled = html_font_db_for_text("Noto Sans", "0");
    let source = matching_font_face(&bundled, "Noto Sans", TEST_NORMAL_WEIGHT, false)
        .and_then(|id| bundled.face(id))
        .ok_or("bundled test family missing")?;
    let family = "Arial, Noto Sans";
    let mut database = Database::new();
    let fallback = insert_test_family(&mut database, source, "Noto Sans");
    let selected = |db: &Database| matching_font_face(db, family, TEST_NORMAL_WEIGHT, false);
    assert_eq!(selected(&database), Some(fallback));
    let compatible = insert_test_family(&mut database, source, "Liberation Sans");
    assert_eq!(selected(&database), Some(compatible));
    let requested = insert_test_family(&mut database, source, "Arial");
    assert_eq!(selected(&database), Some(requested));
    Ok(())
}

#[cfg(target_os = "linux")]
fn insert_test_family(
    database: &mut Database,
    source: &resvg::usvg::fontdb::FaceInfo,
    family: &str,
) -> ID {
    let mut face = source.clone();
    face.id = ID::dummy();
    face.families = vec![(
        family.to_string(),
        resvg::usvg::fontdb::Language::English_UnitedStates,
    )];
    database.push_face_info(face)
}

fn per_character_oracle(
    database: &Arc<Database>,
    base: ID,
    family: &str,
    text: &str,
    weight: u16,
    italic: bool,
) -> FontRuns {
    let candidates = family_candidates(database, family, weight, italic);
    super::with_reusable_stamp_batch(|| {
        let mut result = Vec::new();
        for (fallback, run) in super::html_font_runs(database, base, text, weight, italic) {
            for character in run.chars() {
                let selected = candidates
                    .iter()
                    .copied()
                    .find(|id| {
                        cached_font_has_char_with_generation(database, *id, character).0
                            == Some(true)
                    })
                    .unwrap_or(fallback);
                append_font_run(&mut result, selected, character);
            }
        }
        result
    })
}

fn assert_known_new_result(
    database: &Arc<Database>,
    base: ID,
    family: &str,
    primed: Vec<(ID, String)>,
    actual: Vec<(ID, String)>,
    expected: Vec<(ID, String)>,
) {
    assert_eq!(primed, prime_oracle(database, base, family));
    assert_eq!(actual, expected);
    assert_eq!(reconstruct_runs(&actual), KNOWN_AND_NEW_TEXT);
    assert!(
        family_scope_cache::lookup_runs(
            database,
            base,
            family,
            TEST_NORMAL_WEIGHT,
            false,
            KNOWN_AND_NEW_TEXT,
        )
        .is_none()
    );
}

fn prime_oracle(database: &Arc<Database>, base: ID, family: &str) -> Vec<(ID, String)> {
    per_character_oracle(
        database,
        base,
        family,
        PRIME_TEXT,
        TEST_NORMAL_WEIGHT,
        false,
    )
}

fn prime_then_resolve_new_text(database: &Arc<Database>, base: ID, family: &str) -> RunTriplet {
    with_render_scoped_stamp_batch(|| {
        let primed = resolve_test_runs(database, base, family, PRIME_TEXT);
        let actual = resolve_test_runs(database, base, family, KNOWN_AND_NEW_TEXT);
        let expected = per_character_oracle(
            database,
            base,
            family,
            KNOWN_AND_NEW_TEXT,
            TEST_NORMAL_WEIGHT,
            false,
        );
        (primed, actual, expected)
    })
}

fn resolve_test_runs(database: &Arc<Database>, base: ID, family: &str, text: &str) -> FontRuns {
    resolved_font_runs(database, base, family, text, TEST_NORMAL_WEIGHT, false)
}

fn reconstruct_runs(runs: &[(ID, String)]) -> String {
    runs.iter().map(|(_, run)| run.as_str()).collect()
}

fn large_mixed_script_fixture() -> (&'static str, String, u16, bool) {
    let mut text = String::from("A日本A日本");
    for codepoint in LARGE_SCRIPT_START..LARGE_SCRIPT_END {
        if let Some(character) = char::from_u32(codepoint) {
            text.push(character);
        }
    }
    ("Noto Sans, serif", text, TEST_NORMAL_WEIGHT, false)
}

#[cfg(target_os = "macos")]
#[path = "svg_rasterize_text_family_runs_scope_tests.rs"]
mod scope_tests;

#[path = "svg_rasterize_text_family_runs_selection_tests.rs"]
mod selection_tests;
