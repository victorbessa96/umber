//! Deterministic SVG export (K5a) and bounded SVG-to-vector import (K5b).
//!
//! Export uses a 1×1 UV viewBox, the same direct x/y coordinate mapping as
//! K2's `device_point`. K5b parsing delegates to `umber_core::svg`'s strict
//! tokenizer, root geometry, and path walker. Neither direction reads or
//! writes files itself; native file selection lives in the app panel.

use thiserror::Error;

use crate::vector::{VectorShape, MAX_VECTOR_ANCHORS};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VectorSvgError {
    #[error("vector has more than {limit} {what}")]
    TooComplex { what: &'static str, limit: usize },
    #[error("vector anchor {anchor} contains non-finite geometry")]
    NonFinite { anchor: usize },
    #[error("invalid stroke dash pattern")]
    InvalidDash,
    #[error("invalid stroke miter limit")]
    InvalidMiterLimit,
}

/// Serializes one vector shape as deterministic SVG output, using SVG 1.1
/// geometry and paint plus the optional SVG 2 non-scaling-stroke effect. Open
/// paths never fill; closed paths use the shape's nonzero or even-odd fill
/// rule. Painted strokes carry the configured cap, join, miter limit, and dash
/// pattern.
pub fn export_svg(shape: &VectorShape) -> Result<String, VectorSvgError> {
    if shape.total_anchors() > MAX_VECTOR_ANCHORS {
        return Err(VectorSvgError::TooComplex {
            what: "anchors",
            limit: MAX_VECTOR_ANCHORS,
        });
    }
    for (index, anchor) in shape
        .anchors
        .iter()
        .chain(
            shape
                .subpaths
                .iter()
                .flat_map(|subpath| subpath.anchors.iter()),
        )
        .enumerate()
    {
        if anchor
            .pos
            .iter()
            .chain(anchor.in_handle.iter())
            .chain(anchor.out_handle.iter())
            .any(|value| !value.is_finite())
        {
            return Err(VectorSvgError::NonFinite { anchor: index });
        }
    }

    let mut out = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\" viewBox=\"0 0 1 1\">\n<path d=\"",
    );
    write_contour(&mut out, &shape.anchors, shape.closed);
    let mut has_contour = !shape.anchors.is_empty();
    for subpath in shape.subpaths.iter() {
        if has_contour && !subpath.anchors.is_empty() {
            out.push(' ');
        }
        write_contour(&mut out, &subpath.anchors, subpath.closed);
        has_contour |= !subpath.anchors.is_empty();
    }
    out.push_str("\" fill-rule=\"");
    out.push_str(match shape.fill_rule {
        crate::svg::FillRule::NonZero => "nonzero",
        crate::svg::FillRule::EvenOdd => "evenodd",
    });
    out.push('"');

    let drawable = !shape.is_empty();
    let has_closed_contour = (shape.closed && shape.anchors.len() >= 2)
        || shape
            .subpaths
            .iter()
            .any(|subpath| subpath.closed && subpath.anchors.len() >= 2);
    if has_closed_contour && shape.fill[3] > 0 {
        out.push_str(" fill=\"");
        out.push_str(&hex(shape.fill));
        out.push('"');
        if shape.fill[3] < 255 {
            out.push_str(" fill-opacity=\"");
            out.push_str(&alpha(shape.fill[3]));
            out.push('"');
        }
    } else {
        out.push_str(" fill=\"none\"");
    }

    let painted_stroke = shape.stroke.filter(|stroke| {
        drawable && stroke.color[3] > 0 && stroke.width.is_finite() && stroke.width > 0.0
    });
    if let Some(stroke) = painted_stroke {
        stroke
            .dash
            .validate()
            .map_err(|_| VectorSvgError::InvalidDash)?;
        if !stroke.miter_limit.is_finite() || stroke.miter_limit < 1.0 {
            return Err(VectorSvgError::InvalidMiterLimit);
        }
        out.push_str(" stroke=\"");
        out.push_str(&hex(stroke.color));
        out.push('"');
        if stroke.color[3] < 255 {
            out.push_str(" stroke-opacity=\"");
            out.push_str(&alpha(stroke.color[3]));
            out.push('"');
        }
        out.push_str(" stroke-width=\"");
        out.push_str(&number(stroke.width));
        out.push_str("\" stroke-linecap=\"");
        out.push_str(match stroke.cap {
            crate::vector::StrokeCap::Butt => "butt",
            crate::vector::StrokeCap::Round => "round",
            crate::vector::StrokeCap::Square => "square",
        });
        out.push_str("\" stroke-linejoin=\"");
        out.push_str(match stroke.join {
            crate::vector::StrokeJoin::Miter => "miter",
            crate::vector::StrokeJoin::Round => "round",
            crate::vector::StrokeJoin::Bevel => "bevel",
        });
        out.push('"');
        if stroke.miter_limit != crate::vector::DEFAULT_MITER_LIMIT {
            out.push_str(" stroke-miterlimit=\"");
            out.push_str(&number(stroke.miter_limit));
            out.push('"');
        }
        if stroke.non_scaling_stroke {
            out.push_str(" vector-effect=\"non-scaling-stroke\"");
        }
        if !stroke.dash.is_solid() {
            out.push_str(" stroke-dasharray=\"");
            for (index, length) in stroke.dash.lengths().iter().enumerate() {
                if index > 0 {
                    out.push(' ');
                }
                out.push_str(&number(*length));
            }
            out.push('"');
            if stroke.dash.offset != 0.0 {
                out.push_str(" stroke-dashoffset=\"");
                out.push_str(&number(stroke.dash.offset));
                out.push('"');
            }
        }
    } else {
        out.push_str(" stroke=\"none\"");
    }
    out.push_str("/>\n</svg>\n");
    Ok(out)
}

fn write_contour(out: &mut String, anchors: &[crate::vector::Anchor], closed: bool) {
    let Some(first) = anchors.first() else {
        return;
    };
    out.push_str("M ");
    point(out, first.pos);
    let segments = if closed {
        anchors.len()
    } else {
        anchors.len().saturating_sub(1)
    };
    for index in 0..segments {
        let a = &anchors[index];
        let b = &anchors[(index + 1) % anchors.len()];
        if a.out_handle == a.pos && b.in_handle == b.pos {
            out.push_str(" L ");
            point(out, b.pos);
        } else {
            out.push_str(" C ");
            point(out, a.out_handle);
            out.push(' ');
            point(out, b.in_handle);
            out.push(' ');
            point(out, b.pos);
        }
    }
    if closed {
        out.push_str(" Z");
    }
}

/// Imports the bounded SVG subset into one compound vector shape per supported
/// visible path or basic-shape element, with scoped group paint, affine
/// transforms, display pruning, and inherited visibility.
pub fn import_svg_many(
    bytes: &[u8],
) -> Result<Vec<crate::vector::VectorParams>, crate::svg::SvgError> {
    crate::svg::import_vector_svg_many(bytes)
}

/// Imports the bounded SVG subset when it contains exactly one vector shape.
/// Multi-shape documents remain available through [`import_svg_many`].
pub fn import_svg(bytes: &[u8]) -> Result<crate::vector::VectorParams, crate::svg::SvgError> {
    crate::svg::import_vector_svg(bytes)
}

fn hex(color: [u8; 4]) -> String {
    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
}

fn alpha(value: u8) -> String {
    number(f32::from(value) / 255.0)
}

fn point(out: &mut String, value: [f32; 2]) {
    out.push_str(&number(value[0]));
    out.push(' ');
    out.push_str(&number(value[1]));
}

/// Rust's shortest f32 Display round-trips every finite value, including tiny
/// UV coordinates and stroke widths that fixed decimal places would lose.
/// Canonicalizing -0 keeps the document stable across equivalent shapes.
fn number(value: f32) -> String {
    let text = value.to_string();
    if text == "-0" {
        "0".to_owned()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector::{Anchor, Stroke};

    /// Independent 90° circular-arc derivative coefficient, not a production
    /// constant: `4/3 * tan((π/2) / 4)`.
    fn quarter_cubic_k() -> f64 {
        (4.0 / 3.0) * (std::f64::consts::PI / 8.0).tan()
    }

    fn positions(shape: &VectorShape) -> Vec<[f32; 2]> {
        shape.anchors.iter().map(|anchor| anchor.pos).collect()
    }

    fn assert_point_near(actual: [f32; 2], expected: [f32; 2]) {
        // sin/cos at quarter turns leaves a few f32 ULPs around mathematically
        // zero coordinates; all non-zero geometry is still pinned exactly enough
        // to catch center, flag, radius, and derivative regressions.
        for axis in 0..2 {
            assert!(
                (actual[axis] - expected[axis]).abs() <= 2.0e-6,
                "axis {axis}: actual {actual:?}, expected {expected:?}"
            );
        }
    }

    #[test]
    fn closed_shape_matches_the_exact_deterministic_golden() {
        let shape = VectorShape {
            subpaths: Vec::new().into(),
            closed: true,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [255, 0, 128, 128],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.01,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [0, 0, 0, 255],
            }),
            anchors: vec![
                Anchor::corner([0.0, -0.0]),
                Anchor {
                    pos: [0.5, 0.5],
                    in_handle: [0.25, 0.5],
                    out_handle: [0.75, 0.5],
                },
                Anchor::corner([1.0, 0.0]),
            ],
        };
        let actual = export_svg(&shape).expect("export");
        let expected = concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\" viewBox=\"0 0 1 1\">\n",
            "<path d=\"M 0 0 C 0 0 0.25 0.5 0.5 0.5 C 0.75 0.5 1 0 1 0 L 0 0 Z\" ",
            "fill-rule=\"nonzero\" fill=\"#FF0080\" fill-opacity=\"0.5019608\" ",
            "stroke=\"#000000\" stroke-width=\"0.01\" stroke-linecap=\"round\" ",
            "stroke-linejoin=\"round\"/>\n</svg>\n"
        );
        assert_eq!(actual, expected);
        assert_eq!(export_svg(&shape).expect("second export"), actual);
    }

    #[test]
    fn open_and_unpainted_shapes_use_none_and_no_close() {
        let shape = VectorShape {
            anchors: vec![Anchor::corner([0.25, 0.25]), Anchor::corner([0.75, 0.75])],
            ..VectorShape::empty()
        };
        let actual = export_svg(&shape).expect("export");
        assert!(actual.contains("M 0.25 0.25 L 0.75 0.75"));
        assert!(!actual.contains(" Z"));
        assert!(actual.contains("fill=\"none\""));
        assert!(actual.contains("stroke=\"none\""));
    }

    #[test]
    fn fewer_than_two_anchors_export_no_paint() {
        let shape = VectorShape {
            subpaths: Vec::new().into(),
            closed: true,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [255, 255, 255, 255],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.1,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [255, 255, 255, 255],
            }),
            anchors: vec![Anchor::corner([0.5, 0.5])],
        };
        let actual = export_svg(&shape).expect("export");
        assert!(actual.contains("fill=\"none\""));
        assert!(actual.contains("stroke=\"none\""));
    }

    #[test]
    fn invisible_or_invalid_strokes_are_stroke_none() {
        for stroke in [
            Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.0,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [255, 255, 255, 255],
            },
            Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: f32::NAN,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [255, 255, 255, 255],
            },
            Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.1,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [255, 255, 255, 0],
            },
        ] {
            let shape = VectorShape {
                stroke: Some(stroke),
                anchors: vec![Anchor::corner([0.0, 0.0]), Anchor::corner([1.0, 1.0])],
                ..VectorShape::empty()
            };
            assert!(export_svg(&shape)
                .expect("export")
                .contains("stroke=\"none\""));
        }
    }

    #[test]
    fn non_finite_geometry_and_anchor_floods_are_typed_refusals() {
        let mut bad = VectorShape::empty();
        bad.anchors.push(Anchor::corner([f32::INFINITY, 0.0]));
        assert_eq!(
            export_svg(&bad),
            Err(VectorSvgError::NonFinite { anchor: 0 })
        );
        let full = VectorShape {
            anchors: vec![Anchor::corner([0.5, 0.5]); MAX_VECTOR_ANCHORS + 1],
            ..VectorShape::empty()
        };
        assert_eq!(
            export_svg(&full),
            Err(VectorSvgError::TooComplex {
                what: "anchors",
                limit: MAX_VECTOR_ANCHORS,
            })
        );
    }

    #[test]
    fn number_format_roundtrips_small_f32_values() {
        for value in [
            f32::from_bits(0x3c08_9c92),
            0.0001,
            0.0000001,
            -f32::from_bits(0x3c08_9c92),
            f32::from(128u8) / 255.0,
        ] {
            let text = number(value);
            let parsed: f32 = text.parse().expect("formatted number parses");
            assert_eq!(parsed.to_bits(), value.to_bits(), "{value} -> {text}");
        }
        assert_eq!(number(-0.0), "0");
    }

    #[test]
    fn every_alpha_byte_roundtrips_through_svg_opacity() {
        for alpha in 0..=255u8 {
            let shape = VectorShape {
                subpaths: Vec::new().into(),
                closed: true,
                fill_rule: crate::svg::FillRule::NonZero,
                fill: [1, 2, 3, alpha],
                stroke: None,
                anchors: vec![Anchor::corner([0.0, 0.0]), Anchor::corner([1.0, 1.0])],
            };
            let svg = export_svg(&shape).expect("export");
            let imported = import_svg(svg.as_bytes()).expect("import");
            assert_eq!(imported.shape.fill[3], alpha, "fill alpha {alpha}");

            let shape = VectorShape {
                subpaths: Vec::new().into(),
                closed: true,
                fill_rule: crate::svg::FillRule::NonZero,
                fill: [0, 0, 0, 0],
                stroke: Some(Stroke {
                    miter_limit: 4.0,
                    non_scaling_stroke: false,
                    width: 0.1,
                    cap: crate::vector::StrokeCap::Round,

                    join: crate::vector::StrokeJoin::Round,
                    dash: crate::vector::StrokeDash::solid(),
                    color: [1, 2, 3, alpha],
                }),
                anchors: vec![Anchor::corner([0.0, 0.0]), Anchor::corner([1.0, 1.0])],
            };
            let svg = export_svg(&shape).expect("stroke export");
            let imported = import_svg(svg.as_bytes()).expect("stroke import");
            if alpha == 0 {
                assert_eq!(imported.shape.stroke, None);
            } else {
                assert_eq!(
                    imported.shape.stroke.expect("painted stroke").color[3],
                    alpha,
                    "stroke alpha {alpha}"
                );
            }
        }
    }

    #[test]
    fn canonical_export_import_export_is_byte_identical() {
        let closed_mixed = VectorShape {
            subpaths: Vec::new().into(),
            closed: true,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [255, 0, 128, 128],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.01,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [0, 0, 0, 255],
            }),
            anchors: vec![
                Anchor::corner([0.0, -0.0]),
                Anchor {
                    pos: [0.5, 0.5],
                    in_handle: [0.25, 0.5],
                    out_handle: [0.75, 0.5],
                },
                Anchor::corner([1.0, 0.0]),
            ],
        };
        let open_line = VectorShape {
            subpaths: Vec::new().into(),
            closed: false,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [0, 0, 0, 0],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.02,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [10, 20, 30, 255],
            }),
            anchors: vec![Anchor::corner([0.1, 0.2]), Anchor::corner([0.8, 0.9])],
        };
        let open_cubic = VectorShape {
            subpaths: Vec::new().into(),
            closed: false,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [0, 0, 0, 0],
            stroke: None,
            anchors: vec![
                Anchor::corner([0.0, 0.0]),
                Anchor {
                    pos: [0.5, 0.5],
                    in_handle: [0.25, 0.5],
                    out_handle: [0.75, 0.5],
                },
                Anchor::corner([1.0, 0.0]),
            ],
        };
        let stroke_alpha = VectorShape {
            subpaths: Vec::new().into(),
            closed: true,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [1, 2, 3, 255],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.125,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [10, 20, 30, 128],
            }),
            anchors: vec![Anchor::corner([0.0, 0.0]), Anchor::corner([1.0, 1.0])],
        };
        for (name, shape) in [
            ("closed mixed", closed_mixed),
            ("open line", open_line),
            ("open cubic", open_cubic),
            ("stroke alpha", stroke_alpha),
        ] {
            let first = export_svg(&shape).expect("export");
            let imported = import_svg(first.as_bytes()).expect("import");
            assert_eq!(imported.shape, shape, "{name}");
            let second = export_svg(&imported.shape).expect("re-export");
            assert_eq!(second, first, "{name}");
        }
    }

    #[test]
    fn unpainted_fill_normalization_is_pinned() {
        let open_painted = VectorShape {
            subpaths: Vec::new().into(),
            closed: false,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [255, 0, 0, 255],
            stroke: None,
            anchors: vec![Anchor::corner([0.0, 0.0]), Anchor::corner([1.0, 1.0])],
        };
        let first = export_svg(&open_painted).expect("open export");
        let imported = import_svg(first.as_bytes()).expect("open import");
        assert_eq!(imported.shape.fill, [0, 0, 0, 0]);
        assert_eq!(export_svg(&imported.shape).expect("open re-export"), first);

        let closed_stroke_only = VectorShape {
            subpaths: Vec::new().into(),
            closed: true,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [1, 2, 3, 0],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.1,
                cap: crate::vector::StrokeCap::Round,

                join: crate::vector::StrokeJoin::Round,
                dash: crate::vector::StrokeDash::solid(),
                color: [255, 255, 255, 255],
            }),
            anchors: vec![Anchor::corner([0.0, 0.0]), Anchor::corner([1.0, 1.0])],
        };
        let first = export_svg(&closed_stroke_only).expect("closed export");
        let imported = import_svg(first.as_bytes()).expect("closed import");
        assert_eq!(imported.shape.fill, [0, 0, 0, 0]);
        assert_eq!(
            export_svg(&imported.shape).expect("closed re-export"),
            first
        );
    }

    #[test]
    fn quadratic_and_smooth_quadratic_elevate_to_exact_cubics() {
        let svg =
            br#"<svg width="1" height="1"><path d="m 0.1 0.1 q 0.2 0.3 0.4 0.1 t 0.4 0"/></svg>"#;
        let params = import_svg(svg).expect("import");
        assert_eq!(params.shape.anchors.len(), 3);
        let anchors = &params.shape.anchors;
        let uv = |point: [f64; 2]| [point[0] as f32, point[1] as f32];
        let elevate = |from: [f64; 2], ctrl: [f64; 2], to: [f64; 2]| {
            (
                [
                    from[0] + (2.0 / 3.0) * (ctrl[0] - from[0]),
                    from[1] + (2.0 / 3.0) * (ctrl[1] - from[1]),
                ],
                [
                    to[0] + (2.0 / 3.0) * (ctrl[0] - to[0]),
                    to[1] + (2.0 / 3.0) * (ctrl[1] - to[1]),
                ],
            )
        };
        let (c1, c2) = elevate([0.1, 0.1], [0.3, 0.4], [0.5, 0.2]);
        assert_eq!(anchors[0].out_handle, uv(c1));
        assert_eq!(anchors[1].pos, uv([0.5, 0.2]));
        assert_eq!(anchors[1].in_handle, uv(c2));
        let reflected = [2.0 * 0.5 - 0.3, 2.0 * 0.2 - 0.4];
        let (c1, c2) = elevate([0.5, 0.2], reflected, [0.9, 0.2]);
        assert_eq!(anchors[1].out_handle, uv(c1));
        assert_eq!(anchors[2].in_handle, uv(c2));
        assert_eq!(anchors[2].pos, uv([0.9, 0.2]));
    }

    #[test]
    fn viewbox_short_hex_and_opacity_map_to_uv() {
        let svg = br##"<svg width="100" height="200" viewBox="0 0 10 20"><path d="M1 2 L3 4 Z" fill="#abc" fill-opacity="0.5"/></svg>"##;
        let params = import_svg(svg).expect("import");
        assert_eq!(params.shape.anchors[0].pos, [0.1, 0.1]);
        assert_eq!(params.shape.anchors[1].pos, [0.3, 0.2]);
        assert_eq!(params.shape.fill, [170, 187, 204, 128]);
        assert!(params.shape.closed);
        assert_eq!(params.shape.stroke, None);
    }

    #[test]
    fn root_group_and_path_transforms_compose_once_and_scale_strokes() {
        let svg =
            br#"<svg width="2" height="2" transform="translate(1 0)"><path d="M0 0 L1 1"/></svg>"#;
        let params = import_svg(svg).expect("one root transform");
        assert_eq!(params.shape.anchors[0].pos, [0.5, 0.0]);
        assert_eq!(params.shape.anchors[1].pos, [1.0, 0.5]);

        let nested = br##"<svg width="4" height="4"><g transform="translate(1 0)"><g transform="scale(2)"><path transform="translate(0.5 0.5)" fill="none" stroke="#000000" stroke-width="0.5" stroke-dasharray="1 2" stroke-dashoffset="0.5" d="M0 0 L1 0"/></g></g><path d="M0 0 L1 0"/></svg>"##;
        let shapes = import_svg_many(nested).expect("nested transforms");
        assert_eq!(shapes.len(), 2);
        assert_eq!(shapes[0].shape.anchors[0].pos, [0.5, 0.25]);
        assert_eq!(shapes[0].shape.anchors[1].pos, [1.0, 0.25]);
        let stroke = shapes[0].shape.stroke.as_ref().expect("scaled stroke");
        assert_eq!(stroke.width, 0.25);
        assert_eq!(stroke.dash.lengths(), &[0.5, 1.0]);
        assert_eq!(stroke.dash.offset, 0.25);
        assert_eq!(shapes[1].shape.anchors[0].pos, [0.0, 0.0]);
        assert_eq!(shapes[1].shape.anchors[1].pos, [0.25, 0.0]);

        for invalid in [
            r#"<svg width="1" height="1"><g transform="bogus(1)"><path d="M0 0"/></g></svg>"#,
            r#"<svg width="1" height="1"><path transform="scale(1 2 3)" d="M0 0"/></svg>"#,
        ] {
            assert!(import_svg(invalid.as_bytes()).is_err());
        }
    }

    #[test]
    fn evenodd_exports_and_imports_as_the_same_rule() {
        let shape = VectorShape {
            subpaths: Vec::new().into(),
            closed: true,
            fill: [255, 0, 0, 255],
            fill_rule: crate::svg::FillRule::EvenOdd,
            stroke: None,
            anchors: vec![
                Anchor::corner([0.50, 0.05]),
                Anchor::corner([0.79, 0.95]),
                Anchor::corner([0.02, 0.39]),
                Anchor::corner([0.98, 0.39]),
                Anchor::corner([0.21, 0.95]),
            ],
        };
        let first = export_svg(&shape).expect("evenodd export");
        assert!(first.contains("fill-rule=\"evenodd\""));
        let imported = import_svg(first.as_bytes()).expect("evenodd import");
        assert_eq!(imported.shape.fill_rule, crate::svg::FillRule::EvenOdd);
        assert_eq!(export_svg(&imported.shape).expect("re-export"), first);

        let root =
            br#"<svg width="1" height="1" fill-rule="evenodd"><path d="M0 0 L1 1 Z"/></svg>"#;
        assert_eq!(
            import_svg(root)
                .expect("root evenodd import")
                .shape
                .fill_rule,
            crate::svg::FillRule::EvenOdd
        );
        let invalid = br#"<svg width="1" height="1" fill-rule="winding"><path d="M0 0"/></svg>"#;
        assert!(matches!(
            import_svg(invalid),
            Err(crate::svg::SvgError::Unsupported { .. })
        ));
    }

    #[test]
    fn stroke_caps_export_and_import_as_the_same_cap() {
        for (cap, text) in [
            (crate::vector::StrokeCap::Butt, "butt"),
            (crate::vector::StrokeCap::Round, "round"),
            (crate::vector::StrokeCap::Square, "square"),
        ] {
            let shape = VectorShape {
                subpaths: Vec::new().into(),
                closed: false,
                fill_rule: crate::svg::FillRule::NonZero,
                fill: [0, 0, 0, 0],
                stroke: Some(Stroke {
                    miter_limit: 4.0,
                    non_scaling_stroke: false,
                    width: 0.25,
                    color: [10, 20, 30, 255],
                    cap,
                    join: crate::vector::StrokeJoin::Round,
                    dash: crate::vector::StrokeDash::solid(),
                }),
                anchors: vec![Anchor::corner([0.25, 0.5]), Anchor::corner([0.75, 0.5])],
            };
            let first = export_svg(&shape).expect("cap export");
            assert!(first.contains(&format!("stroke-linecap=\"{text}\"")));
            let imported = import_svg(first.as_bytes()).expect("cap import");
            assert_eq!(imported.shape.stroke.expect("imported stroke").cap, cap);
            assert_eq!(export_svg(&imported.shape).expect("re-export"), first);
        }
        let invalid = br##"<svg width="1" height="1"><path stroke="#000" stroke-linecap="pointed" d="M0 0"/></svg>"##;
        assert!(matches!(
            import_svg(invalid),
            Err(crate::svg::SvgError::Unsupported { .. })
        ));
    }

    #[test]
    fn stroke_joins_export_and_import_as_the_same_join() {
        for (join, text) in [
            (crate::vector::StrokeJoin::Miter, "miter"),
            (crate::vector::StrokeJoin::Round, "round"),
            (crate::vector::StrokeJoin::Bevel, "bevel"),
        ] {
            let shape = VectorShape {
                subpaths: Vec::new().into(),
                closed: false,
                fill_rule: crate::svg::FillRule::NonZero,
                fill: [0, 0, 0, 0],
                stroke: Some(Stroke {
                    miter_limit: 4.0,
                    non_scaling_stroke: false,
                    width: 0.25,
                    color: [10, 20, 30, 255],
                    cap: crate::vector::StrokeCap::Butt,
                    join,
                    dash: crate::vector::StrokeDash::solid(),
                }),
                anchors: vec![Anchor::corner([0.25, 0.75]), Anchor::corner([0.50, 0.25])],
            };
            let first = export_svg(&shape).expect("join export");
            assert!(first.contains(&format!("stroke-linejoin=\"{text}\"")));
            let imported = import_svg(first.as_bytes()).expect("join import");
            assert_eq!(imported.shape.stroke.expect("imported stroke").join, join);
            assert_eq!(export_svg(&imported.shape).expect("re-export"), first);
        }
        let invalid = br##"<svg width="1" height="1"><path stroke="#000" stroke-linejoin="pointed" d="M0 0"/></svg>"##;
        assert!(matches!(
            import_svg(invalid),
            Err(crate::svg::SvgError::Unsupported { .. })
        ));
    }

    #[test]
    fn dash_patterns_export_import_and_reject_invalid_values() {
        let dash =
            crate::vector::StrokeDash::from_lengths(&[0.25, 0.125], 0.0625).expect("valid dash");
        let shape = VectorShape {
            subpaths: Vec::new().into(),
            closed: false,
            fill_rule: crate::svg::FillRule::NonZero,
            fill: [0, 0, 0, 0],
            stroke: Some(Stroke {
                miter_limit: 4.0,
                non_scaling_stroke: false,
                width: 0.25,
                color: [10, 20, 30, 255],
                cap: crate::vector::StrokeCap::Butt,
                join: crate::vector::StrokeJoin::Bevel,
                dash,
            }),
            anchors: vec![Anchor::corner([0.25, 0.75]), Anchor::corner([0.50, 0.25])],
        };
        let first = export_svg(&shape).expect("dash export");
        assert!(first.contains("stroke-dasharray=\"0.25 0.125\""));
        assert!(first.contains("stroke-dashoffset=\"0.0625\""));
        let imported = import_svg(first.as_bytes()).expect("dash import");
        assert_eq!(imported.shape.stroke.expect("stroke").dash, dash);
        assert_eq!(export_svg(&imported.shape).expect("re-export"), first);

        let odd = crate::vector::StrokeDash::from_lengths(&[0.25], -0.125).expect("odd dash");
        let mut odd_shape = shape.clone();
        odd_shape.stroke.as_mut().unwrap().dash = odd;
        let odd_svg = export_svg(&odd_shape).expect("odd export");
        let odd_import = import_svg(odd_svg.as_bytes()).expect("odd import");
        assert_eq!(odd_import.shape.stroke.expect("odd stroke").dash, odd);
        assert_eq!(
            export_svg(&odd_import.shape).expect("odd re-export"),
            odd_svg
        );

        for invalid in [
            "stroke-dasharray=\"0 0\"",
            "stroke-dasharray=\"-1 2\"",
            "stroke-dasharray=\"1 2 3 4 5 6 7 8 9\"",
        ] {
            let svg = format!(
                "<svg width=\"1\" height=\"1\"><path stroke=\"#000\" {invalid} d=\"M0 0 L1 1\"/></svg>"
            );
            assert!(matches!(
                import_svg(svg.as_bytes()),
                Err(crate::svg::SvgError::Unsupported { .. })
            ));
        }
        let solid = br##"<svg width="1" height="1"><path stroke="#000" stroke-dasharray="none" d="M0 0 L1 1"/></svg>"##;
        assert!(import_svg(solid)
            .expect("none dash")
            .shape
            .stroke
            .expect("stroke")
            .dash
            .is_solid());
    }

    #[test]
    fn multi_path_import_preserves_order_paint_and_single_path_compatibility() {
        let svg = br##"<svg width="1" height="1"><path fill="#FF0000" d="M0 0 L1 0 L1 1 Z"/><path fill="#00FF00" stroke="#000000" stroke-dasharray="0.25 0.25" d="M0 0 L1 1"/></svg>"##;
        let shapes = import_svg_many(svg).expect("two paths import");
        assert_eq!(shapes.len(), 2);
        assert_eq!(shapes[0].shape.fill, [255, 0, 0, 255]);
        assert_eq!(shapes[1].shape.fill, [0, 255, 0, 255]);
        assert_eq!(
            shapes[1]
                .shape
                .stroke
                .expect("second path stroke")
                .dash
                .lengths(),
            &[0.25, 0.25]
        );
        assert!(matches!(
            import_svg(svg),
            Err(crate::svg::SvgError::Unsupported { .. })
        ));
    }

    #[test]
    fn basic_shapes_import_exact_geometry_and_closure() {
        let svg = br##"<svg width="8" height="8"><g transform="translate(1 0)" stroke="#000000"><rect x="1" y="2" width="3" height="4" rx="-1"/><polyline points="0,0 1,0 1,1" fill="none"/><polygon points="0 0 2 0 1 2"/><line x1="0" y1="7" x2="1" y2="7"/></g><rect width="0" height="1"/><polyline/></svg>"##;
        let shapes = import_svg_many(svg).expect("basic shapes");
        assert_eq!(shapes.len(), 4);
        let rect = &shapes[0].shape;
        assert!(rect.closed);
        assert_eq!(
            rect.anchors
                .iter()
                .map(|anchor| anchor.pos)
                .collect::<Vec<_>>(),
            vec![[0.25, 0.25], [0.625, 0.25], [0.625, 0.75], [0.25, 0.75]]
        );
        assert!(!shapes[1].shape.closed);
        assert_eq!(shapes[1].shape.anchors.len(), 3);
        assert_eq!(shapes[1].shape.fill, [0, 0, 0, 0]);
        assert!(shapes[2].shape.closed);
        assert_eq!(shapes[2].shape.anchors.len(), 3);
        assert!(!shapes[3].shape.closed);
        assert_eq!(shapes[3].shape.anchors[0].pos, [0.125, 0.875]);
        assert_eq!(shapes[3].shape.anchors[1].pos, [0.25, 0.875]);
        assert!(shapes[3].shape.stroke.is_some());

        let one = br#"<svg width="1" height="1"><rect width="1" height="1"/></svg>"#;
        let rect = import_svg(one).expect("single rect compatibility").shape;
        assert!(rect.closed);
        assert_eq!(rect.anchors.len(), 4);
        let square =
            br#"<svg width="1" height="1"><rect width="1" height="1" rx="1" ry="0"/></svg>"#;
        assert!(import_svg(square).is_ok());

        let unsupported = r#"<svg width="1" height="1"><line x1="1mm"/></svg>"#;
        assert!(matches!(
            import_svg(unsupported.as_bytes()),
            Err(crate::svg::SvgError::Unsupported { .. })
        ));
    }

    #[test]
    fn absolute_relative_and_negative_radius_arcs_share_exact_quarter_cubics() {
        let absolute =
            import_svg(br#"<svg width="2" height="2"><path d="M1 0 A1 1 0 0 1 0 1"/></svg>"#)
                .expect("absolute arc")
                .shape;
        let relative =
            import_svg(br#"<svg width="2" height="2"><path d="M1 0 a1 1 0 0 1 -1 1"/></svg>"#)
                .expect("relative arc")
                .shape;
        let negative =
            import_svg(br#"<svg width="2" height="2"><path d="M1 0 A-1 -1 0 0 1 0 1"/></svg>"#)
                .expect("negative radii use absolute values")
                .shape;
        let k = quarter_cubic_k();
        assert_eq!(positions(&absolute), vec![[0.5, 0.0], [0.0, 0.5]]);
        assert_eq!(absolute.anchors[0].out_handle, [0.5, (k / 2.0) as f32]);
        assert_eq!(absolute.anchors[1].in_handle, [(k / 2.0) as f32, 0.5]);
        assert_eq!(relative.anchors, absolute.anchors);
        assert_eq!(negative.anchors, absolute.anchors);
        assert!(!absolute.closed);
    }

    #[test]
    fn arc_large_arc_and_sweep_flags_select_the_derived_center_and_direction() {
        let k = quarter_cubic_k();
        for (large, sweep, expected_anchors, expected_out) in [
            (0, 0, 2, [(1.0 - k) as f32, 0.0]),
            (0, 1, 2, [1.0, k as f32]),
            (1, 0, 4, [1.0, (-k) as f32]),
            (1, 1, 4, [(1.0 + k) as f32, 0.0]),
        ] {
            let svg = format!(
                "<svg width=\"1\" height=\"1\"><path d=\"M1 0 A1 1 0 {large} {sweep} 0 1\"/></svg>"
            );
            let shape = import_svg(svg.as_bytes()).expect("flagged arc").shape;
            assert_eq!(shape.anchors.len(), expected_anchors, "{large}{sweep}");
            assert_point_near(shape.anchors[0].out_handle, expected_out);
            assert_eq!(
                shape.anchors.last().map(|anchor| anchor.pos),
                Some([0.0, 1.0])
            );
            if large == 1 && sweep == 0 {
                // Center (0,0), angles 0 → -π/2 → -π → exact SVG end (0,1).
                let angle = -std::f64::consts::FRAC_PI_2;
                assert_eq!(
                    shape.anchors[1].pos,
                    [angle.cos() as f32, angle.sin() as f32]
                );
            }
            if large == 1 && sweep == 1 {
                // Center (1,1), angles -π/2 → 0 → π/2 → exact SVG end (0,1).
                assert_eq!(shape.anchors[1].pos, [2.0, 1.0]);
                assert_eq!(shape.anchors[2].pos, [1.0, 2.0]);
            }
        }
    }

    #[test]
    fn arc_rotation_and_radius_correction_match_independent_center_geometry() {
        let rotated =
            import_svg(br#"<svg width="1" height="1"><path d="M1 0 A2 1 90 0 1 0 2"/></svg>"#)
                .expect("rotated ellipse quarter")
                .shape;
        let k = quarter_cubic_k();
        // With φ=90°, this is center (0,0), θ=-π/2 → 0: start derivative
        // (0,2), end derivative (-1,0), independently fixing both handles.
        assert_eq!(rotated.anchors.len(), 2, "{:?}", rotated.anchors);
        assert_point_near(rotated.anchors[0].out_handle, [1.0, (2.0 * k) as f32]);
        assert_point_near(rotated.anchors[1].in_handle, [k as f32, 2.0]);

        let corrected =
            import_svg(br#"<svg width="1" height="1"><path d="M2 0 A1 1 0 0 1 0 2"/></svg>"#)
                .expect("radii grow uniformly")
                .shape;
        // λ=2, hence rx=ry=√2 and the center is (1,1). The two cubics meet
        // at θ=π/4, independently derived rather than sampled from production.
        let radius = 2.0f64.sqrt();
        let angle = std::f64::consts::FRAC_PI_4;
        assert_eq!(corrected.anchors.len(), 3);
        assert_eq!(
            corrected.anchors[1].pos,
            [
                (1.0 + radius * angle.cos()) as f32,
                (1.0 + radius * angle.sin()) as f32,
            ]
        );
        assert_eq!(positions(&corrected).last(), Some(&[0.0, 2.0]));
    }

    #[test]
    fn arc_degenerate_and_non_finite_cases_follow_svg_or_fail_typed() {
        let line =
            import_svg(br#"<svg width="1" height="1"><path d="M0 0 A0 1 0 0 1 1 0"/></svg>"#)
                .expect("zero radius is a line")
                .shape;
        assert_eq!(positions(&line), vec![[0.0, 0.0], [1.0, 0.0]]);
        assert!(line
            .anchors
            .iter()
            .all(|anchor| anchor.in_handle == anchor.pos && anchor.out_handle == anchor.pos));

        let omitted =
            import_svg(br#"<svg width="1" height="1"><path d="M0 0 A1 1 0 0 1 0 0"/></svg>"#)
                .expect("identical endpoints omit the arc")
                .shape;
        assert_eq!(omitted.anchors.len(), 1);

        let overflow =
            br#"<svg width="1" height="1"><path d="M0 0 A1e308 1e308 0 0 1 1 1"/></svg>"#;
        assert!(matches!(
            import_svg(overflow),
            Err(crate::svg::SvgError::Unsupported { .. })
        ));
        let bad_flag = br#"<svg width="1" height="1"><path d="M0 0 A1 1 0 2 1 1 1"/></svg>"#;
        assert!(matches!(
            import_svg(bad_flag),
            Err(crate::svg::SvgError::Parse { .. })
        ));
    }

    #[test]
    fn rounded_rect_imports_exact_lines_cubic_corners_and_closure() {
        let shape =
            import_svg(br#"<svg width="8" height="8"><rect width="4" height="4" rx="1"/></svg>"#)
                .expect("rounded rect")
                .shape;
        let k = quarter_cubic_k() / 8.0;
        assert!(shape.closed);
        assert_eq!(
            positions(&shape),
            vec![
                [0.125, 0.0],
                [0.375, 0.0],
                [0.5, 0.125],
                [0.5, 0.375],
                [0.375, 0.5],
                [0.125, 0.5],
                [0.0, 0.375],
                [0.0, 0.125],
            ]
        );
        assert_eq!(shape.anchors[0].out_handle, shape.anchors[0].pos);
        assert_point_near(shape.anchors[1].out_handle, [0.375 + k as f32, 0.0]);
        assert_point_near(shape.anchors[2].in_handle, [0.5, 0.125 - k as f32]);
        assert_point_near(shape.anchors[0].in_handle, [0.125 - k as f32, 0.0]);
        assert_point_near(shape.anchors[7].out_handle, [0.0, 0.125 - k as f32]);
    }

    #[test]
    fn rounded_rect_radius_rules_clamp_inherit_and_preserve_square_behavior() {
        let clamped = import_svg(
            br#"<svg width="1" height="1"><rect width="4" height="4" rx="99" ry="99"/></svg>"#,
        )
        .expect("clamped full-round rect")
        .shape;
        let circle =
            import_svg(br#"<svg width="1" height="1"><circle cx="2" cy="2" r="2"/></svg>"#)
                .expect("equivalent circle")
                .shape;
        assert!(clamped.closed);
        // Circle starts at its rightmost point; the rect starts at the top.
        // Rotating the closed anchor ring compares identical cubics in order.
        let mut circle_from_top = circle.anchors[3..].to_vec();
        circle_from_top.extend_from_slice(&circle.anchors[..3]);
        assert_eq!(clamped.anchors, circle_from_top);
        assert_eq!(
            clamped.anchors.len(),
            4,
            "zero-length edges emit no anchors"
        );

        for square in [
            r#"<svg width="1" height="1"><rect width="4" height="4" rx="99" ry="0"/></svg>"#,
            r#"<svg width="1" height="1"><rect width="4" height="4" rx="-1"/></svg>"#,
        ] {
            let shape = import_svg(square.as_bytes()).expect("square rect").shape;
            assert_eq!(shape.anchors.len(), 4);
            assert!(shape
                .anchors
                .iter()
                .all(|anchor| anchor.in_handle == anchor.pos && anchor.out_handle == anchor.pos));
        }
        let negative_auto = import_svg(
            br#"<svg width="1" height="1"><rect width="4" height="4" rx="-1" ry="1"/></svg>"#,
        )
        .expect("negative rx is auto and ry supplies both")
        .shape;
        assert_eq!(negative_auto.anchors.len(), 8);
    }

    #[test]
    fn circles_ellipses_close_exactly_and_zero_geometry_emits_no_layer() {
        let k = quarter_cubic_k();
        let circle = import_svg(br#"<svg width="1" height="1"><circle r="1"/></svg>"#)
            .expect("circle")
            .shape;
        assert!(circle.closed);
        assert_eq!(
            positions(&circle),
            vec![[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]]
        );
        assert_eq!(circle.anchors[0].out_handle, [1.0, k as f32]);
        assert_eq!(circle.anchors[0].in_handle, [1.0, (-k) as f32]);

        let ellipse = import_svg(br#"<svg width="1" height="1"><ellipse rx="2" ry="1"/></svg>"#)
            .expect("ellipse")
            .shape;
        assert!(ellipse.closed);
        assert_eq!(
            positions(&ellipse),
            vec![[2.0, 0.0], [0.0, 1.0], [-2.0, 0.0], [0.0, -1.0]]
        );
        assert_eq!(ellipse.anchors[0].out_handle, [2.0, k as f32]);
        assert_eq!(ellipse.anchors[1].in_handle, [(2.0 * k) as f32, 1.0]);

        let mixed = import_svg_many(
            br#"<svg width="1" height="1"><circle r="0"/><circle r="-1"/><ellipse rx="0" ry="1"/><ellipse rx="1" ry="-1"/><line x2="1"/></svg>"#,
        )
        .expect("empty curved geometry is skipped");
        assert_eq!(mixed.len(), 1);
        assert!(!mixed[0].shape.closed);
    }

    #[test]
    fn curved_shapes_use_effective_ctm_scoped_paint_and_cubic_roundtrip() {
        let transformed = import_svg(
            br##"<svg width="8" height="8" fill="#123456"><g transform="translate(1 0) scale(2 1)" stroke="#ABCDEF"><ellipse cx="1" cy="1" rx="1" ry="0.5"/></g></svg>"##,
        )
        .expect("transformed ellipse")
        .shape;
        assert_eq!(
            positions(&transformed),
            vec![
                [0.625, 0.125],
                [0.375, 0.1875],
                [0.125, 0.125],
                [0.375, 0.0625],
            ]
        );
        assert_eq!(transformed.fill, [18, 52, 86, 255]);
        let stroke = transformed.stroke.expect("inherited stroke");
        assert_eq!(stroke.color, [171, 205, 239, 255]);
        assert_eq!(stroke.width, 0.25);

        for svg in [
            r#"<svg width="1" height="1"><circle r="1"/></svg>"#,
            r#"<svg width="1" height="1"><rect width="4" height="4" rx="1"/></svg>"#,
            r#"<svg width="1" height="1"><path d="M1 0 A1 1 0 1 1 0 1"/></svg>"#,
        ] {
            let imported = import_svg(svg.as_bytes()).expect("initial curved import");
            let exported = export_svg(&imported.shape).expect("cubic export");
            assert!(exported.contains(" C "));
            assert!(!exported.contains(" A "));
            let reimported = import_svg(exported.as_bytes()).expect("cubic reimport");
            assert_eq!(
                export_svg(&reimported.shape).expect("second export"),
                exported
            );
        }
    }

    #[test]
    fn generated_arc_anchors_charge_the_exact_per_shape_budget() {
        let mut d = String::from("M0 0");
        for _ in 0..MAX_VECTOR_ANCHORS - 2 {
            d.push_str(" L0 0");
        }
        let exact = format!("<svg width=\"1\" height=\"1\"><path d=\"{d} A1 1 0 0 1 0 1\"/></svg>");
        assert_eq!(
            import_svg(exact.as_bytes())
                .expect("arc's final generated anchor reaches the cap exactly")
                .shape
                .anchors
                .len(),
            MAX_VECTOR_ANCHORS
        );

        let over = format!(
            "<svg width=\"1\" height=\"1\"><path d=\"{d} A1 1 0 0 1 0 1 A1 1 0 0 1 1 1\"/></svg>"
        );
        assert!(matches!(
            import_svg(over.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "anchors",
                limit: MAX_VECTOR_ANCHORS,
            })
        ));
    }

    #[test]
    fn curved_shapes_charge_the_existing_shape_and_total_anchor_budgets() {
        let mut exact = String::from("<svg width=\"1\" height=\"1\">");
        for _ in 0..crate::vector::MAX_VECTOR_SHAPES {
            exact.push_str("<circle r=\"1\"/>");
        }
        exact.push_str("</svg>");
        let shapes = import_svg_many(exact.as_bytes()).expect("exact curved shape cap");
        assert_eq!(shapes.len(), crate::vector::MAX_VECTOR_SHAPES);
        assert_eq!(
            shapes
                .iter()
                .map(|params| params.shape.anchors.len())
                .sum::<usize>(),
            4 * crate::vector::MAX_VECTOR_SHAPES
        );

        let mut over = String::from("<svg width=\"1\" height=\"1\">");
        for _ in 0..=crate::vector::MAX_VECTOR_SHAPES {
            over.push_str("<ellipse rx=\"1\" ry=\"1\"/>");
        }
        over.push_str("</svg>");
        assert!(matches!(
            import_svg_many(over.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "vector paths",
                ..
            })
        ));
    }

    #[test]
    fn subpaths_combine_into_one_compound_shape() {
        let svg = br##"<svg width="1" height="1"><path fill="none" stroke="#000000" d="M0 0 L1 0 M0 1 L1 1"/></svg>"##;
        let shapes = import_svg_many(svg).expect("stroke subpaths combine");
        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0].shape.fill[3], 0);
        assert!(shapes[0].shape.stroke.is_some());
        assert_eq!(shapes[0].shape.anchors[0].pos, [0.0, 0.0]);
        assert_eq!(shapes[0].shape.subpaths.len(), 1);
        assert_eq!(shapes[0].shape.subpaths[0].anchors[0].pos, [0.0, 1.0]);
        assert!(
            import_svg(svg).is_ok(),
            "one compound path stays strict-compatible"
        );

        let after_close = br##"<svg width="1" height="1"><path fill="none" stroke="#000000" d="M0 0 L1 0 Z L1 1"/></svg>"##;
        let compound = import_svg(after_close).expect("segment after closepath becomes secondary");
        assert!(compound.shape.closed);
        assert_eq!(compound.shape.subpaths.len(), 1);
        assert!(!compound.shape.subpaths[0].closed);
        assert_eq!(compound.shape.subpaths[0].anchors[0].pos, [0.0, 0.0]);

        let filled = br##"<svg width="1" height="1"><path fill="#FFFFFF" d="M0 0 L1 0 L1 1 Z M0 0 L1 1 L0 1 Z"/></svg>"##;
        let compound = import_svg(filled).expect("filled compound imports");
        assert_eq!(compound.shape.subpaths.len(), 1);
        assert!(compound.shape.subpaths[0].closed);

        let mut d = String::new();
        for index in 0..=crate::vector::MAX_VECTOR_SHAPES {
            d.push_str(&format!("M{index} 0 L{index} 1 "));
        }
        let flood = format!(
            "<svg width=\"1\" height=\"1\"><path fill=\"none\" stroke=\"#000\" d=\"{d}\"/></svg>"
        );
        assert!(matches!(
            import_svg_many(flood.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "vector contours across paths",
                ..
            })
        ));
    }

    #[test]
    fn multi_path_import_has_shape_and_total_anchor_budgets() {
        let mut accepted_paths = String::from("<svg width=\"1\" height=\"1\"><g>");
        for _ in 0..crate::vector::MAX_VECTOR_SHAPES {
            accepted_paths.push_str("<path d=\"M0 0 L1 1\"/>");
        }
        accepted_paths.push_str("</g></svg>");
        assert_eq!(
            import_svg_many(accepted_paths.as_bytes())
                .expect("exact path cap is accepted")
                .len(),
            crate::vector::MAX_VECTOR_SHAPES
        );

        let mut paths = String::from("<svg width=\"1\" height=\"1\"><g>");
        for _ in 0..=crate::vector::MAX_VECTOR_SHAPES {
            paths.push_str("<rect width=\"1\" height=\"1\"/>");
        }
        paths.push_str("</g></svg>");
        assert!(matches!(
            import_svg_many(paths.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "vector paths",
                ..
            })
        ));

        let mut exact_anchors = String::from("<svg width=\"1\" height=\"1\">");
        for path in 0..218 {
            exact_anchors.push_str("<path d=\"M0 0");
            for point in 1..300 {
                exact_anchors.push_str(&format!(" L{} {}", point, path));
            }
            exact_anchors.push_str("\"/>");
        }
        exact_anchors.push_str("<path d=\"M0 0");
        for point in 1..136 {
            exact_anchors.push_str(&format!(" L{} 218", point));
        }
        exact_anchors.push_str("\"/></svg>");
        assert_eq!(
            import_svg_many(exact_anchors.as_bytes())
                .expect("exact total anchor cap is accepted")
                .len(),
            219
        );

        let mut anchors = String::from("<svg width=\"1\" height=\"1\">");
        for path in 0..220 {
            anchors.push_str("<path d=\"M0 0");
            for point in 1..300 {
                anchors.push_str(&format!(" L{} {}", point, path));
            }
            anchors.push_str("\"/>");
        }
        anchors.push_str("</svg>");
        assert!(matches!(
            import_svg_many(anchors.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "vector anchors across paths",
                ..
            })
        ));
    }

    #[test]
    fn root_and_nested_groups_inherit_override_and_isolate_paint() {
        let svg = br##"<svg width="1" height="1" fill="#112233" fill-opacity="0.5" fill-rule="evenodd" stroke="#445566" stroke-opacity="0.25" stroke-width="2" stroke-linecap="butt" stroke-linejoin="miter" stroke-dasharray="2 3" stroke-dashoffset="1"><g stroke="#AABBCC" stroke-linecap="square"><g fill="none" fill-rule="nonzero"><path d="M0 0 L1 1"/></g></g><g><path d="M0 1 L1 0"/></g></svg>"##;
        let shapes = import_svg_many(svg).expect("group paint inheritance");
        assert_eq!(shapes.len(), 2);
        assert_eq!(shapes[0].shape.fill, [0, 0, 0, 0]);
        assert_eq!(shapes[0].shape.fill_rule, crate::svg::FillRule::NonZero);
        let first = shapes[0].shape.stroke.as_ref().expect("first stroke");
        assert_eq!(first.color, [170, 187, 204, 64]);
        assert_eq!(first.width, 2.0);
        assert_eq!(first.cap, crate::vector::StrokeCap::Square);
        assert_eq!(first.join, crate::vector::StrokeJoin::Miter);
        assert_eq!(
            first.dash,
            crate::vector::StrokeDash::from_lengths(&[2.0, 3.0], 1.0).expect("dash")
        );

        assert_eq!(shapes[1].shape.fill, [17, 34, 51, 128]);
        assert_eq!(shapes[1].shape.fill_rule, crate::svg::FillRule::EvenOdd);
        let second = shapes[1].shape.stroke.as_ref().expect("second stroke");
        assert_eq!(second.color, [68, 85, 102, 64]);
        assert_eq!(second.cap, crate::vector::StrokeCap::Butt);
        assert_eq!(second.dash, first.dash);
    }

    #[test]
    fn group_inherit_and_empty_values_preserve_parent_properties() {
        let svg = br##"<svg width="1" height="1" fill="#010203" fill-opacity="0.5"><g fill="inherit" fill-opacity="inherit"><path fill="" d="M0 0 L1 1 Z"/></g><g fill="#A0B0C0"><path fill="inherit" d="M0 1 L1 0 Z"/></g></svg>"##;
        let shapes = import_svg_many(svg).expect("explicit inheritance");
        assert_eq!(shapes[0].shape.fill, [1, 2, 3, 128]);
        assert_eq!(shapes[1].shape.fill, [160, 176, 192, 128]);

        let skipped = br##"<svg width="1" height="1"><defs><g fill="#FFFFFF"><path d="M0 0 L1 1"/></g></defs><g><path d="M0 0 L1 1"/></g></svg>"##;
        assert_eq!(
            import_svg_many(skipped)
                .expect("unknown subtree is skipped")
                .len(),
            1
        );
        let one =
            br##"<svg width="1" height="1"><g fill="#010203"><path d="M0 0 L1 1 Z"/></g></svg>"##;
        assert_eq!(
            import_svg(one)
                .expect("single grouped path compatibility")
                .shape
                .fill,
            [1, 2, 3, 255]
        );
        let default_miter = br##"<svg width="1" height="1" stroke-miterlimit="4"><g stroke-miterlimit="inherit"><path stroke-miterlimit="4.0" d="M0 0 L1 1"/></g></svg>"##;
        assert!(import_svg(default_miter).is_ok());
    }

    #[test]
    fn non_scaling_stroke_uses_host_viewport_units() {
        let svg = br##"<svg width="200" height="100" viewBox="0 0 10 10"><g transform="scale(4 1)"><path vector-effect="non-scaling-stroke" transform="scale(2)" fill="none" stroke="#000000" stroke-width="2" stroke-dasharray="1 2" stroke-dashoffset="0.5" d="M0 0 L1 1"/><path transform="scale(2)" fill="none" stroke="#000000" stroke-width="2" stroke-dasharray="1 2" stroke-dashoffset="0.5" d="M0 0 L1 1"/></g></svg>"##;
        let shapes = import_svg_many(svg).expect("non-scaling and ordinary strokes");
        assert_eq!(shapes.len(), 2);
        let fixed = shapes[0].shape.stroke.expect("non-scaling stroke");
        assert!((fixed.width - 0.02).abs() < 1.0e-6, "{}", fixed.width);
        assert_eq!(fixed.dash.lengths(), &[0.01, 0.02]);
        assert!((fixed.dash.offset - 0.005).abs() < 1.0e-6);
        let ordinary = shapes[1].shape.stroke.expect("ordinary stroke");
        assert!((ordinary.width - 3.2).abs() < 1.0e-6, "{}", ordinary.width);
        assert_eq!(ordinary.dash.lengths(), &[1.6, 3.2]);
        assert!((ordinary.dash.offset - 0.8).abs() < 1.0e-6);
        assert!(fixed.non_scaling_stroke);
        assert!(!ordinary.non_scaling_stroke);
        let exported = export_svg(&shapes[0].shape).expect("export");
        assert!(exported.contains(" vector-effect=\"non-scaling-stroke\""));
        assert!(!export_svg(&shapes[1].shape)
            .expect("ordinary export")
            .contains("vector-effect"));
        let reparsed = import_svg(exported.as_bytes()).expect("reimport");
        assert!(reparsed.shape.stroke.expect("stroke").non_scaling_stroke);
        assert_eq!(
            export_svg(&reparsed.shape).expect("canonical re-export"),
            exported
        );
    }

    #[test]
    fn non_scaling_stroke_scope_values_and_shear_are_pinned() {
        let svg = br##"<svg width="100" height="100"><g transform="matrix(1 0 1 1 0 0)"><path vector-effect="non-scaling-stroke" fill="none" stroke="#000000" stroke-width="2" d="M0 0 L1 1"/></g></svg>"##;
        let shape = import_svg(svg).expect("shear host units");
        assert!((shape.shape.stroke.expect("stroke").width - 0.02).abs() < 1.0e-6);

        for value in ["none", "", "inherit"] {
            let source = format!(
                r##"<svg width="100" height="100"><path vector-effect="{value}" transform="scale(2)" fill="none" stroke="#000000" stroke-width="2" d="M0 0 L1 1"/></svg>"##
            );
            let shape = import_svg(source.as_bytes()).expect("ordinary vector-effect");
            assert!((shape.shape.stroke.expect("stroke").width - 0.04).abs() < 1.0e-6);
        }

        for (source, needle) in [
            (
                r#"<svg width="1" height="1" vector-effect="non-scaling-stroke"><path d="M0 0"/></svg>"#,
                "root vector-effect",
            ),
            (
                r#"<svg width="1" height="1"><g vector-effect="non-scaling-stroke"><path d="M0 0"/></g></svg>"#,
                "group vector-effect",
            ),
            (
                r#"<svg width="1" height="1"><path vector-effect="non-scaling-size" d="M0 0"/></svg>"#,
                "path vector-effect",
            ),
            (
                r#"<svg width="1" height="1"><path visibility="hidden" vector-effect="non-scaling-size" d="M0 0"/><path d="M0 0 L1 1"/></svg>"#,
                "path vector-effect",
            ),
        ] {
            match import_svg_many(source.as_bytes()) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains(needle), "{what} lacks {needle}")
                }
                other => panic!("invalid vector-effect was accepted: {other:?}"),
            }
        }
    }

    #[test]
    fn inline_style_overrides_presentation_and_inherits() {
        let svg = br##"<svg width="100" height="100" style="fill:#112233; fill-opacity:0.5; fill-rule:evenodd; stroke:#445566; stroke-opacity:0.25; stroke-width:2" fill="#000000" stroke="#000000"><g style="fill:none; stroke-linecap:square" fill="#ff0000"><path style="fill:#aabbcc; stroke-linejoin:miter; stroke-miterlimit:6; stroke-dasharray:2 3; stroke-dashoffset:1; vector-effect:non-scaling-stroke; visibility:visible" fill="#000000" stroke-dasharray="9 9" transform="scale(2)" d="M0 0 L1 1 L0 1 Z"/><path d="M1 0 L1 1"/></g><path d="M0 0 L0 1"/><path style="display:none" d="M0 0 L1 0"/><path style="visibility:hidden" d="M1 0 L1 1"/><path style="display:none!important" d="M0 1 L1 0"/></svg>"##;
        let shapes = import_svg_many(svg).expect("inline styles");
        assert_eq!(shapes.len(), 3);
        let styled = &shapes[0].shape;
        assert_eq!(styled.fill, [170, 187, 204, 128]);
        assert_eq!(styled.fill_rule, crate::svg::FillRule::EvenOdd);
        let stroke = styled.stroke.expect("styled stroke");
        assert_eq!(stroke.color, [68, 85, 102, 64]);
        assert!((stroke.width - 0.02).abs() < 1.0e-6);
        assert_eq!(stroke.cap, crate::vector::StrokeCap::Square);
        assert_eq!(stroke.join, crate::vector::StrokeJoin::Miter);
        assert_eq!(stroke.miter_limit, 6.0);
        assert_eq!(stroke.dash.lengths(), &[0.02, 0.03]);
        assert!((stroke.dash.offset - 0.01).abs() < 1.0e-6);
        assert!(stroke.non_scaling_stroke);

        let group_inherited = &shapes[1].shape;
        assert_eq!(group_inherited.fill, [0, 0, 0, 0]);
        assert_eq!(group_inherited.fill_rule, crate::svg::FillRule::EvenOdd);
        let group_stroke = group_inherited.stroke.expect("group stroke");
        assert_eq!(group_stroke.color, [68, 85, 102, 64]);
        assert_eq!(group_stroke.cap, crate::vector::StrokeCap::Square);

        let inherited = &shapes[2].shape;
        assert_eq!(inherited.fill, [17, 34, 51, 128]);
        assert_eq!(inherited.fill_rule, crate::svg::FillRule::EvenOdd);
        let inherited_stroke = inherited.stroke.expect("inherited stroke");
        assert_eq!(inherited_stroke.color, [68, 85, 102, 64]);
        assert!((inherited_stroke.width - 0.02).abs() < 1.0e-6);
        assert!(!inherited_stroke.non_scaling_stroke);

        let exported = export_svg(styled).expect("canonical export");
        assert!(!exported.contains("style="));
        assert!(exported.contains("fill=\"#AABBCC\""));
        assert!(exported.contains(" vector-effect=\"non-scaling-stroke\""));
    }

    #[test]
    fn inline_style_last_wins_important_case_and_invalid_values() {
        let svg = br##"<svg width="100" height="100"><path style="fill:#111111; FILL:#222222!ImPoRtAnT; FILL-OPACITY:0.25; stroke:#000000" d="M0 0 L1 1"/><path style="" d="M0 0 L0 1"/><path style="fill:#333333 !ImPoRtAnT" d="M1 0 L1 1"/><path style=";;;" d="M0 1 L1 0"/><path style="fill:#111111!important; FILL:#222222" d="M0 0 L1 1"/></svg>"##;
        let shapes = import_svg_many(svg).expect("last-wins and empty styles");
        assert_eq!(shapes.len(), 5);
        assert_eq!(shapes[0].shape.fill, [34, 34, 34, 64]);
        assert_eq!(shapes[1].shape.fill, [0, 0, 0, 255]);
        assert_eq!(shapes[2].shape.fill, [51, 51, 51, 255]);
        assert_eq!(shapes[3].shape.fill, [0, 0, 0, 255]);
        assert_eq!(shapes[4].shape.fill, [34, 34, 34, 255]);

        for (source, needle) in [
            (
                r#"<svg width="1" height="1" style="vector-effect:non-scaling-stroke"><path d="M0 0"/></svg>"#,
                "root vector-effect",
            ),
            (
                r#"<svg width="1" height="1"><g style="vector-effect:non-scaling-stroke"><path d="M0 0"/></g></svg>"#,
                "group vector-effect",
            ),
            (
                r#"<svg width="1" height="1"><path style="opacity:0.5" d="M0 0"/></svg>"#,
                "path style opacity",
            ),
            (
                r#"<svg width="1" height="1"><path style="transform:scale(2)" d="M0 0"/></svg>"#,
                "path style transform",
            ),
            (
                r#"<svg width="1" height="1"><path style="fill" d="M0 0"/></svg>"#,
                "path style declaration",
            ),
            (
                r#"<svg width="1" height="1"><path style=":red" d="M0 0"/></svg>"#,
                "path style declaration",
            ),
            (
                r#"<svg width="1" height="1"><path style="fill:" d="M0 0"/></svg>"#,
                "path style declaration",
            ),
            (
                r#"<svg width="1" height="1"><path style="fill:var(--x)" d="M0 0"/></svg>"#,
                "fill",
            ),
            (
                r#"<svg width="1" height="1"><path style="visibility:hidden; opacity:0.5" d="M0 0"/><path d="M0 0 L1 1"/></svg>"#,
                "path style opacity",
            ),
        ] {
            match import_svg_many(source.as_bytes()) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains(needle), "{what} lacks {needle}")
                }
                other => panic!("invalid inline style was accepted: {other:?}"),
            }
        }
    }

    #[test]
    fn root_group_and_path_presentation_effects_are_typed_refusals() {
        let cases: &[(&[u8], &str)] = &[
            (
                br#"<svg width="1" height="1" style="opacity:0.5"><path d="M0 0"/></svg>"#,
                "root style opacity",
            ),
            (
                br#"<svg width="1" height="1" opacity="0.5"><path d="M0 0"/></svg>"#,
                "root opacity",
            ),
            (
                br#"<svg width="1" height="1"><g style="opacity:0.5"><path d="M0 0"/></g></svg>"#,
                "group style opacity",
            ),
            (
                br#"<svg width="1" height="1"><g opacity="0.5"><path d="M0 0"/></g></svg>"#,
                "group opacity",
            ),
            (
                br#"<svg width="1" height="1"><g clip-path="url(#c)"><path d="M0 0"/></g></svg>"#,
                "group clip-path",
            ),
            (
                br#"<svg width="1" height="1"><path opacity="0.5" d="M0 0"/></svg>"#,
                "path opacity",
            ),
            (
                br#"<svg width="1" height="1"><path style="opacity:0.5" d="M0 0"/></svg>"#,
                "path style opacity",
            ),
            (
                br#"<svg width="1" height="1"><path clip-path="url(#c)" d="M0 0"/></svg>"#,
                "path clip-path",
            ),
            (
                br#"<svg width="1" height="1"><path mask="url(#m)" d="M0 0"/></svg>"#,
                "path mask",
            ),
            (
                br#"<svg width="1" height="1"><path filter="url(#f)" d="M0 0"/></svg>"#,
                "path filter",
            ),
            (
                br#"<svg width="1" height="1"><path marker-end="url(#a)" d="M0 0"/></svg>"#,
                "path marker-end",
            ),
            (
                br#"<svg width="1" height="1"><path vector-effect="non-scaling-size" d="M0 0"/></svg>"#,
                "path vector-effect",
            ),
            (
                br#"<svg width="1" height="1" clip-path="url(#c)"><path d="M0 0"/></svg>"#,
                "root clip-path",
            ),
            (
                br#"<svg width="1" height="1" mask="url(#m)"><path d="M0 0"/></svg>"#,
                "root mask",
            ),
            (
                br#"<svg width="1" height="1" filter="url(#f)"><path d="M0 0"/></svg>"#,
                "root filter",
            ),
            (
                br#"<svg width="1" height="1" marker-end="url(#a)"><path d="M0 0"/></svg>"#,
                "root marker-end",
            ),
            (
                br#"<svg width="1" height="1" vector-effect="non-scaling-stroke"><path d="M0 0"/></svg>"#,
                "root vector-effect",
            ),
            (
                br#"<svg width="1" height="1" paint-order="stroke"><path d="M0 0"/></svg>"#,
                "root paint-order",
            ),
            (
                br#"<svg width="1" height="1"><path paint-order="stroke" d="M0 0"/></svg>"#,
                "path paint-order",
            ),
        ];
        for (svg, needle) in cases {
            match import_svg(svg) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains(needle), "{what} lacks {needle}")
                }
                _ => panic!("accepted or mistyped refusal for {needle}"),
            }
        }
        // An explicit nonzero root rule is the implemented default, not an
        // unsupported semantic change.
        let svg = br#"<svg width="1" height="1" fill-rule="nonzero"><path d="M0 0 L1 1 Z"/></svg>"#;
        assert!(import_svg(svg).is_ok());
    }

    #[test]
    fn display_none_prunes_shapes_and_groups_before_geometry() {
        let svg = br##"<svg width="1" height="1" display="block"><path display="inherit" fill="#010203" d="M0 0 L1 0 L1 1 Z"/><path display="none" d="not a path"/><rect display="none" width="1" height="1"/><circle visibility="hidden" r="1"/><g display="none"><path d="not a path"/></g><g display="block"><path display="inline" fill="#040506" d="M0 1 L1 0"/><rect display="inline" fill="#070809" width="1" height="1"/></g></svg>"##;
        let shapes = import_svg_many(svg).expect("display filtering");
        assert_eq!(shapes.len(), 3);
        assert_eq!(shapes[0].shape.fill, [1, 2, 3, 255]);
        assert_eq!(shapes[1].shape.fill, [4, 5, 6, 255]);
        assert_eq!(shapes[2].shape.fill, [7, 8, 9, 255]);

        let all_hidden =
            br#"<svg width="1" height="1" display="none"><path d="not a path"/></svg>"#;
        match import_svg_many(all_hidden) {
            Err(crate::svg::SvgError::Unsupported { what }) => {
                assert!(what.contains("no supported vector geometry"), "{what}")
            }
            other => panic!("all-hidden document was not refused: {other:?}"),
        }

        let hidden_effect = br#"<svg width="1" height="1"><path display="none" opacity="0.5" d="not a path"/></svg>"#;
        match import_svg_many(hidden_effect) {
            Err(crate::svg::SvgError::Unsupported { what }) => {
                assert!(what.contains("path opacity"), "{what}")
            }
            other => panic!("hidden element bypassed effect validation: {other:?}"),
        }
    }

    #[test]
    fn visibility_is_inherited_and_children_can_override() {
        let svg = br##"<svg width="1" height="1" visibility="hidden"><path visibility="visible" fill="#010203" d="M0 0 L1 0"/><g visibility="hidden"><path fill="#020304" d="M0 0 L1 0"/><path visibility="visible" fill="#030405" d="M0 1 L1 0"/><g visibility="collapse"><path visibility="inherit" d="not a path"/></g></g><path visibility="inherit" d="not a path"/><g visibility="visible"><path visibility="inherit" fill="#050607" d="M0 0 L1 1"/><path visibility="" fill="#060708" d="M0 1 L1 1"/></g></svg>"##;
        let shapes = import_svg_many(svg).expect("visibility filtering");
        assert_eq!(shapes.len(), 4);
        assert_eq!(shapes[0].shape.fill, [1, 2, 3, 255]);
        assert_eq!(shapes[1].shape.fill, [3, 4, 5, 255]);
        assert_eq!(shapes[2].shape.fill, [5, 6, 7, 255]);
        assert_eq!(shapes[3].shape.fill, [6, 7, 8, 255]);

        for svg in [
            br#"<svg width="1" height="1" visibility="hidden"><path d="M0 0"/></svg>"#.as_slice(),
            br#"<svg width="1" height="1"><g visibility="collapse"><path d="M0 0"/></g></svg>"#
                .as_slice(),
            br#"<svg width="1" height="1"><path visibility="hidden" d="M0 0"/></svg>"#.as_slice(),
        ] {
            match import_svg_many(svg) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains("no supported vector geometry"), "{what}")
                }
                other => panic!("all-hidden document was not refused: {other:?}"),
            }
        }

        let invalid = br#"<svg width="1" height="1"><path visibility="bogus" d="M0 0"/></svg>"#;
        match import_svg_many(invalid) {
            Err(crate::svg::SvgError::Unsupported { what }) => {
                assert!(what.contains("path visibility"), "{what}")
            }
            other => panic!("invalid visibility was not refused: {other:?}"),
        }
    }

    #[test]
    fn display_pruning_still_validates_descendants() {
        let visible = r##"<path fill="#010203" d="M0 0 L1 1"/>"##;
        for (document, needle) in [
            (
                format!(
                    r#"<svg width="1" height="1"><g display="none"><path opacity="0.5" d="not a path"/></g>{visible}</svg>"#
                ),
                "path opacity",
            ),
            (
                format!(
                    r#"<svg width="1" height="1" display="none"><path clip-path="url(#c)" d="not a path"/>{visible}</svg>"#
                ),
                "path clip-path",
            ),
            (
                format!(
                    r#"<svg width="1" height="1"><g display="none"><g opacity="0.5"><path d="not a path"/></g></g>{visible}</svg>"#
                ),
                "group opacity",
            ),
            (
                format!(
                    r#"<svg width="1" height="1"><g display="none"><path visibility="bogus" d="not a path"/></g>{visible}</svg>"#
                ),
                "path visibility",
            ),
        ] {
            match import_svg_many(document.as_bytes()) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains(needle), "{what} lacks {needle}")
                }
                other => panic!("pruned descendant bypassed {needle}: {other:?}"),
            }
        }
    }

    #[test]
    fn hidden_leaves_validate_transform_and_paint_without_changing_zero_geometry() {
        let visible = r##"<path fill="#010203" d="M0 0 L1 1"/>"##;
        for document in [
            format!(
                r#"<svg width="1" height="1"><path display="none" transform="bogus" d="not a path"/>{visible}</svg>"#
            ),
            format!(
                r#"<svg width="1" height="1"><path visibility="hidden" transform="bogus" d="not a path"/>{visible}</svg>"#
            ),
            format!(
                r#"<svg width="1" height="1"><rect display="none" transform="bogus" width="1" height="1"/>{visible}</svg>"#
            ),
            format!(
                r#"<svg width="1" height="1"><g display="none" transform="bogus"><path d="not a path"/></g>{visible}</svg>"#
            ),
        ] {
            assert!(
                matches!(
                    import_svg_many(document.as_bytes()),
                    Err(crate::svg::SvgError::Parse { .. })
                ),
                "hidden transform was not validated: {document}"
            );
        }
        for document in [
            format!(
                r##"<svg width="1" height="1"><path display="none" fill="#GG0000" d="not a path"/>{visible}</svg>"##
            ),
            format!(
                r##"<svg width="1" height="1"><rect visibility="hidden" fill="#GG0000" width="1" height="1"/>{visible}</svg>"##
            ),
        ] {
            match import_svg_many(document.as_bytes()) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains("fill"), "{what}")
                }
                other => panic!("hidden paint was not validated: {other:?}"),
            }
        }

        let zero_geometry = br##"<svg width="1" height="1"><rect width="0" height="1" fill="#GG0000"/><path fill="#010203" d="M0 0 L1 1"/></svg>"##;
        assert_eq!(
            import_svg_many(zero_geometry)
                .expect("visible zero-geometry paint stays unparsed")
                .len(),
            1
        );
    }

    #[test]
    fn hidden_geometry_does_not_consume_shape_or_anchor_budgets() {
        let mut svg = String::from("<svg width=\"1\" height=\"1\">");
        for _ in 0..crate::vector::MAX_VECTOR_SHAPES {
            svg.push_str("<path display=\"none\" d=\"M0 0\"/>");
        }
        svg.push_str("<path d=\"M0 0 L1 1\"/></svg>");
        assert_eq!(
            import_svg_many(svg.as_bytes())
                .expect("hidden paths do not consume the shape budget")
                .len(),
            1
        );

        let mut flood = String::from("M0 0");
        for _ in 0..=crate::vector::MAX_VECTOR_ANCHORS {
            flood.push_str(" L0 0");
        }
        let svg = format!(
            "<svg width=\"1\" height=\"1\"><path visibility=\"hidden\" d=\"{flood}\"/><path d=\"M0 0 L1 1\"/></svg>"
        );
        assert_eq!(
            import_svg_many(svg.as_bytes())
                .expect("hidden path data is neither parsed nor charged")
                .len(),
            1
        );
    }

    #[test]
    fn path_effects_are_refused_before_path_data_is_parsed() {
        let svg = br#"<svg width="1" height="1"><path opacity="0.5" d="not a path"/></svg>"#;
        match import_svg(svg) {
            Err(crate::svg::SvgError::Unsupported { what }) => {
                assert!(what.contains("path opacity"), "{what}")
            }
            _ => panic!("geometry parse ran before the effect refusal"),
        }
    }

    #[test]
    fn self_closing_root_is_refused_without_path_content() {
        assert!(import_svg(br#"<svg width="1" height="1"/>"#).is_err());
        assert!(import_svg(br#"<svg width="1" height="1"/><path d="M0 0"/>"#).is_err());
    }

    #[test]
    fn unsupported_documents_and_anchor_floods_are_typed_refusals() {
        let cases: &[&[u8]] = &[
            br#"<svg width="1" height="1"><path d="M0 0"/><path d="M1 1"/></svg>"#,
            br#"<svg width="1" height="1"><path d="M0 0 L1 1 Z" fill-rule="winding"/></svg>"#,
            "<svg width=\"1\" height=\"1\"><path d=\"M0 0\" fill=\"#øøø\"/></svg>".as_bytes(),
        ];
        for svg in cases {
            assert!(
                matches!(
                    import_svg(svg),
                    Err(crate::svg::SvgError::Unsupported { .. })
                ),
                "accepted or mistyped unsupported {svg:?}"
            );
        }

        let mut d = String::from("M0 0");
        for index in 1..=crate::vector::MAX_VECTOR_ANCHORS {
            d.push_str(&format!(" L{index} 1"));
        }
        let svg = format!("<svg width=\"1\" height=\"1\"><path d=\"{d}\"/></svg>");
        assert!(matches!(
            import_svg(svg.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "anchors",
                limit: crate::vector::MAX_VECTOR_ANCHORS,
            })
        ));
    }

    #[test]
    fn compound_export_emits_one_path_with_every_contour() {
        let shape = VectorShape {
            closed: true,
            fill: [255, 255, 255, 255],
            anchors: vec![
                Anchor::corner([0.0, 0.0]),
                Anchor::corner([0.0, 1.0]),
                Anchor::corner([1.0, 1.0]),
                Anchor::corner([1.0, 0.0]),
            ],
            subpaths: vec![crate::vector::VectorSubpath {
                closed: true,
                anchors: vec![
                    Anchor::corner([0.25, 0.25]),
                    Anchor::corner([0.75, 0.25]),
                    Anchor::corner([0.75, 0.75]),
                    Anchor::corner([0.25, 0.75]),
                ],
            }]
            .into(),
            ..VectorShape::empty()
        };
        let svg = export_svg(&shape).expect("compound export");
        assert_eq!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\" viewBox=\"0 0 1 1\">\n<path d=\"M 0 0 L 0 1 L 1 1 L 1 0 L 0 0 Z M 0.25 0.25 L 0.75 0.25 L 0.75 0.75 L 0.25 0.75 L 0.25 0.25 Z\" fill-rule=\"nonzero\" fill=\"#FFFFFF\" stroke=\"none\"/>\n</svg>\n"
        );
    }

    #[test]
    fn compound_import_combines_contours_and_roundtrips_bytes() {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\" viewBox=\"0 0 1 1\">\n<path d=\"M 0 0 L 0 1 L 1 1 L 1 0 L 0 0 Z M 0.25 0.25 L 0.75 0.25 L 0.75 0.75 L 0.25 0.75 L 0.25 0.25 Z\" fill-rule=\"nonzero\" fill=\"#FFFFFF\" stroke=\"none\"/>\n</svg>\n";
        let params = import_svg(svg.as_bytes()).expect("compound import");
        assert_eq!(params.shape.anchors.len(), 4);
        assert!(params.shape.closed);
        assert_eq!(params.shape.subpaths.len(), 1);
        assert_eq!(params.shape.subpaths[0].anchors.len(), 4);
        assert!(params.shape.subpaths[0].closed);
        assert_eq!(export_svg(&params.shape).expect("compound re-export"), svg);
    }

    #[test]
    fn compound_primary_empty_export_paints_secondary_geometry() {
        let shape = VectorShape {
            fill: [255, 255, 255, 255],
            subpaths: vec![crate::vector::VectorSubpath {
                closed: true,
                anchors: vec![
                    Anchor::corner([0.25, 0.25]),
                    Anchor::corner([0.75, 0.25]),
                    Anchor::corner([0.75, 0.75]),
                ],
            }]
            .into(),
            ..VectorShape::empty()
        };
        let svg = export_svg(&shape).expect("secondary-only export");
        assert!(svg.contains("<path d=\"M 0.25 0.25"), "{svg}");
        assert!(svg.contains("fill=\"#FFFFFF\""), "{svg}");
        assert!(!svg.contains("fill=\"none\""), "{svg}");
    }

    #[test]
    fn compound_export_validates_every_contour() {
        let shape = VectorShape {
            subpaths: vec![crate::vector::VectorSubpath {
                closed: false,
                anchors: vec![Anchor::corner([f32::NAN, 0.5])],
            }]
            .into(),
            ..VectorShape::empty()
        };
        assert_eq!(
            export_svg(&shape),
            Err(VectorSvgError::NonFinite { anchor: 0 })
        );
        let too_many = VectorShape {
            anchors: vec![Anchor::corner([0.5, 0.5]); MAX_VECTOR_ANCHORS],
            subpaths: vec![crate::vector::VectorSubpath {
                closed: false,
                anchors: vec![Anchor::corner([0.25, 0.25])],
            }]
            .into(),
            ..VectorShape::empty()
        };
        assert_eq!(
            export_svg(&too_many),
            Err(VectorSvgError::TooComplex {
                what: "anchors",
                limit: MAX_VECTOR_ANCHORS,
            })
        );
    }

    #[test]
    fn miter_limit_export_roundtrips_and_omits_default() {
        let shape = |miter_limit| VectorShape {
            closed: false,
            stroke: Some(crate::vector::Stroke {
                width: 0.125,
                color: [0, 0, 0, 255],
                cap: crate::vector::StrokeCap::Butt,
                join: crate::vector::StrokeJoin::Miter,
                dash: crate::vector::StrokeDash::solid(),
                miter_limit,
                non_scaling_stroke: false,
            }),
            anchors: vec![
                crate::vector::Anchor::corner([0.25, 0.5]),
                crate::vector::Anchor::corner([0.75, 0.5]),
            ],
            ..VectorShape::empty()
        };
        let custom = export_svg(&shape(6.0)).expect("custom export");
        assert!(custom.contains("stroke-miterlimit=\"6\""), "{custom}");
        let imported = import_svg(custom.as_bytes()).expect("custom import");
        assert_eq!(imported.shape.stroke.expect("stroke").miter_limit, 6.0);
        assert_eq!(export_svg(&imported.shape).expect("re-export"), custom);
        let default = export_svg(&shape(4.0)).expect("default export");
        assert!(!default.contains("stroke-miterlimit"), "{default}");
        for join in [
            crate::vector::StrokeJoin::Round,
            crate::vector::StrokeJoin::Bevel,
        ] {
            let mut custom_shape = shape(6.0);
            custom_shape.stroke.as_mut().expect("stroke").join = join;
            let custom = export_svg(&custom_shape).expect("non-Miter export");
            assert!(custom.contains("stroke-miterlimit=\"6\""), "{custom}");
            let imported = import_svg(custom.as_bytes()).expect("non-Miter import");
            let stroke = imported.shape.stroke.expect("stroke");
            assert_eq!(stroke.join, join);
            assert_eq!(stroke.miter_limit, 6.0);
            assert_eq!(
                export_svg(&imported.shape).expect("non-Miter re-export"),
                custom
            );
        }
    }

    #[test]
    fn invalid_miter_limit_is_typed_in_import_and_export() {
        for raw in ["0", "0.5", "-1", "NaN", "inf", "junk"] {
            let svg = format!(
                r##"<svg width="1" height="1"><path stroke="#000000" stroke-miterlimit="{raw}" d="M0 0 L1 0 L1 1"/></svg>"##
            );
            let error = import_svg(svg.as_bytes()).expect_err("invalid import must refuse");
            assert!(
                matches!(error, crate::svg::SvgError::Unsupported { ref what } if what.contains("stroke-miterlimit")),
                "{raw}: {error:?}"
            );
        }
        for invalid in [f32::NAN, 0.5, f32::INFINITY] {
            let shape = VectorShape {
                closed: false,
                stroke: Some(crate::vector::Stroke {
                    width: 0.125,
                    color: [0, 0, 0, 255],
                    cap: crate::vector::StrokeCap::Butt,
                    join: crate::vector::StrokeJoin::Miter,
                    dash: crate::vector::StrokeDash::solid(),
                    miter_limit: invalid,
                    non_scaling_stroke: false,
                }),
                anchors: vec![
                    crate::vector::Anchor::corner([0.25, 0.5]),
                    crate::vector::Anchor::corner([0.75, 0.5]),
                ],
                ..VectorShape::empty()
            };
            assert_eq!(export_svg(&shape), Err(VectorSvgError::InvalidMiterLimit));
        }
    }

    #[test]
    fn invalid_ancestor_miter_limit_cannot_be_masked_by_a_path_override() {
        let cases: &[(&[u8], &str)] = &[
            (
                br##"<svg width="1" height="1" stroke="#000000" stroke-miterlimit="0"><path stroke-miterlimit="6" d="M0 0 L1 0 L1 1"/></svg>"##,
                "root stroke-miterlimit",
            ),
            (
                br##"<svg width="1" height="1" stroke="#000000"><g stroke-miterlimit="0.5"><path stroke-miterlimit="6" d="M0 0 L1 0 L1 1"/></g></svg>"##,
                "group stroke-miterlimit",
            ),
            (
                br##"<svg width="1" height="1" stroke="#000000"><g stroke-miterlimit="NaN"><path stroke-miterlimit="6" d="M0 0 L1 0 L1 1"/></g></svg>"##,
                "group stroke-miterlimit",
            ),
        ];
        for (svg, needle) in cases {
            match import_svg(svg) {
                Err(crate::svg::SvgError::Unsupported { what }) => {
                    assert!(what.contains(needle), "{what} lacks {needle}")
                }
                result => panic!("masked invalid ancestor was accepted for {needle}: {result:?}"),
            }
        }
    }

    #[test]
    fn miter_limit_inherits_overrides_and_isolates_siblings() {
        let svg = br##"<svg width="1" height="1" stroke="#000000" stroke-linejoin="miter" stroke-miterlimit="6"><g stroke-miterlimit="5"><path d="M0 0 L1 0 L1 1"/><path stroke-miterlimit="6" d="M0 1 L1 1 L1 0"/></g><g stroke-miterlimit=""><path stroke-miterlimit="inherit" d="M0 0 L0 1 L1 1"/></g><path d="M0 0 L1 1 L1 0"/></svg>"##;
        let shapes = import_svg_many(svg).expect("miter-limit inheritance");
        assert_eq!(shapes.len(), 4);
        let limits: Vec<f32> = shapes
            .iter()
            .map(|params| params.shape.stroke.expect("stroke").miter_limit)
            .collect();
        assert_eq!(limits, [5.0, 6.0, 6.0, 6.0]);
    }

    #[test]
    fn compound_builder_charges_aggregate_anchors() {
        let mut d = String::from("M0 0");
        for index in 1..40_000 {
            d.push_str(&format!(" L{index} 0"));
        }
        d.push_str(" M0 1");
        for index in 1..40_000 {
            d.push_str(&format!(" L{index} 1"));
        }
        let svg = format!("<svg width=\"1\" height=\"1\"><path d=\"{d}\"/></svg>");
        assert!(matches!(
            import_svg_many(svg.as_bytes()),
            Err(crate::svg::SvgError::TooComplex {
                what: "anchors",
                limit: MAX_VECTOR_ANCHORS,
            })
        ));
    }

    fn import_functional_fill(paint: &str) -> Result<VectorShape, crate::svg::SvgError> {
        let svg = format!(
            "<svg width=\"1\" height=\"1\"><path fill=\"{paint}\" d=\"M0 0 L1 0 L1 1 Z\"/></svg>"
        );
        import_svg(svg.as_bytes()).map(|params| params.shape)
    }

    #[test]
    fn functional_rgb_accepts_css2_forms_and_clips_gamut() {
        for (paint, expected) in [
            ("rgb(255,0,128)", [255, 0, 128]),
            (" RgB( +255 , -10 , 300 ) ", [255, 0, 255]),
            ("rgb(0%,50%,100%)", [0, 128, 255]),
            ("rgb(-10%,110%,25%)", [0, 255, 64]),
            ("rgb(.5%,1.5%,2.5%)", [1, 4, 6]),
            ("rgb(000,001,002)", [0, 1, 2]),
            ("#abc", [170, 187, 204]),
            ("#A1B2C3", [161, 178, 195]),
        ] {
            let shape = import_functional_fill(paint).expect("accepted CSS2 paint");
            assert_eq!(
                shape.fill,
                [expected[0], expected[1], expected[2], 255],
                "{paint}"
            );
        }

        let huge = "9".repeat(400);
        for (paint, expected) in [
            (format!("rgb({huge},0,0)"), [255, 0, 0]),
            (format!("rgb(-{huge},0,0)"), [0, 0, 0]),
            (format!("rgb({huge}%,0%,0%)"), [255, 0, 0]),
            (format!("rgb(-{huge}%,0%,0%)"), [0, 0, 0]),
        ] {
            let shape = import_functional_fill(&paint).expect("overflowing CSS2 paint clips");
            assert_eq!(
                shape.fill,
                [expected[0], expected[1], expected[2], 255],
                "{paint}"
            );
        }
    }

    #[test]
    fn functional_rgb_inherits_composes_opacity_and_exports_hex() {
        let svg = br##"<svg width="1" height="1" style="fill:rgb(1,2,3); stroke:rgb(10%,20%,30%)" stroke-opacity="0.5" stroke-width="1"><g style="fill:rgb(4,5,6)"><path style="fill:rgb(7, 8, 9); fill-opacity:0.25; stroke: RGB(300, -10, 128)" d="M0 0 L1 0 L1 1 Z"/><path d="M0 0 L0 1 L1 1 Z"/></g></svg>"##;
        let shapes = import_svg_many(svg).expect("functional RGB inheritance");
        assert_eq!(shapes.len(), 2);
        let styled = &shapes[0].shape;
        assert_eq!(styled.fill, [7, 8, 9, 64]);
        assert_eq!(
            styled.stroke.expect("styled stroke").color,
            [255, 0, 128, 128]
        );
        let inherited = &shapes[1].shape;
        assert_eq!(inherited.fill, [4, 5, 6, 255]);
        assert_eq!(
            inherited.stroke.expect("inherited stroke").color,
            [26, 51, 77, 128]
        );

        let exported = export_svg(styled).expect("canonical export");
        assert!(exported.contains("fill=\"#070809\""), "{exported}");
        assert!(exported.contains("stroke=\"#FF0080\""), "{exported}");
        assert!(!exported.contains("rgb("), "{exported}");
        let imported = import_svg(exported.as_bytes()).expect("canonical import");
        assert_eq!(
            export_svg(&imported.shape).expect("canonical re-export"),
            exported
        );
    }

    #[test]
    fn rgba_accepts_css2_forms_and_composes_opacity() {
        for (paint, expected) in [
            ("rgba(255,0,128,0.5)", [255, 0, 128, 128]),
            (" RGBA( +255 , -10 , 300 , 1 ) ", [255, 0, 255, 255]),
            ("rgba(0%,50%,100%,25%)", [0, 128, 255, 64]),
            ("rgba(-10%,110%,25%,125%)", [0, 255, 64, 255]),
            ("rgba(.5%,1.5%,2.5%,.5)", [1, 4, 6, 128]),
            ("rgba(000,001,002,0.0)", [0, 1, 2, 0]),
        ] {
            let shape = import_functional_fill(paint).expect("accepted CSS2 rgba paint");
            assert_eq!(shape.fill, expected, "{paint}");
        }

        let svg = br##"<svg width="1" height="1" style="fill:rgba(1,2,3,0.5); stroke:rgba(10%,20%,30%,50%)" stroke-opacity="0.5" stroke-width="1"><path style="fill:rgba(7,8,9,0.5); fill-opacity:0.5; stroke: RGBA(300, -10, 128, 0.5)" d="M0 0 L1 0 L1 1 Z"/></svg>"##;
        let params = import_svg(svg).expect("rgba fill and stroke");
        assert_eq!(params.shape.fill, [7, 8, 9, 64]);
        assert_eq!(
            params.shape.stroke.expect("rgba stroke").color,
            [255, 0, 128, 64]
        );
        let exported = export_svg(&params.shape).expect("canonical rgba export");
        assert!(exported.contains("fill=\"#070809\""), "{exported}");
        assert!(exported.contains("stroke=\"#FF0080\""), "{exported}");
        assert!(!exported.contains("rgba("), "{exported}");
        let imported = import_svg(exported.as_bytes()).expect("canonical rgba import");
        assert_eq!(
            export_svg(&imported.shape).expect("canonical rgba re-export"),
            exported
        );
    }

    #[test]
    fn rgba_rejects_malformed_alpha_and_component_forms() {
        for paint in [
            "rgba()",
            "rgba(1,2,3)",
            "rgba(1,2,3,4,5)",
            "rgba(1,,3,0.5)",
            "rgba(1,2,3,)",
            "rgba(1 2 3 / 0.5)",
            "rgba(1.0,2,3,0.5)",
            "rgba(1%,2,3%,0.5)",
            "rgba(1e2,0,0,0.5)",
            "rgba(NaN,0,0,0.5)",
            "rgba(1,2,3,NaN)",
            "rgba(1,2,3,1e-1)",
            "rgba(1,2,3,50.%)",
            "rgba(1,2,3,.%)",
            "rgba(+,2,3,0.5)",
            "rgba(-,2,3,0.5)",
            "rgba(1,2,3) junk",
            "rgba (1,2,3,0.5)",
            "rgba(1,2,3,0.5))",
            "rgba(1,2,3,0.5",
            &format!("rgba({},0,0,0.5)", "9".repeat(400)),
            &format!("rgba({}%,0%,0%,50%)", "9".repeat(400)),
            &format!("rgba(-{},0,0,0.5)", "9".repeat(400)),
            &format!("rgba(-{}%,0%,0%,50%)", "9".repeat(400)),
        ] {
            let error = import_functional_fill(paint).expect_err("invalid rgba must refuse");
            assert!(
                matches!(error, crate::svg::SvgError::Unsupported { ref what } if what.contains("fill paint")),
                "{paint}: {error:?}"
            );
        }
    }

    #[test]
    fn functional_hsl_matches_css_reference_colors() {
        for (paint, expected) in [
            ("hsl(0,100%,50%)", [255, 0, 0]),
            ("hsl(120,100%,50%)", [0, 255, 0]),
            ("hsl(120,100%,25%)", [0, 128, 0]),
            ("hsl(120,100%,75%)", [128, 255, 128]),
            ("hsl(180,100%,50%)", [0, 255, 255]),
            ("hsl(300,100%,50%)", [255, 0, 255]),
            ("hsl(480,100%,50%)", [0, 255, 0]),
            ("hsl(-120,100%,50%)", [0, 0, 255]),
        ] {
            let shape = import_functional_fill(paint).expect("accepted CSS HSL paint");
            assert_eq!(
                shape.fill,
                [expected[0], expected[1], expected[2], 255],
                "{paint}"
            );
        }
    }

    #[test]
    fn functional_hsl_handles_fractional_lightness_and_saturation() {
        let shape = import_functional_fill("hsl(0,50%,50%)").expect("fractional HSL");
        assert_eq!(shape.fill, [191, 64, 64, 255]);
    }

    #[test]
    fn functional_hsla_composes_alpha_and_opacity() {
        let svg = br##"<svg width="1" height="1" style="fill:hsla(120,100%,50%,0.5); fill-opacity:0.5; stroke:hsla(0,100%,50%,50%)" stroke-opacity="0.5" stroke-width="1"><path d="M0 0 L1 0 L1 1 Z"/></svg>"##;
        let params = import_svg(svg).expect("hsla fill and stroke");
        assert_eq!(params.shape.fill, [0, 255, 0, 64]);
        assert_eq!(
            params.shape.stroke.expect("hsla stroke").color,
            [255, 0, 0, 64]
        );
    }

    #[test]
    fn functional_hsl_clips_percentages_and_rejects_bad_syntax() {
        for (paint, expected) in [
            ("hsl(0,-20%,50%)", [128, 128, 128, 255]),
            ("hsl(0,100%,150%)", [255, 255, 255, 255]),
            ("hsl(0,100%,-10%)", [0, 0, 0, 255]),
        ] {
            let shape = import_functional_fill(paint).expect("clipped HSL");
            assert_eq!(shape.fill, expected, "{paint}");
        }
        for paint in [
            "hsl()",
            "hsl(0,100,50%)",
            "hsl(0deg,100%,50%)",
            "hsl(0 100% 50%)",
            "hsl(0 100% 50% / 0.5)",
            "hsl(NaN,100%,50%)",
            "hsl(inf,100%,50%)",
            "hsl(1e2,100%,50%)",
            "hsla(0,100%,50%,NaN)",
            "hsla(0,100%,50%,1e-1)",
        ] {
            let error = import_functional_fill(paint).expect_err("invalid HSL must refuse");
            assert!(
                matches!(error, crate::svg::SvgError::Unsupported { ref what } if what.contains("fill paint")),
                "{paint}: {error:?}"
            );
        }
    }

    #[test]
    fn functional_hsl_round_trips_through_editable_import_export() {
        let svg = br##"<svg width="1" height="1"><path fill="hsl(240,100%,50%)" stroke="hsl(0,100%,50%)" stroke-width="1" d="M0 0 L1 0 L1 1 Z"/></svg>"##;
        let params = import_svg(svg).expect("HSL import");
        let exported = export_svg(&params.shape).expect("canonical HSL export");
        assert!(exported.contains("fill=\"#0000FF\""), "{exported}");
        assert!(exported.contains("stroke=\"#FF0000\""), "{exported}");
        assert!(!exported.contains("hsl("), "{exported}");
        let imported = import_svg(exported.as_bytes()).expect("canonical HSL import");
        assert_eq!(
            export_svg(&imported.shape).expect("canonical HSL re-export"),
            exported
        );
    }

    #[test]
    fn functional_rgb_basic_shapes_use_the_same_paint_entry_point() {
        let svg = br##"<svg width="2" height="2"><rect width="2" height="2" fill="rgb(9,10,11)" stroke="rgb(12,13,14)" stroke-width="1"/></svg>"##;
        let params = import_svg(svg).expect("basic-shape functional RGB");
        assert_eq!(params.shape.fill, [9, 10, 11, 255]);
        assert_eq!(
            params.shape.stroke.expect("rect stroke").color,
            [12, 13, 14, 255]
        );
    }

    #[test]
    fn functional_rgb_rejects_malformed_and_other_color_functions() {
        for paint in [
            "rgb()",
            "rgb(1,2)",
            "rgb(1,2,3,4)",
            "rgb(1,,3)",
            "rgb(1,2,)",
            "rgb(,1,2,3)",
            "rgb(1 2 3)",
            "rgb(1 2 3 / 0.5)",
            "rgb(1.0,2,3)",
            "rgb(1%,2,3%)",
            "rgb(1e2,0,0)",
            "rgb(NaN,0,0)",
            "rgb(inf,0,0)",
            "rgb(1,2,3) junk",
            "rgb (1,2,3)",
            "rgb(1,2,3))",
            "rgb(1,2,3",
            "rgb(1%,2%,3.%)",
            "rgb(1%,2%,.%)",
            "rgb(+,2,3)",
            "rgb(-,2,3)",
            "rgb(１,2,3)",
            "red",
            "currentColor",
        ] {
            let error = import_functional_fill(paint).expect_err("invalid paint must refuse");
            assert!(
                matches!(error, crate::svg::SvgError::Unsupported { ref what } if what.contains("fill paint")),
                "{paint}: {error:?}"
            );
        }

        let hidden = br##"<svg width="1" height="1"><path display="none" fill="rgb(1,2)" d="not a path"/><path fill="#010203" d="M0 0 L1 1"/></svg>"##;
        match import_svg_many(hidden) {
            Err(crate::svg::SvgError::Unsupported { what }) => {
                assert!(what.contains("fill paint"), "{what}")
            }
            other => panic!("hidden malformed RGB paint was not validated: {other:?}"),
        }

        let stroke =
            br##"<svg width="1" height="1"><path stroke="rgb(1,2)" d="M0 0 L1 1"/></svg>"##;
        match import_svg(stroke) {
            Err(crate::svg::SvgError::Unsupported { what }) => {
                assert!(what.contains("stroke paint"), "{what}")
            }
            other => panic!("malformed RGB stroke was not refused: {other:?}"),
        }
    }

    #[test]
    fn raster_functional_rgb_coverage_stays_parser_independent() {
        let svg =
            br##"<svg width="2" height="2"><rect width="2" height="2" fill="rgb(1,2,3)"/></svg>"##;
        let raster = crate::svg::rasterize_svg_default(svg).expect("raster coverage");
        assert_eq!(raster.coverage(), &[255; 4]);
    }
}
