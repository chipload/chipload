// SPDX-License-Identifier: GPL-3.0-or-later
//! Texts along a drawn shape (docs/specs/text-along-shape.md §8): letters moved and turned
//! whole onto a line that follows the shape, and following it when it changes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use chipload_job::{ArcSide, Geometry, Job, PathSegment, TextAlign, TextAlong, TextArc};
use chipload_pipeline::empty_project;
use chipload_pipeline::fonts::BuiltinOnly;
use chipload_pipeline::shapes::{add_shape, set_shape};
use chipload_pipeline::texts::{NewText, add_text, follow_shapes, straighten_texts};

/// A project with drawn shape `geometry` (its id returned).
fn with_shape(geometry: Geometry) -> (Job, u64) {
    add_shape(&empty_project(), "0", geometry).unwrap()
}

fn circle() -> Geometry {
    Geometry::Circle {
        center: [0.0, 0.0],
        radius: 50.0,
    }
}

fn along(job: &Job, words: &str, at: (f64, f64), along: TextAlong) -> Result<Job, String> {
    let mut new = NewText::new(words, 10.0);
    new.align = TextAlign::Center;
    (new.x, new.y) = at;
    new.along = Some(along);
    add_text(job, new, &BuiltinOnly)
        .map(|(job, _)| job)
        .map_err(|e| e.message().english())
}

fn on_arc(words: &str, side: ArcSide) -> Job {
    let mut new = NewText::new(words, 10.0);
    new.align = TextAlign::Center;
    new.arc = Some(TextArc {
        radius: 50.0,
        side,
        angle: side.default_angle(),
    });
    add_text(&empty_project(), new, &BuiltinOnly).unwrap().0
}

/// The letters' segments, in order.
fn letters(job: &Job) -> Vec<Vec<PathSegment>> {
    job.drawing
        .shapes
        .iter()
        .filter(|s| s.text().is_some())
        .map(|s| s.segments())
        .collect()
}

/// Every point of two letters' segments within `tol` of each other.
fn same_letters(a: &[Vec<PathSegment>], b: &[Vec<PathSegment>], tol: f64) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.len() == y.len()
                && x.iter().zip(y).all(|(p, q)| {
                    let (p, q) = (p.to_primitive(), q.to_primitive());
                    let d = |u: (f64, f64), v: (f64, f64)| {
                        chipload_core::math::hypot(u.0 - v.0, u.1 - v.1)
                    };
                    d(p.start(), q.start()) < tol && d(p.end(), q.end()) < tol
                })
        })
}

/// The box round all letters.
fn letters_box(job: &Job) -> ((f64, f64), (f64, f64)) {
    let mut lo = (f64::INFINITY, f64::INFINITY);
    let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for (a, b) in letters(job)
        .iter()
        .flatten()
        .map(|s| s.to_primitive().bounds())
    {
        lo = (lo.0.min(a.0), lo.1.min(a.1));
        hi = (hi.0.max(b.0), hi.1.max(b.1));
    }
    (lo, hi)
}

#[test]
fn along_a_circle_it_is_the_same_as_on_an_arc() {
    let (job, id) = with_shape(circle());
    // A drawn circle runs counter-clockwise: reversed reads along the top.
    let top = along(
        &job,
        "OAK & ASH",
        (0.0, 80.0),
        TextAlong {
            shape: id,
            reversed: true,
            offset: 0.0,
        },
    )
    .unwrap();
    assert!(same_letters(
        &letters(&top),
        &letters(&on_arc("OAK & ASH", ArcSide::Top)),
        1e-6
    ));
    let bottom = along(
        &job,
        "EST. 2026",
        (0.0, -80.0),
        TextAlong {
            shape: id,
            reversed: false,
            offset: 0.0,
        },
    )
    .unwrap();
    assert!(same_letters(
        &letters(&bottom),
        &letters(&on_arc("EST. 2026", ArcSide::Bottom)),
        1e-6
    ));
}

#[test]
fn along_a_line_the_letters_middles_lie_on_it() {
    let (job, id) = with_shape(Geometry::Polyline {
        points: vec![[0.0, 0.0], [200.0, 0.0]],
        closed: false,
        bulges: vec![0.0],
        radii: Vec::new(),
    });
    let line = TextAlong {
        shape: id,
        reversed: false,
        offset: 0.0,
    };
    let job = along(&job, "HIH", (100.0, 30.0), line).unwrap();
    let ((x0, y0), (x1, y1)) = letters_box(&job);
    // Capitals 10 mm tall, their middles on the line, centred on the point nearest (100, 30).
    assert!(
        (y0 + 5.0).abs() < 0.05 && (y1 - 5.0).abs() < 0.05,
        "{y0} {y1}"
    );
    assert!(((x0 + x1) / 2.0 - 100.0).abs() < 1.0, "{x0} {x1}");
    // Offset 8 mm to the letters' left: up.
    let mut up = job.clone();
    up.drawing.texts[0].along = Some(TextAlong {
        offset: 8.0,
        ..line
    });
    let (up, _) = follow_shapes(up, &BuiltinOnly);
    let ((_, y0), _) = letters_box(&up);
    assert!((y0 - 3.0).abs() < 0.05, "{y0}");
}

#[test]
fn letters_follow_their_shape_and_keep_their_ids_when_it_stays() {
    let (job, id) = with_shape(circle());
    let job = along(
        &job,
        "RING",
        (0.0, 80.0),
        TextAlong {
            shape: id,
            reversed: true,
            offset: 0.0,
        },
    )
    .unwrap();
    let (same, notes) = follow_shapes(job.clone(), &BuiltinOnly);
    assert!(notes.is_empty());
    assert_eq!(same, job, "nothing changed: the same letters, the same ids");
    let moved = set_shape(
        &job,
        id,
        "0",
        Geometry::Circle {
            center: [30.0, 0.0],
            radius: 50.0,
        },
    )
    .unwrap();
    let (followed, _) = follow_shapes(moved, &BuiltinOnly);
    let ((a, _), _) = letters_box(&job);
    let ((b, _), _) = letters_box(&followed);
    // The text still sits nearest (0, 80): on the moved circle that is a little left of
    // its top, so the letters moved right by less than 30 mm.
    assert!(b > a && b - a < 30.0, "{a} {b}");
}

#[test]
fn a_text_whose_shape_goes_is_written_straight_where_it_was() {
    let (job, id) = with_shape(circle());
    let job = along(
        &job,
        "RING",
        (0.0, 80.0),
        TextAlong {
            shape: id,
            reversed: true,
            offset: 0.0,
        },
    )
    .unwrap();
    let (gone, _) = chipload_pipeline::shapes::delete_shape(&job, id).unwrap();
    let (straight, notes) = follow_shapes(gone, &BuiltinOnly);
    assert!(straight.drawing.texts[0].along.is_none());
    assert!(notes[0].english().contains("written straight"), "{notes:?}");
    let ((x0, y0), (x1, y1)) = letters_box(&straight);
    let ((a0, b0), (a1, b1)) = letters_box(&job);
    assert!(((x0 + x1) / 2.0 - (a0 + a1) / 2.0).abs() < 0.01);
    assert!(((y0 + y1) / 2.0 - (b0 + b1) / 2.0).abs() < 0.01);
    // The same from straighten_texts before deleting.
    let straightened = straighten_texts(&job, &[id], &BuiltinOnly).unwrap();
    assert!(straightened.drawing.texts[0].along.is_none());
}

#[test]
fn too_long_an_offset_leaving_nothing_and_missing_shapes_are_refused() {
    let (job, id) = with_shape(Geometry::Polyline {
        points: vec![[0.0, 0.0], [30.0, 0.0]],
        closed: false,
        bulges: vec![0.0],
        radii: Vec::new(),
    });
    let long = along(
        &job,
        "MUCH TOO LONG",
        (15.0, 0.0),
        TextAlong {
            shape: id,
            reversed: false,
            offset: 0.0,
        },
    )
    .unwrap_err();
    assert!(long.contains("longer than the shape it follows"), "{long}");
    let (round, c) = with_shape(Geometry::Circle {
        center: [0.0, 0.0],
        radius: 10.0,
    });
    let inside = along(
        &round,
        "A",
        (0.0, -10.0),
        TextAlong {
            shape: c,
            reversed: false,
            offset: 12.0,
        },
    )
    .unwrap_err();
    assert!(inside.contains("leaves no line"), "{inside}");
    let missing = along(
        &job,
        "A",
        (0.0, 0.0),
        TextAlong {
            shape: 99,
            reversed: false,
            offset: 0.0,
        },
    )
    .unwrap_err();
    assert!(missing.contains("no drawn shape 99"), "{missing}");
}

#[test]
fn a_text_along_a_shape_and_on_an_arc_is_a_problem() {
    let (job, id) = with_shape(circle());
    let mut job = along(
        &job,
        "RING",
        (0.0, 80.0),
        TextAlong {
            shape: id,
            reversed: true,
            offset: 0.0,
        },
    )
    .unwrap();
    job.drawing.texts[0].arc = Some(TextArc {
        radius: 40.0,
        side: ArcSide::Top,
        angle: 90.0,
    });
    let problems = job.validate();
    assert!(
        problems
            .iter()
            .any(|p| p.path == "drawing.texts.0.along" && p.short.contains("one of them")),
        "{problems:?}"
    );
}

#[test]
fn a_bend_tighter_than_the_letters_is_noted() {
    let (job, id) = with_shape(Geometry::Circle {
        center: [0.0, 0.0],
        radius: 8.0,
    });
    let mut new = NewText::new("AB", 10.0);
    new.align = TextAlign::Center;
    (new.x, new.y) = (0.0, 20.0);
    new.along = Some(TextAlong {
        shape: id,
        reversed: true,
        offset: 0.0,
    });
    let (_, report) = add_text(&job, new, &BuiltinOnly).unwrap();
    assert!(
        report.lines.iter().any(|l| l.contains("bend tighter")),
        "{:?}",
        report.lines
    );
}

#[test]
fn a_text_along_a_shape_is_saved_and_loaded_the_same() {
    let (job, id) = with_shape(circle());
    let job = along(
        &job,
        "RING",
        (0.0, 80.0),
        TextAlong {
            shape: id,
            reversed: true,
            offset: 2.5,
        },
    )
    .unwrap();
    let dir = std::env::temp_dir().join(format!("chipload-along-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("along.chipload");
    chipload_job::save_job(&job, &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"along\""), "{text}");
    let loaded = chipload_job::load_job(&path).unwrap();
    assert_eq!(loaded.drawing.texts, job.drawing.texts);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_shape_library_keeps_a_text_with_the_shape_it_follows() {
    use chipload_pipeline::shape_library::{InsertSize, entry_from, insert};
    let (job, id) = with_shape(circle());
    let job = along(
        &job,
        "RING",
        (0.0, 80.0),
        TextAlong {
            shape: id,
            reversed: true,
            offset: 2.0,
        },
    )
    .unwrap();
    let entry = entry_from(&job, &[id], &[1]).unwrap();
    let saved = entry.texts[0].along.unwrap();
    assert_eq!(saved.shape, 1, "the circle is the entry's first shape");
    let inserted = insert(
        &job,
        &entry,
        "Ring",
        Some((300.0, 0.0)),
        &InsertSize::Scale(2.0),
        None,
    )
    .unwrap();
    let text = inserted
        .job
        .drawing
        .texts
        .iter()
        .find(|t| inserted.texts.contains(&t.id))
        .unwrap();
    let along = text.along.unwrap();
    assert!(inserted.shapes.contains(&along.shape));
    assert_eq!(along.offset, 4.0);
    assert!(
        inserted.job.validate().is_empty(),
        "{:?}",
        inserted.job.validate()
    );
    // Saved without its shape: straight where it is.
    let alone = entry_from(&job, &[], &[1]).unwrap();
    assert!(alone.texts[0].along.is_none());
}
