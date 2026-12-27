use super::{
    CTFont, CTFontTableOptions, MAX_COLLECTION_FACES, MAX_FONT_TABLE_BYTES,
    MAX_POSTSCRIPT_NAME_BYTES, kCTFontTableName, name_id, ttf_parser,
};

pub(super) fn coretext_postscript_name(font: &CTFont) -> Option<String> {
    validated_postscript_name(unsafe { font.post_script_name() }.to_string())
}

pub(super) fn validated_postscript_name(name: String) -> Option<String> {
    if name.is_empty()
        || name.len() > MAX_POSTSCRIPT_NAME_BYTES
        || !name
            .bytes()
            .all(|byte| (b'!'..=b'~').contains(&byte) && !b"[](){}<>/%".contains(&byte))
    {
        return None;
    }
    Some(name)
}

pub(super) fn unique_postscript_index(bytes: &[u8], name: &str) -> Option<u32> {
    let count = collection_face_count(bytes)?;
    let mut matched = None;
    for index in 0..count {
        let face = ttf_parser::Face::parse(bytes, index).ok()?;
        let names = face
            .names()
            .into_iter()
            .filter(|item| item.name_id == name_id::POST_SCRIPT_NAME)
            .map(postscript_name)
            .collect::<Option<Vec<_>>>()?;
        if names.is_empty() {
            return None;
        }
        if names.iter().any(|candidate| candidate == name) {
            if matched.is_some() {
                return None;
            }
            matched = Some(index);
        }
    }
    matched
}

pub(super) fn unique_name_table_index(bytes: &[u8], font: &CTFont) -> Option<u32> {
    let table = name_table(font)?;
    let mut matched = None;
    for index in 0..collection_face_count(bytes)? {
        let face = ttf_parser::Face::parse(bytes, index).ok()?;
        if face.raw_face().table(ttf_parser::Tag::from_bytes(b"name")) != Some(table.as_slice()) {
            continue;
        }
        if matched.replace(index).is_some() {
            return None;
        }
    }
    matched
}

pub(in crate::markdown::svg_rasterize) fn name_table(font: &CTFont) -> Option<Vec<u8>> {
    let table = unsafe { font.table(kCTFontTableName, CTFontTableOptions::empty()) }?;
    (table.len() <= MAX_FONT_TABLE_BYTES).then_some(())?;
    Some(table.to_vec())
}

fn collection_face_count(bytes: &[u8]) -> Option<u32> {
    let count = ttf_parser::fonts_in_collection(bytes).unwrap_or(1);
    (count <= MAX_COLLECTION_FACES).then_some(count)
}

pub(in crate::markdown::svg_rasterize) fn postscript_name(
    item: ttf_parser::name::Name<'_>,
) -> Option<String> {
    let name = if let Some(name) = item.to_string() {
        name
    } else if item.platform_id == ttf_parser::PlatformId::Macintosh
        && item.encoding_id == 0
        && item.name.is_ascii()
    {
        String::from_utf8_lossy(item.name).into_owned()
    } else {
        return None;
    };
    validated_postscript_name(name)
}
