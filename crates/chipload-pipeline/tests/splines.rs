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
        ends: Default::default(),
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
    let Geometry::Spline {
        ends: _,
        closed,
        points,
    } = &shape.geometry
    else {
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
                ends: _,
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

/// The curve's direction at its first point (leaving) and last (arriving), radians.
fn end_headings(geometry: &Geometry) -> (f64, f64) {
    chipload_job::edit::spline_end_directions(geometry).unwrap()
}

fn shape(job: &Job, id: u64) -> &chipload_job::Shape {
    job.drawing.shapes.iter().find(|s| s.id == id).unwrap()
}

/// A spline drawn from a line's end, set *Along what it meets*, leaves it without a kink
/// (docs/specs/spline-polyline-join-tangents.md §7).
#[test]
fn along_what_it_meets_continues_a_line_without_a_kink() {
    use chipload_core::tolerances::ANGLE_TOL_RAD;
    use chipload_pipeline::spline_ends::{Direction, End, along, set_ends};
    // A line up and to the right, a spline from its end; another line into its last point.
    let job = drawn(vec![
        Geometry::straight_polyline(false, vec![[0.0, 0.0], [30.0, 30.0]]),
        spline(&[[30.0, 30.0], [60.0, 20.0], [90.0, 40.0]]),
        Geometry::straight_polyline(false, vec![[90.0, 40.0], [90.0, 80.0]]),
    ]);
    let ids: Vec<u64> = job.drawing.shapes.iter().map(|s| s.id).collect();
    let id = ids[1];
    let before = end_headings(&shape(&job, id).geometry);
    assert!(
        (before.0 - std::f64::consts::FRAC_PI_4).abs() > 0.1,
        "a kink to begin with"
    );
    let start = along(&job, id, End::Start).unwrap();
    assert!((start - std::f64::consts::FRAC_PI_4).abs() < ANGLE_TOL_RAD);
    // Arriving where a line leaves straight up: arriving straight up.
    let end = along(&job, id, End::End).unwrap();
    assert!((end - std::f64::consts::FRAC_PI_2).abs() < ANGLE_TOL_RAD);
    let set = set_ends(&job, id, Direction::Along, Direction::Along).unwrap();
    let after = end_headings(&shape(&set, id).geometry);
    assert!((after.0 - std::f64::consts::FRAC_PI_4).abs() < ANGLE_TOL_RAD);
    assert!((after.1 - std::f64::consts::FRAC_PI_2).abs() < ANGLE_TOL_RAD);
    // Still through every point.
    let Geometry::Spline { points, .. } = &shape(&set, id).geometry else {
        panic!()
    };
    assert_eq!(points, &vec![[30.0, 30.0], [60.0, 20.0], [90.0, 40.0]]);
    // The cut segments begin along the line too, as closely as arcs within 0.01 mm of the
    // curve follow its direction.
    let first = shape(&set, id).segments()[0].to_primitive();
    let heading = match first {
        chipload_core::primitives::Primitive::Line(l) => {
            chipload_core::math::atan2(l.end.1 - l.start.1, l.end.0 - l.start.0)
        }
        chipload_core::primitives::Primitive::Arc(a) => {
            a.start_angle + a.sweep.signum() * std::f64::consts::FRAC_PI_2
        }
    };
    assert!(
        (heading - std::f64::consts::FRAC_PI_4).abs() < 0.05,
        "{heading}"
    );
    // Auto clears it: the curve as drawn.
    let auto = set_ends(&set, id, Direction::Auto, Direction::Keep).unwrap();
    assert_eq!(end_headings(&shape(&auto, id).geometry).0, before.0);
}

#[test]
fn along_is_refused_with_why() {
    use chipload_pipeline::spline_ends::{End, along};
    let job = drawn(vec![
        spline(&[[0.0, 0.0], [20.0, 15.0], [40.0, 0.0]]),
        Geometry::straight_polyline(false, vec![[40.0, 0.0], [60.0, 0.0]]),
        Geometry::straight_polyline(false, vec![[40.0, 0.0], [40.0, -20.0]]),
        Geometry::Circle {
            center: [100.0, 0.0],
            radius: 5.0,
        },
    ]);
    let ids: Vec<u64> = job.drawing.shapes.iter().map(|s| s.id).collect();
    let text = |end| along(&job, ids[0], end).unwrap_err().message().english();
    assert!(
        text(End::Start).contains("Nothing ends at"),
        "{}",
        text(End::Start)
    );
    assert!(
        text(End::End).contains("2 shapes end at"),
        "{}",
        text(End::End)
    );
    let circle = along(&job, ids[3], End::Start)
        .unwrap_err()
        .message()
        .english();
    assert!(circle.contains("isn't an open spline"), "{circle}");
}

/// Turning, mirroring, scaling and stretching carry the directions; closing drops them; a
/// closed spline given one is refused; they round-trip through the file.
#[test]
fn directions_go_with_the_shape_and_into_the_file() {
    use chipload_pipeline::spline_ends::{Direction, set_ends};
    let job = drawn(vec![spline(&[[0.0, 0.0], [20.0, 15.0], [40.0, 0.0]])]);
    let id = job.drawing.shapes[0].id;
    let job = set_ends(
        &job,
        id,
        Direction::Angle(0.0),
        Direction::Angle(-std::f64::consts::FRAC_PI_2),
    )
    .unwrap();
    let ends = |g: &Geometry| match g {
        Geometry::Spline { ends, .. } => (ends.start.unwrap(), ends.end.unwrap()),
        _ => panic!(),
    };
    let geometry = shape(&job, id).geometry.clone();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let turned =
        chipload_job::edit::transformed(&geometry, [0.0, 0.0], [5.0, 5.0], 2.0, 90.0).unwrap();
    let (s, e) = ends(&turned);
    assert!(
        close(s, std::f64::consts::FRAC_PI_2) && close(e, 0.0),
        "{s} {e}"
    );
    let mirrored =
        chipload_job::edit::mirrored(&geometry, chipload_job::edit::Mirror::LeftRight, 0.0)
            .unwrap();
    let (s, e) = ends(&mirrored);
    assert!(close(s, std::f64::consts::PI) && close(e, -std::f64::consts::FRAC_PI_2));
    // Closing: no ends, no directions.
    let mut closed = geometry.clone();
    chipload_job::edit::set_closed(&mut closed, true);
    assert!(matches!(closed, Geometry::Spline { ends, .. } if ends.is_auto()));
    // In the file, radians; a closed spline with one is refused.
    let dir = std::env::temp_dir().join(format!("chipload-spline-ends-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ends.chipload");
    chipload_job::save_job(&job, &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"start_direction\": 0.0"), "{text}");
    assert!(
        text.contains("\"end_direction\": -1.5707963267948966"),
        "{text}"
    );
    assert_eq!(load_job(&path).unwrap().drawing.shapes, job.drawing.shapes);
    let refused = text.replace("\"closed\": false", "\"closed\": true");
    std::fs::write(&path, refused).unwrap();
    let err = load_job(&path).unwrap_err().to_string();
    assert!(err.contains("closed spline has no ends"), "{err}");
}

/// Joining keeps the outer ends' directions: a spline running backwards into the chain
/// gives its own turned round.
#[test]
fn joining_keeps_the_outer_directions() {
    use chipload_pipeline::spline_ends::{Direction, set_ends};
    let job = drawn(vec![
        spline(&[[0.0, 0.0], [20.0, 15.0], [40.0, 0.0]]),
        spline(&[[80.0, 0.0], [60.0, -15.0], [40.0, 0.0]]),
    ]);
    let ids: Vec<u64> = job.drawing.shapes.iter().map(|s| s.id).collect();
    let job = set_ends(&job, ids[0], Direction::Angle(1.0), Direction::Angle(0.5)).unwrap();
    // The second starts at (80, 0) heading 2.0: run backwards, it arrives there at 2.0 − π.
    let job = set_ends(&job, ids[1], Direction::Angle(2.0), Direction::Keep).unwrap();
    let (joined, _) = join_shapes(&job, &[], 0.01).unwrap();
    let Geometry::Spline { ends, .. } = &joined.drawing.shapes[0].geometry else {
        panic!()
    };
    assert_eq!(ends.start, Some(1.0));
    assert!((ends.end.unwrap() - (2.0 - std::f64::consts::PI)).abs() < 1e-12);
}
