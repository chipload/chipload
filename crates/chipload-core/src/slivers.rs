// SPDX-License-Identifier: GPL-3.0-or-later
//! Slivers: segments of an offset far shorter than the arc tolerance. An offset of arcs
//! that meet at a slight angle (a fitted oval, a fitted spline) joins them with a round of
//! a few thousandths of a millimetre; written out, each is a G1 of 0.002 mm between two
//! arcs, and a controller slows down at every one (issue #17: LinuxCNC stuttered round an
//! oval frame's border). A sliver is merged into its neighbours: its two ends meet at its
//! middle, each neighbour keeping its bulge, so nothing moves more than half a sliver: the
//! arc tolerance at most.

use cavalier_contours::polyline::{PlineVertex, Polyline};

use crate::math;
use crate::tolerances::SLIVER_MM;

/// The length of segment `a` → `b` with `a`'s bulge, mm.
fn segment_length(a: &PlineVertex<f64>, b: &PlineVertex<f64>) -> f64 {
    let chord = math::hypot(b.x - a.x, b.y - a.y);
    if a.bulge == 0.0 || chord == 0.0 {
        return chord;
    }
    let sweep = 4.0 * math::atan(a.bulge);
    let radius = chord / 2.0 / math::sin(sweep / 2.0).abs();
    radius * sweep.abs()
}

/// Merge every segment of `pline` shorter than [`SLIVER_MM`] into its neighbours. An open
/// polyline keeps its ends where they are; a closed one keeps at least three vertices, an
/// open one two. Returns how many were merged.
pub fn absorb_slivers(pline: &mut Polyline<f64>) -> usize {
    let mut merged = 0;
    loop {
        let v = &pline.vertex_data;
        let n = v.len();
        let fewest = if pline.is_closed { 3 } else { 2 };
        if n <= fewest {
            return merged;
        }
        let segments = if pline.is_closed { n } else { n - 1 };
        let Some(i) = (0..segments).find(|&i| segment_length(&v[i], &v[(i + 1) % n]) < SLIVER_MM)
        else {
            return merged;
        };
        let j = (i + 1) % n;
        let data = &mut pline.vertex_data;
        if !pline.is_closed && i == 0 {
            // The start stays: the next vertex goes, its segment starting here.
            data[0].bulge = data[1].bulge;
            data.remove(1);
        } else if !pline.is_closed && j == n - 1 {
            // The end stays: the sliver's start goes, the segment before reaching the end.
            data.remove(i);
        } else {
            let (a, b) = (data[i], data[j]);
            data[i] = PlineVertex::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, b.bulge);
            data.remove(j);
        }
        merged += 1;
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn closed(points: &[(f64, f64, f64)]) -> Polyline<f64> {
        let mut p = Polyline::new_closed();
        for &(x, y, b) in points {
            p.vertex_data.push(PlineVertex::new(x, y, b));
        }
        p
    }

    #[test]
    fn a_sliver_between_two_arcs_goes_and_its_neighbours_meet_at_its_middle() {
        // A square with a 0.004 mm step at one corner and arcs either side of it.
        let mut p = closed(&[
            (0.0, 0.0, 0.1),
            (10.0, 0.0, 0.0),
            (10.004, 0.0, 0.1),
            (10.0, 10.0, 0.0),
            (0.0, 10.0, 0.0),
        ]);
        assert_eq!(absorb_slivers(&mut p), 1);
        assert_eq!(p.vertex_data.len(), 4);
        let corner = p.vertex_data[1];
        assert!((corner.x - 10.002).abs() < 1e-12 && corner.y == 0.0);
        // The arc after the sliver keeps its bulge, the arc before it too.
        assert_eq!((p.vertex_data[0].bulge, corner.bulge), (0.1, 0.1));
    }

    #[test]
    fn an_open_polylines_ends_stay_put() {
        let mut p = Polyline::new();
        for (x, y) in [
            (0.0, 0.0),
            (0.003, 0.0),
            (5.0, 0.0),
            (10.0, 0.0),
            (10.0, 0.002),
        ] {
            p.vertex_data.push(PlineVertex::new(x, y, 0.0));
        }
        assert_eq!(absorb_slivers(&mut p), 2);
        let v = &p.vertex_data;
        assert_eq!((v[0].x, v[0].y), (0.0, 0.0));
        let last = v.last().unwrap();
        assert_eq!((last.x, last.y), (10.0, 0.002));
    }

    #[test]
    fn segments_of_the_tolerance_or_longer_are_kept() {
        let mut p = closed(&[
            (0.0, 0.0, 0.0),
            (SLIVER_MM, 0.0, 0.0),
            (SLIVER_MM, 5.0, 0.0),
        ]);
        assert_eq!(absorb_slivers(&mut p), 0);
        // A tiny triangle keeps its three vertices.
        let mut tiny = closed(&[(0.0, 0.0, 0.0), (0.001, 0.0, 0.0), (0.0, 0.001, 0.0)]);
        assert_eq!(absorb_slivers(&mut tiny), 0);
    }
}
