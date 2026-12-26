/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{AId, Attribute, Document, NodeId};

pub(super) fn resolve_inherit(parent_id: NodeId, aid: AId, doc: &mut Document) -> bool {
    if copy_inherited_attribute(parent_id, aid, doc) {
        return true;
    }
    let value = match inherited_default(aid) {
        Some(value) => value,
        None => return false,
    };
    doc.append_attribute(aid, roxmltree::StringStorage::Borrowed(value), false);
    true
}

fn copy_inherited_attribute(parent_id: NodeId, aid: AId, doc: &mut Document) -> bool {
    let source = if aid.is_inheritable() {
        doc.get(parent_id)
            .ancestors()
            .find(|n| n.has_attribute(aid))
            .map(|n| n.id)
    } else {
        Some(parent_id)
    };
    let attr = source.and_then(|id| {
        doc.get(id)
            .attributes()
            .iter()
            .find(|a| a.name == aid)
            .cloned()
    });
    if let Some(attr) = attr {
        doc.attrs.push(Attribute {
            name: aid,
            value: attr.value,
            important: attr.important,
        });
        return true;
    }
    false
}

fn inherited_default(aid: AId) -> Option<&'static str> {
    inherited_group_default(aid)
        .or_else(|| inherited_paint_default(aid))
        .or_else(|| inherited_property_default(aid))
}

fn inherited_group_default(aid: AId) -> Option<&'static str> {
    match aid {
        AId::ImageRendering | AId::ShapeRendering | AId::TextRendering => Some("auto"),
        AId::ClipPath
        | AId::Filter
        | AId::MarkerEnd
        | AId::MarkerMid
        | AId::MarkerStart
        | AId::Mask
        | AId::Stroke
        | AId::StrokeDasharray
        | AId::TextDecoration => Some("none"),
        AId::FontStretch
        | AId::FontStyle
        | AId::FontVariant
        | AId::FontWeight
        | AId::LetterSpacing
        | AId::WordSpacing => Some("normal"),
        _ => None,
    }
}

fn inherited_paint_default(aid: AId) -> Option<&'static str> {
    match aid {
        AId::Fill | AId::FloodColor | AId::StopColor => Some("black"),
        AId::FillOpacity
        | AId::FloodOpacity
        | AId::Opacity
        | AId::StopOpacity
        | AId::StrokeOpacity => Some("1"),
        AId::ClipRule | AId::FillRule => Some("nonzero"),
        _ => None,
    }
}

fn inherited_property_default(aid: AId) -> Option<&'static str> {
    match aid {
        AId::BaselineShift => Some("baseline"),
        AId::ColorInterpolationFilters => Some("linearRGB"),
        AId::Direction => Some("ltr"),
        AId::Display => Some("inline"),
        AId::FontSize => Some("medium"),
        AId::Overflow => Some("visible"),
        AId::StrokeDashoffset => Some("0"),
        AId::StrokeLinecap => Some("butt"),
        AId::StrokeLinejoin => Some("miter"),
        AId::StrokeMiterlimit => Some("4"),
        AId::StrokeWidth => Some("1"),
        AId::TextAnchor => Some("start"),
        AId::Visibility => Some("visible"),
        AId::WritingMode => Some("lr-tb"),
        _ => None,
    }
}
