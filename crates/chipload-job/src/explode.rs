// SPDX-License-Identifier: GPL-3.0-or-later
//! An imported path as drawn shapes, and open polylines whose ends lie within a small gap
//! joined into one (docs/specs/explode-and-join.md §2, §3). Plain values in, plain values
//! out; the pipeline applies them to a project.

use chipload_core::math;
use std::f64::consts::{PI, TAU};

use chipload_core::primitives::{Arc, Primitive};
use chipload_core::tolerances::{ANGLE_TOL_RAD, CHAIN_TOL_MM};

use crate::edit::insert_point_after;
use crate::models::{Geometry, PathSegment, shape_problems};

/// The gap *Join* closes unless told otherwise, mm.
pub const DEFAULT_JOIN_GAP_MM: f64 = 0.01;
/// The widest gap *Join* takes, mm: further apart, a gap is usually meant.
pub const MAX_JOIN_GAP_MM: f64 = 1.0;

/// Whether `gap` (mm) is one *Join* takes: at least the chaining tolerance, at most
/// [`MAX_JOIN_GAP_MM`].
pub fn gap_allowed(gap: f64) -> bool {
    (CHAIN_TOL_MM..=MAX_JOIN_GAP_MM).contains(&gap)
}

/// An imported path's segments as drawn shapes (§2): a full circle as a circle (which
/// starts at angle 0, counter-clockwise, whatever the DXF's did), anything else as polylines, one per run of segments that follow on. Arcs of more
/// than a half circle are split at their middles; segments shorter than the chaining
/// tolerance are left out. Empty when nothing of the path is left.
pub fn path_to_drawn(segments: &[PathSegment]) -> Vec<Geometry> {
    let prims: Vec<Primitive> = segments
        .iter()
        .map(PathSegment::to_primitive)
        .filter(|p| p.length() > CHAIN_TOL_MM)
        .collect();
    if let [Primitive::Arc(arc)] = &prims[..]
        && (arc.sweep.abs() - TAU).abs() <= ANGLE_TOL_RAD
    {
        return vec![Geometry::Circle {
            center: [arc.center.0, arc.center.1],
            radius: arc.radius,
        }];
    }
    runs(&prims)
        .iter()
        .filter_map(|run| polyline(run))
        .collect()
}

/// `prims` split where one doesn't start where the one before ends.
fn runs(prims: &[Primitive]) -> Vec<Vec<Primitive>> {
    let mut runs: Vec<Vec<Primitive>> = Vec::new();
    for prim in prims {
        match runs.last_mut() {
            Some(run) if run.last().is_some_and(|p| close(p.end(), prim.start())) => {
                run.push(*prim);
            }
            _ => runs.push(vec![*prim]),
        }
    }
    runs
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    math::hypot(a.0 - b.0, a.1 - b.1) <= CHAIN_TOL_MM
}

/// One run of segments as a polyline, closed when it ends where it starts.
fn polyline(run: &[Primitive]) -> Option<Geometry> {
    let first = run.first()?.start();
    let mut points = vec![[first.0, first.1]];
    let mut bulges = Vec::new();
    for prim in run {
        for (end, bulge) in pieces(prim) {
            let last = points[points.len() - 1];
            if close((last[0], last[1]), end) {
                continue;
            }
            points.push([end.0, end.1]);
            bulges.push(bulge);
        }
    }
    let n = points.len();
    let closes = n > 2
        && close(
            (points[0][0], points[0][1]),
            (points[n - 1][0], points[n - 1][1]),
        );
    let mut geometry = if closes {
        points.pop();
        Geometry::Polyline {
            closed: true,
            points,
            bulges,
            radii: Vec::new(),
        }
    } else {
        Geometry::Polyline {
            closed: false,
            points,
            bulges,
            radii: Vec::new(),
        }
    };
    enough_points(&mut geometry);
    shape_problems(&geometry).is_empty().then_some(geometry)
}

/// A primitive as polyline segments: each one's end point and bulge. An arc of more than a
/// half circle becomes equal parts of at most a half circle each; the last ends exactly
/// where the arc does.
fn pieces(prim: &Primitive) -> Vec<((f64, f64), f64)> {
    match prim {
        Primitive::Line(line) => vec![(line.end, 0.0)],
        Primitive::Arc(arc) => {
            let count = (arc.sweep.abs() / PI - ANGLE_TOL_RAD).ceil().max(1.0) as usize;
            let sweep = arc.sweep / count as f64;
            (1..=count)
                .map(|i| {
                    let end = if i == count {
                        prim.end()
                    } else {
                        arc.point_at(arc.start_angle + sweep * i as f64)
                    };
                    (end, part_bulge(arc, sweep))
                })
                .collect()
        }
    }
}

/// The bulge of a part of at most a half circle. A half circle whose sweep came out a hair
/// over π (a DXF arc from 195.59° to 15.59°) would give a bulge just over 1, which a polyline
/// refuses: it is 1.
fn part_bulge(arc: &Arc, sweep: f64) -> f64 {
    Arc { sweep, ..*arc }.bulge().clamp(-1.0, 1.0)
}

/// A closed polyline needs three points, or two with a bent segment: split its most bent
/// segments until it has them. One made of two straight segments can't be, and is left
/// open (back and forth).
fn enough_points(geometry: &mut Geometry) {
    loop {
        let Geometry::Polyline {
            closed,
            points,
            bulges,
            ..
        } = geometry
        else {
            return;
        };
        let bends = bulges.iter().any(|b| *b != 0.0);
        if !*closed || points.len() >= 3 || (points.len() == 2 && bends) {
            return;
        }
        let most = bulges
            .iter()
            .enumerate()
            .filter(|(_, b)| **b != 0.0)
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
        match most {
            Some((i, _)) => {
                insert_point_after(geometry, i);
            }
            None => {
                let first = points[0];
                points.push(first);
                *closed = false;
                bulges.truncate(points.len() - 1);
                bulges.resize(points.len() - 1, 0.0);
                return;
            }
        }
    }
}

/// One shape given to [`join`].
#[derive(Debug, Clone, Copy)]
pub struct JoinPiece<'a> {
    pub id: u64,
    pub layer: &'a str,
    pub geometry: &'a Geometry,
}

/// Pieces joined into one polyline or spline (or one closed on itself).
#[derive(Debug, Clone, PartialEq)]
pub struct Joined {
    /// The id the joined shape keeps: the lowest of its pieces.
    pub id: u64,
    /// Every piece in it, the kept one first, then the others by id.
    pub pieces: Vec<u64>,
    /// Whether it closes.
    pub closed: bool,
    pub geometry: Geometry,
    /// The splines that went into a polyline as their lines and arcs, by id
    /// (docs/specs/spline-polyline-join-tangents.md §3).
    pub converted: Vec<u64>,
    /// When splines joined into one spline: how far the old curves lie from the new one at
    /// most, mm (it is smooth where they met at an angle); 0 otherwise.
    pub moved: f64,
}

/// An end left open after joining, and how far the nearest other end on its layer is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenEnd {
    pub at: [f64; 2],
    /// None when no other end is on its layer.
    pub nearest: Option<f64>,
}

/// What [`join`] did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinOutcome {
    pub joined: Vec<Joined>,
    /// The widest gap closed, mm; 0 when none was.
    pub widest: f64,
    /// Ends that stay open, nearest other end first (ends at a branch aren't among them).
    pub open_ends: Vec<OpenEnd>,
    /// Where three or more ends lie within the gap: nothing joins there.
    pub branches: Vec<[f64; 2]>,
}

/// An end of a candidate: the piece's index and which end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct End {
    piece: usize,
    last: bool,
}

/// Join open polylines and splines whose ends lie within `gap` (mm) of each other, on the
/// same layer (§3): an end joins another only when each is the other's only end that
/// close; both move to their midpoint. A chain that comes back to its start closes.
/// Splines alone join into a spline through all their points; with a polyline, into a
/// polyline, the splines as their lines and arcs
/// (docs/specs/spline-polyline-join-tangents.md §3). Circles, rectangles and closed shapes
/// are left alone. The same pieces in any order give the same outcome.
pub fn join(pieces: &[JoinPiece], gap: f64) -> JoinOutcome {
    let mut candidates: Vec<&JoinPiece> = pieces
        .iter()
        .filter(|p| match p.geometry {
            Geometry::Polyline {
                closed: false,
                points,
                ..
            }
            | Geometry::Spline {
                closed: false,
                points,
                ..
            } => points.len() >= 2,
            _ => false,
        })
        .collect();
    candidates.sort_by_key(|p| p.id);
    let layers: Vec<String> = candidates.iter().map(|p| p.layer.to_lowercase()).collect();
    let ends: Vec<End> = (0..candidates.len())
        .flat_map(|piece| [End { piece, last: false }, End { piece, last: true }])
        .collect();
    let at = |e: End| end_point(candidates[e.piece].geometry, e.last);
    let near = near_ends(&ends, &at, &layers, gap);

    let index = |e: End| 2 * e.piece + usize::from(e.last);
    let mut partner: Vec<Option<End>> = vec![None; ends.len()];
    let mut branches: Vec<[f64; 2]> = Vec::new();
    for &e in &ends {
        match near[index(e)][..] {
            [f] if near[index(f)][..] == [e] => partner[index(e)] = Some(f),
            [_, _, ..] => {
                let p = at(e);
                if !branches.iter().any(|b| distance(*b, p) <= 2.0 * gap) {
                    branches.push(p);
                }
            }
            _ => {}
        }
    }

    let mut outcome = JoinOutcome {
        branches,
        ..JoinOutcome::default()
    };
    let mut done = vec![false; candidates.len()];
    let mut free: Vec<End> = Vec::new();
    for k in 0..candidates.len() {
        if done[k] {
            continue;
        }
        let (chain, cycle) = chain_through(k, &partner);
        for &(piece, _) in &chain {
            done[piece] = true;
        }
        let joins = |outcome: &mut JoinOutcome| {
            let splines = chain
                .iter()
                .all(|&(p, _)| matches!(candidates[p].geometry, Geometry::Spline { .. }));
            let built = if splines {
                build_spline(&chain, cycle, &candidates)?
            } else {
                build(&chain, cycle, &candidates)?
            };
            let mut ids: Vec<u64> = chain.iter().map(|&(p, _)| candidates[p].id).collect();
            ids.sort_unstable();
            let mut converted: Vec<u64> = chain
                .iter()
                .filter(|&&(p, _)| {
                    !splines && matches!(candidates[p].geometry, Geometry::Spline { .. })
                })
                .map(|&(p, _)| candidates[p].id)
                .collect();
            converted.sort_unstable();
            let moved = if splines {
                let old: Vec<&Geometry> =
                    chain.iter().map(|&(p, _)| candidates[p].geometry).collect();
                curve_moved(&old, &built.0)
            } else {
                0.0
            };
            outcome.widest = outcome.widest.max(built.1);
            outcome.joined.push(Joined {
                id: ids[0],
                pieces: ids,
                closed: cycle,
                geometry: built.0,
                converted,
                moved,
            });
            Some(())
        };
        if (chain.len() > 1 || cycle) && joins(&mut outcome).is_some() {
            if !cycle {
                let (first, first_reversed) = chain[0];
                let (last, last_reversed) = chain[chain.len() - 1];
                free.push(End {
                    piece: first,
                    last: first_reversed,
                });
                free.push(End {
                    piece: last,
                    last: !last_reversed,
                });
            }
        } else {
            // Not joined (or its result would be no valid shape): every end stays.
            for &(piece, _) in &chain {
                free.push(End { piece, last: false });
                free.push(End { piece, last: true });
            }
        }
    }
    outcome.open_ends = open_ends(&free, &at, &layers, gap);
    outcome
}

/// For each end (by `2 · piece + last`), the other ends on its layer within `gap`, in
/// order. Ends sorted by x, so each looks only at those within `gap` in x.
fn near_ends(
    ends: &[End],
    at: &impl Fn(End) -> [f64; 2],
    layers: &[String],
    gap: f64,
) -> Vec<Vec<End>> {
    let mut near: Vec<Vec<End>> = vec![Vec::new(); ends.len()];
    let mut by_x: Vec<End> = ends.to_vec();
    by_x.sort_by(|a, b| at(*a)[0].total_cmp(&at(*b)[0]).then(a.cmp(b)));
    for (i, &e) in by_x.iter().enumerate() {
        let p = at(e);
        for &f in &by_x[i + 1..] {
            let q = at(f);
            if q[0] - p[0] > gap {
                break;
            }
            if layers[e.piece] == layers[f.piece] && distance(p, q) <= gap {
                near[2 * e.piece + usize::from(e.last)].push(f);
                near[2 * f.piece + usize::from(f.last)].push(e);
            }
        }
    }
    for list in &mut near {
        list.sort();
    }
    near
}

/// The ends in `free` with the distance to the nearest other free end on their layer, the
/// nearest first; ends with another within `gap` (a branch) left out.
fn open_ends(
    free: &[End],
    at: &impl Fn(End) -> [f64; 2],
    layers: &[String],
    gap: f64,
) -> Vec<OpenEnd> {
    let mut out: Vec<OpenEnd> = free
        .iter()
        .map(|&e| {
            let p = at(e);
            let nearest = free
                .iter()
                .filter(|&&f| f != e && layers[f.piece] == layers[e.piece])
                .map(|&f| distance(p, at(f)))
                .min_by(f64::total_cmp);
            OpenEnd { at: p, nearest }
        })
        .filter(|o| o.nearest.is_none_or(|d| d > gap))
        .collect();
    out.sort_by(|a, b| {
        let key = |o: &OpenEnd| o.nearest.unwrap_or(f64::INFINITY);
        key(a)
            .total_cmp(&key(b))
            .then(a.at[0].total_cmp(&b.at[0]))
            .then(a.at[1].total_cmp(&b.at[1]))
    });
    out
}

/// The chain of pieces through piece `k`, each with whether it runs reversed, following
/// `k`'s direction; and whether it's a cycle (then it starts at `k`).
fn chain_through(k: usize, partner: &[Option<End>]) -> (Vec<(usize, bool)>, bool) {
    // Back from k's start to the chain's first piece.
    let mut begin = (k, false);
    let mut cycle = false;
    loop {
        let start = End {
            piece: begin.0,
            last: begin.1,
        };
        let Some(before) = partner[2 * start.piece + usize::from(start.last)] else {
            break;
        };
        // The piece before runs so that its last end (in the chain's direction) is `before`.
        let previous = (before.piece, !before.last);
        if previous.0 == k {
            cycle = true;
            begin = (k, false);
            break;
        }
        begin = previous;
    }
    let mut chain = vec![begin];
    loop {
        let (piece, reversed) = chain[chain.len() - 1];
        let Some(next) = partner[2 * piece + usize::from(!reversed)] else {
            break;
        };
        if next.piece == begin.0 {
            break;
        }
        chain.push((next.piece, next.last));
    }
    (chain, cycle)
}

/// The joined polyline of `chain`, and the widest gap it closed; None when the result
/// isn't a valid shape (a piece shorter than the gap collapsed).
fn build(
    chain: &[(usize, bool)],
    cycle: bool,
    candidates: &[&JoinPiece],
) -> Option<(Geometry, f64)> {
    let mut points: Vec<[f64; 2]> = Vec::new();
    let mut bulges: Vec<f64> = Vec::new();
    let mut widest: f64 = 0.0;
    for &(piece, reversed) in chain {
        let (mut p, mut b) = polyline_values(candidates[piece].geometry)?;
        if reversed {
            p.reverse();
            b.reverse();
            b.iter_mut().for_each(|x| *x = -*x);
        }
        if let Some(last) = points.last_mut() {
            widest = widest.max(distance(*last, p[0]));
            *last = midpoint(*last, p[0]);
            points.extend_from_slice(&p[1..]);
        } else {
            points = p;
        }
        bulges.extend(b);
    }
    if cycle {
        let last = points.pop()?;
        widest = widest.max(distance(last, points[0]));
        points[0] = midpoint(last, points[0]);
    }
    let mut geometry = Geometry::Polyline {
        closed: cycle,
        points,
        bulges,
        radii: Vec::new(),
    };
    enough_points(&mut geometry);
    let valid = matches!(geometry, Geometry::Polyline { closed, .. } if closed == cycle)
        && shape_problems(&geometry).is_empty();
    valid.then_some((geometry, widest))
}

/// The joined spline of `chain`: every piece's points in order, the meeting points made
/// one at their midpoint; and the widest gap it closed. None when the result isn't a valid
/// shape.
fn build_spline(
    chain: &[(usize, bool)],
    cycle: bool,
    candidates: &[&JoinPiece],
) -> Option<(Geometry, f64)> {
    let mut points: Vec<[f64; 2]> = Vec::new();
    let mut widest: f64 = 0.0;
    // The outer ends keep their directions; the joined ones go, the curve smooth there.
    let mut ends = chipload_core::spline::Ends::default();
    for (k, &(piece, reversed)) in chain.iter().enumerate() {
        let Geometry::Spline {
            points: p,
            ends: own,
            ..
        } = candidates[piece].geometry
        else {
            return None;
        };
        let mut p = p.clone();
        let mut own = *own;
        if reversed {
            p.reverse();
            own = crate::edit::reversed_ends(own);
        }
        if k == 0 {
            ends.start = own.start;
        }
        if k + 1 == chain.len() {
            ends.end = own.end;
        }
        if let Some(last) = points.last_mut() {
            widest = widest.max(distance(*last, p[0]));
            *last = midpoint(*last, p[0]);
            points.extend_from_slice(&p[1..]);
        } else {
            points = p;
        }
    }
    if cycle {
        let last = points.pop()?;
        widest = widest.max(distance(last, points[0]));
        points[0] = midpoint(last, points[0]);
        ends = chipload_core::spline::Ends::default();
    }
    let geometry = Geometry::Spline {
        closed: cycle,
        points,
        ends,
    };
    shape_problems(&geometry)
        .is_empty()
        .then_some((geometry, widest))
}

/// How far the old splines' curves lie from the joined spline's at most, mm: points every
/// [`MOVED_STEP_MM`] along each old curve, each measured to the new one.
fn curve_moved(old: &[&Geometry], joined: &Geometry) -> f64 {
    let curve = |geometry: &Geometry| -> Vec<chipload_core::Point> {
        match geometry {
            Geometry::Spline {
                closed,
                points,
                ends,
            } => {
                let points: Vec<chipload_core::Point> =
                    points.iter().map(|p| (p[0], p[1])).collect();
                let beziers = chipload_core::spline::beziers_with(&points, *closed, *ends);
                chipload_core::spline::flatten(&beziers, *closed, CHAIN_TOL_MM)
            }
            _ => Vec::new(),
        }
    };
    let new = curve(joined);
    let mut moved: f64 = 0.0;
    for geometry in old {
        for p in along(&curve(geometry), MOVED_STEP_MM) {
            moved = moved.max(distance_to_polyline(p, &new));
        }
    }
    moved
}

/// How far apart the points [`curve_moved`] measures lie along the old curves, mm.
const MOVED_STEP_MM: f64 = 0.5;

/// Points along a polyline every `step`, its ends included.
fn along(line: &[chipload_core::Point], step: f64) -> Vec<chipload_core::Point> {
    let mut out: Vec<chipload_core::Point> = line.first().copied().into_iter().collect();
    let mut carried = 0.0;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = math::hypot(b.0 - a.0, b.1 - a.1);
        let mut at = step - carried;
        while at < length {
            let t = at / length;
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
            at += step;
        }
        carried = length - (at - step);
    }
    out.extend(line.last().copied());
    out
}

/// The distance from `p` to the nearest point of a polyline.
fn distance_to_polyline(p: chipload_core::Point, line: &[chipload_core::Point]) -> f64 {
    line.windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let length2 = dx * dx + dy * dy;
            let t = if length2 > 0.0 {
                (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            math::hypot(p.0 - (a.0 + t * dx), p.1 - (a.1 + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}

/// An open polyline's points and bulges. Its rounded corners, if any, become arcs between
/// points of their own: a joined corner isn't one of its points any more
/// (docs/specs/polyline-radii.md §5). A spline is the lines and arcs it is cut with
/// (docs/specs/spline-polyline-join-tangents.md §3).
fn polyline_values(geometry: &Geometry) -> Option<(Vec<[f64; 2]>, Vec<f64>)> {
    match geometry {
        Geometry::Polyline {
            points,
            bulges,
            radii,
            closed,
        } if radii.iter().any(|&r| r != 0.0) => segment_values(&crate::rounded_polyline_segments(
            points, bulges, radii, *closed,
        )),
        Geometry::Polyline { points, bulges, .. } => Some((points.clone(), bulges.clone())),
        Geometry::Spline {
            points,
            closed,
            ends,
        } => segment_values(&crate::spline_segments_with(points, *closed, *ends)),
        _ => None,
    }
}

/// Open segments as polyline points and bulges.
fn segment_values(segments: &[PathSegment]) -> Option<(Vec<[f64; 2]>, Vec<f64>)> {
    let mut out_points: Vec<[f64; 2]> = Vec::new();
    let mut out_bulges = Vec::new();
    for segment in segments {
        let prim = segment.to_primitive();
        let start = prim.start();
        out_points.push([start.0, start.1]);
        out_bulges.push(match prim {
            chipload_core::primitives::Primitive::Line(_) => 0.0,
            chipload_core::primitives::Primitive::Arc(arc) => arc.bulge(),
        });
    }
    let end = segments.last()?.to_primitive().end();
    out_points.push([end.0, end.1]);
    Some((out_points, out_bulges))
}

fn end_point(geometry: &Geometry, last: bool) -> [f64; 2] {
    match geometry {
        Geometry::Polyline { points, .. } | Geometry::Spline { points, .. }
            if !points.is_empty() =>
        {
            if last {
                points[points.len() - 1]
            } else {
                points[0]
            }
        }
        _ => [f64::NAN, f64::NAN],
    }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    math::hypot(a[0] - b[0], a[1] - b[1])
}

fn midpoint(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ArcSegment, LineSegment};

    fn line(a: [f64; 2], b: [f64; 2]) -> PathSegment {
        PathSegment::Line(LineSegment { start: a, end: b })
    }

    fn arc(center: [f64; 2], radius: f64, start_angle: f64, sweep: f64) -> PathSegment {
        PathSegment::Arc(ArcSegment {
            center,
            radius,
            start_angle,
            sweep,
        })
    }

    fn open(points: Vec<[f64; 2]>) -> Geometry {
        Geometry::straight_polyline(false, points)
    }

    /// Every end point of `a` within `tol` of the matching one of `b`.
    fn same_path(a: &[PathSegment], b: &[PathSegment], tol: f64) {
        let ends = |s: &[PathSegment]| -> Vec<(f64, f64)> {
            s.iter()
                .flat_map(|s| {
                    let p = s.to_primitive();
                    [p.start(), p.end()]
                })
                .collect()
        };
        let (ea, eb) = (ends(a), ends(b));
        assert_eq!(ea.len(), eb.len(), "{a:?}\n{b:?}");
        for (p, q) in ea.iter().zip(&eb) {
            assert!(math::hypot(p.0 - q.0, p.1 - q.1) <= tol, "{p:?} vs {q:?}");
        }
    }

    #[test]
    fn a_circle_from_angle_0_stays_a_circle() {
        let drawn = path_to_drawn(&[arc([5.0, 6.0], 2.0, 0.0, TAU)]);
        assert_eq!(
            drawn,
            vec![Geometry::Circle {
                center: [5.0, 6.0],
                radius: 2.0
            }]
        );
    }

    #[test]
    fn a_turned_or_clockwise_circle_is_a_circle_too() {
        for (start, sweep) in [(1.0, TAU), (0.0, -TAU)] {
            let drawn = path_to_drawn(&[arc([0.0, 0.0], 2.0, start, sweep)]);
            assert_eq!(
                drawn,
                vec![Geometry::Circle {
                    center: [0.0, 0.0],
                    radius: 2.0
                }]
            );
        }
    }

    #[test]
    fn a_polyline_circle_of_two_half_circles_keeps_its_two_points() {
        let path = [arc([0.0, 0.0], 2.0, 0.0, PI), arc([0.0, 0.0], 2.0, PI, PI)];
        let drawn = path_to_drawn(&path);
        let [
            Geometry::Polyline {
                closed: true,
                points,
                bulges,
                ..
            },
        ] = &drawn[..]
        else {
            panic!("{drawn:?}");
        };
        assert_eq!(points.len(), 2);
        assert!(bulges.iter().all(|b| (b - 1.0).abs() < 1e-12));
        assert!(shape_problems(&drawn[0]).is_empty());
    }

    #[test]
    fn a_closed_polyline_of_two_straight_segments_is_refused() {
        let back_and_forth = Geometry::Polyline {
            closed: true,
            points: vec![[0.0, 0.0], [5.0, 0.0]],
            bulges: vec![0.0, 0.0],
            radii: Vec::new(),
        };
        assert!(!shape_problems(&back_and_forth).is_empty());
        let mut kept = back_and_forth.clone();
        enough_points(&mut kept);
        assert!(
            matches!(kept, Geometry::Polyline { closed: false, ref points, .. } if points.len() == 3)
        );
    }

    #[test]
    fn lines_and_arcs_keep_their_points() {
        let path = [
            line([0.0, 0.0], [10.0, 0.0]),
            arc([10.0, 5.0], 5.0, -PI / 2.0, PI / 2.0),
            line([15.0, 5.0], [0.0, 5.0]),
            line([0.0, 5.0], [0.0, 0.0]),
        ];
        let drawn = path_to_drawn(&path);
        assert_eq!(drawn.len(), 1);
        assert!(matches!(drawn[0], Geometry::Polyline { closed: true, .. }));
        let shape = crate::models::Shape {
            construction: false,
            id: 1,
            layer: "0".into(),
            name: None,
            geometry: drawn[0].clone(),
        };
        same_path(&shape.segments(), &path, 1e-9);
    }

    #[test]
    fn an_arc_over_a_half_circle_is_split_and_a_clockwise_one_keeps_its_way() {
        let path = [arc([0.0, 0.0], 3.0, 0.0, -1.5 * PI)];
        let drawn = path_to_drawn(&path);
        let Geometry::Polyline { points, bulges, .. } = &drawn[0] else {
            panic!();
        };
        assert_eq!(points.len(), 3);
        assert!(bulges.iter().all(|b| *b < 0.0 && b.abs() <= 1.0));
        let shape = crate::models::Shape {
            construction: false,
            id: 1,
            layer: "0".into(),
            name: None,
            geometry: drawn[0].clone(),
        };
        let segments = shape.segments();
        let sweep: f64 = segments
            .iter()
            .map(|s| match s {
                PathSegment::Arc(a) => a.sweep,
                PathSegment::Line(_) => 0.0,
            })
            .sum();
        assert!((sweep + 1.5 * PI).abs() < 1e-9);
    }

    #[test]
    fn a_half_circle_a_hair_over_pi_stays() {
        // A user's DXF (2026-10-25): a slot's end arc from 195.59° to 15.59° was dropped.
        for sweep in [PI + 1e-12, -PI - 1e-12] {
            let drawn = path_to_drawn(&[arc([1118.43, 619.9], 7.0, 3.4137, sweep)]);
            let [Geometry::Polyline { points, bulges, .. }] = &drawn[..] else {
                panic!("{drawn:?}");
            };
            assert_eq!(points.len(), 2);
            assert_eq!(bulges, &[sweep.signum()]);
        }
    }

    #[test]
    fn a_path_in_two_runs_is_two_polylines_and_tiny_segments_go() {
        let path = [
            line([0.0, 0.0], [10.0, 0.0]),
            line([10.0, 0.0], [10.0, 0.0005]),
            line([10.0, 0.0005], [10.0, 10.0]),
            line([20.0, 0.0], [30.0, 0.0]),
        ];
        let drawn = path_to_drawn(&path);
        assert_eq!(drawn.len(), 2);
        let Geometry::Polyline { points, .. } = &drawn[0] else {
            panic!();
        };
        assert_eq!(points, &vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
    }

    #[test]
    fn two_pieces_join_within_the_gap_and_not_beyond() {
        let a = open(vec![[0.0, 0.0], [10.0, 0.0]]);
        let b = open(vec![[10.03, 0.0], [20.0, 0.0]]);
        let pieces = [
            JoinPiece {
                id: 4,
                layer: "Cut",
                geometry: &b,
            },
            JoinPiece {
                id: 2,
                layer: "cut",
                geometry: &a,
            },
        ];
        let outcome = join(&pieces, DEFAULT_JOIN_GAP_MM);
        assert!(outcome.joined.is_empty());
        assert_eq!(outcome.open_ends.len(), 4);
        assert!((outcome.open_ends[0].nearest.unwrap() - 0.03).abs() < 1e-9);

        let outcome = join(&pieces, 0.05);
        assert_eq!(outcome.joined.len(), 1);
        let joined = &outcome.joined[0];
        assert_eq!(
            (joined.id, &joined.pieces[..], joined.closed),
            (2, &[2, 4][..], false)
        );
        let Geometry::Polyline { points, .. } = &joined.geometry else {
            panic!();
        };
        assert_eq!(points.len(), 3);
        assert!((points[1][0] - 10.015).abs() < 1e-12 && points[1][1] == 0.0);
        assert!((outcome.widest - 0.03).abs() < 1e-9);
    }

    #[test]
    fn reversed_pieces_turn_and_a_loop_closes() {
        // A square of four lines, the second and fourth drawn the other way, with gaps.
        let pieces = [
            open(vec![[0.0, 0.0], [10.0, 0.0]]),
            open(vec![[10.0, 10.0], [10.0, 0.004]]),
            open(vec![[10.0, 10.003], [0.0, 10.0]]),
            Geometry::Polyline {
                closed: false,
                points: vec![[0.0, 0.002], [0.0, 10.0]],
                bulges: vec![0.3],
                radii: Vec::new(),
            },
        ];
        let given: Vec<JoinPiece> = pieces
            .iter()
            .enumerate()
            .map(|(i, g)| JoinPiece {
                id: i as u64 + 1,
                layer: "0",
                geometry: g,
            })
            .collect();
        let outcome = join(&given, DEFAULT_JOIN_GAP_MM);
        assert_eq!(outcome.joined.len(), 1);
        let joined = &outcome.joined[0];
        assert!(joined.closed);
        assert_eq!(joined.pieces, vec![1, 2, 3, 4]);
        let Geometry::Polyline {
            closed,
            points,
            bulges,
            ..
        } = &joined.geometry
        else {
            panic!();
        };
        assert!(*closed);
        assert_eq!(points.len(), 4);
        assert_eq!(points[0], [0.0, 0.001]);
        assert_eq!(points[1], [10.0, 0.002]);
        // The fourth piece runs backwards: its bulge turns.
        assert_eq!(bulges, &vec![0.0, 0.0, 0.0, -0.3]);
        assert!(outcome.open_ends.is_empty());
    }

    #[test]
    fn a_branch_stays_open_and_other_layers_and_closed_shapes_dont_join() {
        let a = open(vec![[0.0, 0.0], [10.0, 0.0]]);
        let b = open(vec![[10.0, 0.001], [20.0, 0.0]]);
        let c = open(vec![[10.0, -0.001], [10.0, -10.0]]);
        let d = open(vec![[20.0, 0.002], [30.0, 0.0]]);
        let closed = Geometry::straight_polyline(true, vec![[30.0, 0.0], [40.0, 0.0], [35.0, 5.0]]);
        let pieces = [
            JoinPiece {
                id: 1,
                layer: "0",
                geometry: &a,
            },
            JoinPiece {
                id: 2,
                layer: "0",
                geometry: &b,
            },
            JoinPiece {
                id: 3,
                layer: "0",
                geometry: &c,
            },
            JoinPiece {
                id: 4,
                layer: "other",
                geometry: &d,
            },
            JoinPiece {
                id: 5,
                layer: "0",
                geometry: &closed,
            },
        ];
        let outcome = join(&pieces, DEFAULT_JOIN_GAP_MM);
        assert!(outcome.joined.is_empty());
        assert_eq!(outcome.branches.len(), 1);
    }

    #[test]
    fn the_same_pieces_in_any_order_join_the_same() {
        let shapes: Vec<Geometry> = (0..6)
            .map(|i| {
                let x = i as f64 * 10.0;
                open(vec![[x + 0.002 * (i % 3) as f64, 0.0], [x + 10.0, 0.0]])
            })
            .collect();
        let mut given: Vec<JoinPiece> = shapes
            .iter()
            .enumerate()
            .map(|(i, g)| JoinPiece {
                id: i as u64 + 10,
                layer: "0",
                geometry: g,
            })
            .collect();
        let first = join(&given, DEFAULT_JOIN_GAP_MM);
        given.reverse();
        assert_eq!(join(&given, DEFAULT_JOIN_GAP_MM), first);
        assert_eq!(first.joined.len(), 1);
        assert_eq!(first.joined[0].pieces, vec![10, 11, 12, 13, 14, 15]);
    }

    /// Splines alone, and splines mixed with polylines, join the same in any order
    /// (docs/specs/spline-polyline-join-tangents.md §7).
    #[test]
    fn splines_join_the_same_in_any_order() {
        for mixed in [false, true] {
            let shapes: Vec<Geometry> = (0..6)
                .map(|i| {
                    let x = i as f64 * 10.0;
                    let points = vec![
                        [x + 0.002 * (i % 3) as f64, 0.0],
                        [x + 5.0, 3.0],
                        [x + 10.0, 0.0],
                    ];
                    if mixed && i % 2 == 1 {
                        open(points)
                    } else {
                        Geometry::Spline {
                            ends: Default::default(),
                            closed: false,
                            points,
                        }
                    }
                })
                .collect();
            let mut given: Vec<JoinPiece> = shapes
                .iter()
                .enumerate()
                .map(|(i, g)| JoinPiece {
                    id: i as u64 + 10,
                    layer: "0",
                    geometry: g,
                })
                .collect();
            let first = join(&given, DEFAULT_JOIN_GAP_MM);
            given.reverse();
            assert_eq!(join(&given, DEFAULT_JOIN_GAP_MM), first);
            given.swap(1, 4);
            assert_eq!(join(&given, DEFAULT_JOIN_GAP_MM), first);
            assert_eq!(first.joined.len(), 1);
            let joined = &first.joined[0];
            assert_eq!(joined.pieces, vec![10, 11, 12, 13, 14, 15]);
            if mixed {
                assert!(matches!(joined.geometry, Geometry::Polyline { .. }));
                assert_eq!(joined.converted, vec![10, 12, 14]);
                assert_eq!(joined.moved, 0.0);
            } else {
                assert!(
                    matches!(&joined.geometry, Geometry::Spline { points, .. } if points.len() == 13)
                );
                assert!(joined.converted.is_empty());
                assert!(joined.moved > 0.1, "{}", joined.moved);
            }
        }
    }

    #[test]
    fn gaps_have_limits() {
        assert!(gap_allowed(DEFAULT_JOIN_GAP_MM));
        assert!(gap_allowed(MAX_JOIN_GAP_MM));
        assert!(!gap_allowed(0.0));
        assert!(!gap_allowed(1.5));
        assert!(!gap_allowed(f64::NAN));
    }
}
