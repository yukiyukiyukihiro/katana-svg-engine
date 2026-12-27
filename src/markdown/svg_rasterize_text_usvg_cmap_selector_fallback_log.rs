use resvg::usvg::fontdb;

pub(super) fn log_fallback(base_face: &fontdb::FaceInfo, face: &fontdb::FaceInfo) {
    let base_family = preferred_family(base_face);
    let new_family = face
        .families
        .iter()
        .find(|family| family.1 == fontdb::Language::English_UnitedStates)
        .unwrap_or(&base_face.families[0]);
    log::warn!("Fallback from {} to {}.", base_family.0, new_family.0);
}

fn preferred_family(face: &fontdb::FaceInfo) -> &(String, fontdb::Language) {
    face.families
        .iter()
        .find(|family| family.1 == fontdb::Language::English_UnitedStates)
        .unwrap_or(&face.families[0])
}
