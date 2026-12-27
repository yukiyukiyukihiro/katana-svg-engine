/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, EId, SvgNode};
use super::super::{converter, units};
use super::{CharacterPosition, count_chars};

/// Resolves text's character positions.
///
/// This includes: x, y, dx, dy.
///
/// # The character
///
/// The first problem with this task is that the *character* itself
/// is basically undefined in the SVG spec. Sometimes it's an *XML character*,
/// sometimes a *glyph*, and sometimes just a *character*.
///
/// There is an ongoing [discussion](https://github.com/w3c/svgwg/issues/537)
/// on the SVG working group that addresses this by stating that a character
/// is a Unicode code point. But it's not final.
///
/// Also, according to the SVG 2 spec, *character* is *a Unicode code point*.
///
/// Anyway, we treat a character as a Unicode code point.
///
/// # Algorithm
///
/// To resolve positions, we have to iterate over descendant nodes and
/// if the current node is a `tspan` and has x/y/dx/dy attribute,
/// than the positions from this attribute should be assigned to the characters
/// of this `tspan` and it's descendants.
///
/// Positions list can have more values than characters in the `tspan`,
/// so we have to clamp it, because values should not overlap, e.g.:
///
/// (we ignore whitespaces for example purposes,
/// so the `text` content is `Text` and not `T ex t`)
///
/// ```text
/// <text>
///   a
///   <tspan x="10 20 30">
///     bc
///   </tspan>
///   d
/// </text>
/// ```
///
/// In this example, the `d` position should not be set to `30`.
/// And the result should be: `[None, 10, 20, None]`
///
/// Another example:
///
/// ```text
/// <text>
///   <tspan x="100 110 120 130">
///     a
///     <tspan x="50">
///       bc
///     </tspan>
///   </tspan>
///   d
/// </text>
/// ```
///
/// The result should be: `[100, 50, 120, None]`
pub(super) fn resolve_positions_list(
    text_node: SvgNode,
    state: &converter::State,
) -> Vec<CharacterPosition> {
    let total_chars = count_chars(text_node);
    let mut list = vec![
        CharacterPosition {
            x: None,
            y: None,
            dx: None,
            dy: None,
        };
        total_chars
    ];

    let mut offset = 0;
    for child in text_node.descendants() {
        if child.is_element() {
            /* WHY: textPath 上の文字はパスに沿って配置する。 */
            if !matches!(child.tag_name(), Some(EId::Text) | Some(EId::Tspan)) {
                continue;
            }

            resolve_element_positions(child, state, &mut list, offset);
        } else {
            /* WHY: text 要素の部分木に現れる要素以外のノードは文字列を持つ。 */
            offset += child.text().chars().count();
        }
    }

    list
}

fn resolve_element_positions(
    child: SvgNode,
    state: &converter::State,
    list: &mut [CharacterPosition],
    offset: usize,
) {
    let child_chars = count_chars(child);
    macro_rules! push_list {
        ($aid:expr, $field:ident) => {
            if let Some(num_list) = units::convert_list(child, $aid, state) {
                let len = std::cmp::min(num_list.len(), child_chars);
                for i in 0..len {
                    list[offset + i].$field = Some(num_list[i]);
                }
            }
        };
    }
    push_list!(AId::X, x);
    push_list!(AId::Y, y);
    push_list!(AId::Dx, dx);
    push_list!(AId::Dy, dy);
}

/// Resolves characters rotation.
///
/// The algorithm is well explained
/// [in the SVG spec](https://www.w3.org/TR/SVG11/text.html#TSpanElement) (scroll down a bit).
///
/// ![](https://www.w3.org/TR/SVG11/images/text/tspan05-diagram.png)
///
/// Note: this algorithm differs from the position resolving one.
pub(super) fn resolve_rotate_list(text_node: SvgNode) -> Vec<f32> {
    let mut list = vec![0.0; count_chars(text_node)];
    let mut last = 0.0;
    let mut offset = 0;
    for child in text_node.descendants() {
        if !child.is_element() {
            /* WHY: 回転位置はテキストノードに含まれる文字数だけ進む。 */
            offset += child.text().chars().count();
            continue;
        }
        let Some(rotate) = child.attribute::<Vec<f32>>(AId::Rotate) else {
            continue;
        };
        for i in 0..count_chars(child) {
            /* WHY: 回転指定が文字数より短い場合は直前の値を引き継ぐ。 */
            last = rotate.get(i).copied().unwrap_or(last);
            list[offset + i] = last;
        }
    }

    list
}
