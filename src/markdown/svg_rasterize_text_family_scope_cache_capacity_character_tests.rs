use super::*;

#[test]
fn fifo_character_bound_replaces_oldest_real_font_selection() -> Result<(), String> {
    super::super::super::font::with_validated_stamp_batch(character_capacity_case)
}

fn character_capacity_case() -> Result<(), String> {
    let first_text = bounded_text(CHARACTER_CAPACITY);
    let new_character = char::from_u32(NEW_TEST_CODEPOINT).ok_or("new character missing")?;
    let second_text = format!("{first_text}{new_character}");
    let database = html_font_db_for_text(TEST_FAMILY, &second_text);
    let base = matching_font_face(&database, TEST_FAMILY, TEST_WEIGHT, false)
        .ok_or_else(|| "public Noto Sans face must be available".to_string())?;
    let expected = expected_runs(&database, base, &second_text);
    let _scope = Scope::enter();
    seed_character_context(&database, base, &first_text)?;
    let actual = resolve_context(
        &database,
        base,
        TEST_FAMILY,
        TEST_WEIGHT,
        false,
        &second_text,
    );
    assert_selection(&database, base, new_character)?;
    assert_cache_bounds()?;
    assert_eq!(reconstruct_runs(&actual), second_text);
    assert_eq!(actual, expected);
    Ok(())
}

fn seed_character_context(
    database: &Arc<Database>,
    base: ID,
    first_text: &str,
) -> Result<(), String> {
    let first_character = first_text.chars().next().ok_or("first character missing")?;
    let new_character = char::from_u32(NEW_TEST_CODEPOINT).ok_or("new character missing")?;
    resolve_context(database, base, TEST_FAMILY, TEST_WEIGHT, false, first_text);
    assert_selection(database, base, first_character)?;
    super::super::store(
        database,
        base,
        TEST_FAMILY,
        TEST_WEIGHT,
        false,
        [(new_character, base)],
    );
    assert_oldest_evicted(database, base, first_character)?;
    assert_selection(database, base, new_character)?;
    Ok(())
}

fn assert_oldest_evicted(
    database: &Arc<Database>,
    base: ID,
    first_character: char,
) -> Result<(), String> {
    let (_, missing) = lookup_known(
        database,
        base,
        TEST_FAMILY,
        TEST_WEIGHT,
        false,
        &first_character.to_string(),
    )
    .ok_or_else(|| "character cache context disappeared".to_string())?;
    if !missing.contains(first_character) {
        return Err("oldest cached character was not evicted".to_string());
    }
    Ok(())
}

fn expected_runs(database: &Arc<Database>, base: ID, text: &str) -> FontRuns {
    per_character_oracle(database, base, TEST_FAMILY, text, TEST_WEIGHT, false)
}

fn assert_selection(database: &Arc<Database>, base: ID, character: char) -> Result<(), String> {
    let text = character.to_string();
    assert_known(database, base, TEST_FAMILY, TEST_WEIGHT, false, &text)
}

pub(super) fn resolve_context(
    database: &Arc<Database>,
    base: ID,
    family: &str,
    weight: u16,
    italic: bool,
    text: &str,
) -> FontRuns {
    resolved_font_runs(database, base, family, text, weight, italic)
}

pub(super) fn assert_known(
    database: &Arc<Database>,
    base: ID,
    family: &str,
    weight: u16,
    italic: bool,
    text: &str,
) -> Result<(), String> {
    let (known, missing) = lookup_known(database, base, family, weight, italic, text)
        .ok_or_else(|| "expected cached real-font selection".to_string())?;
    if !missing.is_empty() {
        return Err("cached selection still has missing characters".to_string());
    }
    if known.len() != text.chars().count() {
        return Err("cached selection character count mismatch".to_string());
    }
    Ok(())
}

pub(super) fn context_count() -> usize {
    super::super::ACTIVE.with(|active| {
        active
            .borrow()
            .as_ref()
            .map_or(0, |cache| cache.contexts.len())
    })
}
