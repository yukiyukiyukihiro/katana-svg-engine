/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::svgtree::{AId, SvgNode};
use super::{Options, converter};
use crate::svg_engine::usvg::{Group, Node};

/* WHY: 機能名の判定には SVG 1.1 の一覧を使う。 */
static FEATURES: &[&str] = &[
    "http://www.w3.org/TR/SVG11/feature#SVGDOM-static",
    "http://www.w3.org/TR/SVG11/feature#SVG-static",
    "http://www.w3.org/TR/SVG11/feature#CoreAttribute", /* WHY: この分類のうち xml:base と xml:lang は未対応。 */
    "http://www.w3.org/TR/SVG11/feature#Structure",
    "http://www.w3.org/TR/SVG11/feature#BasicStructure",
    "http://www.w3.org/TR/SVG11/feature#ContainerAttribute", /* WHY: enable-background を扱えるため、この分類に対応する。 */
    "http://www.w3.org/TR/SVG11/feature#ConditionalProcessing",
    "http://www.w3.org/TR/SVG11/feature#Image",
    "http://www.w3.org/TR/SVG11/feature#Style",
    /* WHY: clip と overflow は未対応のためビューポート機能を含めない。 */
    "http://www.w3.org/TR/SVG11/feature#Shape",
    "http://www.w3.org/TR/SVG11/feature#Text",
    "http://www.w3.org/TR/SVG11/feature#BasicText",
    "http://www.w3.org/TR/SVG11/feature#PaintAttribute", /* WHY: この分類のうち color-interpolation と color-rendering は未対応。 */
    "http://www.w3.org/TR/SVG11/feature#BasicPaintAttribute", /* WHY: この分類のうち color-interpolation は未対応。 */
    "http://www.w3.org/TR/SVG11/feature#OpacityAttribute",
    "http://www.w3.org/TR/SVG11/feature#GraphicsAttribute",
    "http://www.w3.org/TR/SVG11/feature#BasicGraphicsAttribute",
    "http://www.w3.org/TR/SVG11/feature#Marker",
    /* WHY: 未対応の ColorProfile は含めない。 */
    "http://www.w3.org/TR/SVG11/feature#Gradient",
    "http://www.w3.org/TR/SVG11/feature#Pattern",
    "http://www.w3.org/TR/SVG11/feature#Clip",
    "http://www.w3.org/TR/SVG11/feature#BasicClip",
    "http://www.w3.org/TR/SVG11/feature#Mask",
    "http://www.w3.org/TR/SVG11/feature#Filter",
    "http://www.w3.org/TR/SVG11/feature#BasicFilter",
    /* WHY: XLink で扱う属性は xlink:href に限る。 */
    "http://www.w3.org/TR/SVG11/feature#XlinkAttribute",
    /* WHY: 未対応の Font と BasicFont は含めない。 */
];

pub(super) fn convert(
    node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) -> Option<()> {
    let child = node
        .children()
        .find(|n| is_condition_passed(*n, state.opt))?;
    if let Some(g) = converter::convert_group(node, state, false, cache, parent, &|cache, g| {
        converter::convert_element(child, state, cache, g);
    }) {
        parent.children.push(Node::Group(Box::new(g)));
    }

    Some(())
}

pub(super) fn is_condition_passed(node: SvgNode, opt: &Options) -> bool {
    if node.has_attribute(AId::RequiredExtensions) {
        return false;
    }

    /* WHY: SVG 1.1 の requiredFeatures は、空白区切りの全機能を満たした要素だけを描画する。 */
    if let Some(features) = node.attribute::<&str>(AId::RequiredFeatures) {
        for feature in features.split(' ') {
            if !FEATURES.contains(&feature) {
                return false;
            }
        }
    }

    is_valid_sys_lang(node, opt)
}

/// SVG spec 5.8.5
fn is_valid_sys_lang(node: SvgNode, opt: &Options) -> bool {
    /* WHY: BCP 47 の言語リストのうち en や en-US など単純な指定に対応する。 */
    if let Some(langs) = node.attribute::<&str>(AId::SystemLanguage) {
        matches_system_language(langs, opt)
    } else {
        true
    }
}

fn matches_system_language(langs: &str, opt: &Options) -> bool {
    let mut has_match = false;
    for lang in langs.split(',') {
        let lang = lang.trim();

        /* WHY: 言語タグは地域指定を含む完全一致を優先する。 */
        if opt.languages.iter().any(|v| v == lang) {
            has_match = true;
            break;
        }

        /* WHY: 完全一致しない場合も、最初のハイフンまでが利用言語と一致すれば選択できる。 */
        if let Some(idx) = lang.bytes().position(|c| c == b'-') {
            let lang_prefix = &lang[..idx];
            if opt.languages.iter().any(|v| v == lang_prefix) {
                has_match = true;
                break;
            }
        }
    }

    has_match
}
