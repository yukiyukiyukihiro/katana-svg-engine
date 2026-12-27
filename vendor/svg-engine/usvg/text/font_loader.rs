use std::cell::Cell;

use fontdb::{Database, ID};
use harfrust::Font;

pub(crate) enum LayoutFontLoad {
    UseDefault,
    Accepted,
    Rejected,
}

type LayoutFontLoader = fn(&Database, ID, &mut dyn FnMut(&Font) -> bool) -> LayoutFontLoad;

thread_local! {
    static LAYOUT_FONT_LOADER: Cell<Option<LayoutFontLoader>> = const { Cell::new(None) };
}

pub(crate) struct LayoutFontScope(Option<LayoutFontLoader>);

impl Drop for LayoutFontScope {
    fn drop(&mut self) {
        LAYOUT_FONT_LOADER.set(self.0);
    }
}

impl LayoutFontScope {
    pub(crate) fn run<T>(loader: LayoutFontLoader, operation: impl FnOnce() -> T) -> T {
        let _scope = Self(LAYOUT_FONT_LOADER.replace(Some(loader)));
        operation()
    }
}

pub(super) fn with_font<T>(
    database: &Database,
    id: ID,
    shape: impl FnOnce(&Font) -> Option<T>,
) -> Option<Option<T>> {
    let loader = LAYOUT_FONT_LOADER.get()?;
    let mut shape = Some(shape);
    let mut result = None;
    match loader(database, id, &mut |font| {
        result = shape.take().and_then(|shape| shape(font));
        result.is_some()
    }) {
        LayoutFontLoad::UseDefault => None,
        LayoutFontLoad::Accepted => Some(result),
        LayoutFontLoad::Rejected => Some(None),
    }
}

#[cfg(test)]
mod tests {
    use super::{Database, Font, ID, LayoutFontLoad, LayoutFontScope, with_font};

    fn reject_source(_: &Database, _: ID, _: &mut dyn FnMut(&Font) -> bool) -> LayoutFontLoad {
        LayoutFontLoad::Rejected
    }

    #[test]
    fn rejects_a_source_inside_the_scope_and_restores_default_loading() -> Result<(), &'static str>
    {
        let mut database = Database::new();
        database.load_font_data(
            include_bytes!("../../../../assets/fonts/NotoSans-Regular.ttf").to_vec(),
        );
        let id = database
            .faces()
            .next()
            .ok_or("fixture face unavailable")?
            .id;
        let units = || with_font(&database, id, |font| Some(font.units_per_em()));
        assert_eq!(units(), None);
        LayoutFontScope::run(reject_source, || assert_eq!(units(), Some(None)));
        assert_eq!(units(), None);
        Ok(())
    }
}
