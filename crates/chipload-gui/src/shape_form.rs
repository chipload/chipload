// SPDX-License-Identifier: GPL-3.0-or-later
//! The editor for one drawn shape's defining values (docs/specs/drawing-tools.md section 6).
//! It only edits a draft; the app applies it through the pipeline, which validates.

use chipload_core::math;
use chipload_job::edit::{insert_point_after, remove_point, set_closed};
use chipload_job::{Geometry, Shape, polyline_segment_count};
use eframe::egui::{self, Grid, TextEdit};
use std::collections::BTreeSet;

use crate::i18n::{Lang, t};

/// A drawn shape as being edited. `error` holds why the last edit couldn't be applied; the
/// draft keeps the user's values until they fix them.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeDraft {
    pub id: u64,
    pub layer: String,
    /// Its name as typed; empty: no name (docs/specs/drawn-shapes-box.md §4).
    pub name: String,
    pub geometry: Geometry,
    pub error: Option<String>,
    /// The name field takes the keyboard (Browser: Rename…).
    pub grab_name: bool,
}

impl ShapeDraft {
    pub fn of(shape: &Shape) -> Self {
        ShapeDraft {
            id: shape.id,
            layer: shape.layer.clone(),
            name: shape.name.clone().unwrap_or_default(),
            geometry: shape.geometry.clone(),
            error: None,
            grab_name: false,
        }
    }

    /// Whether the name as typed differs from `shape`'s (spaces around it don't count).
    pub fn name_differs_from(&self, shape: &Shape) -> bool {
        self.name.trim() != shape.name.as_deref().unwrap_or("")
    }

    /// Whether the draft says something different from `shape`.
    pub fn differs_from(&self, shape: &Shape) -> bool {
        self.layer != shape.layer || self.geometry != shape.geometry
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeAction {
    None,
    Delete,
}

fn mm(value: &mut f64) -> crate::units::Field<'_> {
    crate::units::length(value).speed(0.1).max_decimals(3)
}

/// The form. Edits change `draft` in place; the caller applies it if it differs. `along`:
/// for an open spline, the direction at each end that continues what meets it there, or
/// why there is none (docs/specs/spline-polyline-join-tangents.md §4).
pub fn shape_form(
    ui: &mut egui::Ui,
    draft: &mut ShapeDraft,
    along: &[Result<f64, String>; 2],
) -> ShapeAction {
    let mut action = ShapeAction::None;
    let id = draft.id;
    let title = match draft.geometry {
        Geometry::Path { .. } => t!(ui, "shape-form-title-path", id = id),
        Geometry::Circle { .. } => t!(ui, "shape-form-title-circle", id = id),
        ref g if chipload_job::edit::is_slot(g) => t!(ui, "shape-form-title-slot", id = id),
        Geometry::Rectangle { .. } => t!(ui, "shape-form-title-rectangle", id = id),
        Geometry::Polyline { .. } => t!(ui, "shape-form-title-polyline", id = id),
        Geometry::Polygon { inner: Some(_), .. } => t!(ui, "shape-form-title-star", id = id),
        Geometry::Polygon { .. } => t!(ui, "shape-form-title-polygon", id = id),
        Geometry::Spline { .. } => t!(ui, "shape-form-title-spline", id = id),
        Geometry::Ellipse { .. } => t!(ui, "shape-form-title-ellipse", id = id),
    };
    ui.label(crate::style::bold(ui, title));
    Grid::new(("shape-form", draft.id))
        .num_columns(2)
        .show(ui, |ui| {
            name_row(ui, draft);
            ui.label(t!(ui, "shape-form-layer"));
            ui.add(TextEdit::singleline(&mut draft.layer).desired_width(140.0));
            ui.end_row();
            let bounds = geometry_box(&draft.geometry);
            match &mut draft.geometry {
                Geometry::Path { .. } => {}
                Geometry::Circle { center, radius } => {
                    position_row(ui, id, bounds, center);
                    ui.label(t!(ui, "shape-form-radius"));
                    ui.add(mm(radius));
                    ui.end_row();
                }
                Geometry::Rectangle {
                    center,
                    length,
                    width,
                    angle,
                    corner_radius,
                    radii,
                } => {
                    position_row(ui, id, bounds, center);
                    linked_size_rows(ui, id, length, width);
                    ui.label(t!(ui, "shape-form-angle"));
                    angle_field(ui, angle);
                    ui.end_row();
                    let most = length.min(*width) / 2.0;
                    if each_corner_row(ui, id, !radii.is_empty()) {
                        if radii.is_empty() {
                            *radii = vec![*corner_radius; 4];
                            *corner_radius = 0.0;
                        }
                        corner_fields_row(ui, radii);
                    } else {
                        if !radii.is_empty() {
                            *corner_radius = radii[0];
                            radii.clear();
                        }
                        corner_radius_row(ui, corner_radius, most);
                    }
                }
                Geometry::Polygon {
                    center,
                    radius,
                    sides,
                    angle,
                    radii,
                    inner,
                } => {
                    position_row(ui, id, bounds, center);
                    // A star (docs/specs/star.md §5): its points, inner radius and ratio.
                    let mut star = inner.is_some();
                    ui.label(t!(ui, "shape-form-star"));
                    if ui
                        .checkbox(&mut star, t!(ui, "shape-form-star-checkbox"))
                        .on_hover_text(t!(ui, "shape-form-star-hover"))
                        .changed()
                    {
                        *inner = star.then_some(*radius * chipload_job::STAR_RATIO);
                        radii.clear();
                    }
                    ui.end_row();
                    ui.label(if inner.is_some() {
                        t!(ui, "shape-form-points")
                    } else {
                        t!(ui, "shape-form-sides")
                    });
                    ui.add(
                        egui::DragValue::new(sides)
                            .range(chipload_job::POLYGON_SIDES)
                            .speed(0.1),
                    );
                    ui.end_row();
                    ui.label(t!(ui, "shape-form-polygon-radius"))
                        .on_hover_text(t!(ui, "shape-form-polygon-radius-hover"));
                    let was = *radius;
                    if ui.add(mm(radius)).changed()
                        && let Some(i) = inner.as_mut()
                        && was > 0.0
                    {
                        // Resized, a star keeps its shape.
                        *i *= *radius / was;
                    }
                    ui.end_row();
                    if let Some(i) = inner.as_mut() {
                        ui.label(t!(ui, "shape-form-inner"))
                            .on_hover_text(t!(ui, "shape-form-inner-hover"));
                        ui.add(mm(i));
                        ui.end_row();
                        let mut ratio = if *radius > 0.0 { *i / *radius } else { 0.0 };
                        ui.label(t!(ui, "shape-form-ratio"))
                            .on_hover_text(t!(ui, "shape-form-ratio-hover"));
                        if ui
                            .add(
                                egui::DragValue::new(&mut ratio)
                                    .range(0.01..=0.99)
                                    .speed(0.005)
                                    .fixed_decimals(3),
                            )
                            .changed()
                        {
                            *i = *radius * ratio;
                        }
                        ui.end_row();
                    } else {
                        // Across the flats: twice the distance from the centre to a side's
                        // middle; changing it changes the radius.
                        let cos = math::cos(std::f64::consts::PI / f64::from((*sides).max(3)));
                        let mut flats = 2.0 * *radius * cos;
                        ui.label(t!(ui, "shape-form-across-flats"))
                            .on_hover_text(t!(ui, "shape-form-across-flats-hover"));
                        if ui.add(mm(&mut flats)).changed() {
                            *radius = flats / 2.0 / cos;
                        }
                        ui.end_row();
                    }
                    ui.label(t!(ui, "shape-form-polygon-angle"))
                        .on_hover_text(t!(ui, "shape-form-polygon-angle-hover"));
                    angle_field(ui, angle);
                    ui.end_row();
                    // Its corners: one radius for all, or one each
                    // (docs/specs/polyline-radii.md §4a).
                    let n = *sides as usize * if inner.is_some() { 2 } else { 1 };
                    let alike = radii.windows(2).all(|w| w[0] == w[1]);
                    if each_corner_row(ui, id, !alike) {
                        if radii.len() != n {
                            *radii = vec![radii.first().copied().unwrap_or(0.0); n];
                        }
                        corner_fields_row(ui, radii);
                    } else {
                        let mut r = radii.first().copied().unwrap_or(0.0);
                        ui.label(t!(ui, "shape-form-corner-radius"));
                        ui.add(mm(&mut r))
                            .on_hover_text(t!(ui, "shape-form-corner-radius-column-hover"));
                        ui.end_row();
                        if r == 0.0 {
                            radii.clear();
                        } else if radii.len() != n || radii.iter().any(|&x| x != r) {
                            *radii = vec![r; n];
                        }
                    }
                }
                Geometry::Ellipse {
                    center,
                    length,
                    width,
                    angle,
                } => {
                    position_row(ui, id, bounds, center);
                    linked_size_rows(ui, id, length, width);
                    ui.label(t!(ui, "shape-form-angle"));
                    angle_field(ui, angle);
                    ui.end_row();
                }
                Geometry::Polyline { closed, .. } | Geometry::Spline { closed, .. } => {
                    let mut close = *closed;
                    ui.label(t!(ui, "shape-form-closed"));
                    ui.checkbox(&mut close, t!(ui, "shape-form-closed-checkbox"));
                    ui.end_row();
                    if close != *closed {
                        set_closed(&mut draft.geometry, close);
                    }
                }
            }
            if let Some(now) = chipload_job::edit::spline_end_directions(&draft.geometry)
                && let Geometry::Spline { ends, .. } = &mut draft.geometry
            {
                let rows = [
                    (
                        &mut ends.start,
                        now.0,
                        t!(ui, "shape-form-start-direction"),
                        &along[0],
                    ),
                    (
                        &mut ends.end,
                        now.1,
                        t!(ui, "shape-form-end-direction"),
                        &along[1],
                    ),
                ];
                for (k, (direction, now, label, along)) in rows.into_iter().enumerate() {
                    ui.label(label);
                    ui.push_id(("spline-direction", k), |ui| {
                        direction_row(ui, direction, now, along);
                    });
                    ui.end_row();
                }
            }
            // A polyline has no position or angle of its own: these move and turn its
            // points (docs/specs/drawn-shapes-box.md §3).
            if matches!(
                draft.geometry,
                Geometry::Polyline { .. } | Geometry::Spline { .. }
            ) && let Some(bounds) = geometry_box(&draft.geometry)
                && let Some(edit) = place_rows(ui, egui::Id::new(("polyline-place", id)), bounds)
                && let Some(moved) = edit.apply(&draft.geometry, bounds)
            {
                draft.geometry = moved;
            }
        });
    if matches!(draft.geometry, Geometry::Polyline { .. }) {
        ui.label(egui::RichText::new(polyline_help(ui)).weak());
    }
    if matches!(
        draft.geometry,
        Geometry::Polyline { .. } | Geometry::Spline { .. }
    ) {
        points_table(ui, draft.id, &mut draft.geometry);
    }
    if let Some(error) = &draft.error {
        ui.colored_label(ui.visuals().error_fg_color, error);
    }
    if ui
        .button(t!(ui, "shape-form-delete"))
        .on_hover_text(t!(ui, "shape-form-delete-hover"))
        .clicked()
    {
        action = ShapeAction::Delete;
    }
    action
}

/// One end's direction: the angle when set, with *Auto* to clear it; *automatic* and *Set*
/// (starting from the direction it has now) when not; and *Along what it meets*.
fn direction_row(
    ui: &mut egui::Ui,
    direction: &mut Option<f64>,
    now: f64,
    along: &Result<f64, String>,
) {
    ui.horizontal(|ui| {
        match direction {
            Some(angle) => {
                angle_field(ui, angle);
                if ui
                    .small_button(t!(ui, "shape-form-direction-auto"))
                    .on_hover_text(t!(ui, "shape-form-direction-auto-hover"))
                    .clicked()
                {
                    *direction = None;
                }
            }
            None => {
                ui.weak(t!(ui, "shape-form-direction-automatic"));
                if ui
                    .small_button(t!(ui, "shape-form-direction-set"))
                    .on_hover_text(t!(ui, "shape-form-direction-set-hover"))
                    .clicked()
                {
                    *direction = Some(now);
                }
            }
        }
        let button = ui
            .add_enabled(
                along.is_ok(),
                egui::Button::new(t!(ui, "shape-form-direction-along")).small(),
            )
            .on_hover_text(t!(ui, "shape-form-direction-along-hover"));
        let button = match along {
            Err(why) => button.on_disabled_hover_text(why),
            Ok(_) => button,
        };
        if button.clicked()
            && let Ok(angle) = along
        {
            *direction = Some(*angle);
        }
    });
}

/// An angle field in degrees. Written back only when changed, so an untouched angle never
/// drifts through the degree conversion.
fn angle_field(ui: &mut egui::Ui, angle: &mut f64) {
    let mut degrees = angle.to_degrees();
    let response = ui.add(
        crate::units::number(ui, &mut degrees)
            .speed(0.5)
            .max_decimals(3)
            .suffix("°"),
    );
    if response.changed() {
        *angle = degrees.to_radians();
    }
}

/// The name row. While the field has the keyboard it shows what was typed, spaces
/// included; the stored name is trimmed.
fn name_row(ui: &mut egui::Ui, draft: &mut ShapeDraft) {
    ui.label(t!(ui, "shape-form-name"));
    let field = egui::Id::new(("shape-name", draft.id));
    let buffer = field.with("typed");
    if ui.memory(|m| m.has_focus(field))
        && let Some(typed) = ui.data(|d| d.get_temp::<String>(buffer))
    {
        draft.name = typed;
    }
    let response = ui
        .add(
            TextEdit::singleline(&mut draft.name)
                .id(field)
                .desired_width(140.0)
                .hint_text(format!("S{}", draft.id)),
        )
        .on_hover_text(t!(ui, "shape-form-name-hover"));
    if std::mem::take(&mut draft.grab_name) {
        response.request_focus();
    }
    ui.data_mut(|d| d.insert_temp(buffer, draft.name.clone()));
    ui.end_row();
}

/// A change asked for in the Position and Turn rows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlaceEdit {
    /// Move so that the box's lower-left corner is here, mm.
    CornerTo(f64, f64),
    /// Turn about the middle of the box, degrees counter-clockwise.
    TurnBy(f64),
    /// Scale evenly about the middle of the box by this factor (*Keep proportions*).
    ScaleBy(f64),
    /// Make the box this wide and high, mm, about its middle: a stretch, one way more than
    /// the other.
    Size(f64, f64),
}

impl PlaceEdit {
    /// What it does to the shapes in box `bounds`: from, to, scale, degrees.
    pub fn transform(self, bounds: ((f64, f64), (f64, f64))) -> ((f64, f64), (f64, f64), f64, f64) {
        let ((x0, y0), (x1, y1)) = bounds;
        match self {
            PlaceEdit::CornerTo(x, y) => ((x0, y0), (x, y), 1.0, 0.0),
            PlaceEdit::TurnBy(degrees) => {
                let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                (middle, middle, 1.0, degrees)
            }
            PlaceEdit::ScaleBy(factor) => {
                let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                (middle, middle, factor, 0.0)
            }
            PlaceEdit::Size(..) => {
                let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                let (fx, fy) = self.factors(bounds).unwrap_or((1.0, 1.0));
                (middle, middle, if fx == 1.0 { fy } else { fx }, 0.0)
            }
        }
    }

    /// A size's factors along X and Y (1 along a flat side), when it stretches unevenly;
    /// None for anything else.
    pub fn factors(self, bounds: ((f64, f64), (f64, f64))) -> Option<(f64, f64)> {
        let PlaceEdit::Size(w, h) = self else {
            return None;
        };
        let ((x0, y0), (x1, y1)) = bounds;
        let factor = |new: f64, now: f64| {
            if now > chipload_core::tolerances::CHAIN_TOL_MM {
                new / now
            } else {
                1.0
            }
        };
        Some((factor(w, x1 - x0), factor(h, y1 - y0)))
    }

    /// A size that stretches one way more than the other: the middle that stays and the
    /// factors.
    pub fn stretch(self, bounds: ((f64, f64), (f64, f64))) -> Option<((f64, f64), f64, f64)> {
        let (fx, fy) = self.factors(bounds)?;
        let ((x0, y0), (x1, y1)) = bounds;
        let flat_x = x1 - x0 <= chipload_core::tolerances::CHAIN_TOL_MM;
        let flat_y = y1 - y0 <= chipload_core::tolerances::CHAIN_TOL_MM;
        // A flat side has no proportion to keep: a line along X scales evenly with its
        // length.
        let even = fx == fy || flat_x || flat_y;
        (!even).then_some((((x0 + x1) / 2.0, (y0 + y1) / 2.0), fx, fy))
    }

    /// `geometry`, in box `bounds`, changed by it.
    fn apply(self, geometry: &Geometry, bounds: ((f64, f64), (f64, f64))) -> Option<Geometry> {
        if let Some((middle, fx, fy)) = self.stretch(bounds) {
            return chipload_job::edit::stretch::stretched(geometry, [middle.0, middle.1], fx, fy)
                .map(|done| done.geometry);
        }
        let (from, to, scale, degrees) = self.transform(bounds);
        chipload_job::edit::transformed(geometry, [from.0, from.1], [to.0, to.1], scale, degrees)
    }
}

/// A rectangle's or an ellipse's *Length* and *Width*, and *Keep proportions* after them
/// (docs/specs/editing-shortcuts.md §6): ticked, a new length changes the width in
/// proportion and the other way round. Unticked to start with, remembered per shape.
fn linked_size_rows(ui: &mut egui::Ui, id: u64, length: &mut f64, width: &mut f64) {
    let key = egui::Id::new(("shape-keep-proportions", id));
    let mut keep: bool = ui.data(|d| d.get_temp(key)).unwrap_or(false);
    let (l0, w0) = (*length, *width);
    ui.label(t!(ui, "shape-form-length"));
    let new_length = ui.add(mm(length)).changed();
    ui.end_row();
    ui.label(t!(ui, "shape-form-width"));
    ui.add(mm(width));
    ui.end_row();
    ui.label("");
    ui.checkbox(&mut keep, t!(ui, "shape-form-keep-proportions"))
        .on_hover_text(t!(ui, "shape-form-keep-sides-hover"));
    ui.end_row();
    ui.data_mut(|d| d.insert_temp(key, keep));
    if keep {
        (*length, *width) = linked((l0, w0), (*length, *width), new_length);
    }
}

/// Length and width `now` kept in the proportion of `before`: the one just typed
/// (`length_typed`, else the width) stays, the other follows.
pub(crate) fn linked(before: (f64, f64), now: (f64, f64), length_typed: bool) -> (f64, f64) {
    let ((l0, w0), (l, w)) = (before, now);
    match length_typed {
        true if l0 > 0.0 && l > 0.0 => (l, w0 * l / l0),
        false if w0 > 0.0 && w > 0.0 && w != w0 => (l0 * w / w0, w),
        _ => now,
    }
}

/// The exact box round a shape, mm.
pub fn geometry_box(geometry: &Geometry) -> Option<((f64, f64), (f64, f64))> {
    let shape = Shape {
        construction: false,
        id: 0,
        layer: String::new(),
        name: None,
        geometry: geometry.clone(),
    };
    shape
        .segments()
        .iter()
        .map(|s| s.to_primitive().bounds())
        .reduce(|(lo, hi), (a, b)| {
            (
                (lo.0.min(a.0), lo.1.min(a.1)),
                (hi.0.max(b.0), hi.1.max(b.1)),
            )
        })
}

/// Three grid rows: *Position* (the lower-left corner of box `bounds`), *Size* (its width
/// and height, with *Keep proportions*: on, a new width scales evenly; off, it stretches one
/// way; docs/specs/scale-and-stretch.md §3) and *Turn* (⟲ 90, ⟳ 90 and a field that turns
/// by its value when the edit is finished, then shows 0 again).
pub fn place_rows(
    ui: &mut egui::Ui,
    id: egui::Id,
    bounds: ((f64, f64), (f64, f64)),
) -> Option<PlaceEdit> {
    let mut edit = None;
    let ((x0, y0), (x1, y1)) = bounds;
    ui.label(t!(ui, "shape-form-position"))
        .on_hover_text(t!(ui, "shape-form-position-hover"));
    ui.horizontal(|ui| {
        edit = position_fields(ui, id, bounds, None);
    });
    ui.end_row();
    ui.label(t!(ui, "shape-form-size"))
        .on_hover_text(t!(ui, "shape-form-size-hover"));
    ui.horizontal(|ui| {
        let key = id.with("keep-proportions");
        let mut keep: bool = ui.data(|d| d.get_temp(key)).unwrap_or(true);
        let (w0, h0) = (x1 - x0, y1 - y0);
        let (mut w, mut h) = (w0, h0);
        let flat = |v: f64| v <= chipload_core::tolerances::CHAIN_TOL_MM;
        let new_w = ui.add_enabled(!flat(w0), mm(&mut w).prefix("W ")).changed();
        let new_h = ui.add_enabled(!flat(h0), mm(&mut h).prefix("H ")).changed();
        if (new_w && w > 0.0) || (new_h && h > 0.0) {
            edit = Some(match (keep, new_w) {
                (true, true) => PlaceEdit::ScaleBy(w / w0),
                (true, false) => PlaceEdit::ScaleBy(h / h0),
                (false, _) => PlaceEdit::Size(w, h),
            });
        }
        ui.checkbox(&mut keep, t!(ui, "shape-form-keep-proportions"))
            .on_hover_text(t!(ui, "shape-form-keep-proportions-hover"));
        ui.data_mut(|d| d.insert_temp(key, keep));
    });
    ui.end_row();
    ui.label(t!(ui, "shape-form-turn"));
    ui.horizontal(|ui| {
        if ui
            .small_button("⟲ 90")
            .on_hover_text(t!(ui, "shape-form-turn-ccw-hover"))
            .clicked()
        {
            edit = Some(PlaceEdit::TurnBy(90.0));
        }
        if ui
            .small_button("⟳ 90")
            .on_hover_text(t!(ui, "shape-form-turn-cw-hover"))
            .clicked()
        {
            edit = Some(PlaceEdit::TurnBy(-90.0));
        }
        let key = id.with("turn-by");
        let mut degrees: f64 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
        let response = ui
            .add(
                crate::units::number(ui, &mut degrees)
                    .speed(1.0)
                    .max_decimals(3)
                    .prefix(t!(ui, "shape-form-turn-by"))
                    .suffix("°"),
            )
            .on_hover_text(t!(ui, "shape-form-turn-by-hover"));
        let finished = response.lost_focus() || response.drag_stopped();
        if finished && degrees != 0.0 {
            edit = Some(PlaceEdit::TurnBy(degrees));
            degrees = 0.0;
        }
        ui.data_mut(|d| d.insert_temp(key, degrees));
    });
    ui.end_row();
    edit
}

/// *Position*'s fields (docs/specs/editing-shortcuts.md §4): a 3 × 3 anchor picker (a
/// corner, a side's middle or the centre of box `bounds`), X and Y of that point, and
/// *Relative*: the fields then show 0 and move by what is typed. The anchor and the tick
/// are remembered for the window's session (all forms share them).
fn position_fields(
    ui: &mut egui::Ui,
    id: egui::Id,
    bounds: ((f64, f64), (f64, f64)),
    centre: Option<(f64, f64)>,
) -> Option<PlaceEdit> {
    use chipload_pipeline::anchors::BoxAnchor;
    let ((x0, y0), _) = bounds;
    let shared = egui::Id::new("place-anchor");
    let mut anchor: usize = ui.data(|d| d.get_temp(shared)).unwrap_or(6);
    let mut relative: bool = ui
        .data(|d| d.get_temp(shared.with("relative")))
        .unwrap_or(false);
    anchor_picker(ui, &mut anchor).on_hover_text(t!(ui, "shape-form-anchor-hover"));
    let chosen = BoxAnchor::ALL.get(anchor).copied().unwrap_or_default();
    // The middle square is the shape's own centre when it has one (a polygon's isn't its
    // box's middle; docs/specs/coves-segments-anchors.md §3.2).
    let (ax, ay) = anchor_point(chosen, bounds, centre);
    let mut edit = None;
    if relative {
        // Typed distances move the selection when the field is left, then show 0 again.
        let key = id.with("relative-by");
        let (mut dx, mut dy): (f64, f64) = ui.data(|d| d.get_temp(key)).unwrap_or((0.0, 0.0));
        let fx = ui.add(mm(&mut dx).prefix("ΔX "));
        let fy = ui.add(mm(&mut dy).prefix("ΔY "));
        let done = |r: &egui::Response| r.lost_focus() || r.drag_stopped();
        if (done(&fx) || done(&fy)) && (dx != 0.0 || dy != 0.0) {
            edit = Some(PlaceEdit::CornerTo(x0 + dx, y0 + dy));
            (dx, dy) = (0.0, 0.0);
        }
        ui.data_mut(|d| d.insert_temp(key, (dx, dy)));
    } else {
        let (mut x, mut y) = (ax, ay);
        let moved_x = ui.add(mm(&mut x).prefix("X ")).changed();
        let moved_y = ui.add(mm(&mut y).prefix("Y ")).changed();
        if moved_x || moved_y {
            edit = Some(PlaceEdit::CornerTo(x0 + x - ax, y0 + y - ay));
        }
    }
    ui.checkbox(&mut relative, t!(ui, "shape-form-relative"))
        .on_hover_text(t!(ui, "shape-form-relative-hover"));
    ui.data_mut(|d| {
        d.insert_temp(shared, anchor);
        d.insert_temp(shared.with("relative"), relative);
    });
    edit
}

/// Where anchor `chosen` is: a point of box `bounds`, or for the middle square the shape's
/// own `centre` when it has one.
pub(crate) fn anchor_point(
    chosen: chipload_pipeline::anchors::BoxAnchor,
    bounds: ((f64, f64), (f64, f64)),
    centre: Option<(f64, f64)>,
) -> (f64, f64) {
    match (chosen, centre) {
        (chipload_pipeline::anchors::BoxAnchor::Centre, Some(c)) => c,
        _ => chosen.point(bounds),
    }
}

/// The 3 × 3 anchor picker (docs/specs/coves-segments-anchors.md §3.1): nine squares
/// painted in one box about two lines high, row by row from the top left as
/// `BoxAnchor::ALL`, the chosen one `anchor` filled. One widget, so a form row can't clip
/// part of it.
pub(crate) fn anchor_picker(ui: &mut egui::Ui, anchor: &mut usize) -> egui::Response {
    const SQUARE: f32 = 7.0;
    const GAP: f32 = 3.0;
    let side = 3.0 * SQUARE + 2.0 * GAP;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click());
    let square = |k: usize| {
        let (col, row) = ((k % 3) as f32, (k / 3) as f32);
        let min = rect.min + egui::vec2(col * (SQUARE + GAP), row * (SQUARE + GAP));
        egui::Rect::from_min_size(min, egui::vec2(SQUARE, SQUARE))
    };
    if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(k) = (0..9).find(|&k| square(k).expand(GAP / 2.0).contains(pos))
    {
        *anchor = k;
    }
    let visuals = ui.style().interact(&response);
    let painter = ui.painter_at(rect.expand(1.0));
    for k in 0..9 {
        let r = square(k);
        if k == *anchor {
            painter.rect_filled(r, 1.0, ui.visuals().selection.bg_fill);
        }
        painter.rect_stroke(
            r,
            1.0,
            egui::Stroke::new(1.0, visuals.fg_stroke.color),
            egui::StrokeKind::Inside,
        );
    }
    response
}

/// *Position* in a rectangle's, polygon's, circle's or ellipse's form
/// (docs/specs/coves-segments-anchors.md §3.2): the anchor picker over the outline's box
/// `bounds`, its middle square the shape's `center`; a typed X, Y moves the centre.
fn position_row(
    ui: &mut egui::Ui,
    id: u64,
    bounds: Option<((f64, f64), (f64, f64))>,
    center: &mut [f64; 2],
) {
    let Some(bounds) = bounds else {
        return centre_row(ui, center);
    };
    ui.label(t!(ui, "shape-form-position"))
        .on_hover_text(t!(ui, "shape-form-position-hover"));
    let mut edit = None;
    ui.horizontal(|ui| {
        edit = position_fields(
            ui,
            egui::Id::new(("shape-place", id)),
            bounds,
            Some((center[0], center[1])),
        );
    });
    ui.end_row();
    if let Some(PlaceEdit::CornerTo(x, y)) = edit {
        let ((x0, y0), _) = bounds;
        center[0] += x - x0;
        center[1] += y - y0;
    }
}

/// How to edit a selected polyline on the canvas: shown under its form and in the status bar.
pub fn polyline_help(lang: &impl Lang) -> String {
    t!(lang, "shape-form-polyline-help")
}

/// The rectangle's corner radius, from 0 (sharp) to half its shorter side `most`, or as
/// far below 0 for coves (docs/specs/coves-segments-anchors.md §1.3), with a reset back to
/// sharp (docs/specs/rectangle-corner-radius.md §5).
fn corner_radius_row(ui: &mut egui::Ui, corner_radius: &mut f64, most: f64) {
    ui.label(t!(ui, "shape-form-corner-radius"));
    ui.horizontal(|ui| {
        // A radius that no longer fits is left as it is, to be flagged, not shrunk.
        ui.add(
            mm(corner_radius)
                .range(-most.max(0.0)..=most.max(0.0))
                .clamp_existing_to_range(false),
        )
        .on_hover_text(t!(ui, "shape-form-corner-radius-hover"));
        let sharp = *corner_radius == 0.0;
        let reset = t!(ui, "shape-form-reset");
        if crate::app::header::icon_button(
            ui,
            crate::icons::Icon::Undo,
            &reset,
            !sharp,
            false,
            18.0,
        )
        .on_hover_text(t!(ui, "shape-form-sharp-corners"))
        .clicked()
        {
            *corner_radius = 0.0;
        }
    });
    ui.end_row();
}

/// The *Corners* row: whether each corner has its own radius. Starts as `each` says (the
/// shape's radii differ), then kept per shape while the form is open, so ticking it with
/// every radius still alike doesn't untick it again.
fn each_corner_row(ui: &mut egui::Ui, id: u64, each: bool) -> bool {
    let key = egui::Id::new(("each-corner", id));
    let mut on = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(each) || each;
    ui.label(t!(ui, "shape-form-corners"));
    ui.checkbox(&mut on, t!(ui, "shape-form-each-corner"))
        .on_hover_text(t!(ui, "shape-form-each-corner-hover"));
    ui.end_row();
    ui.data_mut(|d| d.insert_temp(key, on));
    on
}

/// A radius field per corner, numbered from the first.
fn corner_fields_row(ui: &mut egui::Ui, radii: &mut [f64]) {
    ui.label("");
    ui.horizontal_wrapped(|ui| {
        for (k, r) in radii.iter_mut().enumerate() {
            ui.label(format!("{}", k + 1));
            ui.add(mm(r))
                .on_hover_text(t!(ui, "shape-form-corner-radius-column-hover"));
        }
    });
    ui.end_row();
}

fn centre_row(ui: &mut egui::Ui, center: &mut [f64; 2]) {
    ui.label(t!(ui, "shape-form-centre"));
    ui.horizontal(|ui| {
        ui.add(mm(&mut center[0]).prefix("X "));
        ui.add(mm(&mut center[1]).prefix("Y "));
    });
    ui.end_row();
}

/// Where the app puts shape `id`'s points to mark in its point list: those picked, and the
/// one last clicked on the canvas (docs/specs/points-and-board-corner.md §3).
pub(crate) fn marked_points_id(id: u64) -> egui::Id {
    egui::Id::new(("shape-points-marked", id))
}

/// A point's number in the list, on the selection colour when it is marked; the list
/// scrolls to the point last clicked when that changes.
fn point_number(ui: &mut egui::Ui, id: u64, i: usize, marked: &(BTreeSet<usize>, Option<usize>)) {
    let text = format!("{}", i + 1);
    if !marked.0.contains(&i) {
        ui.label(text);
        return;
    }
    let colours = &ui.visuals().selection;
    let label = ui.label(
        egui::RichText::new(format!(" {text} "))
            .strong()
            .color(colours.stroke.color)
            .background_color(colours.bg_fill),
    );
    if marked.1 == Some(i) {
        let shown = egui::Id::new(("shape-points-scrolled", id));
        if ui.data(|d| d.get_temp::<usize>(shown)) != Some(i) {
            label.scroll_to_me(None);
            ui.data_mut(|d| d.insert_temp(shown, i));
        }
    }
}

/// X, Y per point, the bulge of the segment that follows it, and insert-after and delete
/// per row (docs/specs/drawing-follow-ups.md section 3).
fn points_table(ui: &mut egui::Ui, id: u64, geometry: &mut Geometry) {
    // A spline has no bulges: its curve is smooth through the points (splines.md §2).
    let (closed, points, mut bulges, mut radii) = match geometry {
        Geometry::Polyline {
            closed,
            points,
            bulges,
            radii,
        } => (*closed, points, Some(bulges), Some(radii)),
        Geometry::Spline {
            ends: _,
            closed,
            points,
        } => (*closed, points, None, None),
        _ => return,
    };
    let mut insert_after: Option<usize> = None;
    let mut remove: Option<usize> = None;
    let segments = polyline_segment_count(points.len(), closed);
    // Which points are corners, beside an arc too, that a radius can round
    // (docs/specs/polyline-radii.md §4, fillet-between-shapes.md §4); an open polyline's
    // ends aren't.
    let corners: Vec<Option<bool>> = match &bulges {
        Some(bulges) => {
            let pts: Vec<(f64, f64)> = points.iter().map(|p| (p[0], p[1])).collect();
            let path = chipload_core::corners::Path {
                points: &pts,
                bulges,
                closed,
            };
            (0..pts.len())
                .map(|k| {
                    let end = !closed && (k == 0 || k + 1 == pts.len());
                    (!end).then(|| path.turn(k).is_some())
                })
                .collect()
        }
        None => Vec::new(),
    };
    // The radii as a full list while editing; all sharp again is stored as none.
    let mut rounds: Vec<f64> = match &radii {
        Some(r) if r.len() == points.len() => r.to_vec(),
        _ => vec![0.0; points.len()],
    };
    let marked: (BTreeSet<usize>, Option<usize>) = ui
        .data(|d| d.get_temp(marked_points_id(id)))
        .unwrap_or_default();
    Grid::new(("polyline-points", id))
        .num_columns(6)
        .striped(true)
        .show(ui, |ui| {
            let count = points.len();
            ui.label("");
            ui.label("");
            ui.label("");
            if bulges.is_some() {
                ui.label(t!(ui, "shape-form-bulge"));
                ui.label(t!(ui, "shape-form-corner-radius-column"))
                    .on_hover_text(t!(ui, "shape-form-corner-radius-column-hover"));
            } else {
                ui.label("");
                ui.label("");
            }
            ui.end_row();
            for (i, point) in points.iter_mut().enumerate() {
                point_number(ui, id, i, &marked);
                ui.add(mm(&mut point[0]).prefix("X "));
                ui.add(mm(&mut point[1]).prefix("Y "));
                match bulges
                    .as_mut()
                    .and_then(|b| b.get_mut(i))
                    .filter(|_| i < segments)
                {
                    Some(bulge) => {
                        ui.add(
                            crate::units::number(ui, bulge)
                                .speed(0.01)
                                .range(-1.0..=1.0)
                                .max_decimals(3),
                        )
                        .on_hover_text(t!(ui, "shape-form-bulge-hover"));
                    }
                    None => {
                        ui.label("");
                    }
                }
                match corners.get(i).copied().flatten() {
                    Some(true) => {
                        ui.add(mm(&mut rounds[i]))
                            .on_hover_text(t!(ui, "shape-form-corner-radius-column-hover"));
                    }
                    Some(false) => {
                        ui.add_enabled(false, egui::Label::new("–"))
                            .on_disabled_hover_text(t!(ui, "shape-form-corner-radius-none"));
                    }
                    None => {
                        ui.label("");
                    }
                }
                ui.horizontal(|ui| {
                    if ui
                        .small_button("+")
                        .on_hover_text(t!(ui, "shape-form-insert-point"))
                        .clicked()
                    {
                        insert_after = Some(i);
                    }
                    if ui
                        .add_enabled(count > 2, egui::Button::new("−").small())
                        .on_hover_text(t!(ui, "shape-form-delete-point"))
                        .clicked()
                    {
                        remove = Some(i);
                    }
                });
                ui.end_row();
            }
        });
    if let Some(radii) = radii.as_mut() {
        let sharp = rounds.iter().all(|&r| r == 0.0);
        if sharp && !radii.is_empty() {
            radii.clear();
        } else if !sharp && **radii != rounds {
            **radii = rounds;
        }
    }
    if let Some(i) = insert_after {
        insert_point_after(geometry, i);
    }
    if let Some(i) = remove {
        remove_point(geometry, i);
    }
}

/// What the selection panel says about an imported shape (not editable).
pub fn imported_lines(shape: &Shape, lang: &impl Lang) -> Vec<String> {
    let entity = match shape.dxf_type() {
        Some(kind) => kind.to_string(),
        None => t!(lang, "shape-form-entity"),
    };
    vec![
        t!(lang, "shape-form-imported", id = shape.id),
        t!(
            lang,
            "shape-form-imported-from",
            layer = &shape.layer,
            entity = entity,
            handle = shape.dxf_handle().unwrap_or("?"),
        ),
    ]
}
