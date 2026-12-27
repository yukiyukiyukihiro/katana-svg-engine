use super::*;

fn collection_with_duplicate_face() -> Result<(Vec<u8>, usize), String> {
    let mut bytes = std::fs::read(HIRAGINO_W3_PATH).map_err(|error| error.to_string())?;
    assert_eq!(bytes.get(..TAG_BYTES), Some(b"ttcf".as_slice()));
    let first: [u8; TAG_BYTES] = bytes
        .get(FIRST_TTC_FACE_OFFSET..SECOND_TTC_FACE_OFFSET)
        .ok_or("missing first offset")?
        .try_into()
        .map_err(|_| "invalid first offset")?;
    bytes
        .get_mut(SECOND_TTC_FACE_OFFSET..SECOND_TTC_FACE_OFFSET + size_of::<u32>())
        .ok_or("missing second offset")?
        .copy_from_slice(&first);
    Ok((bytes, u32::from_be_bytes(first) as usize))
}

fn reject_native_collection(bytes: &[u8]) {
    assert!(
        native_ttc::typeface(
            Path::new(HIRAGINO_W3_PATH),
            SECOND_FACE,
            HIRAGINO_INTERFACE_W3,
            bytes
        )
        .is_none()
    );
}

#[test]
fn native_ttc_rejects_duplicate_name_table_in_collection() -> Result<(), String> {
    let (bytes, _) = collection_with_duplicate_face()?;
    let face = rustybuzz::ttf_parser::Face::parse(&bytes, SECOND_FACE)
        .map_err(|error| format!("{error:?}"))?;
    assert!(
        face.raw_face()
            .table(rustybuzz::ttf_parser::Tag::from_bytes(b"fvar"))
            .is_none()
    );
    reject_native_collection(&bytes);
    Ok(())
}

#[test]
fn native_ttc_rejects_collection_without_name_table() -> Result<(), String> {
    let (bytes, face_offset) = collection_with_duplicate_face()?;
    let record = name_table_record(&bytes, face_offset)?;
    for tag in [b"NONE", b"fvar"] {
        let mut candidate = bytes.clone();
        candidate[record..record + 4].copy_from_slice(tag);
        sort_table_records(&mut candidate, face_offset)?;
        let face = rustybuzz::ttf_parser::Face::parse(&candidate, SECOND_FACE)
            .map_err(|error| format!("{error:?}"))?;
        assert!(
            face.raw_face()
                .table(rustybuzz::ttf_parser::Tag::from_bytes(b"name"))
                .is_none()
        );
        assert_eq!(
            face.raw_face()
                .table(rustybuzz::ttf_parser::Tag::from_bytes(b"fvar"))
                .is_some(),
            tag == b"fvar"
        );
        reject_native_collection(&candidate);
    }
    Ok(())
}
