// SPDX-License-Identifier: GPL-3.0-or-later
//! Shapes from the command line's values: points, bulges, a new shape, a shape changed.

use super::*;
use chipload_core::math;
use chipload_job::STAR_RATIO;

/// "X,Y" in mm, each optionally with a unit (`1in,2in`).
pub(crate) fn point_arg(text: &str) -> Result<[f64; 2], String> {
    lengths::point(text)
}

pub(crate) fn points_arg(text: &str) -> Result<Vec<[f64; 2]>, String> {
    text.split_whitespace().map(point_arg).collect()
}

/// Bulges "B B ...", each a number or `t`: a tangent arc, worked out from the side before it
/// (docs/specs/polyline-tangent-arcs.md §4) once the points are known.
pub(crate) fn bulges_arg(text: &str) -> Result<Vec<Option<f64>>, String> {
    text.split_whitespace()
        .map(|b| {
            if b == "t" {
                return Ok(None);
            }
            b.parse::<f64>().map(Some).map_err(|_| {
                format!("expected a bulge as a number, or t for a tangent arc, got {b:?}")
            })
        })
        .collect()
}

/// The bulges with each `t` worked out (docs/specs/polyline-tangent-arcs.md §4).
pub(crate) fn tangent_bulges(
    points: &[[f64; 2]],
    closed: bool,
    given: &[Option<f64>],
) -> Result<Vec<f64>, String> {
    use chipload_pipeline::shapes::{TangentWhy, tangent_bulges};
    tangent_bulges(points, closed, given).map_err(|why| match why {
        TangentWhy::First => {
            "the first side can't be a tangent arc (t): it has no side before it".to_string()
        }
        TangentWhy::AfterTangent(i) => {
            format!("side {i} is a tangent arc (t) after one that is worked out later")
        }
        TangentWhy::Behind(i) => {
            format!("side {i}: its end lies straight behind, no tangent arc reaches it")
        }
        TangentWhy::Points => "a tangent arc (t) needs a point at each end of its side".into(),
    })
}

/// Lengths "R R ...", each as any length option takes it (units, arithmetic).
pub(crate) fn radii_arg(text: &str) -> Result<Vec<f64>, String> {
    text.split_whitespace()
        .map(crate::lengths::length)
        .collect()
}

pub(crate) fn need<T>(value: Option<T>, what: &str, kind: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("a {kind} needs --{what}"))
}

pub(crate) fn new_geometry(kind: KindArg, v: &ShapeValues) -> Result<Geometry, String> {
    let center = v.center.as_deref().map(point_arg).transpose()?;
    if v.corner_radius.is_some() && !matches!(kind, KindArg::Rectangle) {
        return Err("--corner-radius is for a rectangle".into());
    }
    if v.radii.is_some()
        && !matches!(
            kind,
            KindArg::Polyline | KindArg::Rectangle | KindArg::Polygon | KindArg::Star
        )
    {
        return Err("--radii is for a polyline, a rectangle, a polygon or a star".into());
    }
    if v.radii.is_some() && v.corner_radius.is_some() {
        return Err("give --corner-radius (every corner) or --radii (each), not both".into());
    }
    let radii = v
        .radii
        .as_deref()
        .map(radii_arg)
        .transpose()?
        .unwrap_or_default();
    if (v.start_deg.is_some() || v.end_deg.is_some()) && !matches!(kind, KindArg::ArcSlot) {
        return Err("--start-deg and --end-deg are for an arc slot".into());
    }
    if (v.sides.is_some() || v.across_flats.is_some())
        && !matches!(kind, KindArg::Polygon | KindArg::Star)
    {
        return Err("--sides and --across-flats are for a polygon or a star".into());
    }
    if (v.inner.is_some() || v.ratio.is_some()) && !matches!(kind, KindArg::Star) {
        return Err("--inner and --ratio are for a star".into());
    }
    if v.no_star {
        return Err("--no-star is for `shape set` on a star".into());
    }
    Ok(match kind {
        KindArg::Circle => Geometry::Circle {
            center: need(center, "center", "circle")?,
            radius: need(v.radius, "radius", "circle")?,
        },
        KindArg::Rectangle => Geometry::Rectangle {
            center: need(center, "center", "rectangle")?,
            length: need(v.length, "length", "rectangle")?,
            width: need(v.width, "width", "rectangle")?,
            angle: v.angle_deg.unwrap_or(0.0).to_radians(),
            corner_radius: v.corner_radius.unwrap_or(0.0),
            radii: radii.clone(),
        },
        KindArg::Polyline => {
            let closed = !v.open;
            let points = points_arg(need(v.points.as_deref(), "points", "polyline")?)?;
            let bulges = match &v.bulges {
                Some(text) => tangent_bulges(&points, closed, &bulges_arg(text)?)?,
                None => vec![0.0; polyline_segment_count(points.len(), closed)],
            };
            Geometry::Polyline {
                closed,
                points,
                bulges,
                radii,
            }
        }
        KindArg::ArcSlot => {
            let start = need(v.start_deg, "start-deg", "arc slot")?;
            let end = need(v.end_deg, "end-deg", "arc slot")?;
            chipload_pipeline::shapes::arc_slot_geometry(
                need(center, "center", "arc slot")?,
                need(v.radius, "radius", "arc slot")?,
                start,
                end,
                need(v.width, "width", "arc slot")?,
            )
            .ok_or_else(|| {
                "that arc slot can't be: it needs a width more than 0 and less than twice its \
                 radius, an end other than its start less than a whole turn away, and ends \
                 that don't meet"
                    .to_string()
            })?
        }
        KindArg::Spline => {
            if v.bulges.is_some() {
                return Err(
                    "--bulges is for a polyline; a spline is smooth through its points".into(),
                );
            }
            Geometry::Spline {
                ends: Default::default(),
                closed: v.closed,
                points: points_arg(need(v.points.as_deref(), "points", "spline")?)?,
            }
        }
        KindArg::Ellipse => {
            if v.points.is_some() || v.bulges.is_some() || v.open || v.closed {
                return Err("--points, --bulges, --open and --closed aren't for an ellipse".into());
            }
            if v.radius.is_some() {
                return Err("an ellipse takes --length and --width, not --radius".into());
            }
            Geometry::Ellipse {
                center: need(center, "center", "ellipse")?,
                length: need(v.length, "length", "ellipse")?,
                width: need(v.width, "width", "ellipse")?,
                angle: v.angle_deg.unwrap_or(0.0).to_radians(),
            }
        }
        KindArg::Polygon => {
            let sides = need(v.sides, "sides", "polygon")?;
            let radius = match v.across_flats {
                Some(flats) => polygon_radius_across_flats(flats, sides),
                None => need(v.radius, "radius", "polygon")?,
            };
            Geometry::Polygon {
                center: need(center, "center", "polygon")?,
                radius,
                sides,
                angle: v.angle_deg.unwrap_or(0.0).to_radians(),
                radii,
                inner: None,
            }
        }
        KindArg::Star => {
            if v.across_flats.is_some() {
                return Err("a star has no flats: give --radius".into());
            }
            let radius = need(v.radius, "radius", "star")?;
            Geometry::Polygon {
                center: need(center, "center", "star")?,
                radius,
                sides: need(v.sides, "sides", "star")?,
                angle: v.angle_deg.unwrap_or(90.0).to_radians(),
                radii,
                inner: Some(star_inner(v, radius)?.unwrap_or(radius * STAR_RATIO)),
            }
        }
    })
}

/// A star's inner radius from --inner or --ratio of `radius`, if either is given.
fn star_inner(v: &ShapeValues, radius: f64) -> Result<Option<f64>, String> {
    match (v.inner, v.ratio) {
        (Some(inner), _) => Ok(Some(inner)),
        (None, Some(ratio)) if ratio > 0.0 && ratio < 1.0 => Ok(Some(radius * ratio)),
        (None, Some(ratio)) => Err(format!(
            "--ratio is more than 0 and less than 1, got {ratio}"
        )),
        (None, None) => Ok(None),
    }
}

/// A polygon's radius to its corners from its size across the flats.
pub(crate) fn polygon_radius_across_flats(flats: f64, sides: u32) -> f64 {
    flats / 2.0 / math::cos(std::f64::consts::PI / f64::from(sides.max(3)))
}

/// The shape's geometry with the given values replaced; values that don't belong to its
/// kind are refused rather than ignored.
pub(crate) fn changed_geometry(current: &Geometry, v: &ShapeValues) -> Result<Geometry, String> {
    let center = v.center.as_deref().map(point_arg).transpose()?;
    if v.start_deg.is_some() || v.end_deg.is_some() {
        return Err(
            "--start-deg and --end-deg are for `shape add … arc-slot`; an arc slot is \
                    a polyline afterwards"
                .into(),
        );
    }
    let not_for = |kind: &str, given: &[(&str, bool)]| -> Result<(), String> {
        match given.iter().find(|(_, set)| *set) {
            Some((name, _)) => Err(format!("--{name} doesn't apply to a {kind}")),
            None => Ok(()),
        }
    };
    if (v.inner.is_some() || v.ratio.is_some() || v.no_star)
        && !matches!(current, Geometry::Polygon { .. })
    {
        return Err("--inner, --ratio and --no-star are for a polygon or a star".into());
    }
    let mut geometry = current.clone();
    match &mut geometry {
        Geometry::Path { .. } => {}
        Geometry::Circle { center: c, radius } => {
            not_for(
                "circle",
                &[
                    ("length", v.length.is_some()),
                    ("width", v.width.is_some()),
                    ("angle-deg", v.angle_deg.is_some()),
                    ("corner-radius", v.corner_radius.is_some()),
                    ("points", v.points.is_some()),
                    ("bulges", v.bulges.is_some()),
                    ("radii", v.radii.is_some()),
                    ("open", v.open),
                    ("closed", v.closed),
                    ("sides", v.sides.is_some()),
                    ("across-flats", v.across_flats.is_some()),
                ],
            )?;
            *c = center.unwrap_or(*c);
            *radius = v.radius.unwrap_or(*radius);
        }
        Geometry::Polygon {
            center: c,
            radius,
            sides,
            angle,
            radii,
            inner,
        } => {
            if inner.is_some() && v.across_flats.is_some() {
                return Err("a star has no flats: give --radius".into());
            }
            not_for(
                "polygon",
                &[
                    ("length", v.length.is_some()),
                    ("width", v.width.is_some()),
                    ("corner-radius", v.corner_radius.is_some()),
                    ("points", v.points.is_some()),
                    ("bulges", v.bulges.is_some()),
                    ("open", v.open),
                    ("closed", v.closed),
                ],
            )?;
            *c = center.unwrap_or(*c);
            let old_sides = *sides;
            *sides = v.sides.unwrap_or(*sides);
            if let Some(text) = &v.radii {
                *radii = radii_arg(text)?;
            } else if *sides != old_sides && radii.iter().any(|&r| r != 0.0) {
                return Err(format!(
                    "the polygon now has {sides} corners and some were rounded: give --radii too"
                ));
            } else if *sides != old_sides {
                radii.clear();
            }
            let old_radius = *radius;
            *radius = match v.across_flats {
                Some(flats) => polygon_radius_across_flats(flats, *sides),
                None => v.radius.unwrap_or(*radius),
            };
            if let Some(degrees) = v.angle_deg {
                *angle = degrees.to_radians();
            }
            // Between a star and a polygon its corners double or halve.
            let was_star = inner.is_some();
            if v.no_star {
                *inner = None;
            } else if let Some(given) = star_inner(v, *radius)? {
                *inner = Some(given);
            } else if let Some(i) = inner.as_mut()
                && old_radius > 0.0
            {
                // Resized, a star keeps its shape.
                *i *= *radius / old_radius;
            }
            if was_star != inner.is_some() && v.radii.is_none() {
                if radii.iter().any(|&r| r != 0.0) {
                    return Err(
                        "its number of corners changes and some were rounded: give --radii too"
                            .into(),
                    );
                }
                radii.clear();
            }
        }
        Geometry::Rectangle {
            center: c,
            length,
            width,
            angle,
            corner_radius,
            radii,
        } => {
            not_for(
                "rectangle",
                &[
                    ("radius", v.radius.is_some()),
                    ("points", v.points.is_some()),
                    ("bulges", v.bulges.is_some()),
                    ("open", v.open),
                    ("closed", v.closed),
                    ("sides", v.sides.is_some()),
                    ("across-flats", v.across_flats.is_some()),
                ],
            )?;
            *c = center.unwrap_or(*c);
            *length = v.length.unwrap_or(*length);
            *width = v.width.unwrap_or(*width);
            // One radius for every corner, or one each (docs/specs/polyline-radii.md §4a).
            match (v.corner_radius, &v.radii) {
                (Some(_), Some(_)) => {
                    return Err(
                        "give --corner-radius (every corner) or --radii (each), not both".into(),
                    );
                }
                (Some(r), None) => {
                    *corner_radius = r;
                    radii.clear();
                }
                (None, Some(text)) => {
                    *radii = radii_arg(text)?;
                    *corner_radius = 0.0;
                }
                (None, None) => {}
            }
            if let Some(degrees) = v.angle_deg {
                *angle = degrees.to_radians();
            }
        }
        Geometry::Polyline {
            closed,
            points,
            bulges,
            radii,
        } => {
            not_for(
                "polyline",
                &[
                    ("center", center.is_some()),
                    ("radius", v.radius.is_some()),
                    ("length", v.length.is_some()),
                    ("width", v.width.is_some()),
                    ("angle-deg", v.angle_deg.is_some()),
                    ("corner-radius", v.corner_radius.is_some()),
                    ("sides", v.sides.is_some()),
                    ("across-flats", v.across_flats.is_some()),
                ],
            )?;
            if let Some(text) = &v.points {
                *points = points_arg(text)?;
            }
            if v.open {
                *closed = false;
            } else if v.closed {
                *closed = true;
            }
            let count = polyline_segment_count(points.len(), *closed);
            if let Some(text) = &v.bulges {
                *bulges = tangent_bulges(points, *closed, &bulges_arg(text)?)?;
            } else if bulges.len() != count {
                // The segments changed: straight ones stay straight, but which bend a curved
                // one should keep isn't ours to guess.
                if bulges.iter().any(|&b| b != 0.0) {
                    return Err(format!(
                        "the polyline now has {count} segments and some were curved: \
                         give --bulges too"
                    ));
                }
                *bulges = vec![0.0; count];
            }
            if let Some(text) = &v.radii {
                *radii = radii_arg(text)?;
            } else if !radii.is_empty() && radii.len() != points.len() {
                // As for bulges: which corner keeps which radius isn't ours to guess.
                if radii.iter().any(|&r| r != 0.0) {
                    return Err(format!(
                        "the polyline now has {} points and some corners were rounded: \
                         give --radii too",
                        points.len()
                    ));
                }
                radii.clear();
            }
        }
        Geometry::Spline {
            ends,
            closed,
            points,
        } => {
            not_for(
                "spline",
                &[
                    ("center", center.is_some()),
                    ("radius", v.radius.is_some()),
                    ("length", v.length.is_some()),
                    ("width", v.width.is_some()),
                    ("angle-deg", v.angle_deg.is_some()),
                    ("corner-radius", v.corner_radius.is_some()),
                    ("bulges", v.bulges.is_some()),
                    ("radii", v.radii.is_some()),
                    ("sides", v.sides.is_some()),
                    ("across-flats", v.across_flats.is_some()),
                ],
            )?;
            if let Some(text) = &v.points {
                *points = points_arg(text)?;
            }
            if v.open {
                *closed = false;
            } else if v.closed {
                // Closed, it has no ends to give a direction.
                *closed = true;
                *ends = Default::default();
            }
        }
        Geometry::Ellipse {
            center: c,
            length,
            width,
            angle,
        } => {
            not_for(
                "ellipse",
                &[
                    ("radius", v.radius.is_some()),
                    ("corner-radius", v.corner_radius.is_some()),
                    ("points", v.points.is_some()),
                    ("bulges", v.bulges.is_some()),
                    ("radii", v.radii.is_some()),
                    ("open", v.open),
                    ("closed", v.closed),
                    ("sides", v.sides.is_some()),
                    ("across-flats", v.across_flats.is_some()),
                ],
            )?;
            *c = center.unwrap_or(*c);
            *length = v.length.unwrap_or(*length);
            *width = v.width.unwrap_or(*width);
            if let Some(degrees) = v.angle_deg {
                *angle = degrees.to_radians();
            }
        }
    }
    Ok(geometry)
}
