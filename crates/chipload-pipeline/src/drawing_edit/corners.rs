// SPDX-License-Identifier: GPL-3.0-or-later
//! Rounding and chamfering a shape's corners.

use chipload_i18n::{Digits, Message, Value};
use chipload_job::{Geometry, Job, Shape};

use crate::PipelineError;
use crate::shapes::reshape;

use super::{drawn, refused};
pub use chipload_draw::corner::Cut;
use chipload_draw::corner::{self, CornerError, Poly};

/// A drawn shape as a polyline of its sharp corners for filleting (a rounded corner too:
/// its point is where the sides meet): None for a circle or a spline.
fn corner_poly(geometry: &Geometry) -> Option<Poly> {
    let points = |corners: Vec<[f64; 2]>| corners.iter().map(|p| (p[0], p[1])).collect();
    match geometry {
        Geometry::Rectangle {
            center,
            length,
            width,
            angle,
            ..
        } => Some(Poly {
            points: points(
                chipload_job::edit::rectangle_corners(*center, *length, *width, *angle).to_vec(),
            ),
            bulges: vec![0.0; 4],
            closed: true,
        }),
        Geometry::Polygon {
            center,
            radius,
            sides,
            angle,
            inner,
            ..
        } => {
            let corners = chipload_job::polygon_corners(*center, *radius, *sides, *angle, *inner);
            Some(Poly {
                bulges: vec![0.0; corners.len()],
                points: points(corners),
                closed: true,
            })
        }
        Geometry::Polyline {
            closed,
            points: p,
            bulges,
            ..
        } => Some(Poly {
            points: points(p.clone()),
            bulges: bulges.clone(),
            closed: *closed,
        }),
        _ => None,
    }
}

/// The corners of a drawn shape that can be filleted (`fillet`) or chamfered: (vertex,
/// where). A fillet rounds a polyline's corner beside an arc too
/// (docs/specs/fillet-between-shapes.md §4); a chamfer only cuts between straight sides.
pub fn shape_corners(shape: &Shape, fillet: bool) -> Vec<(usize, (f64, f64))> {
    let Some(poly) = corner_poly(&shape.geometry) else {
        return Vec::new();
    };
    let ks: Vec<usize> = if fillet {
        let path = chipload_core::corners::Path {
            points: &poly.points,
            bulges: &poly.bulges,
            closed: poly.closed,
        };
        (0..poly.points.len())
            .filter(|&k| path.turn(k).is_some())
            .collect()
    } else {
        corner::corners(&poly)
    };
    ks.into_iter().map(|k| (k, poly.points[k])).collect()
}

/// Fillet or chamfer corner `corner` of drawn shape `id` (None: every corner). The shape
/// keeps its id; a rectangle filleted all round keeps its kind (its corner radius), any
/// other becomes a polyline.
pub fn cut_shape_corners(
    job: &Job,
    id: u64,
    corner: Option<usize>,
    cut: Cut,
) -> Result<Job, PipelineError> {
    let shape = drawn(job, id)?;
    if let (
        Geometry::Rectangle {
            center,
            length,
            width,
            angle,
            ..
        },
        None,
        Cut::Fillet(r),
    ) = (&shape.geometry, corner, cut)
    {
        return reshape(
            job,
            id,
            Geometry::Rectangle {
                center: *center,
                length: *length,
                width: *width,
                angle: *angle,
                corner_radius: r,
                radii: Vec::new(),
            },
        );
    }
    // A rectangle's or polygon's corner gets its own radius, the shape keeping its kind
    // (docs/specs/polyline-radii.md §4a).
    if let (Geometry::Rectangle { .. } | Geometry::Polygon { .. }, Cut::Fillet(r)) =
        (&shape.geometry, cut)
    {
        return fillet_corners(job, id, &shape.geometry, corner, r);
    }
    // A polyline's corner is rounded by its radius, so it stays editable
    // (docs/specs/polyline-radii.md §4, decision 3).
    if let (
        Geometry::Polyline {
            closed,
            points,
            bulges,
            radii,
        },
        Cut::Fillet(r),
    ) = (&shape.geometry, cut)
    {
        return fillet_polyline(job, id, (*closed, points, bulges, radii), corner, r);
    }
    let poly = corner_poly(&shape.geometry)
        .ok_or_else(|| refused(Message::new("pipeline-corner-none").arg("id", id)))?;
    // A chamfered shape with rounded corners keeps them: Shift cuts only its sharp
    // corners, one at a time from the last so the others keep their numbers.
    if let (Some(radii), Cut::Chamfer(_)) = (rounded_corners(&shape.geometry), cut) {
        let chosen: Vec<usize> = match corner {
            Some(k) => vec![k],
            None => corner::corners(&poly)
                .into_iter()
                .filter(|&k| radii.get(k).copied().unwrap_or(0.0) == 0.0)
                .collect(),
        };
        if chosen.is_empty() {
            return Err(refused(Message::new("pipeline-corner-none").arg("id", id)));
        }
        let mut poly = poly;
        let mut rounds = radii.clone();
        for &k in chosen.iter().rev() {
            poly = corner::cut_corners(&poly, Some(k), cut).map_err(|e| corner_refusal(id, e))?;
            rounds.splice(k..=k, [0.0, 0.0]);
        }
        return reshape(
            job,
            id,
            Geometry::Polyline {
                closed: poly.closed,
                points: poly.points.iter().map(|&(x, y)| [x, y]).collect(),
                bulges: poly.bulges,
                radii: rounds,
            },
        );
    }
    let done = corner::cut_corners(&poly, corner, cut).map_err(|e| corner_refusal(id, e))?;
    reshape(
        job,
        id,
        Geometry::Polyline {
            closed: done.closed,
            points: done.points.iter().map(|&(x, y)| [x, y]).collect(),
            bulges: done.bulges,
            radii: Vec::new(),
        },
    )
}

/// The radius at each corner of a shape with any corner rounded, as a list: a rectangle's
/// one corner radius for all four, or its, a polygon's or a polyline's own; None when
/// every corner is sharp.
fn rounded_corners(geometry: &Geometry) -> Option<Vec<f64>> {
    let radii = match geometry {
        Geometry::Rectangle {
            corner_radius,
            radii,
            ..
        } if radii.is_empty() => vec![*corner_radius; 4],
        Geometry::Rectangle { radii, .. }
        | Geometry::Polygon { radii, .. }
        | Geometry::Polyline { radii, .. } => radii.clone(),
        _ => return None,
    };
    radii.iter().any(|&r| r != 0.0).then_some(radii)
}

/// The first refusal among a shape's corner `problems`, at corner `corner` first when one
/// was asked for: a round or cove too large (with the most that fits), a cove beside an
/// arc.
fn radius_refusal(
    id: u64,
    corner: Option<usize>,
    mut problems: Vec<chipload_core::corners::RadiusError>,
) -> Option<Message> {
    use chipload_core::corners::RadiusError;
    problems.sort_by_key(|problem| Some(problem.at()) != corner);
    problems.into_iter().find_map(|problem| match problem {
        RadiusError::TooLarge { most, .. } => Some(
            Message::new("pipeline-corner-too-large")
                .arg("id", id)
                .arg("most", Value::Length(most, Digits::Fixed(3))),
        ),
        RadiusError::CoveTooLarge { most, .. } => Some(
            Message::new("pipeline-cove-too-large")
                .arg("id", id)
                .arg("most", Value::Length(most, Digits::Fixed(3))),
        ),
        RadiusError::CoveBesideArc(k) => Some(
            Message::new("pipeline-cove-beside-arc")
                .arg("id", id)
                .arg("corner", k),
        ),
        RadiusError::End(_) | RadiusError::NotACorner(_) => None,
    })
}

/// A rectangle's or polygon's corner `corner` (None: every corner) given radius `r`, the
/// shape keeping its kind: a rectangle all alike takes it as its one corner radius, else
/// as a radius per corner. Refused with the most that fits when the sides haven't room.
fn fillet_corners(
    job: &Job,
    id: u64,
    geometry: &Geometry,
    corner: Option<usize>,
    r: f64,
) -> Result<Job, PipelineError> {
    // 0: the corner sharp again (docs/specs/fillet-between-shapes.md decision 8); below
    // 0 a cove (docs/specs/coves-segments-anchors.md §1).
    if !r.is_finite() {
        return Err(refused(Message::new("pipeline-corner-size")));
    }
    let corners: Vec<[f64; 2]> = match geometry {
        Geometry::Rectangle {
            center,
            length,
            width,
            angle,
            ..
        } => chipload_job::edit::rectangle_corners(*center, *length, *width, *angle).to_vec(),
        Geometry::Polygon {
            center,
            radius,
            sides,
            angle,
            inner,
            ..
        } => chipload_job::polygon_corners(*center, *radius, *sides, *angle, *inner),
        _ => return Err(refused(Message::new("pipeline-corner-none").arg("id", id))),
    };
    let n = corners.len();
    if corner.is_some_and(|k| k >= n) {
        return Err(refused(
            Message::new("pipeline-corner-not")
                .arg("id", id)
                .arg("corner", corner.unwrap_or(0)),
        ));
    }
    let mut radii = rounded_corners(geometry).unwrap_or_else(|| vec![0.0; n]);
    match corner {
        Some(k) => radii[k] = r,
        None => radii.iter_mut().for_each(|x| *x = r),
    }
    let pts: Vec<(f64, f64)> = corners.iter().map(|p| (p[0], p[1])).collect();
    let bulges = vec![0.0; n];
    let path = chipload_core::corners::Path {
        points: &pts,
        bulges: &bulges,
        closed: true,
    };
    if let Some(message) = radius_refusal(id, corner, chipload_core::corners::check(path, &radii)) {
        return Err(refused(message));
    }
    let all_alike = radii.iter().all(|&x| x == radii[0]);
    let new = match geometry.clone() {
        Geometry::Rectangle {
            center,
            length,
            width,
            angle,
            ..
        } => Geometry::Rectangle {
            center,
            length,
            width,
            angle,
            corner_radius: if all_alike { radii[0] } else { 0.0 },
            radii: if all_alike { Vec::new() } else { radii },
        },
        Geometry::Polygon {
            center,
            radius,
            sides,
            angle,
            inner,
            ..
        } => Geometry::Polygon {
            center,
            radius,
            sides,
            angle,
            radii,
            inner,
        },
        other => other,
    };
    reshape(job, id, new)
}

/// Why corners of shape `id` couldn't be cut.
fn corner_refusal(id: u64, e: CornerError) -> PipelineError {
    refused(match e {
        CornerError::NotACorner(k) => Message::new("pipeline-corner-not")
            .arg("id", id)
            .arg("corner", k),
        CornerError::Straight(k) => Message::new("pipeline-corner-straight")
            .arg("id", id)
            .arg("corner", k),
        CornerError::NoCorners => Message::new("pipeline-corner-none").arg("id", id),
        CornerError::TooLarge { most } => Message::new("pipeline-corner-too-large")
            .arg("id", id)
            .arg("most", Value::Length(most, Digits::Fixed(3))),
        CornerError::BadSize => Message::new("pipeline-corner-size"),
    })
}

/// A polyline's corner `corner` (None: every corner) given radius `r`, refused with the
/// most that fits when its sides haven't the room.
fn fillet_polyline(
    job: &Job,
    id: u64,
    (closed, points, bulges, radii): (bool, &[[f64; 2]], &[f64], &[f64]),
    corner: Option<usize>,
    r: f64,
) -> Result<Job, PipelineError> {
    // 0: the corner sharp again (docs/specs/fillet-between-shapes.md decision 8); below
    // 0 a cove (docs/specs/coves-segments-anchors.md §1).
    if !r.is_finite() {
        return Err(refused(Message::new("pipeline-corner-size")));
    }
    let pts: Vec<(f64, f64)> = points.iter().map(|p| (p[0], p[1])).collect();
    let path = chipload_core::corners::Path {
        points: &pts,
        bulges,
        closed,
    };
    // Coves only between straight sides: every corner means every such one.
    let corners: Vec<usize> = (0..pts.len())
        .filter(|&k| path.turn(k).is_some() && (r >= 0.0 || corner.is_some() || path.can_cove(k)))
        .collect();
    let chosen = match corner {
        Some(k) if corners.contains(&k) => vec![k],
        Some(k) => {
            return Err(refused(
                Message::new("pipeline-corner-not")
                    .arg("id", id)
                    .arg("corner", k),
            ));
        }
        None if corners.is_empty() => {
            return Err(refused(Message::new("pipeline-corner-none").arg("id", id)));
        }
        None => corners,
    };
    let mut new_radii = if radii.len() == pts.len() {
        radii.to_vec()
    } else {
        vec![0.0; pts.len()]
    };
    for &k in &chosen {
        new_radii[k] = r;
    }
    if let Some(message) =
        radius_refusal(id, corner, chipload_core::corners::check(path, &new_radii))
    {
        return Err(refused(message));
    }
    reshape(
        job,
        id,
        Geometry::Polyline {
            closed,
            points: points.to_vec(),
            bulges: bulges.to_vec(),
            radii: new_radii,
        },
    )
}

// -- trim, extend, break (§4)

/// The cutting edges: the segments of every shape the drawing shows, drawn and imported.
pub fn shown_cutters(job: &Job) -> Vec<chipload_core::primitives::Primitive> {
    job.drawing
        .shapes
        .iter()
        .filter(|s| !job.drawing.is_hidden(s))
        .flat_map(|s| s.segments().into_iter().map(|seg| seg.to_primitive()))
        .collect()
}

/// Drawn shape `id` as a polyline whose points can be edited, keeping its id and layer
/// (docs/specs/points-and-board-corner.md §1): a rectangle's or polygon's corners with
/// their radii, a circle's four quadrant points joined by arcs, an ellipse's lines and
/// arcs, a spline's lines and arcs as it is cut (docs/specs/spline-polyline-join-tangents.md
/// §2), so what it cuts doesn't change. A polyline already has points: refused.
pub fn editable_points(job: &Job, id: u64) -> Result<Job, PipelineError> {
    let shape = drawn(job, id)?;
    let geometry = match &shape.geometry {
        Geometry::Rectangle { .. } | Geometry::Polygon { .. } => {
            let poly = corner_poly(&shape.geometry)
                .ok_or_else(|| refused(Message::new("pipeline-points-already").arg("id", id)))?;
            Geometry::Polyline {
                closed: true,
                points: poly.points.iter().map(|&(x, y)| [x, y]).collect(),
                bulges: poly.bulges,
                radii: rounded_corners(&shape.geometry).unwrap_or_default(),
            }
        }
        Geometry::Circle { center, radius } => {
            let [x, y] = *center;
            let r = *radius;
            // A quarter circle's bulge: tan(90° / 4).
            let quarter = chipload_core::math::tan(std::f64::consts::FRAC_PI_8);
            Geometry::Polyline {
                closed: true,
                points: vec![[x + r, y], [x, y + r], [x - r, y], [x, y - r]],
                bulges: vec![quarter; 4],
                radii: Vec::new(),
            }
        }
        Geometry::Ellipse { .. } | Geometry::Spline { .. } => {
            super::polyline_of(&super::chain_of(shape))
        }
        Geometry::Polyline { .. } | Geometry::Path { .. } => {
            return Err(refused(
                Message::new("pipeline-points-already").arg("id", id),
            ));
        }
    };
    reshape(job, id, geometry)
}
