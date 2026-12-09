// SPDX-License-Identifier: GPL-3.0-or-later
//! V-carving (docs/specs/v-carve.md). The checks here are written separately from the
//! planner: they measure the cone's circle at the surface against the drawn outline.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use chipload_core::math;
mod common;

use chipload_core::Point;
use chipload_core::chain::Contour;
use chipload_core::primitives::Primitive;
use chipload_toolpath::vcarve::{CarvePath, VBit, VcarvePlan, plan_vcarve};
use proptest::prelude::*;

/// How far the checks allow the cut to stray: the spec's tolerance, plus the gap between
/// the samples these checks take.
const TOL: f64 = 0.01;

fn bit(degrees: f64, tip: f64) -> VBit {
    VBit {
        angle: degrees.to_radians(),
        tip_diameter: tip,
        diameter: 50.0,
    }
}

fn carve(contours: &[Contour], bit: &VBit, max_depth: f64) -> VcarvePlan {
    let refs: Vec<&Contour> = contours.iter().collect();
    plan_vcarve(&refs, bit, max_depth, (0.0, 0.0), None, 0.0).unwrap()
}

// -- an independent geometry, for the checks

fn dist_to_prim(prim: &Primitive, p: Point) -> f64 {
    match prim {
        Primitive::Line(l) => {
            let (ax, ay) = l.start;
            let (bx, by) = l.end;
            let (dx, dy) = (bx - ax, by - ay);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 0.0 {
                (((p.0 - ax) * dx + (p.1 - ay) * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ((ax + t * dx - p.0).powi(2) + (ay + t * dy - p.1).powi(2)).sqrt()
        }
        Primitive::Arc(a) => {
            let angle = math::atan2(p.1 - a.center.1, p.0 - a.center.0);
            let from_start = if a.sweep >= 0.0 {
                (angle - a.start_angle).rem_euclid(std::f64::consts::TAU)
            } else {
                (a.start_angle - angle).rem_euclid(std::f64::consts::TAU)
            };
            let to_circle =
                (((p.0 - a.center.0).powi(2) + (p.1 - a.center.1).powi(2)).sqrt() - a.radius).abs();
            if from_start <= a.sweep.abs() {
                to_circle
            } else {
                let end = a.start_angle + a.sweep;
                let ends = [
                    (
                        a.center.0 + a.radius * math::cos(a.start_angle),
                        a.center.1 + a.radius * math::sin(a.start_angle),
                    ),
                    (
                        a.center.0 + a.radius * math::cos(end),
                        a.center.1 + a.radius * math::sin(end),
                    ),
                ];
                ends.iter()
                    .map(|e| ((e.0 - p.0).powi(2) + (e.1 - p.1).powi(2)).sqrt())
                    .fold(f64::INFINITY, f64::min)
            }
        }
    }
}

fn dist_to_outline(contours: &[Contour], p: Point) -> f64 {
    contours
        .iter()
        .flat_map(|c| c.parts.iter().map(|part| part.segment.prim))
        .map(|prim| dist_to_prim(&prim, p))
        .fold(f64::INFINITY, f64::min)
}

/// The contour as a ring with arcs split far finer than the import's chords (sag at most
/// a thousandth of TOL): a point between a chord and its arc is outside the shape, and
/// counting it in would turn the chords' sag into a miss.
fn fine_ring(contour: &Contour) -> Vec<Point> {
    let sag = TOL / 1000.0;
    let mut ring = Vec::new();
    for part in &contour.parts {
        let mut points = match part.segment.prim {
            Primitive::Line(l) => vec![l.start, l.end],
            Primitive::Arc(a) => {
                let step = 2.0 * math::acos((1.0 - sag / a.radius).clamp(-1.0, 1.0));
                let n = (a.sweep.abs() / step).ceil().max(1.0) as usize;
                (0..=n)
                    .map(|i| {
                        let t = a.start_angle + a.sweep * i as f64 / n as f64;
                        (
                            a.center.0 + a.radius * math::cos(t),
                            a.center.1 + a.radius * math::sin(t),
                        )
                    })
                    .collect()
            }
        };
        if part.reversed {
            points.reverse();
        }
        ring.extend(points.into_iter().skip(usize::from(!ring.is_empty())));
    }
    ring
}

/// Even-odd: inside the outer contour and outside its holes, with the real arcs.
fn inside(contours: &[Contour], p: Point) -> bool {
    let crossings: usize = contours
        .iter()
        .map(|c| {
            let ring = fine_ring(c);
            let n = ring.len();
            (0..n)
                .filter(|&i| {
                    let (a, b) = (ring[i], ring[(i + 1) % n]);
                    (a.1 > p.1) != (b.1 > p.1)
                        && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
                })
                .count()
        })
        .sum();
    crossings % 2 == 1
}

/// Every point of every path, and points between them, as (point, cut radius).
fn samples(paths: &[CarvePath], bit: &VBit, step: f64) -> Vec<(Point, f64)> {
    let mut out = Vec::new();
    for path in paths {
        for k in 0..path.points.len().saturating_sub(1) {
            let (a, b) = (path.points[k], path.points[k + 1]);
            let (da, db) = (path.depths[k], path.depths[k + 1]);
            let length = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            let n = (length / step).ceil().max(1.0) as usize;
            for i in 0..=n {
                let t = i as f64 / n as f64;
                let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                out.push((p, bit.radius_at(da + (db - da) * t)));
            }
        }
    }
    out
}

/// Rule 1 of spec §1: no cut's circle at the surface leaves the shape.
fn assert_no_gouge(contours: &[Contour], plan: &VcarvePlan, bit: &VBit) {
    for (p, r) in samples(&plan.paths, bit, 0.05) {
        let room = dist_to_outline(contours, p);
        assert!(
            inside(contours, p) || room <= TOL,
            "({:.4}, {:.4}) is outside the shape",
            p.0,
            p.1
        );
        assert!(
            r <= room + TOL,
            "the cut at ({:.4}, {:.4}) is {r:.4} wide, the outline {room:.4} away",
            p.0,
            p.1
        );
    }
}

/// Rule 2 of spec §1: every point of the shape is within reach of some cut (grid points
/// `spacing` apart). Returns the worst miss.
fn worst_miss(contours: &[Contour], plan: &VcarvePlan, bit: &VBit, spacing: f64) -> f64 {
    worst_miss_within(contours, plan, bit, spacing, f64::INFINITY)
}

/// [`worst_miss`] over the points no farther than `band` from the outline: the strip walls
/// reach when the floor between them is left.
fn worst_miss_within(
    contours: &[Contour],
    plan: &VcarvePlan,
    bit: &VBit,
    spacing: f64,
    band: f64,
) -> f64 {
    let cuts = samples(&plan.paths, bit, TOL / 2.0);
    let all: Vec<Point> = contours.iter().flat_map(|c| c.points()).collect();
    let lo = all.iter().fold((f64::INFINITY, f64::INFINITY), |a, p| {
        (a.0.min(p.0), a.1.min(p.1))
    });
    let hi = all
        .iter()
        .fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |a, p| {
            (a.0.max(p.0), a.1.max(p.1))
        });
    let mut worst = 0.0_f64;
    let mut y = lo.1 + spacing / 2.0;
    while y < hi.1 {
        let mut x = lo.0 + spacing / 2.0;
        while x < hi.0 {
            let g = (x, y);
            if inside(contours, g) && dist_to_outline(contours, g) <= band {
                let miss = cuts
                    .iter()
                    .map(|(p, r)| ((g.0 - p.0).powi(2) + (g.1 - p.1).powi(2)).sqrt() - r)
                    .fold(f64::INFINITY, f64::min);
                worst = worst.max(miss);
            }
            x += spacing;
        }
        y += spacing;
    }
    worst
}

fn deepest(plan: &VcarvePlan) -> f64 {
    plan.deepest
}

// -- exact cases (spec §10)

#[test]
fn a_rectangle_is_carved_along_its_centre_line_and_into_its_corners() {
    let shape = [common::rect(1, 0.0, 0.0, 10.0, 4.0)];
    let bit = bit(90.0, 0.0);
    let plan = carve(&shape, &bit, 10.0);
    // A 90° bit: depth = half the width.
    assert!((deepest(&plan) - 2.0).abs() < 1e-6, "{}", deepest(&plan));
    // The centre line from (2, 2) to (8, 2) at depth 2, and a branch into each corner.
    let points: Vec<(Point, f64)> = plan
        .paths
        .iter()
        .flat_map(|p| p.points.iter().copied().zip(p.depths.iter().copied()))
        .collect();
    for corner in [(0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (0.0, 4.0)] {
        assert!(
            points.iter().any(|(p, d)| {
                (p.0 - corner.0).abs() < 1e-6 && (p.1 - corner.1).abs() < 1e-6 && d.abs() < 1e-6
            }),
            "no cut into the corner {corner:?}: {points:?}"
        );
    }
    for x in [2.0, 8.0] {
        assert!(points.iter().any(|(p, d)| (p.0 - x).abs() < 1e-6
            && (p.1 - 2.0).abs() < 1e-6
            && (d - 2.0).abs() < 1e-6));
    }
    assert_no_gouge(&shape, &plan, &bit);
    assert!(worst_miss(&shape, &plan, &bit, 0.1) <= TOL);
    assert!(plan.notes.is_empty(), "{:?}", plan.notes);
}

#[test]
fn nearly_straight_arcs_are_carved_without_running_out_of_memory() {
    // Found by the rounded-shapes property: sides bowed by a bulge of -0.0018 (radius about
    // 2 m). The distance index boxed each arc by its whole circle and ran out of memory.
    let (w, h, bulge) = (
        15.229564116995071,
        7.237798519283311,
        -0.0017924511987609248,
    );
    let shape = vec![common::bulged(
        1,
        &[
            (0.0, 0.0, bulge),
            (w, 0.0, 0.0),
            (w, h, bulge),
            (0.0, h, 0.0),
        ],
    )];
    let bit = bit(60.0, 0.0);
    let plan = carve(&shape, &bit, 100.0);
    assert_no_gouge(&shape, &plan, &bit);
    assert!(worst_miss(&shape, &plan, &bit, 0.4) <= TOL);
}

#[test]
fn a_ring_is_one_circle_at_one_depth_without_spokes() {
    // A letter O: between circles of radius 10 and 6, the centre line is the circle of
    // radius 8, 2 mm from both.
    let shape = [
        common::circle_id(1, (0.0, 0.0), 10.0),
        common::circle_id(2, (0.0, 0.0), 6.0),
    ];
    let bit = bit(60.0, 0.0);
    let plan = carve(&shape, &bit, 10.0);
    let expected = 2.0 / math::tan((30.0f64).to_radians());
    assert_eq!(plan.paths.len(), 1, "one ring, no spokes");
    for (p, d) in plan.paths[0].points.iter().zip(&plan.paths[0].depths) {
        let r = (p.0 * p.0 + p.1 * p.1).sqrt();
        assert!((r - 8.0).abs() < 0.01, "off the centre circle: {r}");
        assert!(
            (d - expected).abs() < 0.02,
            "depth {d}, expected {expected}"
        );
    }
    assert_no_gouge(&shape, &plan, &bit);
    assert!(worst_miss(&shape, &plan, &bit, 0.25) <= TOL);
}

#[test]
fn a_region_with_a_hole_is_carved_round_it() {
    let shape = [
        common::rect(1, 0.0, 0.0, 20.0, 12.0),
        common::rect(2, 6.0, 4.0, 14.0, 8.0),
    ];
    let bit = bit(90.0, 0.0);
    let plan = carve(&shape, &bit, 10.0);
    // Widest between the outer corner and the hole's: at (a, a), a = 10 - √48.
    let widest = 10.0 - 48.0f64.sqrt();
    assert!((deepest(&plan) - widest).abs() < 1e-6, "{}", deepest(&plan));
    assert_no_gouge(&shape, &plan, &bit);
    assert!(worst_miss(&shape, &plan, &bit, 0.2) <= TOL);
}

#[test]
fn a_flat_tip_carves_shallower_and_leaves_the_corner_tips() {
    let shape = [common::rect(1, 0.0, 0.0, 10.0, 4.0)];
    let bit = bit(60.0, 0.2);
    let plan = carve(&shape, &bit, 10.0);
    let t = math::tan((30.0f64).to_radians());
    assert!((deepest(&plan) - (2.0 - 0.1) / t).abs() < 1e-6);
    assert_no_gouge(&shape, &plan, &bit);
    // Only the tips of the corners (where the width is under 0.2) aren't reached.
    assert!(worst_miss(&shape, &plan, &bit, 0.1) <= 0.1 / math::sin((45.0f64).to_radians()));
    assert!(
        plan.notes.is_empty(),
        "corner tips aren't reported: {:?}",
        plan.notes
    );
}

#[test]
fn a_stroke_wider_than_the_cap_gets_walls_and_its_floor_is_reported() {
    // 30 x 10, a 90° bit at most 2 deep: 4 wide at the surface (vcarve-wide-strokes.md §8).
    let shape = [common::rect(7, 0.0, 0.0, 30.0, 10.0)];
    let bit = bit(90.0, 0.0);
    let plan = carve(&shape, &bit, 2.0);
    assert!((deepest(&plan) - 2.0).abs() < 1e-9);
    assert_no_gouge(&shape, &plan, &bit);
    // The walls reach the outline all round: everything within 4 of it is cut.
    assert!(worst_miss_within(&shape, &plan, &bit, 0.25, 4.0 - TOL) <= TOL);
    // A closed wall 2 in from the outline, at 2 deep.
    let wall = plan
        .paths
        .iter()
        .find(|p| p.points.first() == p.points.last() && p.points.len() > 4)
        .expect("a closed wall");
    for (&p, &d) in wall.points.iter().zip(&wall.depths) {
        assert!((dist_to_outline(&shape, p) - 2.0).abs() <= TOL, "{p:?}");
        assert!((d - 2.0).abs() < 1e-9);
    }
    // No centre line down the middle, where the floor is: only the corner branches.
    for path in &plan.paths {
        for &p in &path.points {
            assert!(dist_to_outline(&shape, p) <= 2.0 + TOL, "{p:?}");
        }
    }
    // The floor left is a fact of the operation, not a warning.
    assert!(plan.notes.is_empty(), "{:?}", plan.notes);
    let note = plan
        .floor_left
        .as_ref()
        .expect("a floor-left note")
        .english();
    assert!(note.contains("contours #7"), "{note}");
    assert!(note.contains("floor pass"), "{note}");
}

/// Several wide strokes without a floor pass give one note, every contour in it, in order
/// (the user, 2026-11-07: "enough to say it once").
#[test]
fn several_wide_strokes_give_one_floor_note() {
    let shape = [
        common::rect(9, 0.0, 0.0, 40.0, 10.0),
        common::rect(2, 0.0, 20.0, 40.0, 10.0),
        common::rect(5, 0.0, 40.0, 40.0, 10.0),
    ];
    let bit = bit(90.0, 0.0);
    let plan = carve(&shape, &bit, 2.0);
    assert!(plan.notes.is_empty(), "{:?}", plan.notes);
    let note = plan
        .floor_left
        .as_ref()
        .expect("a floor-left note")
        .english();
    assert!(note.starts_with("contours #2, #5, #9: "), "{note}");
}

/// The share of the floor cleared with an end mill of `radius` (1 when nothing is left).
fn cleared(shape: &[Contour], bit: &VBit, cap: f64, radius: f64) -> f64 {
    let refs: Vec<&Contour> = shape.iter().collect();
    let plan = plan_vcarve(&refs, bit, cap, (0.0, 0.0), Some(radius), 0.0).unwrap();
    plan.floors.iter().map(|f| f.cleared).fold(1.0, f64::min)
}

#[test]
fn a_floor_pass_that_fits_leaves_nothing_and_one_too_wide_gets_a_hint() {
    // 40 x 10, a 90° bit at most 2 deep: the floor is 36 x 6 (vcarve-wide-strokes.md §8).
    let shape = [common::rect(7, 0.0, 0.0, 40.0, 10.0)];
    let bit = bit(90.0, 0.0);
    let refs: Vec<&Contour> = shape.iter().collect();
    // A 3 mm end mill fits: the V-bit cleans the corners, nothing is left.
    let fits = plan_vcarve(&refs, &bit, 2.0, (0.0, 0.0), Some(1.5), 0.0).unwrap();
    assert!(fits.floors.is_empty(), "{:?}", fits.floors);
    assert!(fits.notes.is_empty(), "{:?}", fits.notes);
    assert!(
        fits.floor_left.is_none(),
        "no floor-left note: {:?}",
        fits.floor_left
    );
    assert_no_gouge(&shape, &fits, &bit);
    // A 12 mm one doesn't fit: the hint is about the floor's width.
    let wide = plan_vcarve(&refs, &bit, 2.0, (0.0, 0.0), Some(6.0), 0.0).unwrap();
    assert_eq!(wide.floors.len(), 1, "{:?}", wide.floors);
    let floor = &wide.floors[0];
    assert_eq!(floor.contours, "#7");
    assert!(floor.cleared < 1.0);
    assert!(
        (5.0..=6.0).contains(&floor.largest),
        "largest {}",
        floor.largest
    );
    // The hint holds: an end mill of that size leaves nothing that counts.
    assert_eq!(cleared(&shape, &bit, 2.0, floor.largest / 2.0), 1.0);
    // The V-bit cleans along the centre line where the end mill can't reach.
    assert_no_gouge(&shape, &wide, &bit);
    assert!(
        wide.paths
            .iter()
            .flat_map(|p| &p.points)
            .any(|&p| dist_to_outline(&shape, p) > 4.0),
        "a clean-up down the middle"
    );
}

/// How high the floor stands at `p` above the cap, mm: the V-bit's cuts alone (the end mill
/// reaches nothing in these tests), each leaving the cone's flank beyond its tip, sampled
/// every 0.02 mm along the paths. Written separately from the planner.
fn standing_at(plan: &VcarvePlan, bit: &VBit, cap: f64, p: Point) -> f64 {
    let tip = bit.tip_diameter / 2.0;
    let slope = math::tan(bit.angle / 2.0);
    let mut deepest = 0.0f64;
    for path in &plan.paths {
        for (w, d) in path.points.windows(2).zip(&path.depths) {
            let len = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
            let n = (len / 0.02).ceil().max(1.0) as usize;
            for i in 0..=n {
                let t = i as f64 / n as f64;
                let q = (
                    w[0].0 + (w[1].0 - w[0].0) * t,
                    w[0].1 + (w[1].1 - w[0].1) * t,
                );
                let off = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
                deepest = deepest.max(d - (off - tip).max(0.0) / slope);
            }
        }
    }
    (cap - deepest).max(0.0)
}

#[test]
fn a_floor_too_narrow_for_the_end_mill_is_cleared_flat_by_rings() {
    // 40 x 10, a 90° bit with a 0.2 mm tip at most 2 deep: the floor is 36.2 x 6.2, too
    // narrow for a 12 mm end mill. The V-bit clears it in rings 0.3 mm apart
    // (vcarve-floor-cleanup.md §3), so nothing stands more than 0.05 mm
    // (FLOOR_RIDGE_MM) on it.
    let shape = [common::rect(7, 0.0, 0.0, 40.0, 10.0)];
    let bit = bit(90.0, 0.2);
    let refs: Vec<&Contour> = shape.iter().collect();
    let plan = plan_vcarve(&refs, &bit, 2.0, (0.0, 0.0), Some(6.0), 0.0).unwrap();
    assert_eq!(plan.cleanups.len(), 1, "{:?}", plan.cleanups);
    assert_eq!(plan.cleanups[0].contours, "#7");
    assert!((plan.cleanups[0].step - 0.3).abs() < 1e-9);
    assert_no_gouge(&shape, &plan, &bit);
    // The floor, a little in from its edges and out of its corners.
    let mut worst = (0.0, (0.0, 0.0));
    let mut y = 2.1;
    while y <= 7.9 {
        let mut x = 2.1;
        while x <= 37.9 {
            let high = standing_at(&plan, &bit, 2.0, (x, y));
            if high > worst.0 {
                worst = (high, (x, y));
            }
            x += 0.07;
        }
        y += 0.07;
    }
    assert!(
        worst.0 <= 0.05 + 0.005,
        "{:.3} stands at {:?}",
        worst.0,
        worst.1
    );
    // Without the floor pass the floor is left as it was: no rings.
    assert!(carve(&shape, &bit, 2.0).cleanups.is_empty());
}

#[test]
fn a_floor_the_end_mill_clears_gets_no_rings() {
    // A round floor: an end mill sweeps all of it.
    let shape = [common::circle_id(3, (0.0, 0.0), 10.0)];
    let bit = bit(90.0, 0.2);
    let refs: Vec<&Contour> = shape.iter().collect();
    let plan = plan_vcarve(&refs, &bit, 2.0, (0.0, 0.0), Some(3.0), 0.0).unwrap();
    assert!(plan.cleanups.is_empty(), "{:?}", plan.cleanups);
}

#[test]
fn the_bit_limits_the_depth_too() {
    // A 90° bit 6 mm across carves at most 3 mm deep.
    let shape = [common::rect(1, 0.0, 0.0, 30.0, 10.0)];
    let small = VBit {
        diameter: 6.0,
        ..bit(90.0, 0.0)
    };
    let plan = carve(&shape, &small, 10.0);
    assert!((deepest(&plan) - 3.0).abs() < 1e-9);
    assert!(
        plan.floor_left
            .as_ref()
            .is_some_and(|n| n.english().contains("reaches at most 3.000 mm deep")),
        "{:?}",
        plan.floor_left
    );
}

#[test]
fn a_neck_narrower_than_the_tip_is_reported() {
    // Two 6 × 6 squares joined by a 0.1 mm neck, 2 mm long; the tip is 0.4 mm.
    let shape = [common::polygon(&[
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 2.95),
        (8.0, 2.95),
        (8.0, 0.0),
        (14.0, 0.0),
        (14.0, 6.0),
        (8.0, 6.0),
        (8.0, 3.05),
        (6.0, 3.05),
        (6.0, 6.0),
        (0.0, 6.0),
    ])];
    let bit = bit(90.0, 0.4);
    let plan = carve(&shape, &bit, 10.0);
    assert_no_gouge(&shape, &plan, &bit);
    assert!(
        plan.notes
            .iter()
            .any(|n| n.english().contains("narrower than the tip")),
        "{:?}",
        plan.notes
    );
}

#[test]
fn arcs_and_lines_together() {
    // A rounded slot: a stadium 20 long, 6 wide.
    let shape = [common::bulged(
        1,
        &[
            (0.0, 0.0, 0.0),
            (20.0, 0.0, 1.0),
            (20.0, 6.0, 0.0),
            (0.0, 6.0, 1.0),
        ],
    )];
    let bit = bit(60.0, 0.0);
    let plan = carve(&shape, &bit, 20.0);
    let expected = 3.0 / math::tan((30.0f64).to_radians());
    assert!(
        (deepest(&plan) - expected).abs() < 0.02,
        "{}",
        deepest(&plan)
    );
    assert_no_gouge(&shape, &plan, &bit);
    assert!(worst_miss(&shape, &plan, &bit, 0.2) <= TOL);
}

// -- property test (spec §10)

fn star(points: usize, outer: f64, inner: f64, turn: f64) -> Contour {
    let ring: Vec<Point> = (0..2 * points)
        .map(|i| {
            let r = if i % 2 == 0 { outer } else { inner };
            let a = turn + std::f64::consts::PI * i as f64 / points as f64;
            (r * math::cos(a), r * math::sin(a))
        })
        .collect();
    common::polygon(&ring)
}

proptest! {
    #![proptest_config(common::proptest_config(24))]

    #[test]
    fn stars_are_carved_without_gouging_and_completely(
        points in 3usize..8,
        outer in 6.0f64..14.0,
        ratio in 0.3f64..0.8,
        turn in 0.0f64..1.0,
        angle in 30.0f64..120.0,
    ) {
        let shape = [star(points, outer, outer * ratio, turn)];
        let bit = bit(angle, 0.0);
        let plan = carve(&shape, &bit, 100.0);
        assert_no_gouge(&shape, &plan, &bit);
        let miss = worst_miss(&shape, &plan, &bit, 0.4);
        prop_assert!(miss <= TOL, "missed by {miss}");
    }

    #[test]
    fn rounded_shapes_are_carved_without_gouging_and_completely(
        w in 4.0f64..20.0,
        h in 4.0f64..20.0,
        bulge in -0.6f64..0.6,
        hole in proptest::bool::ANY,
    ) {
        // A rectangle with bulged sides, maybe with a round hole in the middle. Sides bowed
        // inwards stay apart: their sag (bulge × w / 2) is under a third of the height.
        let bulge = bulge.max(-0.6 * h / w);
        let mut shape = vec![common::bulged(
            1,
            &[(0.0, 0.0, bulge), (w, 0.0, 0.0), (w, h, bulge), (0.0, h, 0.0)],
        )];
        let r = w.min(h) / 5.0;
        if hole {
            shape.push(common::circle_id(2, (w / 2.0, h / 2.0), r));
        }
        let bit = bit(60.0, 0.0);
        let plan = carve(&shape, &bit, 100.0);
        assert_no_gouge(&shape, &plan, &bit);
        let miss = worst_miss(&shape, &plan, &bit, 0.4);
        prop_assert!(miss <= TOL, "missed by {miss}");
    }

    /// A smaller end mill never clears less of a floor (vcarve-wide-strokes.md §8).
    #[test]
    fn a_smaller_end_mill_never_clears_less(
        points in 3usize..7,
        outer in 8.0f64..14.0,
        ratio in 0.4f64..0.7,
        angle in 60.0f64..100.0,
        small in 0.3f64..2.0,
        more in 0.1f64..3.0,
    ) {
        let shape = [star(points, outer, outer * ratio, 0.3)];
        let bit = bit(angle, 0.0);
        let (a, b) = (cleared(&shape, &bit, 0.8, small), cleared(&shape, &bit, 0.8, small + more));
        prop_assert!(a >= b - 0.02, "{} mm clears {}, {} mm clears {}", small, a, small + more, b);
    }

    /// With a floor pass whose end mill doesn't fit everywhere: the V-bit's rings over the
    /// floor never gouge the outline (vcarve-floor-cleanup.md §5).
    #[test]
    fn rings_over_a_floor_never_gouge(
        points in 3usize..7,
        outer in 8.0f64..14.0,
        ratio in 0.4f64..0.7,
        angle in 60.0f64..100.0,
        tip in 0.0f64..0.4,
        radius in 0.5f64..4.0,
    ) {
        let shape = [star(points, outer, outer * ratio, 0.3)];
        let bit = bit(angle, tip);
        let refs: Vec<&Contour> = shape.iter().collect();
        let plan = plan_vcarve(&refs, &bit, 0.8, (0.0, 0.0), Some(radius), 0.0).unwrap();
        assert_no_gouge(&shape, &plan, &bit);
    }

    /// Too wide for the depth: walls, no gouge, and everything within the walls' reach
    /// (twice the cut's radius at the surface) of the outline is cut
    /// (vcarve-wide-strokes.md §8).
    #[test]
    fn wide_shapes_get_walls_without_gouging(
        points in 3usize..8,
        outer in 8.0f64..16.0,
        ratio in 0.4f64..0.8,
        turn in 0.0f64..1.0,
        angle in 30.0f64..120.0,
        tip in 0.0f64..0.5,
        cap in 0.3f64..1.5,
    ) {
        let shape = [star(points, outer, outer * ratio, turn)];
        let bit = bit(angle, tip);
        let plan = carve(&shape, &bit, cap);
        assert_no_gouge(&shape, &plan, &bit);
        let band = 2.0 * bit.radius_at(cap) - tip;
        let miss = worst_miss_within(&shape, &plan, &bit, 0.4, band - TOL);
        // Corner tips narrower than a flat tip are never reached (v-carve.md §1).
        let corner_tip = tip / 2.0 / math::sin(std::f64::consts::PI / points as f64 / 2.0);
        prop_assert!(miss <= TOL + corner_tip, "missed by {miss}");
    }
}

// -- the operation in a job (plan_job)

/// A V-carve 0.5 to `end_depth` mm deep in `passes` passes.
fn vcarve_job(tool: serde_json::Value, end_depth: f64, passes: u32) -> chipload_job::Job {
    use chipload_job::migrations::migrate;
    let mut job = chipload_job::parse_job(
        migrate(serde_json::json!({
            "schema_version": 21, // written as v21 JSON: migrated into one part
            "drawing": {"shapes": [], "next_shape_id": 1, "dxfs": []},
            "stock": {"x": 300, "y": 200, "thickness": 18, "origin": "bottom_left",
                      "max_overcut": 0.5},
            "machine": {"post": "grbl", "safe_z": 5, "spindle": "cw", "tool_change": "files"},
            "tools": [tool],
            "operations": [{"type": "vcarve", "select": {"layer": "L"}, "tool": 1,
                            "start_depth": 0.5, "end_depth": end_depth,
                            "feed": 1000, "plunge_feed": 300}],
        }))
        .unwrap(),
        "test.json",
    )
    .unwrap();
    if let chipload_job::Operation::Vcarve(v) = &mut job.operations[0] {
        v.passes = passes;
    }
    job
}

fn vbit_tool(tip: Option<f64>) -> serde_json::Value {
    serde_json::json!({"id": 1, "type": "vbit", "diameter": 20, "rpm": 18000,
                       "angle": std::f64::consts::FRAC_PI_2, "tip_diameter": tip})
}

#[test]
fn a_vcarve_needs_a_vbit_with_an_angle() {
    let shape = [common::rect(1, 0.0, 0.0, 10.0, 4.0)];
    let endmill = serde_json::json!({"id": 1, "diameter": 6, "rpm": 18000});
    let err = chipload_toolpath::plan_job(&vcarve_job(endmill, 10.0, 1), &shape).unwrap_err();
    assert!(err.to_string().contains("needs a V-bit"), "{err}");
    let no_angle = serde_json::json!({"id": 1, "type": "vbit", "diameter": 6, "rpm": 18000});
    let err = chipload_toolpath::plan_job(&vcarve_job(no_angle, 10.0, 1), &shape).unwrap_err();
    assert!(err.to_string().contains("no angle"), "{err}");
    let plan = chipload_toolpath::plan_job(&vcarve_job(vbit_tool(None), 10.0, 1), &shape).unwrap();
    assert!(
        plan.notes.iter().any(|n| n.contains("takes it as pointed")),
        "{:?}",
        plan.notes
    );
    let plan =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 10.0, 1), &shape).unwrap();
    assert!(plan.notes.is_empty(), "{:?}", plan.notes);
}

/// Every feed move as (from, to) in X, Y, Z.
fn feed_moves(program: &chipload_toolpath::model::Program) -> Vec<([f64; 3], [f64; 3])> {
    use chipload_toolpath::model::MoveKind;
    let mut at = [0.0, 0.0, program.safe_z];
    let mut out = Vec::new();
    for m in &program.moves {
        let next = [
            m.x.unwrap_or(at[0]),
            m.y.unwrap_or(at[1]),
            m.z.unwrap_or(at[2]),
        ];
        if m.kind == MoveKind::Feed {
            out.push((at, next));
        }
        at = next;
    }
    out
}

#[test]
fn passes_go_down_in_steps_and_never_recut() {
    // 90° bit, 10 × 4 rectangle: 2 mm deep below the surface at 0.5 mm.
    let shape = [common::rect(1, 0.0, 0.0, 10.0, 4.0)];
    let one =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 3.0, 1), &shape).unwrap();
    let stepped =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 3.0, 4), &shape).unwrap();
    let lowest = |moves: &[([f64; 3], [f64; 3])]| {
        moves
            .iter()
            .map(|(_, b)| b[2])
            .fold(f64::INFINITY, f64::min)
    };
    let (single, passes) = (feed_moves(&one.program), feed_moves(&stepped.program));
    assert!((lowest(&single) + 2.5).abs() < 1e-9, "{}", lowest(&single));
    assert!((lowest(&passes) + 2.5).abs() < 1e-9);
    // Four passes of equal load (v-carve.md decision 12) sharing the depth carved, 2 below
    // the surface (the end depth, 2.5, is only the limit; the review of 2026-11-22): pass k
    // at 0.5 + 2 × √(k / 4) below the top.
    let levels: Vec<f64> = passes
        .iter()
        .filter(|(a, b)| a[2] == b[2] && (a[0] != b[0] || a[1] != b[1]))
        .map(|(_, b)| b[2])
        .collect();
    for z in [
        -0.5 - 1.0,
        -0.5 - 2.0 * 0.5_f64.sqrt(),
        -0.5 - 2.0 * 0.75_f64.sqrt(),
        -2.5,
    ] {
        assert!(
            levels.iter().any(|l| (l - z).abs() < 1e-9),
            "{z} in {levels:?}"
        );
    }
    // A move cut at full depth in one pass is never cut again at that depth.
    let horizontal: Vec<&([f64; 3], [f64; 3])> = passes
        .iter()
        .filter(|(a, b)| a != b && a[2] == b[2])
        .collect();
    for (i, x) in horizontal.iter().enumerate() {
        for y in &horizontal[i + 1..] {
            assert!(x != y, "cut twice: {x:?}");
        }
    }
    // Nothing above the carved surface is cut; nothing goes below 2.5.
    for (_, b) in &passes {
        assert!(b[2] <= -0.5 + 1e-9 || b[2] >= 5.0 - 1e-9, "{b:?}");
    }
}

/// Each area gets all its passes before the tool moves to the next, the nearest first
/// (v-carve.md decision 13; the user, 2026-10-31: "a lot of back and forth").
#[test]
fn each_area_is_finished_before_the_next() {
    // Two rectangles, the far one first in the drawing: the near one is cut first.
    let shape = [
        common::rect(1, 50.0, 0.0, 60.0, 4.0),
        common::rect(2, 20.0, 0.0, 30.0, 4.0),
    ];
    let plan =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 3.0, 3), &shape).unwrap();
    // The area each feed move cuts in, in cut order: once into the far one, never back.
    let areas: Vec<bool> = feed_moves(&plan.program)
        .iter()
        .filter(|(a, b)| a[0] != b[0] || a[1] != b[1])
        .map(|(_, b)| b[0] > 40.0)
        .collect();
    assert!(!areas[0], "the nearer area first");
    let switches = areas.windows(2).filter(|w| w[0] != w[1]).count();
    assert_eq!(switches, 1, "one move from the first area to the second");
    // Both areas get the same passes, three sharing the 2 the 4 wide rectangle is deep
    // below the surface at 0.5: 0.5 + 2 × √(k / 3) below the top.
    let levels = |far: bool| {
        let mut zs: Vec<i64> = feed_moves(&plan.program)
            .iter()
            .filter(|(a, b)| (b[0] > 40.0) == far && a[2] == b[2] && a[0] != b[0])
            .map(|(_, b)| (b[2] * 1000.0).round() as i64)
            .collect();
        zs.sort_unstable();
        zs.dedup();
        zs
    };
    assert_eq!(levels(false), levels(true));
    assert_eq!(levels(false), [-2500, -2133, -1655]);
}

/// Depth passes remove equal cross-sections (v-carve.md decision 12): the last exactly the
/// depth, and a V groove's area (depth²) grows by the same amount each pass.
#[test]
fn passes_remove_equal_areas() {
    use chipload_toolpath::vcarve::carve_levels;
    // The user's example: 5 mm in 6 passes.
    let levels = carve_levels(5.0, 6, None);
    assert_eq!(levels.len(), 6);
    let rounded: Vec<f64> = levels.iter().map(|l| (l * 100.0).round() / 100.0).collect();
    assert_eq!(rounded, [2.04, 2.89, 3.54, 4.08, 4.56, 5.0]);
    for (depth, passes) in [(3.0, 3), (3.5, 4), (6.0, 100), (0.5, 2)] {
        let levels = carve_levels(depth, passes, None);
        assert_eq!(levels.len(), passes as usize);
        assert_eq!(*levels.last().unwrap(), depth);
        let area = levels[0] * levels[0];
        let mut before = 0.0;
        for level in &levels {
            assert!(((level * level - before) - area).abs() < 1e-9, "{levels:?}");
            before = level * level;
        }
    }
    // One pass, and 0 taken as one.
    assert_eq!(carve_levels(3.0, 1, None), [3.0]);
    assert_eq!(carve_levels(3.0, 0, None), [3.0]);
}

/// An ordinary step down (vcarve-step-down.md): equal steps none deeper than it, the last
/// exactly the depth, as a pocket's; the count of passes doesn't matter then.
#[test]
fn a_step_down_gives_equal_steps() {
    use chipload_toolpath::vcarve::carve_levels;
    let rounded = |levels: Vec<f64>| -> Vec<f64> {
        levels.iter().map(|l| (l * 100.0).round() / 100.0).collect()
    };
    assert_eq!(rounded(carve_levels(5.0, 6, Some(2.0))), [1.67, 3.33, 5.0]);
    assert_eq!(rounded(carve_levels(5.0, 1, Some(2.5))), [2.5, 5.0]);
    // A step of the whole depth or more: one pass.
    assert_eq!(carve_levels(3.0, 4, Some(3.0)), [3.0]);
    assert_eq!(carve_levels(3.0, 4, Some(10.0)), [3.0]);
    // Just over a whole number of steps: no extra pass for the last speck.
    assert_eq!(carve_levels(4.0005, 1, Some(2.0)).len(), 2);
    for (depth, step) in [(3.0, 0.7), (6.0, 0.06), (0.5, 0.2)] {
        let levels = carve_levels(depth, 1, Some(step));
        assert_eq!(*levels.last().unwrap(), depth);
        let mut before = 0.0;
        for level in &levels {
            assert!(level - before <= step + 1e-9, "{levels:?}");
            before = *level;
        }
    }
}

/// How many cuts a program has: lifts to safe Z after cutting.
fn lifts(program: &chipload_toolpath::model::Program) -> usize {
    use chipload_toolpath::model::MoveKind;
    let mut cutting = false;
    let mut count = 0;
    for m in &program.moves {
        if m.kind == MoveKind::Feed {
            cutting = true;
        } else if m.z.is_some_and(|z| z >= program.safe_z - 1e-9) && cutting {
            count += 1;
            cutting = false;
        }
    }
    count
}

/// docs/specs/vcarve-fewer-lifts.md: a rectangle's four corner branches (4.2 mm each) are
/// cut out and back from the centre line, not as cuts of their own, and every later pass
/// is one run through the groove already cut. The carve is the same.
#[test]
fn corners_are_cut_out_and_back_and_passes_go_on_through_the_groove() {
    // 90° bit, 30 × 6: the centre line 3 mm deep, its corner branches 3√2 long.
    let shape = [common::rect(1, 0.0, 0.0, 30.0, 6.0)];
    let one =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 3.5, 1), &shape).unwrap();
    assert_eq!(lifts(&one.program), 1, "one cut: the corners out and back");
    let three =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 3.5, 3), &shape).unwrap();
    assert_eq!(lifts(&three.program), 3, "one run a pass");
    // Every point reached at the end is as deep as one pass cuts it: the deepest Z at each
    // XY point is the same (all four corners reached, the centre at 3 below the surface).
    let deepest = |plan: &chipload_toolpath::plan::Plan| {
        let mut at: std::collections::BTreeMap<(i64, i64), i64> = Default::default();
        for (_, b) in feed_moves(&plan.program) {
            let key = (
                (b[0] * 1000.0).round() as i64,
                (b[1] * 1000.0).round() as i64,
            );
            let z = (b[2] * 1000.0).round() as i64;
            let e = at.entry(key).or_insert(z);
            *e = (*e).min(z);
        }
        at
    };
    let (a, b) = (deepest(&one), deepest(&three));
    for (key, z) in &a {
        if let Some(w) = b.get(key) {
            assert_eq!(z, w, "at {key:?}");
        }
    }
    for corner in [(0, 0), (30_000, 0), (30_000, 6_000), (0, 6_000)] {
        assert!(
            a.contains_key(&corner) && b.contains_key(&corner),
            "{corner:?}"
        );
    }
    // A link never goes below what is cut: nothing below the surface outside the strokes'
    // own depth (the bottom at 3.5 below the top).
    for (_, b) in feed_moves(&three.program) {
        assert!(b[2] >= -3.5 - 1e-9, "{b:?}");
    }
}

/// docs/specs/vcarve-smooth.md §3: a kink turning less than *Ignore kinks* gets no branch;
/// a real corner keeps its branch at any setting up to 90°.
#[test]
fn kinks_under_the_angle_get_no_branch() {
    // 30 × 6, the top edge bent 15° outwards in its middle: a kink at (15, 6 + 15·tan 7.5°).
    let rise = 15.0 * math::tan(7.5_f64.to_radians());
    let kink = (15.0, 6.0 + rise);
    let shape = [common::polygon_id(
        1,
        &[(0.0, 0.0), (30.0, 0.0), (30.0, 6.0), kink, (0.0, 6.0)],
    )];
    let refs: Vec<&Contour> = shape.iter().collect();
    let bit = bit(60.0, 0.0);
    let reaches = |plan: &VcarvePlan, at: Point, within: f64| {
        plan.paths
            .iter()
            .flat_map(|p| p.points.iter())
            .any(|p| ((p.0 - at.0).powi(2) + (p.1 - at.1).powi(2)).sqrt() < within)
    };
    let every = plan_vcarve(&refs, &bit, 10.0, (0.0, 0.0), None, 0.0).unwrap();
    assert!(reaches(&every, kink, 0.2), "at 0° the kink has its branch");
    let kinks = plan_vcarve(&refs, &bit, 10.0, (0.0, 0.0), None, 20f64.to_radians()).unwrap();
    assert!(!reaches(&kinks, kink, 1.0), "at 20° it has none");
    assert_no_gouge(&shape, &kinks, &bit);
    // The bottom corners turn 90°: kept at 90. (The top ones turn 82.5°, the top edge
    // sloping: they go at 90.)
    let most = plan_vcarve(&refs, &bit, 10.0, (0.0, 0.0), None, 90f64.to_radians()).unwrap();
    for corner in [(0.0, 0.0), (30.0, 0.0)] {
        assert!(reaches(&most, corner, 0.2), "{corner:?}");
    }
    assert!(!reaches(&most, (30.0, 6.0), 0.2));
    // What the kink's branch leaves: at most r(1/cos(θ/2) − 1), r the cut's radius there.
    let r = 3.0;
    let left = r * (1.0 / math::cos(7.5_f64.to_radians()) - 1.0);
    assert!(
        worst_miss(&shape, &kinks, &bit, 0.1) <= left + TOL,
        "{} > {left}",
        worst_miss(&shape, &kinks, &bit, 0.1)
    );
}

/// The user, 2026-11-01: a traced logo at 20° lost one leg of its "H". A stroke whose end is
/// rounded with kinks (a traced end) has its centre line end in a kink: that branch is the
/// whole stroke, which must stay; only what a kink's sliver allows may go.
#[test]
fn a_stroke_ending_in_kinks_keeps_its_centre_line() {
    // 4 × 30, square at the bottom, the top a half circle of 12 chords (15° kinks).
    let mut points = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 30.0)];
    for k in 1..12 {
        let a = std::f64::consts::PI * f64::from(k) / 12.0;
        points.push((2.0 + 2.0 * math::cos(a), 30.0 + 2.0 * math::sin(a)));
    }
    points.push((0.0, 30.0));
    let shape = [common::polygon_id(1, &points)];
    let refs: Vec<&Contour> = shape.iter().collect();
    let bit = bit(60.0, 0.0);
    let plan = plan_vcarve(&refs, &bit, 10.0, (0.0, 0.0), None, 20f64.to_radians()).unwrap();
    // Near a cut's line (a straight cut has points at its ends only).
    let reaches = |at: Point| {
        samples(&plan.paths, &bit, 0.1)
            .iter()
            .any(|(p, _)| ((p.0 - at.0).powi(2) + (p.1 - at.1).powi(2)).sqrt() < 0.2)
    };
    for y in [5.0, 15.0, 25.0] {
        assert!(reaches((2.0, y)), "the centre line at y = {y}");
    }
    assert!(worst_miss(&shape, &plan, &bit, 0.2) < 0.2);
}

// -- the moves as written (the review of 2026-11-22): what goes into the G-code, joined
// through grooves already cut and split into passes, not the planned paths

/// Rule 1 of spec §1 on the moves `vcarve_moves` writes: rapids sideways only at safe Z, no
/// feed below the last level or past the cone, and the cone's circle at the outline inside
/// the shape (an outline `below` the surface: an inlay's plug).
fn assert_moves_ok(contours: &[Contour], plan: &VcarvePlan, bit: &VBit, levels: &[f64]) {
    assert_moves_ok_below(contours, plan, bit, levels, 0.0)
}

fn assert_moves_ok_below(
    contours: &[Contour],
    plan: &VcarvePlan,
    bit: &VBit,
    levels: &[f64],
    below: f64,
) {
    use chipload_toolpath::model::MoveKind;
    let (surface, safe) = (-0.5, 5.0);
    let moves = chipload_toolpath::vcarve::vcarve_moves(
        &plan.area_walks(),
        levels,
        surface,
        safe,
        1000.0,
        300.0,
    );
    let deepest = *levels.last().unwrap();
    let mut at = (f64::NAN, f64::NAN, safe);
    for m in &moves {
        let to = (
            m.x.unwrap_or(at.0),
            m.y.unwrap_or(at.1),
            m.z.unwrap_or(at.2),
        );
        match m.kind {
            MoveKind::Rapid => {
                if m.x.is_some() || m.y.is_some() {
                    assert!((at.2 - safe).abs() < 1e-9, "rapid XY at z {}", at.2);
                }
            }
            _ => {
                if at.0.is_nan() {
                    at = to;
                    continue;
                }
                let len = ((to.0 - at.0).powi(2) + (to.1 - at.1).powi(2)).sqrt();
                let n = (len / 0.05).ceil().max(1.0) as usize;
                for i in 0..=n {
                    let t = i as f64 / n as f64;
                    let p = (at.0 + (to.0 - at.0) * t, at.1 + (to.1 - at.1) * t);
                    let depth = surface - (at.2 + (to.2 - at.2) * t);
                    assert!(depth <= deepest + 1e-6, "depth {depth} below {deepest}");
                    assert!(depth <= bit.deepest() + 1e-6, "past the cone");
                    if depth <= 1e-6 {
                        continue;
                    }
                    let r = bit.radius_at(depth - below);
                    let room = dist_to_outline(contours, p);
                    assert!(inside(contours, p) || room <= TOL, "outside at {p:?}");
                    assert!(
                        r <= room + TOL,
                        "move gouges at {p:?}: cut {r:.4} room {room:.4} depth {depth:.4}"
                    );
                }
            }
        }
        at = to;
    }
}

proptest! {
    #![proptest_config(common::proptest_config(48))]

    #[test]
    fn the_written_moves_never_gouge(
        points in 3usize..8,
        outer in 6.0f64..16.0,
        ratio in 0.3f64..0.8,
        turn in 0.0f64..1.0,
        angle in 30.0f64..120.0,
        tip in prop_oneof![Just(0.0), 0.05f64..0.8],
        cap in 0.3f64..20.0,
        passes in 1u32..5,
        step in prop_oneof![Just(None), (0.2f64..3.0).prop_map(Some)],
        dia in prop_oneof![Just(50.0), 1.0f64..8.0],
    ) {
        let shape = [star(points, outer, outer * ratio, turn)];
        let mut bit = bit(angle, tip);
        bit.diameter = dia.max(tip + 0.1);
        let plan = carve(&shape, &bit, cap);
        let levels = chipload_toolpath::vcarve::carve_levels(cap, passes, step);
        assert_moves_ok(&shape, &plan, &bit, &levels);
    }
}

proptest! {
    #![proptest_config(common::proptest_config(32))]

    #[test]
    fn the_written_moves_of_rounded_shapes_and_plugs_never_gouge(
        w in 4.0f64..20.0,
        h in 4.0f64..20.0,
        bulge in -0.6f64..0.6,
        hole in proptest::bool::ANY,
        angle in 30.0f64..120.0,
        tip in prop_oneof![Just(0.0), 0.05f64..0.8],
        cap in 0.3f64..20.0,
        passes in 1u32..5,
        below in prop_oneof![Just(0.0), 0.2f64..3.0],
    ) {
        let bulge = bulge.max(-0.6 * h / w);
        let mut shape = vec![common::bulged(
            1,
            &[(0.0, 0.0, bulge), (w, 0.0, 0.0), (w, h, bulge), (0.0, h, 0.0)],
        )];
        if hole {
            shape.push(common::circle_id(2, (w / 2.0, h / 2.0), w.min(h) / 5.0));
        }
        let bit = bit(angle, tip);
        let refs: Vec<&Contour> = shape.iter().collect();
        let plan = chipload_toolpath::vcarve::plan_vcarve_at(&refs, &bit, cap, (0.0, 0.0), None, 0.0, below).unwrap();
        let levels = chipload_toolpath::vcarve::carve_levels(cap + below, passes, None);
        assert_moves_ok_below(&shape, &plan, &bit, &levels, below);
    }
}

// -- the review's findings (2026-11-22)

/// The passes share the depth the carve goes to, not a generous end depth: a 10 × 4
/// rectangle with a 90° bit is 2 deep, so with the end depth 10 below the surface its 3
/// passes go to 2 × √(1/3), 2 × √(2/3) and 2 below the surface, and a fact says so.
#[test]
fn passes_share_the_depth_carved_not_the_end_depth() {
    let shape = [common::rect(1, 0.0, 0.0, 10.0, 4.0)];
    let plan =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 10.5, 3), &shape).unwrap();
    let mut levels: Vec<i64> = feed_moves(&plan.program)
        .iter()
        .filter(|(a, b)| a[2] == b[2] && (a[0] != b[0] || a[1] != b[1]))
        .map(|(_, b)| (b[2] * 1000.0).round() as i64)
        .collect();
    levels.sort_unstable();
    levels.dedup();
    let expected: Vec<i64> = [1.0, 2.0f64 / 3.0, 1.0 / 3.0]
        .iter()
        .map(|share: &f64| ((-0.5 - 2.0 * share.sqrt()) * 1000.0).round() as i64)
        .collect();
    assert_eq!(levels, expected);
    assert!(
        plan.facts
            .iter()
            .any(|f| f.text.contains("its 3 passes share")),
        "{:?}",
        plan.facts
    );
    // Set to the depth carved, no such fact.
    let plan =
        chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), 2.5, 3), &shape).unwrap();
    assert!(!plan.facts.iter().any(|f| f.text.contains("passes share")));
}

/// The end depth is a limit: past the stock and its overcut it isn't refused, nor warned
/// about, when the carve stays in the stock; a carve that does go too deep is refused.
#[test]
fn the_depth_carved_is_checked_against_the_stock_not_the_end_depth() {
    let shape = [common::rect(1, 0.0, 0.0, 10.0, 4.0)];
    // Stock 18 thick, overcut 0.5: an end depth of 18.4 or 30, a carve 2.5 deep.
    for end in [18.4, 30.0] {
        let plan =
            chipload_toolpath::plan_job(&vcarve_job(vbit_tool(Some(0.0)), end, 1), &shape).unwrap();
        assert!(
            !plan.notes.iter().any(|n| n.text.contains("spoilboard")),
            "{end}: {:?}",
            plan.notes
        );
    }
    // From 17 down, 2 deep: 19, more than 0.5 below the stock.
    let mut job = vcarve_job(vbit_tool(Some(0.0)), 30.0, 1);
    if let chipload_job::Operation::Vcarve(v) = &mut job.operations[0] {
        v.start_depth = 17.0;
    }
    let err = chipload_toolpath::plan_job(&job, &shape).unwrap_err();
    assert!(err.to_string().contains("below the stock"), "{err}");
    // From 16.2: 18.2, within the overcut, warned about.
    if let chipload_job::Operation::Vcarve(v) = &mut job.operations[0] {
        v.start_depth = 16.2;
    }
    let plan = chipload_toolpath::plan_job(&job, &shape).unwrap();
    assert!(
        plan.notes.iter().any(|n| n.text.contains("spoilboard")),
        "{:?}",
        plan.notes
    );
}

/// A loop of the centre line goes in where the stroke is narrowest: a ring between two
/// circles off centre is 4 wide on one side and 6 on the other.
#[test]
fn a_loop_starts_at_its_shallowest_point() {
    let shape = [
        common::circle_id(1, (0.0, 0.0), 10.0),
        common::circle_id(2, (1.0, 0.0), 5.0),
    ];
    let bit = bit(90.0, 0.0);
    let plan = carve(&shape, &bit, 100.0);
    let walk = &plan.walks[0];
    let least = walk.depths.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(
        walk.depths[0] <= least + 0.01,
        "starts at {} deep, the loop's least is {least}",
        walk.depths[0]
    );
    // The narrow side is at +x: the start is there.
    assert!(walk.points[0].0 > 5.0, "{:?}", walk.points[0]);
}
