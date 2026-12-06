// SPDX-License-Identifier: GPL-3.0-or-later
//! Drawn shapes placed by a point of the box round them, and moved to a layer
//! (docs/specs/editing-shortcuts.md §2, §4).

use chipload_i18n::Message;
use chipload_job::Job;

use crate::PipelineError;
use crate::shapes::{checked, drawn_box, transform_shapes};

/// A point of the box round shapes that a placing goes by: a corner, the middle of a side,
/// or the centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BoxAnchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Centre,
    Right,
    #[default]
    BottomLeft,
    Bottom,
    BottomRight,
}

impl BoxAnchor {
    /// Every anchor, row by row from the top left, as a 3 × 3 picker shows them.
    pub const ALL: [BoxAnchor; 9] = [
        BoxAnchor::TopLeft,
        BoxAnchor::Top,
        BoxAnchor::TopRight,
        BoxAnchor::Left,
        BoxAnchor::Centre,
        BoxAnchor::Right,
        BoxAnchor::BottomLeft,
        BoxAnchor::Bottom,
        BoxAnchor::BottomRight,
    ];

    /// Its name on the command line.
    pub fn name(self) -> &'static str {
        match self {
            BoxAnchor::TopLeft => "top-left",
            BoxAnchor::Top => "top",
            BoxAnchor::TopRight => "top-right",
            BoxAnchor::Left => "left",
            BoxAnchor::Centre => "centre",
            BoxAnchor::Right => "right",
            BoxAnchor::BottomLeft => "bottom-left",
            BoxAnchor::Bottom => "bottom",
            BoxAnchor::BottomRight => "bottom-right",
        }
    }

    /// The anchor named `name` ("center" too).
    pub fn parse(name: &str) -> Option<BoxAnchor> {
        let name = if name == "center" { "centre" } else { name };
        BoxAnchor::ALL.into_iter().find(|a| a.name() == name)
    }

    /// How far across the box it lies, left to right and bottom to top: 0, ½ or 1.
    pub fn fractions(self) -> (f64, f64) {
        let column = match self {
            BoxAnchor::TopLeft | BoxAnchor::Left | BoxAnchor::BottomLeft => 0.0,
            BoxAnchor::Top | BoxAnchor::Centre | BoxAnchor::Bottom => 0.5,
            BoxAnchor::TopRight | BoxAnchor::Right | BoxAnchor::BottomRight => 1.0,
        };
        let row = match self {
            BoxAnchor::BottomLeft | BoxAnchor::Bottom | BoxAnchor::BottomRight => 0.0,
            BoxAnchor::Left | BoxAnchor::Centre | BoxAnchor::Right => 0.5,
            BoxAnchor::TopLeft | BoxAnchor::Top | BoxAnchor::TopRight => 1.0,
        };
        (column, row)
    }

    /// Where it lies on box `((x0, y0), (x1, y1))`.
    pub fn point(self, ((x0, y0), (x1, y1)): ((f64, f64), (f64, f64))) -> (f64, f64) {
        let (fx, fy) = self.fractions();
        (x0 + fx * (x1 - x0), y0 + fy * (y1 - y0))
    }
}

/// Drawn shapes `ids` moved so the `anchor` of the box round them lands on `to`. They keep
/// their ids, so what follows them follows (as [`transform_shapes`]).
pub fn move_shapes_to(
    job: &Job,
    ids: &[u64],
    anchor: BoxAnchor,
    to: (f64, f64),
) -> Result<Job, PipelineError> {
    let bounds = drawn_box(job, ids)
        .ok_or_else(|| PipelineError::Job(Message::new("pipeline-shapes-no-extent")))?;
    let from = anchor.point(bounds);
    transform_shapes(job, ids, from, to, 1.0, 0.0)
}

/// Drawn shapes `ids` moved to layer `layer`, one change. Imported shapes (a DXF's, a
/// picture's, a text's letters) keep theirs: they are refused.
pub fn set_layer(job: &Job, ids: &[u64], layer: &str) -> Result<Job, PipelineError> {
    let layer = layer.trim();
    if layer.is_empty() {
        return Err(PipelineError::Job(Message::new("pipeline-layer-empty")));
    }
    let mut out = job.clone();
    for &id in ids {
        let shape = out
            .drawing
            .shapes
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| crate::shapes::no_shape(id))?;
        if !shape.is_drawn() {
            return Err(PipelineError::Job(
                Message::new("pipeline-shape-imported-change").arg("id", id),
            ));
        }
        shape.layer = layer.to_string();
    }
    checked(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use chipload_job::Geometry;

    fn project() -> (Job, u64) {
        let job = crate::empty_project();
        crate::shapes::add_shape(
            &job,
            "0",
            Geometry::Circle {
                center: [10.0, 20.0],
                radius: 5.0,
            },
        )
        .unwrap()
    }

    #[test]
    fn each_anchor_lands_where_asked() {
        let (job, id) = project();
        for anchor in BoxAnchor::ALL {
            assert_eq!(BoxAnchor::parse(anchor.name()), Some(anchor));
            let moved = move_shapes_to(&job, &[id], anchor, (100.0, 50.0)).unwrap();
            let bounds = drawn_box(&moved, &[id]).unwrap();
            let (x, y) = anchor.point(bounds);
            assert!(
                (x - 100.0).abs() < 1e-9 && (y - 50.0).abs() < 1e-9,
                "{anchor:?}"
            );
        }
        assert_eq!(BoxAnchor::parse("center"), Some(BoxAnchor::Centre));
    }

    #[test]
    fn shapes_go_to_a_layer_imported_ones_are_refused() {
        let (job, id) = project();
        let moved = set_layer(&job, &[id], " Cut ").unwrap();
        assert_eq!(moved.drawing.shapes[0].layer, "Cut");
        assert!(set_layer(&job, &[id], "  ").is_err());
        assert!(set_layer(&job, &[id + 1], "Cut").is_err());
    }
}
