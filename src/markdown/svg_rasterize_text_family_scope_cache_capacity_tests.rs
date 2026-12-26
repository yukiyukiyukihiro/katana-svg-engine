use super::super::{family_runs::resolved_font_runs, html_font_db_for_text, matching_font_face};
use super::{Scope, lookup_known};
use resvg::usvg::fontdb::{Database, ID};
use std::sync::Arc;

const CONTEXT_CAPACITY: usize = 16;
const CHARACTER_CAPACITY: usize = 256;
const TEST_WEIGHT: u16 = 400;
const TEST_FAMILY: &str = "Noto Sans, serif";
const CONTEXT_WEIGHTS: [u16; 4] = [400, 500, 600, 700];
const FIRST_TEST_CODEPOINT: u32 = 0x0100;
const NEW_TEST_CODEPOINT: u32 = 0x0240;
type FontRuns = Vec<(ID, String)>;
type ContextSpec = (&'static str, u16, bool);

#[test]
fn fifo_context_bound_evicts_oldest_and_keeps_latest_real_font_entry() -> Result<(), String> {
    super::super::font::with_validated_stamp_batch(context_capacity_case)
}

fn context_capacity_case() -> Result<(), String> {
    let text = "A";
    let database = html_font_db_for_text(TEST_FAMILY, text);
    let base = matching_font_face(&database, TEST_FAMILY, TEST_WEIGHT, false)
        .ok_or_else(|| "public Noto Sans face must be available".to_string())?;
    let expected = per_character_oracle(&database, base, TEST_FAMILY, text, TEST_WEIGHT, false);
    let _scope = Scope::enter();
    resolve_context(&database, base, TEST_FAMILY, TEST_WEIGHT, false, text);
    assert_known(&database, base, TEST_FAMILY, TEST_WEIGHT, false, text)?;
    for (family, weight, italic) in distinct_contexts()
        .into_iter()
        .skip(1)
        .take(CONTEXT_CAPACITY)
    {
        resolve_context(&database, base, family, weight, italic, text);
    }
    assert_eq!(context_count(), CONTEXT_CAPACITY);
    assert_cache_bounds()?;
    assert!(lookup_known(&database, base, TEST_FAMILY, TEST_WEIGHT, false, text).is_none());
    let (family, weight, italic) = latest_context()?;
    assert_known(&database, base, family, weight, italic, text)?;
    assert_eq!(
        resolve_context(&database, base, TEST_FAMILY, TEST_WEIGHT, false, text),
        expected
    );
    Ok(())
}

fn latest_context() -> Result<ContextSpec, String> {
    distinct_contexts()
        .into_iter()
        .skip(1)
        .nth(CONTEXT_CAPACITY - 1)
        .ok_or_else(|| "latest context missing".to_string())
}

fn assert_cache_bounds() -> Result<(), String> {
    super::ACTIVE.with(|active| {
        let cache = active.borrow();
        let Some(cache) = cache.as_ref() else {
            return Err("active cache scope missing".to_string());
        };
        if cache.contexts.len() > super::MAX_CONTEXTS
            || cache.total_entries > super::MAX_TOTAL_ENTRIES
            || cache.total_family_bytes > super::MAX_TOTAL_FAMILY_BYTES
        {
            return Err("cache aggregate bound exceeded".to_string());
        }
        for context in &cache.contexts {
            if context.selections.len() > super::MAX_CONTEXT_CHARS
                || context.selections.len() != context.insertion_order.len()
            {
                return Err("cache context bound exceeded".to_string());
            }
        }
        Ok(())
    })
}

fn distinct_contexts() -> Vec<ContextSpec> {
    [
        "Noto Sans, serif",
        "Noto Sans,  serif",
        "Noto Sans , serif",
        "Noto Sans, serif ",
    ]
    .into_iter()
    .flat_map(|family| {
        CONTEXT_WEIGHTS.into_iter().flat_map(move |weight| {
            [false, true]
                .into_iter()
                .map(move |italic| (family, weight, italic))
        })
    })
    .collect()
}

fn bounded_text(count: usize) -> String {
    let mut text = String::new();
    let mut codepoint = FIRST_TEST_CODEPOINT;
    while text.chars().count() < count {
        if let Some(character) = char::from_u32(codepoint) {
            text.push(character);
        }
        codepoint += 1;
    }
    text
}

fn per_character_oracle(
    database: &Arc<Database>,
    base: ID,
    family: &str,
    text: &str,
    weight: u16,
    italic: bool,
) -> FontRuns {
    let mut result = Vec::new();
    for character in text.chars() {
        let character_text = character.to_string();
        for (face, run) in
            resolved_font_runs(database, base, family, &character_text, weight, italic)
        {
            for selected_character in run.chars() {
                super::super::font::append_font_run(&mut result, face, selected_character);
            }
        }
    }
    result
}

fn reconstruct_runs(runs: &[(ID, String)]) -> String {
    runs.iter().map(|(_, run)| run.as_str()).collect()
}

#[path = "svg_rasterize_text_family_scope_cache_capacity_character_tests.rs"]
mod character_tests;
use character_tests::{assert_known, context_count, resolve_context};
