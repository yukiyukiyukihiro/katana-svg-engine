/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{AId, Document, EId, NodeId};
use super::inheritance::resolve_inherit;
use super::{SVG_NS, XLINK_NS, XML_NAMESPACE_NS};

pub(super) fn copy_presentational_attributes<'input>(
    node: roxmltree::Node<'_, 'input>,
    parent_id: NodeId,
    tag_name: EId,
    ignore_ids: bool,
    doc: &mut Document<'input>,
) {
    let mut href_idx = None;
    for attr in node.attributes() {
        copy_presentational_attribute(attr, parent_id, tag_name, ignore_ids, doc, &mut href_idx);
    }
}

fn copy_presentational_attribute<'input>(
    attr: roxmltree::Attribute<'_, 'input>,
    parent_id: NodeId,
    tag_name: EId,
    ignore_ids: bool,
    doc: &mut Document<'input>,
    href_idx: &mut Option<usize>,
) {
    let aid = match presentational_attribute_id(attr, ignore_ids) {
        Some(v) => v,
        None => return,
    };
    if aid == AId::Href && skip_href_attribute(attr, *href_idx, doc) {
        return;
    }
    let added = append_attribute(
        parent_id,
        tag_name,
        aid,
        attr.value_storage().clone(),
        false,
        doc,
    );
    if added && aid == AId::Href {
        *href_idx = Some(doc.attrs.len() - 1);
    }
}

fn presentational_attribute_id(attr: roxmltree::Attribute, ignore_ids: bool) -> Option<AId> {
    match attr.namespace() {
        None | Some(SVG_NS) | Some(XLINK_NS) | Some(XML_NAMESPACE_NS) => {}
        _ => return None,
    }
    let aid = AId::from_str(attr.name())?;
    if ignore_ids && aid == AId::Id {
        return None;
    }
    if matches!(aid, AId::MixBlendMode | AId::Isolation | AId::FontKerning) {
        return None;
    }
    Some(aid)
}

/* WHY: href が重複した場合は名前空間なしの値を優先する。 */
fn skip_href_attribute<'input>(
    attr: roxmltree::Attribute<'_, 'input>,
    href_idx: Option<usize>,
    doc: &mut Document<'input>,
) -> bool {
    let is_unprefixed = attr.namespace().is_none();
    let is_xlink = attr.namespace() == Some(XLINK_NS);
    if !is_unprefixed && !is_xlink {
        return true;
    }
    if let Some(idx) = href_idx {
        if is_unprefixed {
            doc.attrs[idx].value = attr.value_storage().clone();
        }
        return true;
    }
    false
}

pub(super) fn append_attribute<'input>(
    parent_id: NodeId,
    tag_name: EId,
    aid: AId,
    value: roxmltree::StringStorage<'input>,
    important: bool,
    doc: &mut Document<'input>,
) -> bool {
    match aid {
        /* WHY: style は個別属性に展開済みで、class も CSS 適用後には不要になる。 */
        AId::Style | AId::Class => return false,
        _ => {}
    }

    /* WHY: tref や a を tspan に変換した後は元のリンクをコピーしない。 */

    if tag_name == EId::Tspan && aid == AId::Href {
        return false;
    }

    if aid.allows_inherit_value() && &*value == "inherit" {
        return resolve_inherit(parent_id, aid, doc);
    }

    doc.append_attribute(aid, value, important);
    true
}
