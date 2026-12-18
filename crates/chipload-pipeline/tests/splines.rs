// SPDX-License-Identifier: GPL-3.0-or-later
//! Splines converted to polylines, joined, and given end directions
//! (docs/specs/spline-polyline-join-tangents.md §7).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use chipload_core::tolerances::CHAIN_TOL_MM;
use chipload_job::{Geometry, Job, load_job};
use chipload_pipeline::drawing_edit::editable_points;
use chipload_pipeline::explode::join_shapes;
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

/// A project of nothing but the drawn `shapes` on layer "drawn", in order.
fn drawn(shapes: Vec<Geometry>) -> Job {
    let mut job = load_job(&corpus("jobs/v42/spline.chipload")).unwrap();
    job.operations.clear();
    job.drawing.shapes.clear();
    for geometry in shapes {
        job = chipload_pipeline::shapes::add_shape(&job, "drawn", geometry)
            .unwrap()
            .0;
    }
    job
}

fn spline(points: &[[f64; 2]]) -> Geometry {
    Geometry::Spline {
        closed: false,
        points: points.to_vec(),
    }
}

fn english(report: &chipload_pipeline::explode::ShapesReport) -> String {
    report.lines.join("\n")
}

#[test]
fn two_splines_end_to_end_join_into_one_through_every_point() {
    // The second runs backwards: its last point meets the first's last.
    let job = drawn(vec![
        spline(&[[0.0, 0.0], [20.0, 15.0], [40.0, 0.0]]),
        spline(&[[80.0, 0.0], [60.0, -15.0], [40.005, 0.0]]),
    ]);
    let ids: Vec<u64> = job.drawing.shapes.iter().map(|s| s.id).collect();
    let (joined, report) = join_shapes(&job, &[], 0.01).unwrap();
    assert_eq!(joined.drawing.shapes.len(), 1);
    let shape = &joined.drawing.shapes[0];
    assert_eq!(shape.id, ids[0]);
    let Geometry::Spline { closed, points } = &shape.geometry else {
        panic!("a spline: {:?}", shape.geometry);
    };
    assert!(!closed);
    assert_eq!(
        points,
        &vec![
            [0.0, 0.0],
            [20.0, 15.0],
            [40.0025, 0.0],
            [60.0, -15.0],
            [80.0, 0.0]
        ]
    );
    // Two arches meeting at a corner: the smooth curve through the corner lies elsewhere.
    let text = english(&report);
    assert!(text.contains("The curve moved by up to"), "{text}");
    assert!(!text.contains("went in as"), "{text}");
}

#[test]
fn splines_along_one_straight_line_join_without_moving() {
    let job = drawn(vec![
        spline(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]]),
        spline(&[[20.0, 0.0], [30.0, 0.0], [40.0, 0.0]]),
    ]);
    let (joined, report) = join_shapes(&job, &[], 0.01).unwrap();
    assert_eq!(joined.drawing.shapes.len(), 1);
    assert!(
        !english(&report).contains("The curve moved"),
        "{}",
        english(&report)
    );
}

#[test]
fn three_splines_in_a_ring_close_and_one_closes_on_itself() {
    let job = drawn(vec![
        spline(&[[0.0, 0.0], [20.0, -5.0], [40.0, 0.0]]),
        spline(&[[40.0, 0.0], [25.0, 15.0], [20.0, 30.0]]),
        spline(&[[20.0, 30.0], [5.0, 20.0], [0.0, 0.0]]),
        spline(&[[100.0, 0.0], [120.0, 20.0], [100.0, 40.0], [100.0, 0.005]]),
    ]);
    let (joined, _) = join_shapes(&job, &[], 0.01).unwrap();
    assert_eq!(joined.drawing.shapes.len(), 2);
    let points: Vec<usize> = joined
        .drawing
        .shapes
        .iter()
        .map(|s| match &s.geometry {
            Geometry::Spline {
                closed: true,
                points,
            } => points.len(),
            other => panic!("a closed spline: {other:?}"),
        })
        .collect();
    assert_eq!(points, vec![6, 3]);
}

#[test]
fn a_spline_joined_with_a_polyline_goes_in_as_its_lines_and_arcs() {
    let s = spline(&[[0.0, 0.0], [20.0, 15.0], [40.0, 0.0]]);
    let job = drawn(vec![
        s.clone(),
        Geometry::straight_polyline(false, vec![[40.0, 0.0], [60.0, 0.0]]),
    ]);
    let alone = drawn(vec![s]);
    let (joined, report) = join_shapes(&job, &[], 0.01).unwrap();
    assert_eq!(joined.drawing.shapes.len(), 1);
    let Geometry::Polyline { points, .. } = &joined.drawing.shapes[0].geometry else {
        panic!("a polyline");
    };
    assert_eq!(points.last(), Some(&[60.0, 0.0]));
    // Its spline part is the spline's own segments, end for end.
    let first = job.drawing.shapes[0].id;
    let spline_ends = ends(&alone, alone.drawing.shapes[0].id);
    let joined_ends = ends(&joined, first);
    assert_eq!(joined_ends.len(), spline_ends.len() + 2);
    for (p, q) in spline_ends.iter().zip(&joined_ends) {
        assert!(chipload_core::math::hypot(p[0] - q[0], p[1] - q[1]) < CHAIN_TOL_MM);
    }
    let text = english(&report);
    assert!(
        text.contains(&format!("Spline S{first} went in as")),
        "{text}"
    );
}
