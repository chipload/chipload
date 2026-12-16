// SPDX-License-Identifier: GPL-3.0-or-later
//! Small line icons painted with egui's painter, for the Browser and the header
//! (docs/specs/browser-and-layout.md §2, decision 8). Painted, not taken from an icon font,
//! so no font file or licence comes with them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

/// Every icon the interface paints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Project,
    Settings,
    Tools,
    Endmill,
    Drill,
    Vbit,
    Ballnose,
    Relief,
    /// A 3D model: a box seen from a corner.
    Model,
    Drawing,
    Dxf,
    Layer,
    Image,
    Text,
    /// A sign's frame: a rounded outline, a border line, words.
    Frame,
    Circle,
    Rectangle,
    /// An arc slot: a slot bent round a centre.
    SlotArc,
    /// Mirror: a shape and its image about a dashed line.
    Mirror,
    Scale,
    /// A spline: a smooth curve through points.
    Spline,
    /// An ellipse, wider than tall.
    Ellipse,
    /// An ellipse drawn from its centre.
    EllipseCentre,
    /// An arc drawn from its centre.
    ArcCentre,
    /// A polygon drawn by its centre and a side's middle.
    PolygonSide,
    /// A polygon drawn on one of its sides.
    PolygonEdge,
    /// A circle drawn by the two ends of a diameter.
    CircleTwoPoints,
    /// A circle drawn through three points.
    CircleThreePoints,
    /// A rectangle drawn from its centre.
    RectangleCentre,
    /// A rectangle drawn on a slanted edge.
    RectangleAligned,
    Polyline,
    Arc,
    Slot,
    Polygon,
    Offset,
    Fillet,
    Chamfer,
    Trim,
    Extend,
    Break,
    Union,
    Subtract,
    Intersect,
    Array,
    PolarArray,
    AlignLeft,
    AlignCentre,
    AlignRight,
    AlignTop,
    AlignMiddle,
    AlignBottom,
    DistributeAcross,
    DistributeUp,
    Paths,
    Profile,
    Pocket,
    Vcarve,
    FollowPath,
    /// Two arrows, a ring and a centre: the Compass (docs/specs/compass.md).
    Compass,
    /// A board's edge in section, its top corner bevelled: a chamfer operation
    /// (docs/specs/chamfer.md).
    EdgeChamfer,
    /// A groove pointed at both ends, with its centre line: a flute operation
    /// (docs/specs/fluting.md).
    Flute,
    /// A square filled with crossing lines: a fill pattern operation
    /// (docs/specs/fill-pattern.md).
    Hatch,
    /// A raised shape in section, its sides sloping to a ridge: a prism operation
    /// (docs/specs/prism.md).
    Prism,
    /// A board's edge in section with a cove cut into it: a moulding operation
    /// (docs/specs/moulding.md).
    Moulding,
    Holes,
    Surface,
    Eye,
    EyeOff,
    New,
    Open,
    Save,
    Import,
    Undo,
    Redo,
    Generate,
    Stop,
    Export,
    Fit,
    Top,
    ThreeD,
    Simulation,
    Measure,
    Grid,
    /// Snapping: a magnet.
    Snap,
    Toolpath,
    Part,
    Machine,
    ThemeLight,
    ThemeDark,
    ThemeSystem,
    /// Books on a shelf: the user's library.
    Library,
    /// A board with its grain: a material.
    Material,
    /// A style: a stamp, an operation used again (docs/specs/styles.md).
    Style,
    /// Two axes from a dot: the G-code's zero (docs/specs/work-zero-marker.md §2).
    WorkZero,
    /// Edit mode: a pencil (docs/specs/edit-and-simulate.md §2).
    Edit,
    /// A board with an arrow over it: turn the board over (docs/specs/two-sided.md §10.2).
    TurnOver,
    /// A board hanging from two chains, a line of words on it: a sign.
    Sign,
    /// A padlock: set elsewhere, followed here (a back's stock and zero, two-sided.md §10a).
    Lock,
}

/// Line width of the icons, points.
const LINE: f32 = 1.2;
/// Segments of a painted circle.
const CIRCLE_STEPS: usize = 24;

/// Paint `icon` into `rect` (square is best) in `color`.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let pen = Pen {
        painter,
        rect,
        stroke: Stroke::new(LINE, color),
    };
    match icon {
        Icon::Project => pen.cube(),
        Icon::Library => {
            pen.closed(&[(0.14, 0.2), (0.3, 0.2), (0.3, 0.82), (0.14, 0.82)]);
            pen.closed(&[(0.36, 0.3), (0.52, 0.3), (0.52, 0.82), (0.36, 0.82)]);
            pen.closed(&[(0.58, 0.28), (0.72, 0.24), (0.88, 0.78), (0.74, 0.82)]);
            pen.line([(0.08, 0.88), (0.92, 0.88)]);
        }
        Icon::Settings => pen.gear(),
        Icon::Tools => {
            pen.endmill(0.3);
            pen.line([(0.62, 0.15), (0.62, 0.85)]);
            pen.line([(0.62, 0.85), (0.78, 0.85)]);
        }
        Icon::Endmill => pen.endmill(0.5),
        Icon::Drill => {
            pen.poly(&[
                (0.38, 0.1),
                (0.38, 0.7),
                (0.5, 0.92),
                (0.62, 0.7),
                (0.62, 0.1),
            ]);
            pen.line([(0.38, 0.45), (0.62, 0.3)]);
            pen.line([(0.38, 0.65), (0.62, 0.5)]);
        }
        Icon::Vbit => {
            pen.poly(&[
                (0.4, 0.1),
                (0.4, 0.45),
                (0.25, 0.45),
                (0.5, 0.92),
                (0.75, 0.45),
            ]);
            pen.poly(&[(0.75, 0.45), (0.6, 0.45), (0.6, 0.1)]);
        }
        Icon::Ballnose => {
            // An end mill whose end is a half circle.
            let mut outline = vec![(0.63, 0.1), (0.37, 0.1)];
            outline.extend(pen.arc((0.5, 0.77), 0.13, std::f32::consts::PI, 0.0));
            pen.closed(&outline);
            pen.line([(0.37, 0.45), (0.63, 0.33)]);
            pen.line([(0.37, 0.63), (0.63, 0.51)]);
        }
        Icon::Relief => {
            // A mound on a board.
            pen.line([(0.1, 0.8), (0.9, 0.8)]);
            let hill = pen.arc(
                (0.5, 0.8),
                0.32,
                std::f32::consts::PI,
                std::f32::consts::TAU,
            );
            pen.poly(&hill);
        }
        Icon::Model => {
            pen.closed(&[
                (0.5, 0.12),
                (0.86, 0.3),
                (0.86, 0.7),
                (0.5, 0.88),
                (0.14, 0.7),
                (0.14, 0.3),
            ]);
            pen.poly(&[(0.14, 0.3), (0.5, 0.48), (0.86, 0.3)]);
            pen.line([(0.5, 0.48), (0.5, 0.88)]);
        }
        Icon::Drawing | Icon::Dxf => {
            pen.sheet();
            if icon == Icon::Dxf {
                pen.line([(0.3, 0.5), (0.7, 0.5)]);
                pen.line([(0.3, 0.68), (0.7, 0.68)]);
            } else {
                pen.circle((0.5, 0.6), 0.16);
            }
        }
        Icon::Layer => {
            pen.closed(&[(0.5, 0.2), (0.9, 0.4), (0.5, 0.6), (0.1, 0.4)]);
            pen.poly(&[(0.1, 0.6), (0.5, 0.8), (0.9, 0.6)]);
        }
        Icon::Image => {
            pen.closed(&[(0.1, 0.2), (0.9, 0.2), (0.9, 0.8), (0.1, 0.8)]);
            pen.poly(&[
                (0.15, 0.75),
                (0.4, 0.45),
                (0.58, 0.62),
                (0.7, 0.52),
                (0.85, 0.7),
            ]);
            pen.circle((0.68, 0.36), 0.06);
        }
        // A capital A (docs/specs/text.md §5).
        Icon::Text => {
            pen.poly(&[(0.18, 0.86), (0.5, 0.14), (0.82, 0.86)]);
            pen.poly(&[(0.31, 0.6), (0.69, 0.6)]);
        }
        Icon::Sign => {
            pen.line([(0.3, 0.1), (0.3, 0.3)]);
            pen.line([(0.7, 0.1), (0.7, 0.3)]);
            pen.closed(&[(0.1, 0.3), (0.9, 0.3), (0.9, 0.78), (0.1, 0.78)]);
            pen.line([(0.25, 0.54), (0.75, 0.54)]);
        }
        Icon::Frame => {
            pen.rounded((0.5, 0.5), 0.42, 0.12);
            pen.closed(&[(0.24, 0.24), (0.76, 0.24), (0.76, 0.76), (0.24, 0.76)]);
            pen.poly(&[(0.37, 0.5), (0.63, 0.5)]);
        }
        Icon::Circle => pen.circle((0.5, 0.5), 0.36),
        Icon::Rectangle => pen.closed(&[(0.12, 0.25), (0.88, 0.25), (0.88, 0.75), (0.12, 0.75)]),
        Icon::CircleTwoPoints => {
            pen.circle((0.5, 0.5), 0.36);
            pen.line([(0.14, 0.5), (0.86, 0.5)]);
            pen.dot((0.14, 0.5), 0.05);
            pen.dot((0.86, 0.5), 0.05);
        }
        Icon::CircleThreePoints => {
            pen.circle((0.5, 0.5), 0.36);
            // Three points on the circle: upper left, upper right, bottom.
            for (x, y) in [(0.19, 0.32), (0.81, 0.32), (0.5, 0.86)] {
                pen.dot((x, y), 0.05);
            }
        }
        Icon::RectangleCentre => {
            pen.closed(&[(0.12, 0.25), (0.88, 0.25), (0.88, 0.75), (0.12, 0.75)]);
            pen.dot((0.5, 0.5), 0.05);
            pen.line([(0.5, 0.5), (0.88, 0.25)]);
        }
        Icon::RectangleAligned => {
            pen.closed(&[(0.1, 0.62), (0.62, 0.2), (0.9, 0.55), (0.38, 0.97)]);
            pen.dot((0.1, 0.62), 0.05);
            pen.dot((0.62, 0.2), 0.05);
        }
        Icon::Polyline => pen.poly(&[(0.1, 0.8), (0.3, 0.3), (0.55, 0.65), (0.9, 0.2)]),
        Icon::Arc => {
            // Screen y grows downwards: angles past PI bow upwards.
            let points = pen.arc((0.5, 0.78), 0.4, PI + 0.35, TAU - 0.35);
            pen.poly(&points);
            if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
                pen.dot(first, 0.05);
                pen.dot(last, 0.05);
            }
        }
        Icon::Offset => {
            pen.closed(&[(0.35, 0.35), (0.65, 0.35), (0.65, 0.65), (0.35, 0.65)]);
            pen.rounded((0.5, 0.5), 0.38, 0.12);
        }
        Icon::Fillet => {
            let mut points = vec![(0.15, 0.85), (0.15, 0.45)];
            points.extend(pen.arc((0.55, 0.45), 0.4, PI, PI + FRAC_PI_2));
            points.push((0.85, 0.05));
            pen.poly(&points);
        }
        Icon::Chamfer => pen.poly(&[(0.15, 0.85), (0.15, 0.4), (0.4, 0.15), (0.85, 0.15)]),
        // A line crossing another, the piece beyond it cut away (dotted).
        Icon::Trim => {
            pen.line([(0.6, 0.1), (0.6, 0.9)]);
            pen.line([(0.1, 0.5), (0.6, 0.5)]);
            pen.dot((0.72, 0.5), 0.03);
            pen.dot((0.84, 0.5), 0.03);
        }
        // A line grown up to a wall.
        Icon::Extend => {
            pen.line([(0.85, 0.1), (0.85, 0.9)]);
            pen.line([(0.1, 0.5), (0.45, 0.5)]);
            pen.poly(&[(0.5, 0.5), (0.85, 0.5)]);
            pen.poly(&[(0.7, 0.4), (0.82, 0.5), (0.7, 0.6)]);
        }
        // A line with a gap in it.
        Icon::Break => {
            pen.line([(0.1, 0.6), (0.42, 0.4)]);
            pen.line([(0.58, 0.6), (0.9, 0.4)]);
        }
        // Two overlapping circles: their joined outline, the left one with the right bitten
        // out of it, and the lens they share (the rest dotted).
        Icon::Union => {
            let third = PI / 3.0;
            let mut points = pen.arc(LEFT, BOOLEAN_R, third, TAU - third);
            points.extend(pen.arc(RIGHT, BOOLEAN_R, PI + third, PI + TAU - third));
            pen.closed(&points);
        }
        Icon::Subtract => {
            let third = PI / 3.0;
            let mut points = pen.arc(LEFT, BOOLEAN_R, third, TAU - third);
            points.extend(pen.arc(RIGHT, BOOLEAN_R, PI + third, PI - third));
            pen.closed(&points);
            dotted_arc(&pen, RIGHT, -2.0 * third, 2.0 * third);
        }
        Icon::Intersect => {
            let third = PI / 3.0;
            let mut points = pen.arc(LEFT, BOOLEAN_R, -third, third);
            points.extend(pen.arc(RIGHT, BOOLEAN_R, PI - third, PI + third));
            pen.closed(&points);
            dotted_arc(&pen, LEFT, PI - 2.0 * third, PI + 2.0 * third);
            dotted_arc(&pen, RIGHT, -2.0 * third, 2.0 * third);
        }
        // Copies in a grid, and round a centre.
        Icon::Array => {
            for (x, y) in [(0.3, 0.3), (0.7, 0.3), (0.3, 0.7), (0.7, 0.7)] {
                pen.closed(&[
                    (x - 0.13, y - 0.13),
                    (x + 0.13, y - 0.13),
                    (x + 0.13, y + 0.13),
                    (x - 0.13, y + 0.13),
                ]);
            }
        }
        Icon::PolarArray => {
            pen.dot((0.5, 0.5), 0.04);
            for k in 0..6 {
                let t = k as f32 * TAU / 6.0;
                pen.circle((0.5 + 0.32 * t.cos(), 0.5 + 0.32 * t.sin()), 0.09);
            }
        }
        // Two bars lined up on a line (left, centre, right; top, middle, bottom), drawn
        // across and turned for the vertical ones.
        Icon::AlignLeft => align_icon(&pen, 0.15, false, false),
        Icon::AlignCentre => align_icon(&pen, 0.5, false, false),
        Icon::AlignRight => align_icon(&pen, 0.85, false, false),
        Icon::AlignTop => align_icon(&pen, 0.15, true, false),
        Icon::AlignMiddle => align_icon(&pen, 0.5, true, false),
        Icon::AlignBottom => align_icon(&pen, 0.85, true, false),
        // Three boxes with even gaps between them.
        Icon::DistributeAcross => align_icon(&pen, 0.0, false, true),
        Icon::DistributeUp => align_icon(&pen, 0.0, true, true),
        Icon::Polygon => {
            let points: Vec<(f32, f32)> = (0..6)
                .map(|k| {
                    let t = k as f32 * TAU / 6.0;
                    (0.5 + 0.38 * t.cos(), 0.5 + 0.38 * t.sin())
                })
                .collect();
            pen.closed(&points);
        }
        Icon::PolygonSide | Icon::PolygonEdge => {
            let points: Vec<(f32, f32)> = (0..6)
                .map(|k| {
                    let t = k as f32 * TAU / 6.0;
                    (0.5 + 0.38 * t.cos(), 0.5 + 0.38 * t.sin())
                })
                .collect();
            pen.closed(&points);
            if icon == Icon::PolygonSide {
                // The centre and a flat's middle.
                let flat = 0.5 + 0.38 * (TAU / 12.0).cos();
                pen.dot((0.5, 0.5), 0.05);
                pen.line([(0.5, 0.5), (0.5, flat)]);
                pen.dot((0.5, flat), 0.05);
            } else {
                // The bottom side's two ends.
                pen.dot(points[1], 0.06);
                pen.dot(points[2], 0.06);
            }
        }
        Icon::SlotArc => {
            // Screen y grows downwards: angles past PI bow upwards. Round caps at its ends.
            let centre = (0.5, 0.85);
            let (from, to) = (PI + 0.45, TAU - 0.45);
            let mut points = pen.arc(centre, 0.62, from, to);
            let end = (centre.0 + 0.5 * to.cos(), centre.1 + 0.5 * to.sin());
            points.extend(pen.arc(end, 0.12, to, to + PI));
            points.extend(pen.arc(centre, 0.38, to, from));
            let start = (centre.0 + 0.5 * from.cos(), centre.1 + 0.5 * from.sin());
            points.extend(pen.arc(start, 0.12, from + PI, from + TAU));
            pen.closed(&points);
        }
        Icon::Mirror => {
            // A triangle, its image across the dashed line in the middle.
            pen.closed(&[(0.42, 0.2), (0.42, 0.8), (0.1, 0.8)]);
            pen.closed(&[(0.58, 0.2), (0.58, 0.8), (0.9, 0.8)]);
            for k in 0..5 {
                let y = 0.08 + k as f32 * 0.2;
                pen.line([(0.5, y), (0.5, y + 0.1)]);
            }
        }
        Icon::Scale => {
            // A small square grown into a large one from their shared corner, with the
            // line measured along the bottom.
            pen.closed(&[(0.1, 0.9), (0.1, 0.55), (0.45, 0.55), (0.45, 0.9)]);
            pen.closed(&[(0.1, 0.9), (0.1, 0.1), (0.9, 0.1), (0.9, 0.9)]);
            pen.line([(0.45, 0.55), (0.8, 0.2)]);
            pen.dot((0.1, 0.9), 0.06);
        }
        Icon::Ellipse => pen.ellipse((0.5, 0.5), 0.42, 0.26),
        Icon::EllipseCentre => {
            pen.ellipse((0.5, 0.5), 0.42, 0.26);
            pen.dot((0.5, 0.5), 0.06);
        }
        Icon::Spline => {
            // An S through three points, as a few short lines.
            let points: Vec<(f32, f32)> = (0..=16)
                .map(|k| {
                    let t = k as f32 / 16.0;
                    (0.1 + 0.8 * t, 0.5 - 0.3 * (t * TAU).sin())
                })
                .collect();
            pen.poly(&points);
            for p in [points[0], points[8], points[16]] {
                pen.dot(p, 0.05);
            }
        }
        Icon::ArcCentre => {
            // Screen y grows downwards: angles past PI bow upwards.
            let centre = (0.5, 0.72);
            let points = pen.arc(centre, 0.4, PI + 0.35, TAU - 0.35);
            pen.poly(&points);
            pen.dot(centre, 0.05);
            if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
                pen.line([centre, first]);
                pen.line([centre, last]);
            }
        }
        Icon::Slot => {
            let mut points = pen.arc((0.68, 0.5), 0.2, -FRAC_PI_2, FRAC_PI_2);
            points.extend(pen.arc((0.32, 0.5), 0.2, FRAC_PI_2, PI + FRAC_PI_2));
            pen.closed(&points);
        }
        Icon::Paths => pen.poly(&[
            (0.1, 0.6),
            (0.25, 0.35),
            (0.4, 0.35),
            (0.6, 0.65),
            (0.75, 0.65),
            (0.9, 0.4),
        ]),
        Icon::Profile => {
            pen.closed(&[(0.3, 0.3), (0.7, 0.3), (0.7, 0.7), (0.3, 0.7)]);
            pen.rounded((0.5, 0.5), 0.35, 0.12);
        }
        Icon::Pocket => {
            pen.closed(&[(0.12, 0.12), (0.88, 0.12), (0.88, 0.88), (0.12, 0.88)]);
            pen.closed(&[(0.3, 0.3), (0.7, 0.3), (0.7, 0.7), (0.3, 0.7)]);
            pen.line([(0.45, 0.5), (0.55, 0.5)]);
        }
        Icon::Vcarve => {
            pen.poly(&[(0.1, 0.25), (0.5, 0.85), (0.9, 0.25)]);
            pen.line([(0.1, 0.25), (0.9, 0.25)]);
        }
        Icon::FollowPath => {
            pen.wave();
            pen.dot((0.12, 0.62), 0.07);
        }
        Icon::Compass => {
            pen.line([(0.42, 0.58), (0.9, 0.58)]);
            pen.poly(&[(0.78, 0.48), (0.9, 0.58), (0.78, 0.68)]);
            pen.line([(0.42, 0.58), (0.42, 0.1)]);
            pen.poly(&[(0.32, 0.22), (0.42, 0.1), (0.52, 0.22)]);
            pen.circle((0.42, 0.58), 0.18);
        }
        Icon::EdgeChamfer => {
            pen.closed(&[
                (0.12, 0.85),
                (0.12, 0.2),
                (0.55, 0.2),
                (0.88, 0.53),
                (0.88, 0.85),
            ]);
            pen.line([(0.62, 0.12), (0.96, 0.46)]);
        }
        Icon::Moulding => {
            pen.line([(0.1, 0.25), (0.45, 0.25)]);
            pen.line([(0.45, 0.25), (0.45, 0.4)]);
            pen.line([(0.75, 0.7), (0.9, 0.7)]);
            pen.line([(0.9, 0.7), (0.9, 0.9)]);
            pen.line([(0.9, 0.9), (0.1, 0.9)]);
            pen.line([(0.1, 0.9), (0.1, 0.25)]);
            pen.line([(0.45, 0.4), (0.52, 0.55)]);
            pen.line([(0.52, 0.55), (0.6, 0.64)]);
            pen.line([(0.6, 0.64), (0.75, 0.7)]);
        }
        Icon::Prism => {
            pen.closed(&[(0.08, 0.82), (0.5, 0.18), (0.92, 0.82)]);
            pen.line([(0.5, 0.18), (0.5, 0.82)]);
        }
        Icon::Hatch => {
            pen.closed(&[(0.12, 0.12), (0.88, 0.12), (0.88, 0.88), (0.12, 0.88)]);
            pen.line([(0.12, 0.5), (0.5, 0.12)]);
            pen.line([(0.12, 0.88), (0.88, 0.12)]);
            pen.line([(0.5, 0.88), (0.88, 0.5)]);
            pen.line([(0.5, 0.12), (0.88, 0.5)]);
            pen.line([(0.12, 0.12), (0.88, 0.88)]);
            pen.line([(0.12, 0.5), (0.5, 0.88)]);
        }
        Icon::Flute => {
            pen.closed(&[
                (0.5, 0.06),
                (0.62, 0.22),
                (0.68, 0.5),
                (0.62, 0.78),
                (0.5, 0.94),
                (0.38, 0.78),
                (0.32, 0.5),
                (0.38, 0.22),
            ]);
            pen.line([(0.5, 0.28), (0.5, 0.72)]);
        }
        Icon::Holes => {
            pen.circle((0.5, 0.5), 0.34);
            pen.line([(0.5, 0.28), (0.5, 0.72)]);
            pen.line([(0.28, 0.5), (0.72, 0.5)]);
        }
        Icon::Material => {
            pen.closed(&[(0.1, 0.3), (0.9, 0.3), (0.9, 0.7), (0.1, 0.7)]);
            pen.poly(&[(0.18, 0.43), (0.4, 0.39), (0.6, 0.46), (0.82, 0.42)]);
            pen.poly(&[(0.18, 0.58), (0.45, 0.54), (0.65, 0.6), (0.82, 0.56)]);
        }
        Icon::Style => {
            pen.closed(&[(0.4, 0.12), (0.6, 0.12), (0.6, 0.42), (0.4, 0.42)]);
            pen.closed(&[(0.16, 0.42), (0.84, 0.42), (0.84, 0.64), (0.16, 0.64)]);
            pen.line([(0.16, 0.82), (0.84, 0.82)]);
        }
        Icon::Surface => {
            pen.poly(&[
                (0.12, 0.25),
                (0.88, 0.25),
                (0.88, 0.5),
                (0.12, 0.5),
                (0.12, 0.75),
                (0.88, 0.75),
            ]);
        }
        Icon::New => {
            pen.sheet();
            pen.line([(0.36, 0.6), (0.66, 0.6)]);
            pen.line([(0.51, 0.45), (0.51, 0.75)]);
        }
        Icon::Open => {
            pen.closed(&[
                (0.08, 0.25),
                (0.38, 0.25),
                (0.46, 0.35),
                (0.92, 0.35),
                (0.92, 0.82),
                (0.08, 0.82),
            ]);
            pen.line([(0.08, 0.48), (0.92, 0.48)]);
        }
        Icon::Save => {
            pen.closed(&[
                (0.12, 0.12),
                (0.75, 0.12),
                (0.88, 0.25),
                (0.88, 0.88),
                (0.12, 0.88),
            ]);
            pen.closed(&[(0.3, 0.12), (0.66, 0.12), (0.66, 0.36), (0.3, 0.36)]);
            pen.closed(&[(0.28, 0.56), (0.72, 0.56), (0.72, 0.88), (0.28, 0.88)]);
        }
        Icon::Import => {
            pen.sheet();
            pen.line([(0.51, 0.38), (0.51, 0.78)]);
            pen.poly(&[(0.36, 0.63), (0.51, 0.78), (0.66, 0.63)]);
        }
        Icon::Undo | Icon::Redo => {
            let flip = |p: (f32, f32)| {
                if icon == Icon::Redo {
                    (1.0 - p.0, p.1)
                } else {
                    p
                }
            };
            // Over the top from right to left, the head at the left end.
            let arc: Vec<(f32, f32)> = pen
                .arc((0.5, 0.62), 0.3, 0.0, -PI)
                .into_iter()
                .map(flip)
                .collect();
            pen.poly(&arc);
            pen.poly(&[flip((0.06, 0.5)), flip((0.2, 0.66)), flip((0.34, 0.5))]);
        }
        Icon::Generate => {
            let points = vec![
                pen.at((0.25, 0.15)),
                pen.at((0.85, 0.5)),
                pen.at((0.25, 0.85)),
            ];
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Stop => {
            let r = Rect::from_min_max(pen.at((0.22, 0.22)), pen.at((0.78, 0.78)));
            painter.rect_filled(r, 1.0, color);
        }
        Icon::Export => {
            pen.line([(0.5, 0.1), (0.5, 0.62)]);
            pen.poly(&[(0.3, 0.42), (0.5, 0.62), (0.7, 0.42)]);
            pen.poly(&[(0.12, 0.6), (0.12, 0.88), (0.88, 0.88), (0.88, 0.6)]);
        }
        Icon::Fit => {
            for (x, y, dx, dy) in [
                (0.1, 0.1, 1.0, 1.0),
                (0.9, 0.1, -1.0, 1.0),
                (0.9, 0.9, -1.0, -1.0),
                (0.1, 0.9, 1.0, -1.0),
            ] {
                pen.poly(&[(x, y + 0.25 * dy), (x, y), (x + 0.25 * dx, y)]);
            }
            pen.closed(&[(0.35, 0.35), (0.65, 0.35), (0.65, 0.65), (0.35, 0.65)]);
        }
        Icon::Top => {
            pen.closed(&[(0.15, 0.15), (0.85, 0.15), (0.85, 0.85), (0.15, 0.85)]);
            pen.line([(0.15, 0.5), (0.85, 0.5)]);
            pen.line([(0.5, 0.15), (0.5, 0.85)]);
        }
        Icon::ThreeD => pen.cube(),
        Icon::Simulation => {
            pen.poly(&[(0.08, 0.4), (0.08, 0.85), (0.92, 0.85), (0.92, 0.4)]);
            pen.poly(&[
                (0.08, 0.4),
                (0.3, 0.4),
                (0.3, 0.62),
                (0.62, 0.62),
                (0.62, 0.4),
                (0.92, 0.4),
            ]);
            pen.closed(&[(0.42, 0.08), (0.5, 0.08), (0.5, 0.5), (0.42, 0.5)]);
        }
        Icon::Measure => {
            pen.closed(&[(0.06, 0.62), (0.62, 0.06), (0.94, 0.38), (0.38, 0.94)]);
            for t in [0.25_f32, 0.4, 0.55, 0.7] {
                let a = (0.06 + 0.56 * t, 0.62 - 0.56 * t);
                pen.line([a, (a.0 + 0.12, a.1 + 0.12)]);
            }
        }
        Icon::Lock => {
            // The body, its keyhole, and the shackle over it.
            pen.closed(&[(0.2, 0.46), (0.8, 0.46), (0.8, 0.9), (0.2, 0.9)]);
            pen.dot((0.5, 0.66), 0.06);
            let mut shackle = vec![(0.3, 0.46)];
            shackle.extend(pen.arc(
                (0.5, 0.32),
                0.2,
                std::f32::consts::PI,
                std::f32::consts::TAU,
            ));
            shackle.push((0.7, 0.46));
            pen.poly(&shackle);
        }
        Icon::TurnOver => {
            pen.closed(&[(0.1, 0.68), (0.9, 0.68), (0.9, 0.84), (0.1, 0.84)]);
            // Over the top from the left edge to the right, the head pointing down.
            let over = pen.arc(
                (0.5, 0.58),
                0.34,
                std::f32::consts::PI,
                std::f32::consts::TAU,
            );
            pen.poly(&over);
            pen.poly(&[(0.74, 0.48), (0.84, 0.58), (0.92, 0.46)]);
        }
        Icon::Edit => {
            // A pencil leaning right: its body, the sharpened end, the lead.
            pen.closed(&[(0.68, 0.1), (0.9, 0.32), (0.36, 0.86), (0.14, 0.64)]);
            pen.poly(&[(0.14, 0.64), (0.08, 0.92), (0.36, 0.86)]);
            pen.line([(0.58, 0.2), (0.8, 0.42)]);
        }
        Icon::WorkZero => {
            // X along the bottom, Y up the left, each with its arrowhead, from a ring.
            pen.line([(0.3, 0.74), (0.92, 0.74)]);
            pen.poly(&[(0.78, 0.62), (0.92, 0.74), (0.78, 0.86)]);
            pen.line([(0.22, 0.66), (0.22, 0.08)]);
            pen.poly(&[(0.1, 0.22), (0.22, 0.08), (0.34, 0.22)]);
            pen.circle((0.22, 0.74), 0.09);
        }
        Icon::Machine => {
            // A gantry over a bed: two uprights, the beam, the spindle down to the bed.
            pen.line([(0.08, 0.86), (0.92, 0.86)]);
            pen.poly(&[(0.18, 0.86), (0.18, 0.2), (0.82, 0.2), (0.82, 0.86)]);
            pen.closed(&[(0.42, 0.2), (0.58, 0.2), (0.58, 0.5), (0.42, 0.5)]);
            pen.line([(0.5, 0.5), (0.5, 0.66)]);
        }
        Icon::ThemeLight => {
            pen.circle((0.5, 0.5), 0.18);
            for k in 0..8 {
                let a = k as f32 * PI / 4.0;
                let (s, c) = a.sin_cos();
                pen.line([
                    (0.5 + 0.28 * c, 0.5 + 0.28 * s),
                    (0.5 + 0.42 * c, 0.5 + 0.42 * s),
                ]);
            }
        }
        Icon::ThemeDark => {
            // A crescent: the outer circle's arc, and an inner arc cutting it.
            let outer = pen.arc((0.5, 0.5), 0.38, 0.9, 0.9 + 1.55 * PI);
            pen.poly(&outer);
            let inner = pen.arc((0.66, 0.36), 0.3, 0.9 + 1.55 * PI - 0.95, 0.9 + 0.35);
            pen.poly(&inner);
        }
        Icon::ThemeSystem => {
            pen.circle((0.5, 0.5), 0.36);
            let half: Vec<Pos2> = pen
                .arc((0.5, 0.5), 0.36, -FRAC_PI_2, FRAC_PI_2)
                .into_iter()
                .map(|p| pen.at(p))
                .collect();
            painter.add(Shape::convex_polygon(half, color, Stroke::NONE));
        }
        Icon::Part => {
            pen.closed(&[
                (0.12, 0.22),
                (0.88, 0.22),
                (0.88, 0.78),
                (0.55, 0.78),
                (0.55, 0.6),
                (0.45, 0.6),
                (0.45, 0.78),
                (0.12, 0.78),
            ]);
            pen.circle((0.3, 0.45), 0.08);
            pen.circle((0.7, 0.45), 0.08);
        }
        Icon::Grid => {
            for t in [0.15, 0.38, 0.62, 0.85] {
                pen.line([(t, 0.1), (t, 0.9)]);
                pen.line([(0.1, t), (0.9, t)]);
            }
        }
        Icon::Snap => {
            // A horseshoe magnet, its poles down.
            pen.poly(&[
                (0.2, 0.85),
                (0.2, 0.4),
                (0.27, 0.22),
                (0.42, 0.12),
                (0.58, 0.12),
                (0.73, 0.22),
                (0.8, 0.4),
                (0.8, 0.85),
            ]);
            pen.poly(&[
                (0.38, 0.85),
                (0.38, 0.42),
                (0.45, 0.33),
                (0.55, 0.33),
                (0.62, 0.42),
                (0.62, 0.85),
            ]);
            pen.line([(0.2, 0.7), (0.38, 0.7)]);
            pen.line([(0.62, 0.7), (0.8, 0.7)]);
        }
        Icon::Toolpath => {
            pen.poly(&[
                (0.1, 0.25),
                (0.75, 0.25),
                (0.75, 0.5),
                (0.25, 0.5),
                (0.25, 0.75),
                (0.9, 0.75),
            ]);
            pen.dot((0.1, 0.25), 0.06);
        }
        Icon::Eye | Icon::EyeOff => {
            pen.eye();
            if icon == Icon::EyeOff {
                pen.line([(0.15, 0.85), (0.85, 0.15)]);
            }
        }
    }
}

/// Paint the open (pointing down) or closed (pointing right) triangle of a folder.
pub fn chevron(painter: &Painter, rect: Rect, open: bool, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.22;
    let points = if open {
        vec![
            pos2(c.x - r, c.y - r * 0.6),
            pos2(c.x + r, c.y - r * 0.6),
            pos2(c.x, c.y + r * 0.8),
        ]
    } else {
        vec![
            pos2(c.x - r * 0.6, c.y - r),
            pos2(c.x + r * 0.8, c.y),
            pos2(c.x - r * 0.6, c.y + r),
        ]
    };
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Paint a tick box: ticked or empty.
pub fn tick_box(painter: &Painter, rect: Rect, ticked: bool, color: Color32, fill: Color32) {
    let side = rect.width().min(rect.height()) * 0.72;
    let square = Rect::from_center_size(rect.center(), eframe::egui::vec2(side, side));
    if ticked {
        painter.rect_filled(square, 2.0, fill);
    }
    painter.rect_stroke(
        square,
        2.0,
        Stroke::new(LINE, color),
        eframe::egui::StrokeKind::Inside,
    );
    if ticked {
        let at = |x: f32, y: f32| square.min + eframe::egui::vec2(x * side, y * side);
        painter.add(Shape::line(
            vec![at(0.22, 0.52), at(0.42, 0.72), at(0.78, 0.3)],
            Stroke::new(LINE * 1.4, color),
        ));
    }
}

/// The tool's orange in Chipload's mark (packaging/brand/README.md).
pub const LOGO_TOOL: Color32 = Color32::from_rgb(0xf2, 0x9e, 0x38);

/// Chipload's mark (packaging/brand/make-brand.py): a C of three rings spiralling in, as a
/// pocket's rings are cut, and the tool, orange, where the cut starts.
pub fn paint_logo(painter: &Painter, rect: Rect, color: Color32) {
    let side = rect.width().min(rect.height());
    let pen = Pen {
        painter,
        rect,
        // As drawn on a 256 square: rings 20 wide at radii 100, 70 and 40.
        stroke: Stroke::new(side * 20.0 / 256.0, color),
    };
    // The opening faces right: from 42° round to 318°, counter-clockwise (Y is down here).
    let (start, end) = (-42f32.to_radians(), -318f32.to_radians());
    let mut points = Vec::new();
    for (i, r) in [100.0f32, 70.0, 40.0].into_iter().enumerate() {
        let (from, to) = if i % 2 == 0 {
            (start, end)
        } else {
            (end, start)
        };
        points.extend(pen.arc((0.5, 0.5), r / 256.0, from, to));
    }
    pen.poly(&points);
    let tool = (
        0.5 + 100.0 / 256.0 * start.cos(),
        0.5 + 100.0 / 256.0 * start.sin(),
    );
    painter.circle_filled(pen.at(tool), side * 23.0 / 256.0, LOGO_TOOL);
}

/// Lines in unit coordinates of the icon's square (0,0 top left, 1,1 bottom right).
/// The boolean icons' two circles: centres a radius apart, so they cross at ±60°.
const LEFT: (f32, f32) = (0.38, 0.5);
const RIGHT: (f32, f32) = (0.62, 0.5);
const BOOLEAN_R: f32 = 0.24;

/// Dots along an arc, for the part of a shape a boolean leaves out.
fn dotted_arc(pen: &Pen<'_>, centre: (f32, f32), from: f32, to: f32) {
    for k in 0..4 {
        let t = from + (to - from) * (k as f32 + 0.5) / 4.0;
        pen.dot(
            (
                centre.0 + BOOLEAN_R * t.cos(),
                centre.1 + BOOLEAN_R * t.sin(),
            ),
            0.025,
        );
    }
}

/// The align icons: a line at `at` (across the icon) with a long and a short bar lined up
/// on it; `turned` swaps x and y (top, middle, bottom: y grows down on screen). `spread`:
/// three boxes with even gaps instead, for distribute.
fn align_icon(pen: &Pen<'_>, at: f32, turned: bool, spread: bool) {
    let p = |x: f32, y: f32| if turned { (y, x) } else { (x, y) };
    let bar = |x0: f32, x1: f32, y0: f32, y1: f32| {
        pen.closed(&[p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]);
    };
    if spread {
        for x in [0.1, 0.42, 0.74] {
            bar(x, x + 0.16, 0.25, 0.75);
        }
        return;
    }
    pen.line([p(at, 0.08), p(at, 0.92)]);
    for (y, length) in [(0.22, 0.62), (0.58, 0.38)] {
        // Starting on the line, ending on it, or centred on it.
        let x0 = if at < 0.5 {
            at
        } else if at > 0.5 {
            at - length
        } else {
            at - length / 2.0
        };
        bar(x0, x0 + length, y, y + 0.2);
    }
}

struct Pen<'a> {
    painter: &'a Painter,
    rect: Rect,
    stroke: Stroke,
}

impl Pen<'_> {
    fn at(&self, (x, y): (f32, f32)) -> Pos2 {
        let side = self.rect.width().min(self.rect.height());
        let left = self.rect.center().x - side / 2.0;
        let top = self.rect.center().y - side / 2.0;
        pos2(left + x * side, top + y * side)
    }

    fn line(&self, ends: [(f32, f32); 2]) {
        self.painter
            .line_segment([self.at(ends[0]), self.at(ends[1])], self.stroke);
    }

    fn poly(&self, points: &[(f32, f32)]) {
        let points = points.iter().map(|&p| self.at(p)).collect();
        self.painter.add(Shape::line(points, self.stroke));
    }

    fn closed(&self, points: &[(f32, f32)]) {
        let points = points.iter().map(|&p| self.at(p)).collect();
        self.painter.add(Shape::closed_line(points, self.stroke));
    }

    fn arc(&self, centre: (f32, f32), r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
        (0..=CIRCLE_STEPS)
            .map(|i| {
                let t = from + (to - from) * i as f32 / CIRCLE_STEPS as f32;
                (centre.0 + r * t.cos(), centre.1 + r * t.sin())
            })
            .collect()
    }

    fn circle(&self, centre: (f32, f32), r: f32) {
        let points = self.arc(centre, r, 0.0, TAU);
        self.closed(&points[..CIRCLE_STEPS]);
    }

    fn ellipse(&self, centre: (f32, f32), rx: f32, ry: f32) {
        let points: Vec<(f32, f32)> = (0..CIRCLE_STEPS)
            .map(|i| {
                let t = TAU * i as f32 / CIRCLE_STEPS as f32;
                (centre.0 + rx * t.cos(), centre.1 + ry * t.sin())
            })
            .collect();
        self.closed(&points);
    }

    fn dot(&self, centre: (f32, f32), r: f32) {
        let side = self.rect.width().min(self.rect.height());
        self.painter
            .circle_filled(self.at(centre), r * side, self.stroke.color);
    }

    /// A square of half-side `half` with corners rounded by `r`.
    fn rounded(&self, (cx, cy): (f32, f32), half: f32, r: f32) {
        let inner = half - r;
        let mut points = Vec::new();
        for (k, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            let start = k as f32 * FRAC_PI_2;
            points.extend(self.arc(
                (cx + sx * inner, cy + sy * inner),
                r,
                start,
                start + FRAC_PI_2,
            ));
        }
        self.closed(&points);
    }

    fn cube(&self) {
        let top = (0.5, 0.12);
        let left = (0.14, 0.31);
        let right = (0.86, 0.31);
        let middle = (0.5, 0.5);
        self.closed(&[top, right, middle, left]);
        self.poly(&[left, (0.14, 0.7), (0.5, 0.9), (0.86, 0.7), right]);
        self.line([middle, (0.5, 0.9)]);
    }

    fn gear(&self) {
        self.circle((0.5, 0.5), 0.24);
        self.circle((0.5, 0.5), 0.08);
        for k in 0..8 {
            let a = k as f32 * PI / 4.0;
            let (s, c) = a.sin_cos();
            self.line([
                (0.5 + 0.26 * c, 0.5 + 0.26 * s),
                (0.5 + 0.4 * c, 0.5 + 0.4 * s),
            ]);
        }
    }

    /// An endmill centred at `x`: a shank, and flutes below.
    fn endmill(&self, x: f32) {
        let w = 0.13;
        self.closed(&[(x - w, 0.1), (x + w, 0.1), (x + w, 0.9), (x - w, 0.9)]);
        self.line([(x - w, 0.5), (x + w, 0.38)]);
        self.line([(x - w, 0.68), (x + w, 0.56)]);
        self.line([(x - w, 0.86), (x + w, 0.74)]);
    }

    /// A sheet of paper with its top right corner folded.
    fn sheet(&self) {
        self.closed(&[
            (0.2, 0.08),
            (0.62, 0.08),
            (0.82, 0.28),
            (0.82, 0.92),
            (0.2, 0.92),
        ]);
        self.poly(&[(0.62, 0.08), (0.62, 0.28), (0.82, 0.28)]);
    }

    fn wave(&self) {
        let points: Vec<(f32, f32)> = (0..=CIRCLE_STEPS)
            .map(|i| {
                let t = i as f32 / CIRCLE_STEPS as f32;
                (0.12 + 0.76 * t, 0.5 - 0.12 * (t * TAU).sin())
            })
            .collect();
        self.poly(&points);
    }

    fn eye(&self) {
        let mut upper = self.arc((0.5, 0.95), 0.62, -2.35, -0.79);
        let lower = self.arc((0.5, 0.05), 0.62, 0.79, 2.35);
        upper.extend(lower);
        self.closed(&upper);
        self.circle((0.5, 0.5), 0.13);
    }
}
