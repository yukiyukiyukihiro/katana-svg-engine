use super::super::proof::CreationProof;
use resvg::usvg::fontdb::Database;
#[cfg(test)]
use resvg::usvg::fontdb::Source;
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::{Arc, Weak},
};

#[path = "svg_rasterize_html_font_local_missing_fixture_support.rs"]
mod fixture_support;
#[path = "svg_rasterize_html_font_local_missing_source_fixture.rs"]
mod source_fixture;

type ProvenDatabase = (Arc<Database>, Arc<CreationProof>);
type WeakBytes = Weak<dyn AsRef<[u8]> + Send + Sync>;

enum Mutation {
    Missing(PathBuf),
    Replace {
        selected: PathBuf,
        replacement: PathBuf,
    },
}

struct Fixture {
    pending: Option<ProvenDatabase>,
    mutation: Mutation,
    before_acquisition: bool,
    mapped: Vec<WeakBytes>,
    mutated: bool,
    mutation_error: Option<String>,
}

#[test]
fn local_fixture_rejects_removed_real_font() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let font = directory.path().join("NotoSans-Regular.ttf");
    let bytes = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
    std::fs::write(&font, bytes).map_err(|error| error.to_string())?;
    let mut database = Database::new();
    assert!(
        !database
            .load_font_source(Source::File(font.clone()))
            .is_empty()
    );
    let missing = directory.path().join("missing.ttf");
    let mutation = Mutation::Missing(missing);
    fixture_support::validate_fixture(&database, &mutation)?;
    std::fs::remove_file(&font).map_err(|error| error.to_string())?;
    assert!(
        fixture_support::validate_fixture(&database, &mutation)
            .is_err_and(|error| error.starts_with("canonicalize local font source:"))
    );
    Ok(())
}

#[test]
fn local_fixture_rejects_paths_without_existing_parent() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let no_parent = fixture_support::canonical_parent(std::path::Path::new(""));
    assert_eq!(
        no_parent.err().as_deref(),
        Some("local fixture has no parent directory")
    );
    let absent_parent = directory.path().join("absent").join("font.ttf");
    assert!(
        fixture_support::canonical_parent(&absent_parent)
            .is_err_and(|error| error.starts_with("canonicalize local fixture root:"))
    );
    Ok(())
}

pub(in super::super) struct Scope {
    previous: Option<Fixture>,
}

impl Scope {
    pub(in super::super) fn enter(
        database: Arc<Database>,
        proof: Arc<CreationProof>,
        missing: PathBuf,
    ) -> Result<Self, String> {
        fixture_support::require_absent(&missing)?;
        Self::local(database, proof, Mutation::Missing(missing), false)
    }

    pub(in super::super) fn before_acquisition(
        database: Arc<Database>,
        proof: Arc<CreationProof>,
        missing: PathBuf,
    ) -> Result<Self, String> {
        fixture_support::require_absent(&missing)?;
        Self::local(database, proof, Mutation::Missing(missing), true)
    }

    pub(in super::super) fn replace_after_admission(
        database: Arc<Database>,
        proof: Arc<CreationProof>,
        selected: PathBuf,
        replacement: PathBuf,
    ) -> Result<Self, String> {
        Self::local(
            database,
            proof,
            Mutation::Replace {
                selected,
                replacement,
            },
            true,
        )
    }

    fn local(
        database: Arc<Database>,
        proof: Arc<CreationProof>,
        mutation: Mutation,
        before_acquisition: bool,
    ) -> Result<Self, String> {
        fixture_support::validate_fixture(&database, &mutation)?;
        let fixture = Fixture {
            pending: Some((database, proof)),
            mutation,
            before_acquisition,
            mapped: Vec::new(),
            mutated: false,
            mutation_error: None,
        };
        Ok(Self {
            previous: ACTIVE.with(|active| active.replace(Some(fixture))),
        })
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        ACTIVE.with(|active| {
            active.replace(self.previous.take());
        });
    }
}

pub(in super::super) fn take_fixture(
    database: Arc<Database>,
    proof: Arc<CreationProof>,
) -> ProvenDatabase {
    ACTIVE
        .with(|active| {
            active
                .borrow_mut()
                .as_mut()
                .and_then(|fixture| fixture.pending.take())
        })
        .unwrap_or((database, proof))
}

pub(in super::super) fn after_admission() {
    fixture_support::after_admission();
}

pub(in super::super) fn after_selector(database: &Database, admitted: bool) {
    fixture_support::after_selector(database, admitted);
}

#[path = "svg_rasterize_html_font_local_missing_fixture_replacement_tests.rs"]
mod replacement_tests;

thread_local! {
    static ACTIVE: RefCell<Option<Fixture>> = const { RefCell::new(None) };
}
