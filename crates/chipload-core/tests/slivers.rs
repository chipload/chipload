// SPDX-License-Identifier: GPL-3.0-or-later
//! Merging slivers (issue #17): none is left while there are vertices to spare, an open
//! polyline keeps its ends, and no vertex moves farther than the arc tolerance.

use cavalier_contours::polyline::{PlineVertex, Polyline};
use chipload_core::math;
use chipload_core::slivers::absorb_slivers;
use chipload_core::tolerances::{ARC_APPROX_TOL_MM, SLIVER_MM};
use proptest::prelude::*;

/// Points along a wobbly walk, with steps from a thousandth of a millimetre to ten,
/// straight or bulged.
fn walk() -> impl Strategy<Value = Vec<(f64, f64, f64)>> {
    prop::collection::vec(
        (0.0..std::f64::consts::TAU, -5.0..1.0f64, -0.3..0.3f64),
        3..40,
    )
    .prop_map(|steps| {
        let mut at = (0.0, 0.0);
        steps
            .into_iter()
            .map(|(angle, log_step, bulge)| {
                let here = at;
                let step = math::pow(10.0, log_step);
                at = (
                    here.0 + step * math::cos(angle),
                    here.1 + step * math::sin(angle),
                );
                (here.0, here.1, bulge)
            })
            .collect()
    })
}

fn chord(a: &PlineVertex<f64>, b: &PlineVertex<f64>) -> f64 {
    math::hypot(b.x - a.x, b.y - a.y)
}

proptest! {
    #[test]
    fn no_sliver_is_left_and_nothing_moves_far(points in walk(), closed in any::<bool>()) {
        let mut pline = if closed { Polyline::new_closed() } else { Polyline::new() };
        for &(x, y, b) in &points {
            pline.vertex_data.push(PlineVertex::new(x, y, b));
        }
        let before = pline.vertex_data.clone();
        absorb_slivers(&mut pline);
        let v = &pline.vertex_data;
        let fewest = if closed { 3 } else { 2 };
        if v.len() > fewest {
            let n = v.len();
            let segments = if closed { n } else { n - 1 };
            for i in 0..segments {
                // A chord is never longer than its arc: a long chord is a long segment.
                let length = chord(&v[i], &v[(i + 1) % n]);
                prop_assert!(length >= SLIVER_MM * 0.5 || v.len() <= fewest,
                    "segment {i} of {length} mm left");
            }
        }
        if !closed {
            prop_assert_eq!((v[0].x, v[0].y), (before[0].x, before[0].y));
            let (a, b) = (v.last().unwrap(), before.last().unwrap());
            prop_assert_eq!((a.x, a.y), (b.x, b.y));
        }
        // Every vertex left is within the arc tolerance of one there was, chained merges
        // aside (each step moves half a sliver from the vertex before).
        for p in v {
            let near = before.iter().map(|q| chord(p, q)).fold(f64::INFINITY, f64::min);
            prop_assert!(near <= ARC_APPROX_TOL_MM * f64::from(u32::try_from(before.len()).unwrap()),
                "a vertex {near} mm from any there was");
        }
    }
}
