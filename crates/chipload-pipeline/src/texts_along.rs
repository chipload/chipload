// SPDX-License-Identifier: GPL-3.0-or-later
//! A text along a drawn shape (docs/specs/text-along-shape.md §3): its letters, laid out
//! straight by the font, each moved and turned whole onto a line that follows the shape,
//! so they stay exact lines and arcs.
//!
//! The line is the shape's own lines and arcs, in reading order, each moved sideways by
//! the offset on its own: a line along its normal, an arc to a smaller or larger radius
//! about the same centre. Distances along it are exact (a line's length, an arc's radius
//! times its sweep); nothing is sampled.

use std::f64::consts::{FRAC_PI_2, TAU};

use chipload_core::math;
use chipload_core::primitives::{Arc, Line, Primitive};
use chipload_core::tolerances::CHAIN_TOL_MM;
use chipload_i18n::{Digits, Message, Value};
use chipload_job::{Job, Text, TextAlign, TextAlong};
use chipload_text::Lettering;

use crate::PipelineError;

type Point = (f64, f64);

/// Letters placed along a shape: their outlines, each one's letter, and the notes.
type Placed = (Vec<Vec<Primitive>>, Vec<usize>, Vec<Message>);

/// The line one row of letters follows: pieces end to end, and where each starts along it.
#[derive(Debug, Clone)]
pub(crate) struct Track {
    pieces: Vec<Primitive>,
    starts: Vec<f64>,
    total: f64,
    closed: bool,
}

impl Track {
    /// `pieces` end to end (reading order), `closed` when the last ends at the first.
    pub(crate) fn new(pieces: Vec<Primitive>, closed: bool) -> Self {
        let mut starts = Vec::with_capacity(pieces.len());
        let mut total = 0.0;
        for piece in &pieces {
            starts.push(total);
            total += piece.length();
        }
        Track {
            pieces,
            starts,
            total,
            closed,
        }
    }

    /// Its whole length, mm.
    pub(crate) fn length(&self) -> f64 {
        self.total
    }

    /// The piece `s` mm along (wrapped round a closed track, held to the ends of an open
    /// one) and how far into it.
    fn piece_at(&self, s: f64) -> Option<(&Primitive, f64)> {
        let s = if self.closed && self.total > 0.0 {
            s.rem_euclid(self.total)
        } else {
            s.clamp(0.0, self.total)
        };
        let index = self.starts.partition_point(|&start| start <= s).max(1) - 1;
        let piece = self.pieces.get(index)?;
        Some((piece, s - self.starts[index]))
    }

    /// The point `s` mm along and the direction of travel there, radians.
    pub(crate) fn at(&self, s: f64) -> Option<(Point, f64)> {
        let (piece, t) = self.piece_at(s)?;
        Some(point_on(piece, t))
    }

    /// The radius of the bend `s` mm along; None on a straight piece.
    fn bend_at(&self, s: f64) -> Option<f64> {
        match self.piece_at(s)? {
            (Primitive::Arc(a), _) => Some(a.radius),
            (Primitive::Line(_), _) => None,
        }
    }

    /// How far along the track its point nearest to `p` is, mm.
    pub(crate) fn nearest(&self, p: Point) -> f64 {
        let mut best = (f64::INFINITY, 0.0);
        for (piece, &start) in self.pieces.iter().zip(&self.starts) {
            let (t, d) = nearest_on(piece, p);
            if d < best.0 {
                best = (d, start + t);
            }
        }
        best.1
    }
}

/// The point `t` mm into `piece` and the direction of travel there.
fn point_on(piece: &Primitive, t: f64) -> (Point, f64) {
    match piece {
        Primitive::Line(l) => {
            let (dx, dy) = (l.end.0 - l.start.0, l.end.1 - l.start.1);
            let length = math::hypot(dx, dy);
            let k = if length > 0.0 { t / length } else { 0.0 };
            (
                (l.start.0 + k * dx, l.start.1 + k * dy),
                math::atan2(dy, dx),
            )
        }
        Primitive::Arc(a) => {
            let angle = a.start_angle + a.sweep.signum() * t / a.radius;
            let (sin, cos) = math::sin_cos(angle);
            let point = (a.center.0 + a.radius * cos, a.center.1 + a.radius * sin);
            (point, angle + a.sweep.signum() * FRAC_PI_2)
        }
    }
}

/// How far into `piece` its point nearest to `p` is, and how far `p` is from it.
fn nearest_on(piece: &Primitive, p: Point) -> (f64, f64) {
    match piece {
        Primitive::Line(l) => {
            let (dx, dy) = (l.end.0 - l.start.0, l.end.1 - l.start.1);
            let length2 = dx * dx + dy * dy;
            let k = if length2 > 0.0 {
                (((p.0 - l.start.0) * dx + (p.1 - l.start.1) * dy) / length2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let q = (l.start.0 + k * dx, l.start.1 + k * dy);
            (k * length2.sqrt(), math::hypot(p.0 - q.0, p.1 - q.1))
        }
        Primitive::Arc(a) => {
            let sweep = a.sweep.abs();
            let phi = math::atan2(p.1 - a.center.1, p.0 - a.center.0);
            let into = ((phi - a.start_angle) * a.sweep.signum()).rem_euclid(TAU);
            let t = if into <= sweep {
                into * a.radius
            } else {
                // Past its end: the nearer end.
                let before = TAU - into;
                if into - sweep < before {
                    sweep * a.radius
                } else {
                    0.0
                }
            };
            let (q, _) = point_on(piece, t);
            (t, math::hypot(p.0 - q.0, p.1 - q.1))
        }
    }
}

/// `piece` run the other way.
fn reversed(piece: &Primitive) -> Primitive {
    match piece {
        Primitive::Line(l) => Primitive::Line(Line {
            start: l.end,
            end: l.start,
        }),
        Primitive::Arc(a) => Primitive::Arc(Arc {
            center: a.center,
            radius: a.radius,
            start_angle: a.start_angle + a.sweep,
            sweep: -a.sweep,
        }),
    }
}

/// `piece` moved `d` mm to the left of its direction of travel; None for an arc that
/// would shrink to nothing.
fn offset(piece: &Primitive, d: f64) -> Option<Primitive> {
    match piece {
        Primitive::Line(l) => {
            let (dx, dy) = (l.end.0 - l.start.0, l.end.1 - l.start.1);
            let length = math::hypot(dx, dy);
            let (nx, ny) = (-dy / length * d, dx / length * d);
            Some(Primitive::Line(Line {
                start: (l.start.0 + nx, l.start.1 + ny),
                end: (l.end.0 + nx, l.end.1 + ny),
            }))
        }
        Primitive::Arc(a) => {
            // Counter-clockwise, the left is towards the centre.
            let radius = a.radius - a.sweep.signum() * d;
            (radius > CHAIN_TOL_MM).then_some(Primitive::Arc(Arc { radius, ..*a }))
        }
    }
}

/// The drawn shape `along` names, as its lines and arcs in reading order, and whether it
/// is closed.
fn shape_pieces(job: &Job, along: &TextAlong) -> Option<(Vec<Primitive>, bool)> {
    let shape = job
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == along.shape && s.is_drawn())?;
    let mut pieces: Vec<Primitive> = shape
        .segments()
        .iter()
        .map(|s| s.to_primitive())
        .filter(|p| p.length() > CHAIN_TOL_MM)
        .collect();
    if along.reversed {
        pieces = pieces.iter().rev().map(reversed).collect();
    }
    Some((pieces, shape.closed()))
}

/// The point halfway along drawn shape `shape`: where a new text along it sits.
pub fn halfway(job: &Job, shape: u64) -> Option<(f64, f64)> {
    let along = TextAlong {
        shape,
        reversed: false,
        offset: 0.0,
    };
    let (pieces, closed) = shape_pieces(job, &along)?;
    let track = Track::new(pieces, closed);
    track.at(track.length() / 2.0).map(|(p, _)| p)
}

/// How a text at `point` would go along drawn shape `shape`, reading left to right where
/// it lands: reversed when the shape runs leftwards there (docs/specs/text-along-shape.md
/// §5). None if there is no such drawn shape.
pub fn suggested(job: &Job, shape: u64, point: (f64, f64)) -> Option<TextAlong> {
    let along = TextAlong {
        shape,
        reversed: false,
        offset: 0.0,
    };
    let (pieces, closed) = shape_pieces(job, &along)?;
    let track = Track::new(pieces, closed);
    let (_, direction) = track.at(track.nearest(point))?;
    let (_, cos) = math::sin_cos(direction);
    Some(TextAlong {
        reversed: cos < 0.0,
        ..along
    })
}

/// The drawn shape nearest to `point` that a text could follow, by id (the lowest of
/// equally near ones).
pub fn nearest_shape(job: &Job, point: (f64, f64)) -> Option<u64> {
    let mut best: Option<(f64, u64)> = None;
    for shape in job.drawing.shapes.iter().filter(|s| s.is_drawn()) {
        let along = TextAlong {
            shape: shape.id,
            reversed: false,
            offset: 0.0,
        };
        let Some((pieces, closed)) = shape_pieces(job, &along) else {
            continue;
        };
        let track = Track::new(pieces, closed);
        let Some(((x, y), _)) = track.at(track.nearest(point)) else {
            continue;
        };
        let d = math::hypot(x - point.0, y - point.1);
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, shape.id));
        }
    }
    best.map(|(_, id)| id)
}

/// The track a row of letters `d` mm to their left of the shape follows.
fn track(pieces: &[Primitive], closed: bool, d: f64) -> Option<Track> {
    let moved: Option<Vec<Primitive>> = pieces.iter().map(|p| offset(p, d)).collect();
    Some(Track::new(moved?, closed))
}

/// The outlines of `straight` (a text's letters on straight lines, the box at (0, 0))
/// placed along the shape `along` names, each with its letter, and notes for rows on
/// bends tighter than the letters are tall. Refused when the shape is missing, a row
/// would run off an open shape or round a closed one onto itself, or the offset leaves
/// no line.
pub(crate) fn along_shape(
    job: &Job,
    text: &Text,
    along: &TextAlong,
    straight: &Lettering,
) -> Result<Placed, PipelineError> {
    let h = text.height;
    let step = text.line_spacing * h;
    let (pieces, closed) = shape_pieces(job, along).ok_or_else(|| {
        PipelineError::Job(Message::new("job-text-along-no-shape").arg("id", along.shape))
    })?;
    // Each row's track, and where along it the text's position is; the first row on the
    // offset, the others to the letters' right.
    let mut rows = Vec::with_capacity(straight.spans.len());
    for (n, &(start, end)) in straight.spans.iter().enumerate() {
        let d = along.offset - n as f64 * step;
        let row = track(&pieces, closed, d)
            .filter(|t| t.length() > CHAIN_TOL_MM)
            .ok_or_else(|| {
                PipelineError::Job(
                    refusal("pipeline-text-along-offset", text, n)
                        .arg("offset", Value::Length(d, Digits::Shortest)),
                )
            })?;
        let reference = match text.align {
            TextAlign::Left => start,
            TextAlign::Center => (start + end) / 2.0,
            TextAlign::Right => end,
        };
        let at = row.nearest((text.x, text.y)) - reference;
        let fits = if closed {
            end - start <= row.length() + CHAIN_TOL_MM
        } else {
            at + start >= -CHAIN_TOL_MM && at + end <= row.length() + CHAIN_TOL_MM
        };
        if !fits {
            return Err(PipelineError::Job(
                refusal("pipeline-text-along-long", text, n)
                    .arg("length", Value::Length(end - start, Digits::Fixed(1)))
                    .arg("shape", Value::Length(row.length(), Digits::Fixed(1))),
            ));
        }
        rows.push((row, at));
    }
    let mut outlines = Vec::with_capacity(straight.outlines.len());
    let mut letters = Vec::with_capacity(straight.outlines.len());
    let mut tightest: Vec<Option<f64>> = vec![None; rows.len()];
    for (outline, &letter) in straight.outlines.iter().zip(&straight.letter) {
        let Some(&(n, middle)) = straight.places.get(letter) else {
            continue;
        };
        let Some((row, at)) = rows.get(n) else {
            continue;
        };
        let s = at + middle;
        let Some((to, turn)) = row.at(s) else {
            continue;
        };
        if let Some(r) = row.bend_at(s).filter(|&r| r < h) {
            tightest[n] = Some(tightest[n].map_or(r, |t: f64| t.min(r)));
        }
        let base = straight.baselines.get(n).copied().unwrap_or(0.0);
        outlines.push(
            outline
                .iter()
                .map(|p| {
                    p.translated((-middle, -(base + h / 2.0)))
                        .rotated((0.0, 0.0), turn)
                        .translated(to)
                })
                .collect(),
        );
        letters.push(letter);
    }
    let notes = tightest
        .iter()
        .enumerate()
        .filter_map(|(n, r)| {
            r.map(|r| {
                refusal("pipeline-text-along-tight", text, n)
                    .arg("radius", Value::Length(r, Digits::Fixed(1)))
            })
        })
        .collect();
    Ok((outlines, letters, notes))
}

/// A message naming the text and its line (counted from 1).
fn refusal(id: &'static str, text: &Text, line: usize) -> Message {
    Message::new(id)
        .arg("text", crate::texts::text_label(text))
        .arg("line", line + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc(center: Point, radius: f64, start_angle: f64, sweep: f64) -> Primitive {
        Primitive::Arc(Arc {
            center,
            radius,
            start_angle,
            sweep,
        })
    }

    #[test]
    fn a_point_along_a_line_and_an_arc_is_where_its_length_says() {
        let track = Track::new(
            vec![
                Primitive::Line(Line {
                    start: (0.0, 0.0),
                    end: (10.0, 0.0),
                }),
                arc((10.0, 5.0), 5.0, -FRAC_PI_2, std::f64::consts::PI),
            ],
            false,
        );
        let total = 10.0 + 5.0 * std::f64::consts::PI;
        assert!((track.length() - total).abs() < 1e-12);
        let ((x, y), angle) = track.at(4.0).unwrap();
        assert!((x - 4.0).abs() < 1e-12 && y.abs() < 1e-12 && angle.abs() < 1e-12);
        // A quarter round the half circle: its rightmost point, heading up.
        let ((x, y), angle) = track.at(10.0 + 2.5 * std::f64::consts::PI).unwrap();
        assert!((x - 15.0).abs() < 1e-9 && (y - 5.0).abs() < 1e-9, "{x} {y}");
        assert!((angle - FRAC_PI_2).abs() < 1e-9);
        assert!((track.nearest((20.0, 5.0)) - (10.0 + 2.5 * std::f64::consts::PI)).abs() < 1e-9);
        assert!((track.nearest((-3.0, 1.0))).abs() < 1e-12);
    }

    #[test]
    fn a_closed_track_wraps_and_offsets_keep_their_side() {
        let circle = arc((0.0, 0.0), 10.0, 0.0, TAU);
        let track = Track::new(vec![circle], true);
        let (a, _) = track.at(1.0).unwrap();
        let (b, _) = track.at(1.0 + TAU * 10.0).unwrap();
        assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
        // Counter-clockwise, its left is inside; run the other way, outside.
        assert!(
            matches!(offset(&circle, 2.0), Some(Primitive::Arc(a)) if (a.radius - 8.0).abs() < 1e-12)
        );
        let back = reversed(&circle);
        assert!(
            matches!(offset(&back, 2.0), Some(Primitive::Arc(a)) if (a.radius - 12.0).abs() < 1e-12)
        );
        assert!(offset(&circle, 10.0).is_none());
    }
}
