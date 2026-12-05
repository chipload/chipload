// SPDX-License-Identifier: GPL-3.0-or-later
//! Ellipses as lines and arcs (docs/specs/ellipse.md §4): drawn ellipses and the sign
//! maker's oval frame. The parametric ellipse (a·cos t, b·sin t) is sampled closely enough
//! that its chords stay within a tenth of the tolerance (closer where it curves tighter),
//! then lines and arcs are fitted within the rest.

use std::f64::consts::TAU;

use crate::Point;
use crate::fit::fit_path;
use crate::math;
use crate::primitives::Primitive;

/// The tolerance is divided by this for the sampling; the fit gets the rest.
const SAMPLE_DIVISOR: f64 = 10.0;

/// The ellipse with half-axes `a` (along X) and `b` (along Y) about the origin, as a closed
/// path of lines and arcs within `tol` of it, counter-clockwise, starting where `fit_path`
/// starts a closed path.
pub fn segments(a: f64, b: f64, tol: f64) -> Vec<Primitive> {
    let sample_tol = tol / SAMPLE_DIVISOR;
    let mut points = Vec::new();
    let mut t = 0.0;
    while t < TAU {
        let (sin, cos) = math::sin_cos(t);
        points.push((a * cos, b * sin));
        // How fast the point moves with t, and the radius of the curve there: a chord of
        // length L sags L² / 8ρ.
        let speed = (a * a * sin * sin + b * b * cos * cos).sqrt();
        let curve = speed.powi(3) / (a * b);
        let step = (8.0 * curve * sample_tol).sqrt();
        t += (step / speed).min(TAU / 16.0);
    }
    fit_path(&points, true, tol - sample_tol, true)
}

/// The ellipse `length` along its own X axis and `width` along its own Y axis, turned by
/// `angle` (radians, counter-clockwise) about `center`, as [`segments`] gives it.
pub fn placed(center: Point, length: f64, width: f64, angle: f64, tol: f64) -> Vec<Primitive> {
    segments(length / 2.0, width / 2.0, tol)
        .iter()
        .map(|p| p.rotated((0.0, 0.0), angle).translated(center))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::distance;
    use crate::tolerances::ARC_APPROX_TOL_MM;

    /// How far `p` is from the ellipse with half-axes `a`, `b`: the nearest of many of its
    /// points near the ray to `p` (a thin ellipse's other side is near too), narrowed down
    /// by golden sections.
    pub(crate) fn ellipse_distance(a: f64, b: f64, p: Point) -> f64 {
        let at = |t: f64| distance(p, (a * math::cos(t), b * math::sin(t)));
        let guess = math::atan2(p.1 / b, p.0 / a);
        let step = 0.6 / 4000.0;
        let best = (0..=4000)
            .map(|i| guess - 0.3 + step * f64::from(i))
            .min_by(|&s, &t| at(s).total_cmp(&at(t)))
            .unwrap();
        let (mut lo, mut hi) = (best - step, best + step);
        let golden = (5f64.sqrt() - 1.0) / 2.0;
        for _ in 0..100 {
            let (m1, m2) = (hi - golden * (hi - lo), lo + golden * (hi - lo));
            if at(m1) < at(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        at((lo + hi) / 2.0)
    }

    #[test]
    fn the_segments_stay_within_the_tolerance_of_the_ellipse() {
        for (a, b) in [(150.0, 60.0), (200.0, 3.0), (40.0, 40.0), (3.0, 90.0)] {
            let prims = segments(a, b, ARC_APPROX_TOL_MM);
            assert!(prims.len() < 100, "{} pieces", prims.len());
            assert!(prims.iter().any(|p| matches!(p, Primitive::Arc(_))));
            for prim in &prims {
                for p in prim.points() {
                    let off = ellipse_distance(a, b, p);
                    assert!(off < ARC_APPROX_TOL_MM, "{p:?} is {off} off");
                }
            }
        }
    }

    #[test]
    fn the_path_is_closed_and_counter_clockwise() {
        let prims = segments(60.0, 25.0, ARC_APPROX_TOL_MM);
        let (first, last) = (prims.first().unwrap(), prims.last().unwrap());
        assert!(distance(first.start(), last.end()) < 1e-9);
        let ring: Vec<Point> = prims.iter().map(Primitive::start).collect();
        assert!(crate::primitives::signed_area(&ring) > 0.0);
    }

    #[test]
    fn a_placed_ellipse_is_turned_then_moved() {
        let prims = placed(
            (100.0, 50.0),
            80.0,
            30.0,
            std::f64::consts::FRAC_PI_2,
            ARC_APPROX_TOL_MM,
        );
        for prim in &prims {
            for (x, y) in prim.points() {
                // Turned a quarter: 30 across, 80 up, about (100, 50).
                let off = ellipse_distance(15.0, 40.0, (x - 100.0, y - 50.0));
                assert!(off < ARC_APPROX_TOL_MM, "({x}, {y}) is {off} off");
            }
        }
    }
}
