// SPDX-License-Identifier: GPL-3.0-or-later
//! Splines converted to polylines, joined, and given end directions
//! (docs/specs/spline-polyline-join-tangents.md §7).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use chipload_core::tolerances::CHAIN_TOL_MM;
use chipload_job::{Geometry, Job, load_job};
use chipload_pipeline::drawing_edit::editable_points;
use chipload_pipeline::run_job;

fn corpus(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus")
        .join(rel)
}

fn gcode(job: &Job) -> Vec<String> {
    run_job(job)
        .unwrap()
        .files
        .into_iter()
        .map(|f| f.gcode)
        .collect()
}

/// The ends of every segment of shape `id`, in order.
fn ends(job: &Job, id: u64) -> Vec<[f64; 2]> {
    let shape = job.drawing.shapes.iter().find(|s| s.id == id).unwrap();
    shape
        .segments()
        .iter()
        .flat_map(|s| {
            let p = s.to_primitive();
            let (a, b) = (p.start(), p.end());
            [[a.0, a.1], [b.0, b.1]]
        })
        .collect()
}

/// S1 a closed spline (a pocket and a profile), S2 an open one (a follow path): each
/// becomes a polyline of the very segments it was cut with, so the G-code stays the same.
#[test]
fn a_spline_converts_to_the_polyline_it_is_cut_as() {
    let job = load_job(&corpus("jobs/v42/spline.chipload")).unwrap();
    let mut converted = job.clone();
    for id in [1, 2] {
        converted = editable_points(&converted, id).unwrap();
        let before = job.drawing.shapes.iter().find(|s| s.id == id).unwrap();
        let after = converted
            .drawing
            .shapes
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        let Geometry::Polyline { closed, .. } = &after.geometry else {
            panic!("S{id} a polyline: {:?}", after.geometry);
        };
        assert_eq!(*closed, before.closed(), "S{id}");
        assert_eq!(after.layer, before.layer);
        assert_eq!(after.name, before.name);
        assert_eq!(after.construction, before.construction);
        let (a, b) = (ends(&job, id), ends(&converted, id));
        assert_eq!(a.len(), b.len(), "S{id}");
        for (p, q) in a.iter().zip(&b) {
            let d = chipload_core::math::hypot(p[0] - q[0], p[1] - q[1]);
            assert!(d < CHAIN_TOL_MM, "S{id} {p:?} {q:?}");
        }
    }
    assert_eq!(converted.operations, job.operations);
    assert_eq!(gcode(&converted), gcode(&job));
}
