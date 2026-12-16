// SPDX-License-Identifier: GPL-3.0-or-later
//! Deleting one segment of a drawn polyline (docs/specs/coves-segments-anchors.md §2).

use chipload_i18n::Message;
use chipload_job::{Geometry, Job};

use crate::PipelineError;
use crate::shapes::reshape;

use super::{Edited, add_all, drawn, refused};

/// A polyline's points, bulges and radii from point `from`, `count` points along (round the
/// end when closed), as an open polyline: its ends have no radius.
fn open_run(
    points: &[[f64; 2]],
    bulges: &[f64],
    radii: &[f64],
    from: usize,
    count: usize,
) -> Geometry {
    let n = points.len();
    let at = |k: usize| (from + k) % n;
    let mut run_radii: Vec<f64> = if radii.is_empty() {
        Vec::new()
    } else {
        (0..count)
            .map(|k| radii.get(at(k)).copied().unwrap_or(0.0))
            .collect()
    };
    if let Some(r) = run_radii.first_mut() {
        *r = 0.0;
    }
    if let Some(r) = run_radii.last_mut() {
        *r = 0.0;
    }
    if run_radii.iter().all(|&r| r == 0.0) {
        run_radii.clear();
    }
    Geometry::Polyline {
        closed: false,
        points: (0..count).map(|k| points[at(k)]).collect(),
        bulges: (0..count.saturating_sub(1))
            .map(|k| bulges.get(at(k)).copied().unwrap_or(0.0))
            .collect(),
        radii: run_radii,
    }
}

/// Delete segment `segment` (0-based: from point `segment` to the next) of drawn polyline
/// `id`. An open one loses it: one point shorter at an end, two polylines in the middle
/// (the first keeps the id, the second is new, on the same layer). A closed one opens
/// there, starting at the segment's end. A polyline of one segment is refused.
pub fn delete_segment(job: &Job, id: u64, segment: usize) -> Result<Edited, PipelineError> {
    let shape = drawn(job, id)?.clone();
    let Geometry::Polyline {
        closed,
        points,
        bulges,
        radii,
    } = &shape.geometry
    else {
        return Err(refused(
            Message::new("pipeline-segment-not-polyline").arg("id", id),
        ));
    };
    let n = points.len();
    let segments = if *closed { n } else { n.saturating_sub(1) };
    if segment >= segments {
        return Err(refused(
            Message::new("pipeline-segment-none")
                .arg("id", id)
                .arg("segment", segment + 1)
                .arg("count", segments),
        ));
    }
    if segments < 2 {
        return Err(refused(Message::new("pipeline-segment-only").arg("id", id)));
    }
    let (kept, second) = if *closed {
        // Open from the segment's end round to its start.
        (open_run(points, bulges, radii, (segment + 1) % n, n), None)
    } else if segment == 0 {
        (open_run(points, bulges, radii, 1, n - 1), None)
    } else if segment == segments - 1 {
        (open_run(points, bulges, radii, 0, n - 1), None)
    } else {
        (
            open_run(points, bulges, radii, 0, segment + 1),
            Some(open_run(
                points,
                bulges,
                radii,
                segment + 1,
                n - segment - 1,
            )),
        )
    };
    let job = reshape(job, id, kept)?;
    let mut new_ids = Vec::new();
    let mut notes = Vec::new();
    let job = match second {
        None => job,
        Some(piece) => {
            let job = add_all(job, &shape, vec![piece], &mut new_ids, &mut notes)?;
            // Operations that name the polyline by id don't take the new piece.
            let by_id = job.operations.iter().any(|op| {
                op.select()
                    .shapes
                    .as_ref()
                    .is_some_and(|ids| ids.contains(&id))
            });
            if by_id && let Some(&new) = new_ids.first() {
                notes.push(
                    Message::new("pipeline-segment-new-piece")
                        .arg("id", id)
                        .arg("new", new),
                );
            }
            job
        }
    };
    Ok(Edited {
        job,
        new_ids,
        notes,
        joined: None,
    })
}
