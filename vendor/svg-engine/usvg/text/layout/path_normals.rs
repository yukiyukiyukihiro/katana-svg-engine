/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::QUARTER_TURN_DEGREES;
use super::cluster::GlyphCluster;
use super::curve_cursor::NormalPathCursor;
use crate::svg_engine::usvg::Text;
use kurbo::{ParamCurve, ParamCurveArclen, ParamCurveDeriv};

const ARC_LENGTH_TOLERANCE: f32 = 0.5;

pub(crate) struct PathNormal {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) angle: f32,
}

pub(super) fn collect_normals(
    text: &Text,
    clusters: &[GlyphCluster],
    shifts: &[(f32, f32)],
    path: &tiny_skia_path::Path,
    offset: f32,
) -> Vec<Option<PathNormal>> {
    let (offsets, mut normals) = path_cluster_offsets(clusters, shifts, offset);
    let mut cursor = NormalPathCursor::new(path);
    let mut length = 0.0;
    for segment in path.segments() {
        let Some(curve) = cursor.curve(segment) else {
            continue;
        };
        let (sx, sy) = text.abs_transform.get_scale();
        let accuracy = ARC_LENGTH_TOLERANCE / (sx * sy).sqrt().max(1.0);
        let curve_len = curve.arclen(accuracy as f64);
        append_curve_normals(&curve, &offsets, &mut normals, length, curve_len, accuracy);
        length += curve_len;
        cursor.advance(&curve);
    }
    for _ in 0..(offsets.len() - normals.len()) {
        normals.push(None);
    }
    normals
}

fn path_cluster_offsets(
    clusters: &[GlyphCluster],
    shifts: &[(f32, f32)],
    offset: f32,
) -> (Vec<f64>, Vec<Option<PathNormal>>) {
    let mut offsets = Vec::with_capacity(clusters.len());
    let mut normals = Vec::with_capacity(clusters.len());
    let mut advance = offset;
    for (cluster, (shift_x, _)) in clusters.iter().zip(shifts) {
        let half_width = cluster.width / 2.0;
        let offset = advance + shift_x + half_width;
        if offset < 0.0 {
            normals.push(None);
        }
        offsets.push(offset as f64);
        advance += cluster.advance;
    }
    (offsets, normals)
}

fn append_curve_normals(
    curve: &kurbo::CubicBez,
    offsets: &[f64],
    normals: &mut Vec<Option<PathNormal>>,
    length: f64,
    curve_len: f64,
    accuracy: f32,
) {
    for offset in &offsets[normals.len()..] {
        if *offset >= length && *offset <= length + curve_len {
            let mut offset = curve.inv_arclen(offset - length, accuracy as f64);
            debug_assert!((-1.0e-3..=1.0 + 1.0e-3).contains(&offset));
            offset = offset.clamp(0.0, 1.0);
            let pos = curve.eval(offset);
            let d = curve.deriv().eval(offset);
            let d = kurbo::Vec2::new(-d.y, d.x);
            let angle = d.atan2().to_degrees() - f64::from(QUARTER_TURN_DEGREES);
            normals.push(Some(PathNormal {
                x: pos.x as f32,
                y: pos.y as f32,
                angle: angle as f32,
            }));
            if normals.len() == offsets.len() {
                break;
            }
        }
    }
}
