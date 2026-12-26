use super::{
    CachedTypeface,
    typeface::{instantiate, instantiate_native_single_face},
};
use crate::markdown::svg_rasterize::html_glyph_variations;
use moka::sync::Cache as SharedCache;
use resvg::usvg::{FontVariation, fontdb::ID};
use skia_safe::{Typeface, typeface::TypefaceId};
use std::sync::OnceLock;

const SHARED_INSTANCE_LIMIT: u64 = 32;
type AxisKey = Vec<(skrifa::Tag, u32)>;
pub(super) type AppliedTypeface = (Typeface, Vec<FontVariation>);
type SharedInstances = SharedCache<(TypefaceId, AxisKey), AppliedTypeface>;
static SHARED_INSTANCES: OnceLock<SharedInstances> = OnceLock::new();

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct InstanceKey {
    font: ID,
    axes: AxisKey,
}

pub(super) fn instantiate_verified(
    base: &CachedTypeface,
    design: &[FontVariation],
    requested: &InstanceKey,
) -> Result<AppliedTypeface, String> {
    let build = || {
        let (typeface, applied) = match base {
            CachedTypeface::NativeSingleFaceVariable(typeface) => {
                instantiate_native_single_face(typeface, design)?
            }
            _ => instantiate(base.as_skia(), design)?,
        };
        /* WHY: 実Typefaceが適用した全axisを照合してから、描画とcacheへ渡す。 */
        if InstanceKey::new(requested.font, &applied)? != *requested {
            return Err(format!(
                "Skia applied variation coordinates differ for face {:?}",
                requested.font,
            ));
        }
        Ok((typeface, applied))
    };
    let Some(id) = base.reusable_id() else {
        return build();
    };
    /* WHY: 同じ物理書体と変化軸に別のSkia IDを振ると、同じ字形のcacheが増える。 */
    let key = (id, requested.axes.clone());
    SHARED_INSTANCES
        .get_or_init(|| SharedCache::new(SHARED_INSTANCE_LIMIT))
        .try_get_with(key, build)
        .map_err(|error| error.to_string())
}

impl InstanceKey {
    pub(super) fn new(font: ID, axes: &[FontVariation]) -> Result<Self, String> {
        html_glyph_variations::validate_variations(font, axes)?;
        let mut axes = axes
            .iter()
            .map(|axis| {
                let value = if axis.value == 0.0 { 0.0 } else { axis.value };
                (skrifa::Tag::from_be_bytes(axis.tag), value.to_bits())
            })
            .collect::<Vec<_>>();
        axes.sort_unstable();
        Ok(Self { font, axes })
    }
}
