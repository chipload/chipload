// SPDX-License-Identifier: GPL-3.0-or-later
//! Handles for a picture's or a text's box on the canvas: move, turn and size
//! (docs/specs/box-handles.md). Pure functions; the GUI shows the handles and applies the
//! result through the same setters as Properties.

use chipload_core::Point;
use chipload_core::math;
use chipload_core::primitives::{Arc, Line, Primitive};
use chipload_i18n::{Digits, Message, Value};
use chipload_job::{Image, Text, TextAnchor, rotated};

/// The smallest box side a size drag gives, mm.
pub const MIN_SIZE_MM: f64 = 1.0;
/// A turn drag's step, degrees; and with snapping off.
pub const TURN_STEP_DEGREES: f64 = 15.0;
pub const FREE_TURN_STEP_DEGREES: f64 = 0.1;
/// A size drag rounds a picture's width or a text's height to this, mm (snapping on).
pub const SIZE_STEP_MM: f64 = 0.1;

/// A box before its turn: its lower-left corner and size, turned `rotation` degrees
/// counter-clockwise about its centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedBox {
    pub corner: Point,
    pub size: (f64, f64),
    pub rotation: f64,
}

/// A handle of a box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxHandle {
    /// At the centre: moves the box.
    Move,
    /// Beyond the middle of the box's own +X side: turns it about its centre.
    Turn,
    /// Corner k, counter-clockwise from the lower-left before the turn: scales the box
    /// evenly, the opposite corner staying put.
    Size(usize),
    /// The middle of side k, counter-clockwise from the bottom before the turn (bottom,
    /// right, top, left): stretches the box one way, the opposite side staying put
    /// (docs/specs/scale-and-stretch.md §3). Only drawn shapes have them.
    Side(usize),
}

impl PlacedBox {
    pub fn center(&self) -> Point {
        (
            self.corner.0 + self.size.0 / 2.0,
            self.corner.1 + self.size.1 / 2.0,
        )
    }

    /// A point given in the box's own axes from its centre, on the drawing.
    fn at(&self, local: [f64; 2]) -> Point {
        let (cx, cy) = self.center();
        let p = rotated(local, self.rotation);
        (cx + p[0], cy + p[1])
    }

    /// Its four corners, turned: lower-left, lower-right, upper-right, upper-left.
    pub fn corners(&self) -> [Point; 4] {
        let (hw, hh) = (self.size.0 / 2.0, self.size.1 / 2.0);
        [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]].map(|p| self.at(p))
    }
}

/// The box round `prims` in axes turned `degrees` counter-clockwise, standing `pad` mm off
/// them on every side: a box that turns with what it holds, a DXF by its placement's turn
/// or a group by its own (docs/specs/dxf-whole-on-canvas.md §2). None without primitives.
pub fn turned_box(prims: &[Primitive], degrees: f64, pad: f64) -> Option<PlacedBox> {
    let back = |p: Point| {
        let q = rotated([p.0, p.1], -degrees);
        (q[0], q[1])
    };
    let mut bounds: Option<(Point, Point)> = None;
    for prim in prims {
        // The primitive in the box's own axes.
        let local = match prim {
            Primitive::Line(l) => Primitive::Line(Line {
                start: back(l.start),
                end: back(l.end),
            }),
            Primitive::Arc(a) => Primitive::Arc(Arc {
                center: back(a.center),
                start_angle: a.start_angle - degrees.to_radians(),
                ..*a
            }),
        };
        let ((x0, y0), (x1, y1)) = local.bounds();
        bounds = Some(match bounds {
            None => ((x0, y0), (x1, y1)),
            Some(((a0, b0), (a1, b1))) => ((a0.min(x0), b0.min(y0)), (a1.max(x1), b1.max(y1))),
        });
    }
    let ((x0, y0), (x1, y1)) = bounds?;
    let size = (x1 - x0 + 2.0 * pad, y1 - y0 + 2.0 * pad);
    let centre = rotated([(x0 + x1) / 2.0, (y0 + y1) / 2.0], degrees);
    Some(PlacedBox {
        corner: (centre[0] - size.0 / 2.0, centre[1] - size.1 / 2.0),
        size,
        rotation: degrees,
    })
}

/// The handles of `b` and where they are; the turn handle sits `turn_reach` mm beyond the
/// box (the GUI passes a fixed distance on screen).
pub fn box_handles(b: &PlacedBox, turn_reach: f64) -> Vec<(BoxHandle, Point)> {
    let mut out = vec![
        (BoxHandle::Move, b.center()),
        (BoxHandle::Turn, b.at([b.size.0 / 2.0 + turn_reach, 0.0])),
    ];
    out.extend(
        b.corners()
            .into_iter()
            .enumerate()
            .map(|(k, p)| (BoxHandle::Size(k), p)),
    );
    out
}

/// The handles in the middle of `b`'s sides, for a stretch: bottom, right, top, left.
pub fn side_handles(b: &PlacedBox) -> Vec<(BoxHandle, Point)> {
    let (hw, hh) = (b.size.0 / 2.0, b.size.1 / 2.0);
    [[0.0, -hh], [hw, 0.0], [0.0, hh], [-hw, 0.0]]
        .into_iter()
        .enumerate()
        .map(|(k, p)| (BoxHandle::Side(k), b.at(p)))
        .collect()
}

/// The box after dragging `handle` of `start` to `to`. `free`: no steps (Alt). `Err` says
/// why the drag gives no box.
pub fn drag_box(
    start: &PlacedBox,
    handle: BoxHandle,
    to: Point,
    free: bool,
) -> Result<PlacedBox, Message> {
    match handle {
        BoxHandle::Move => Ok(PlacedBox {
            corner: (to.0 - start.size.0 / 2.0, to.1 - start.size.1 / 2.0),
            ..*start
        }),
        BoxHandle::Turn => {
            let (cx, cy) = start.center();
            let (dx, dy) = (to.0 - cx, to.1 - cy);
            if dx == 0.0 && dy == 0.0 {
                return Err(Message::new("pipeline-box-turn-centre"));
            }
            let step = if free {
                FREE_TURN_STEP_DEGREES
            } else {
                TURN_STEP_DEGREES
            };
            let degrees = (math::atan2(dy, dx).to_degrees() / step).round() * step;
            Ok(PlacedBox {
                rotation: normalised(degrees),
                ..*start
            })
        }
        BoxHandle::Size(k) if k < 4 => {
            let corners = start.corners();
            let opposite = corners[(k + 2) % 4];
            let diagonal = (corners[k].0 - opposite.0, corners[k].1 - opposite.1);
            let length2 = diagonal.0 * diagonal.0 + diagonal.1 * diagonal.1;
            if length2 == 0.0 {
                return Err(Message::new("pipeline-box-no-size"));
            }
            let factor =
                ((to.0 - opposite.0) * diagonal.0 + (to.1 - opposite.1) * diagonal.1) / length2;
            let size = (start.size.0 * factor, start.size.1 * factor);
            if size.0.min(size.1) < MIN_SIZE_MM {
                return Err(Message::new("pipeline-box-too-small")
                    .arg("min", Value::Length(MIN_SIZE_MM, Digits::Shortest)));
            }
            // The centre moves along the diagonal, so the opposite corner stays.
            let center = (
                opposite.0 + diagonal.0 * factor / 2.0,
                opposite.1 + diagonal.1 * factor / 2.0,
            );
            Ok(PlacedBox {
                corner: (center.0 - size.0 / 2.0, center.1 - size.1 / 2.0),
                size,
                rotation: start.rotation,
            })
        }
        BoxHandle::Size(k) => Err(Message::new("pipeline-box-no-corner").arg("corner", k)),
        BoxHandle::Side(k) => side_dragged(start, k, to),
    }
}

/// `start` with side `k` dragged to `to`: that side moves along the box's own axis, the
/// opposite side stays.
fn side_dragged(start: &PlacedBox, k: usize, to: Point) -> Result<PlacedBox, Message> {
    let (cx, cy) = start.center();
    let local = rotated([to.0 - cx, to.1 - cy], -start.rotation);
    let (hw, hh) = (start.size.0 / 2.0, start.size.1 / 2.0);
    // The new size and the centre's move, in the box's own axes.
    let (size, shift) = match k {
        0 => ((start.size.0, hh - local[1]), [0.0, (local[1] + hh) / 2.0]),
        1 => ((local[0] + hw, start.size.1), [(local[0] - hw) / 2.0, 0.0]),
        2 => ((start.size.0, local[1] + hh), [0.0, (local[1] - hh) / 2.0]),
        3 => ((hw - local[0], start.size.1), [(local[0] + hw) / 2.0, 0.0]),
        _ => return Err(Message::new("pipeline-box-no-corner").arg("corner", k)),
    };
    if size.0.min(size.1) < MIN_SIZE_MM {
        return Err(Message::new("pipeline-box-too-small")
            .arg("min", Value::Length(MIN_SIZE_MM, Digits::Shortest)));
    }
    let moved = rotated(shift, start.rotation);
    let center = (cx + moved[0], cy + moved[1]);
    Ok(PlacedBox {
        corner: (center.0 - size.0 / 2.0, center.1 - size.1 / 2.0),
        size,
        rotation: start.rotation,
    })
}

/// Degrees in 0 to <360.
fn normalised(degrees: f64) -> f64 {
    let d = degrees.rem_euclid(360.0);
    if d >= 360.0 { 0.0 } else { d }
}

/// `value` rounded to `step`, unless `free`.
fn stepped(value: f64, step: f64, free: bool) -> f64 {
    if free {
        value
    } else {
        (value / step).round() * step
    }
}

/// A picture's box; `aspect` is its height over its width (from its pixels).
pub fn image_box(image: &Image, aspect: f64) -> PlacedBox {
    PlacedBox {
        corner: (image.x, image.y),
        size: (image.width, image.width * aspect),
        rotation: image.rotation,
    }
}

/// `image` placed in box `b`: its width rounded to 0.1 mm unless `free`, the box scaled
/// about its centre to match. Returns (x, y, width, rotation).
pub fn image_in_box(b: &PlacedBox, free: bool) -> (f64, f64, f64, f64) {
    let width = stepped(b.size.0, SIZE_STEP_MM, free);
    let height = if b.size.0 > 0.0 {
        b.size.1 * width / b.size.0
    } else {
        b.size.1
    };
    let (cx, cy) = b.center();
    (cx - width / 2.0, cy - height / 2.0, width, b.rotation)
}

/// A 3D model's box: its footprint's, `aspect` its height over its width
/// (`models::footprint_aspect`). Placed as a picture is, so `image_in_box` reads it back.
pub fn model_box(model: &chipload_job::Model, aspect: f64) -> PlacedBox {
    PlacedBox {
        corner: (model.x, model.y),
        size: (model.width, model.width * aspect),
        rotation: model.rotation,
    }
}

/// A text's box, `size` being its letters' box (`texts::text_size`). On an arc: the square
/// round its ring, centred on the circle's centre, turned as far as its angle is from its
/// side's own (docs/specs/text-on-arc.md §5), so the Turn handle turns it round.
pub fn text_box(text: &Text, size: (f64, f64)) -> PlacedBox {
    if let Some(arc) = &text.arc {
        let across = 2.0 * ring_radius(text, arc);
        return PlacedBox {
            corner: (text.x - across / 2.0, text.y - across / 2.0),
            size: (across, across),
            rotation: (arc.angle - arc.side.default_angle()).rem_euclid(360.0),
        };
    }
    PlacedBox {
        corner: crate::texts::box_corner(text, size),
        size,
        rotation: text.rotation,
    }
}

/// `text` placed in box `b` (from its box of `size`): its capital height scaled with the
/// box and rounded to 0.1 mm unless `free`, its anchor kept. The letters' new box is
/// assumed to scale with the height; it is centred where the dragged box is.
pub fn text_in_box(text: &Text, size: (f64, f64), b: &PlacedBox, free: bool) -> Text {
    if let Some(arc) = &text.arc {
        return arc_text_in_box(text, arc, b, free);
    }
    // Moved or turned only: the height stays exactly.
    let height = if b.size == size || size.1 <= 0.0 {
        text.height
    } else {
        stepped(text.height * b.size.1 / size.1, SIZE_STEP_MM, free)
    };
    let scaled = if text.height > 0.0 {
        height / text.height
    } else {
        1.0
    };
    let new_size = (size.0 * scaled, size.1 * scaled);
    let (cx, cy) = b.center();
    let (x, y) = match text.anchor {
        TextAnchor::Corner => (cx - new_size.0 / 2.0, cy - new_size.1 / 2.0),
        TextAnchor::Center => (cx, cy),
    };
    Text {
        x,
        y,
        height,
        rotation: b.rotation,
        ..text.clone()
    }
}

/// A text along a shape's box: round its letters as they are, unturned (it has no turn of
/// its own; docs/specs/text-along-shape.md §5). None without letters.
pub fn along_text_box(job: &chipload_job::Job, id: u64) -> Option<PlacedBox> {
    let mut lo = (f64::INFINITY, f64::INFINITY);
    let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for shape in job.drawing.shapes.iter().filter(|s| s.text() == Some(id)) {
        for segment in shape.segments() {
            let (a, b) = segment.to_primitive().bounds();
            lo = (lo.0.min(a.0), lo.1.min(a.1));
            hi = (hi.0.max(b.0), hi.1.max(b.1));
        }
    }
    lo.0.is_finite().then_some(PlacedBox {
        corner: lo,
        size: (hi.0 - lo.0, hi.1 - lo.1),
        rotation: 0.0,
    })
}

/// A text along a shape, its box dragged from `start` to `now`: moved as far as the box's
/// centre (so it slides to the point of its shape nearest there), its height scaled with
/// the box (rounded to 0.1 mm unless `free`). A turn is ignored: the shape turns it.
pub fn along_text_in_box(text: &Text, start: &PlacedBox, now: &PlacedBox, free: bool) -> Text {
    let (from, to) = (start.center(), now.center());
    let height = if now.size == start.size || start.size.1 <= 0.0 {
        text.height
    } else {
        stepped(text.height * now.size.1 / start.size.1, SIZE_STEP_MM, free)
    };
    Text {
        x: text.x + to.0 - from.0,
        y: text.y + to.1 - from.1,
        height,
        ..text.clone()
    }
}

/// How far out a text on an arc reaches: its radius and a capital height (its letters
/// stand half a height either side of the circle).
fn ring_radius(text: &Text, arc: &chipload_job::TextArc) -> f64 {
    arc.radius + text.height
}

/// A text on an arc set to box `b`: its centre the box's, its angle turned with the box,
/// its radius and height scaled with it (the height rounded unless `free`).
fn arc_text_in_box(text: &Text, arc: &chipload_job::TextArc, b: &PlacedBox, free: bool) -> Text {
    let across = 2.0 * ring_radius(text, arc);
    let (height, radius) = if (b.size.0 - across).abs() < f64::EPSILON * across.max(1.0) {
        (text.height, arc.radius)
    } else {
        let factor = b.size.0 / across;
        let height = stepped(text.height * factor, SIZE_STEP_MM, free);
        (height, arc.radius * factor)
    };
    let (x, y) = b.center();
    let angle = (arc.side.default_angle() + b.rotation).rem_euclid(360.0);
    Text {
        x,
        y,
        height,
        arc: Some(chipload_job::TextArc {
            radius,
            angle,
            ..*arc
        }),
        ..text.clone()
    }
}

#[cfg(test)]
mod turned_box_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_turned_square_gets_a_box_turned_with_it() {
        // A 10 mm square turned 30° about (5, 5): its own box is 10 x 10, turned 30°.
        let corners = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]].map(|p| {
            let q = rotated([p[0] - 5.0, p[1] - 5.0], 30.0);
            (q[0] + 5.0, q[1] + 5.0)
        });
        let prims: Vec<Primitive> = (0..4)
            .map(|k| {
                Primitive::Line(Line {
                    start: corners[k],
                    end: corners[(k + 1) % 4],
                })
            })
            .collect();
        let b = turned_box(&prims, 30.0, 1.0).unwrap();
        assert!((b.size.0 - 12.0).abs() < 1e-9 && (b.size.1 - 12.0).abs() < 1e-9);
        assert!((b.center().0 - 5.0).abs() < 1e-9 && (b.center().1 - 5.0).abs() < 1e-9);
        assert_eq!(b.rotation, 30.0);
        // Upright, the same square's box is wider.
        let upright = turned_box(&prims, 0.0, 0.0).unwrap();
        assert!(upright.size.0 > 13.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Point, b: Point) -> bool {
        (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
    }

    fn sample() -> PlacedBox {
        PlacedBox {
            corner: (10.0, 20.0),
            size: (40.0, 10.0),
            rotation: 30.0,
        }
    }

    #[test]
    fn a_side_stretches_one_way_its_opposite_side_staying() {
        // docs/specs/scale-and-stretch.md §3: the right side of a box turned 30°, dragged
        // 10 further out along the box's own X axis.
        let b = sample();
        let handles = side_handles(&b);
        let corners = b.corners();
        let (_, right) = handles[1];
        assert!(close(
            right,
            (
                (corners[1].0 + corners[2].0) / 2.0,
                (corners[1].1 + corners[2].1) / 2.0
            )
        ));
        let a = 30f64.to_radians();
        let to = (right.0 + 10.0 * math::cos(a), right.1 + 10.0 * math::sin(a));
        let wider = drag_box(&b, BoxHandle::Side(1), to, false).unwrap();
        assert!((wider.size.0 - 50.0).abs() < 1e-9 && wider.size.1 == 10.0);
        let after = wider.corners();
        assert!(close(after[0], corners[0]) && close(after[3], corners[3]));
        // The bottom dragged up past the top: too small.
        let (_, bottom) = handles[0];
        let up = (
            bottom.0 - 20.0 * math::sin(a),
            bottom.1 + 20.0 * math::cos(a),
        );
        assert!(drag_box(&b, BoxHandle::Side(0), up, false).is_err());
    }

    #[test]
    fn moving_puts_the_centre_at_the_cursor() {
        let moved = drag_box(&sample(), BoxHandle::Move, (100.0, 50.0), false).unwrap();
        assert!(close(moved.center(), (100.0, 50.0)));
        assert_eq!((moved.size, moved.rotation), ((40.0, 10.0), 30.0));
    }

    #[test]
    fn turning_follows_the_cursor_in_steps() {
        let b = sample();
        let (cx, cy) = b.center();
        let a = 50f64.to_radians();
        let to = (cx + 10.0 * math::cos(a), cy + 10.0 * math::sin(a));
        assert_eq!(
            drag_box(&b, BoxHandle::Turn, to, false).unwrap().rotation,
            45.0
        );
        let free = drag_box(&b, BoxHandle::Turn, to, true).unwrap().rotation;
        assert!((free - 50.0).abs() < 1e-9);
        let below = (cx + 1.0, cy - 1.0);
        assert_eq!(
            drag_box(&b, BoxHandle::Turn, below, false)
                .unwrap()
                .rotation,
            315.0
        );
        assert!(drag_box(&b, BoxHandle::Turn, (cx, cy), false).is_err());
    }

    #[test]
    fn a_corner_scales_evenly_and_keeps_the_opposite_corner() {
        let b = sample();
        let corners = b.corners();
        // Dragging the upper-right corner out to twice the diagonal.
        let to = (
            2.0 * corners[2].0 - corners[0].0,
            2.0 * corners[2].1 - corners[0].1,
        );
        let scaled = drag_box(&b, BoxHandle::Size(2), to, false).unwrap();
        assert!((scaled.size.0 - 80.0).abs() < 1e-9 && (scaled.size.1 - 20.0).abs() < 1e-9);
        assert!(close(scaled.corners()[0], corners[0]));
        assert!(close(scaled.corners()[2], to));
        assert_eq!(scaled.rotation, 30.0);
    }

    #[test]
    fn too_small_is_refused() {
        let b = sample();
        let opposite = b.corners()[0];
        assert!(drag_box(&b, BoxHandle::Size(2), opposite, false).is_err());
        assert!(drag_box(&b, BoxHandle::Size(4), (0.0, 0.0), false).is_err());
    }

    #[test]
    fn a_picture_in_a_box_rounds_its_width_about_the_centre() {
        let b = PlacedBox {
            corner: (0.0, 0.0),
            size: (50.04, 25.02),
            rotation: 10.0,
        };
        let (x, y, width, rotation) = image_in_box(&b, false);
        assert!((width - 50.0).abs() < 1e-9);
        assert!((x - 0.02).abs() < 1e-9 && (y - 0.01).abs() < 1e-9);
        assert_eq!(rotation, 10.0);
    }

    #[test]
    fn a_centred_text_keeps_its_anchor_at_the_new_centre() {
        let text = Text {
            along: None,
            id: 1,
            text: "A".into(),
            font: "FreeSans".into(),
            height: 10.0,
            x: 5.0,
            y: 5.0,
            anchor: TextAnchor::Center,
            rotation: 0.0,
            align: chipload_job::TextAlign::Left,
            spacing: 0.0,
            line_spacing: 1.6,
            layer: "text".into(),
            arc: None,
        };
        let size = (8.0, 10.0);
        let b = text_box(&text, size);
        assert!(close(b.center(), (5.0, 5.0)));
        let grown = drag_box(&b, BoxHandle::Size(2), (17.0, 20.0), false).unwrap();
        let after = text_in_box(&text, size, &grown, false);
        assert!((after.height - 20.0).abs() < 1e-9);
        assert_eq!(after.anchor, TextAnchor::Center);
        assert!(close((after.x, after.y), grown.center()));
        let moved = drag_box(&b, BoxHandle::Move, (50.0, 60.0), false).unwrap();
        let after = text_in_box(&text, size, &moved, false);
        assert_eq!((after.x, after.y, after.height), (50.0, 60.0, 10.0));
    }

    #[test]
    fn a_text_on_an_arc_has_the_square_round_its_ring_and_turns_its_angle() {
        // docs/specs/text-on-arc.md §5.
        let text = Text {
            along: None,
            id: 1,
            text: "ROUND".into(),
            font: "FreeSans".into(),
            height: 10.0,
            x: 5.0,
            y: 5.0,
            anchor: TextAnchor::Corner,
            rotation: 0.0,
            align: chipload_job::TextAlign::Center,
            spacing: 0.0,
            line_spacing: 1.6,
            layer: "text".into(),
            arc: Some(chipload_job::TextArc {
                radius: 40.0,
                side: chipload_job::ArcSide::Top,
                angle: 90.0,
            }),
        };
        let b = text_box(&text, (1.0, 1.0));
        assert!(close(b.center(), (5.0, 5.0)) && b.size == (100.0, 100.0));
        assert_eq!(b.rotation, 0.0);
        // Moved and turned: the centre goes, the angle turns with the box.
        let moved = PlacedBox {
            corner: (-40.0, -50.0),
            rotation: 30.0,
            ..b
        };
        let after = text_in_box(&text, (1.0, 1.0), &moved, false);
        assert!(close((after.x, after.y), (10.0, 0.0)));
        let arc = after.arc.unwrap();
        assert_eq!((arc.angle, arc.radius, after.height), (120.0, 40.0, 10.0));
        // Twice the size: twice the radius and height.
        let grown = PlacedBox {
            size: (200.0, 200.0),
            ..b
        };
        let after = text_in_box(&text, (1.0, 1.0), &grown, false);
        assert_eq!((after.arc.unwrap().radius, after.height), (80.0, 20.0));
    }
}
