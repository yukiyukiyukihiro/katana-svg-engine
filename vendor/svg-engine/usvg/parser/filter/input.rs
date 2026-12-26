/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, SvgNode};
use super::children::FilterResults;
use crate::svg_engine::usvg::filter::{Flood, Input, Kind, Primitive};
use crate::svg_engine::usvg::{Color, Opacity};

/* WHY: 不正なプリミティブでも有効な型を返せるよう、透明な feFlood で表す。 */

#[inline(never)]
pub(super) fn create_dummy_primitive() -> Kind {
    Kind::Flood(Flood {
        color: Color::black(),
        opacity: Opacity::ZERO,
    })
}

#[inline(never)]
pub(super) fn resolve_input(node: SvgNode, aid: AId, primitives: &[Primitive]) -> Input {
    match node.attribute(aid) {
        Some(s) => {
            let input = parse_in(s);

            /* WHY: 未定義の入力は直前の結果か SourceGraphic を参照する。 */

            if let Input::Reference(ref name) = input {
                if !primitives.iter().any(|p| p.result == *name) {
                    return previous_input(primitives);
                }
            }

            input
        }
        None => previous_input(primitives),
    }
}

fn previous_input(primitives: &[Primitive]) -> Input {
    if let Some(prev) = primitives.last() {
        Input::Reference(prev.result.clone())
    } else {
        Input::SourceGraphic
    }
}

fn parse_in(s: &str) -> Input {
    match s {
        "SourceGraphic" => Input::SourceGraphic,
        "SourceAlpha" => Input::SourceAlpha,
        "BackgroundImage" | "BackgroundAlpha" | "FillPaint" | "StrokePaint" => {
            log::warn!("{} filter input isn't supported and not planed.", s);
            Input::SourceGraphic
        }
        _ => Input::Reference(s.to_string()),
    }
}

pub(super) fn gen_result(node: SvgNode, results: &mut FilterResults) -> String {
    match node.attribute::<&str>(AId::Result) {
        Some(s) => {
            /* WHY: 明示された結果名は後で生成する名前と重複させない。 */
            results.names.insert(s.to_string());
            results.idx += 1;

            s.to_string()
        }
        None => {
            /* WHY: 名前がない結果にも一意の参照名が必要になる。 */
            loop {
                let name = format!("result{}", results.idx);
                results.idx += 1;

                if !results.names.contains(&name) {
                    return name;
                }
            }
        }
    }
}
