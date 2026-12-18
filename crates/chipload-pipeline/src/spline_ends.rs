// SPDX-License-Identifier: GPL-3.0-or-later
//! An open spline's end directions set to continue what meets it there: *Along what it
//! meets* (docs/specs/spline-polyline-join-tangents.md §4).

use chipload_core::math;
use chipload_core::primitives::{Primitive, distance};
use chipload_core::tolerances::CHAIN_TOL_MM;
use chipload_i18n::Message;
use chipload_job::{Geometry, Job};

use crate::PipelineError;

/// One end of an open spline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Its first point: the direction it leaves it.
    Start,
    /// Its last point: the direction it arrives at it.
    End,
}

impl End {
    fn name(self) -> &'static str {
        match self {
            End::Start => "start",
            End::End => "end",
        }
    }
}

/// The direction (radians, within (−π, π]) that end `end` of open spline `id` takes to
/// continue smoothly the one shown open shape whose end lies on that point (within
/// `CHAIN_TOL_MM`): the spline leaves its first point the way the other shape went into
/// it, and arrives at its last the way the other shape leaves it. Refused when it isn't an
/// open spline, or when nothing, or more than one end, lies there.
pub fn along(job: &Job, id: u64, end: End) -> Result<f64, PipelineError> {
    let refused = |message: Message| PipelineError::Job(message);
    let shape = job
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| crate::shapes::no_shape(id))?;
    let Geometry::Spline {
        closed: false,
        points,
        ..
    } = &shape.geometry
    else {
        return Err(refused(
            Message::new("pipeline-along-not-open-spline").arg("id", id),
        ));
    };
    let at = match end {
        End::Start => points.first(),
        End::End => points.last(),
    }
    .map(|p| (p[0], p[1]))
    .ok_or_else(|| refused(Message::new("pipeline-along-not-open-spline").arg("id", id)))?;
    // The directions pointing away from each other shape's end that lies there.
    let mut away: Vec<f64> = Vec::new();
    for other in &job.drawing.shapes {
        if other.id == id || other.closed() || !ends_near(&other.geometry, at) {
            continue;
        }
        if job.drawing.is_hidden(other) {
            continue;
        }
        let segments: Vec<Primitive> = other.segments().iter().map(|s| s.to_primitive()).collect();
        let (Some(first), Some(last)) = (segments.first(), segments.last()) else {
            continue;
        };
        if distance(last.end(), at) <= CHAIN_TOL_MM {
            away.push(heading(last, true));
        }
        if distance(first.start(), at) <= CHAIN_TOL_MM {
            away.push(heading(first, false) + std::f64::consts::PI);
        }
    }
    let direction = match away[..] {
        [one] => one,
        [] => {
            return Err(refused(
                Message::new("pipeline-along-nothing")
                    .arg("id", id)
                    .arg("end", end.name()),
            ));
        }
        _ => {
            return Err(refused(
                Message::new("pipeline-along-several")
                    .arg("id", id)
                    .arg("end", end.name())
                    .arg("count", away.len()),
            ));
        }
    };
    // Leaving the first point away from the other shape; arriving at the last towards it.
    let direction = match end {
        End::Start => direction,
        End::End => direction + std::f64::consts::PI,
    };
    Ok(half_turn(direction))
}

/// Whether an open shape's first or last point may lie at `at`, from its defining values
/// alone (cheap: no curve worked out), so only those few have their segments made.
fn ends_near(geometry: &Geometry, at: chipload_core::Point) -> bool {
    let near = |p: Option<&[f64; 2]>| p.is_some_and(|p| distance((p[0], p[1]), at) <= CHAIN_TOL_MM);
    match geometry {
        Geometry::Polyline { points, .. } | Geometry::Spline { points, .. } => {
            near(points.first()) || near(points.last())
        }
        Geometry::Path { segments, .. } => {
            let start = segments.first().map(|s| s.to_primitive().start());
            let end = segments.last().map(|s| s.to_primitive().end());
            [start, end]
                .into_iter()
                .flatten()
                .any(|p| distance(p, at) <= CHAIN_TOL_MM)
        }
        _ => true,
    }
}

/// The direction of travel along `prim` at its end (`at_end`) or its start.
fn heading(prim: &Primitive, at_end: bool) -> f64 {
    match prim {
        Primitive::Line(line) => {
            let (a, b) = (line.start, line.end);
            math::atan2(b.1 - a.1, b.0 - a.0)
        }
        Primitive::Arc(arc) => {
            let angle = if at_end {
                arc.start_angle + arc.sweep
            } else {
                arc.start_angle
            };
            let quarter = std::f64::consts::FRAC_PI_2;
            if arc.sweep >= 0.0 {
                angle + quarter
            } else {
                angle - quarter
            }
        }
    }
}

/// `angle` within (−π, π].
fn half_turn(angle: f64) -> f64 {
    let turned = angle.rem_euclid(std::f64::consts::TAU);
    if turned > std::f64::consts::PI {
        turned - std::f64::consts::TAU
    } else {
        turned
    }
}

/// What to do with one end's direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    /// Leave it as it is.
    Keep,
    /// Automatic: from the end piece, as a spline drawn without one.
    Auto,
    /// This angle, radians counter-clockwise from +X (any; kept within (−π, π]).
    Angle(f64),
    /// Continue what meets that end ([`along`]).
    Along,
}

/// Open spline `id` with its end directions set: `start` the way it leaves its first point,
/// `end` the way it arrives at its last. Refused for anything but an open spline (unless
/// both are [`Direction::Keep`]), and as [`along`] refuses.
pub fn set_ends(
    job: &Job,
    id: u64,
    start: Direction,
    end: Direction,
) -> Result<Job, PipelineError> {
    if start == Direction::Keep && end == Direction::Keep {
        return Ok(job.clone());
    }
    let shape = job
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| crate::shapes::no_shape(id))?;
    let Geometry::Spline {
        closed: false,
        points,
        ends,
    } = &shape.geometry
    else {
        return Err(PipelineError::Job(
            Message::new("pipeline-along-not-open-spline").arg("id", id),
        ));
    };
    let resolve = |direction: Direction, now: Option<f64>, which: End| match direction {
        Direction::Keep => Ok(now),
        Direction::Auto => Ok(None),
        Direction::Angle(angle) if angle.is_finite() => Ok(Some(half_turn(angle))),
        Direction::Angle(_) => Err(PipelineError::Job(Message::new("job-must-be-finite"))),
        Direction::Along => along(job, id, which).map(Some),
    };
    let geometry = Geometry::Spline {
        closed: false,
        points: points.clone(),
        ends: chipload_core::spline::Ends {
            start: resolve(start, ends.start, End::Start)?,
            end: resolve(end, ends.end, End::End)?,
        },
    };
    crate::shapes::set_shape(job, id, &shape.layer, geometry)
}
