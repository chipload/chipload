// SPDX-License-Identifier: GPL-3.0-or-later
//! The canvas's right-click menu on a selection: Cut, Copy, Paste, Delete, Layer and
//! Properties; on a point of a selected polyline or spline, Delete point and Start the cut
//! here (docs/specs/editing-shortcuts.md §2, §3). The rules are the pipeline's; this only
//! takes the selection and shows the result.

use std::collections::BTreeSet;

use chipload_job::Geometry;

use super::shortcuts::{Action, with_keys};
use super::*;

impl ChiploadApp {
    /// What can be deleted from the selection: drawn shapes, or a text, a picture or a DXF
    /// selected whole, or texts whose letters are selected (as the Edit menu's Delete).
    pub(super) fn selection_deletable(&self) -> bool {
        matches!(
            &self.selection,
            CanvasSelection::Whole { of, left_out }
                if left_out.is_empty() && of.shape_from().is_some()
        ) || self.selected_group().is_some()
            || {
                let (ids, texts, _) = self.deletion();
                !ids.is_empty() || !texts.is_empty()
            }
    }

    /// Delete what is selected on the canvas: a group with its shapes and texts, or the
    /// selection as the Edit menu's Delete takes it.
    pub(super) fn delete_selection(&mut self) {
        if self.selected_group().is_some() {
            self.delete_selected_group();
        } else {
            self.delete_selected_shapes();
        }
    }

    /// Cut (Ctrl+X): the selected drawn shapes copied, then deleted.
    pub(super) fn cut_selection(&mut self, ctx: &egui::Context) {
        if let Some(text) = self.copy_selected_shapes() {
            ctx.copy_text(text);
            self.delete_selection();
        }
    }

    /// The drawing's layer names, and the one every selected drawn shape is on (None when
    /// they differ).
    fn layer_choices(&self, ids: &[u64]) -> (Vec<String>, Option<String>) {
        let Some(edit) = self.edit.as_ref() else {
            return (Vec::new(), None);
        };
        let all: BTreeSet<String> = edit
            .job
            .drawing
            .shapes
            .iter()
            .map(|s| s.layer.clone())
            .collect();
        let mine: BTreeSet<&str> = edit
            .job
            .drawing
            .shapes
            .iter()
            .filter(|s| ids.contains(&s.id))
            .map(|s| s.layer.as_str())
            .collect();
        let current = (mine.len() == 1)
            .then(|| mine.first().map(|l| (*l).to_string()))
            .flatten();
        (all.into_iter().collect(), current)
    }

    /// The selected drawn shapes moved to `layer`, one undo step.
    pub(super) fn move_to_layer(&mut self, layer: &str) {
        let (ids, imported) = self.deletable_shapes();
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        match chipload_pipeline::anchors::set_layer(&edit.job, &ids, layer) {
            Ok(job) => {
                edit.adopt(job);
                self.drawing_changed(&ids);
                let mut text = t!(
                    self,
                    "edit-menu-layer-moved",
                    count = ids.len(),
                    layer = layer.trim()
                );
                if imported {
                    text = format!("{text} {}", t!(self, "drawing-imported-kept"));
                }
                self.set_status(text, STATUS_SECONDS);
            }
            Err(err) => self.error_report(Report::failed(
                t!(self, "edit-menu-layer-refused"),
                err.message(),
            )),
        }
    }

    /// The selected shape, when it is one drawn rectangle, polygon, circle, ellipse or
    /// spline that *Convert to polyline* takes (docs/specs/points-and-board-corner.md §1,
    /// spline-polyline-join-tangents.md §2).
    pub(super) fn points_to_make(&self) -> Option<u64> {
        let id = self.selected_shape()?;
        let shape = self.shape(id)?;
        matches!(
            shape.geometry,
            chipload_job::Geometry::Rectangle { .. }
                | chipload_job::Geometry::Polygon { .. }
                | chipload_job::Geometry::Circle { .. }
                | chipload_job::Geometry::Ellipse { .. }
                | chipload_job::Geometry::Spline { .. }
        )
        .then_some(id)
    }

    /// Shape `id` as a polyline whose points can be edited; it keeps its number, so the
    /// operations still cut it.
    pub(super) fn make_editable_points(&mut self, id: u64) {
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        match chipload_pipeline::drawing_edit::editable_points(&edit.job, id) {
            Ok(job) => {
                edit.adopt(job);
                self.drawing_changed(&[id]);
                self.set_status(t!(self, "edit-menu-points-made", id = id), STATUS_SECONDS);
            }
            Err(err) => self.error_report(Report::failed(
                t!(self, "edit-menu-points-not-made"),
                err.message(),
            )),
        }
    }

    /// The right-click menu's editing items for the selection, and Paste at `at`. True when
    /// one was chosen (the menu closes).
    pub(super) fn edit_menu_items(&mut self, ui: &mut egui::Ui, at: Option<Point>) -> bool {
        let selected = self.selection != CanvasSelection::Nothing;
        let (drawn, _) = self.deletable_shapes();
        let mut chosen = false;
        if selected {
            if ui
                .add_enabled(
                    !drawn.is_empty(),
                    egui::Button::new(with_keys(&t!(ui, "edit-menu-cut"), Action::Cut)),
                )
                .on_disabled_hover_text(t!(ui, "menu-only-drawn"))
                .clicked()
            {
                self.cut_selection(ui.ctx());
                chosen = true;
            }
            if ui
                .add_enabled(
                    !drawn.is_empty(),
                    egui::Button::new(with_keys(&t!(ui, "menu-copy"), Action::Copy)),
                )
                .on_disabled_hover_text(t!(ui, "menu-only-drawn"))
                .clicked()
            {
                if let Some(text) = self.copy_selected_shapes() {
                    ui.ctx().copy_text(text);
                }
                chosen = true;
            }
        }
        if !self.clipboard.shapes.is_empty()
            && ui
                .button(with_keys(&t!(ui, "menu-paste"), Action::Paste))
                .on_hover_text(t!(ui, "edit-menu-paste-here-hover"))
                .clicked()
        {
            // Centred where the menu was opened.
            let cursor = self.cursor;
            self.cursor = at.or(cursor);
            self.paste(None);
            self.cursor = cursor;
            chosen = true;
        }
        if !selected {
            return chosen;
        }
        if ui
            .add_enabled(
                self.selection_deletable(),
                egui::Button::new(format!("{}  (Del)", t!(ui, "menu-delete-shapes"))),
            )
            .on_hover_text(t!(ui, "menu-delete-shapes-hover"))
            .clicked()
        {
            self.delete_selection();
            chosen = true;
        }
        if !drawn.is_empty() {
            let (layers, current) = self.layer_choices(&drawn);
            let mut to = None;
            super::header::submenu(ui, t!(ui, "edit-menu-layer"), |ui| {
                for layer in &layers {
                    let on = current.as_deref() == Some(layer.as_str());
                    if ui.selectable_label(on, layer).clicked() && !on {
                        to = Some(layer.clone());
                    }
                }
                ui.separator();
                let key = egui::Id::new("edit-menu-new-layer");
                let mut name: String = ui.data(|d| d.get_temp(key)).unwrap_or_default();
                let field = ui.add(
                    egui::TextEdit::singleline(&mut name)
                        .hint_text(t!(ui, "edit-menu-new-layer"))
                        .desired_width(140.0),
                );
                let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if entered && !name.trim().is_empty() {
                    to = Some(name.trim().to_string());
                    name.clear();
                }
                field.on_hover_text(t!(ui, "edit-menu-new-layer-hover"));
                ui.data_mut(|d| d.insert_temp(key, name));
            });
            if let Some(layer) = to {
                self.move_to_layer(&layer);
                chosen = true;
            }
        }
        if let Some(id) = self.points_to_make()
            && ui
                .button(t!(ui, "edit-menu-make-points"))
                .on_hover_text(t!(ui, "edit-menu-make-points-hover"))
                .clicked()
        {
            self.make_editable_points(id);
            chosen = true;
        }
        if ui
            .button(t!(ui, "edit-menu-properties"))
            .on_hover_text(t!(ui, "edit-menu-properties-hover"))
            .clicked()
        {
            self.focus = Focus::Selection;
            self.panels.show(super::layout::Pane::Properties);
            chosen = true;
        }
        chosen
    }

    /// *Delete segment* on segment `segment` of the selected polyline (right-clicked), or
    /// shown disabled on a drawn shape that needs editable points first
    /// (docs/specs/coves-segments-anchors.md §2). True when chosen.
    pub(super) fn segment_menu_items(&mut self, ui: &mut egui::Ui, segment: Option<usize>) -> bool {
        if segment.is_none() && self.points_to_make().is_none() {
            return false;
        }
        let clicked = ui
            .add_enabled(
                segment.is_some(),
                egui::Button::new(t!(ui, "edit-menu-delete-segment")),
            )
            .on_hover_text(t!(ui, "edit-menu-delete-segment-hover"))
            .on_disabled_hover_text(t!(ui, "edit-menu-delete-segment-disabled-hover"))
            .clicked();
        match segment {
            Some(k) if clicked => {
                self.delete_segment(k);
                true
            }
            _ => false,
        }
    }

    /// Segment `segment` of the selected polyline deleted, one undo step: shorter, in two
    /// or opened. The status line names a new second piece.
    pub(super) fn delete_segment(&mut self, segment: usize) -> bool {
        let (Some(id), Some(job)) = (self.selected_shape(), self.job_with_operations()) else {
            return false;
        };
        let result = chipload_pipeline::drawing_edit::delete_segment(&job, id, segment);
        let quiet = result
            .as_ref()
            .ok()
            .filter(|edited| edited.notes.is_empty())
            .map(|edited| edited.new_ids.first().copied());
        if !self.take_edit(result, &[id]) {
            return false;
        }
        self.clear_points();
        match quiet {
            Some(Some(new)) => self.set_status(
                t!(self, "edit-menu-segment-split", id = id, new = new),
                STATUS_SECONDS,
            ),
            Some(None) => self.set_status(
                t!(self, "edit-menu-segment-deleted", id = id),
                STATUS_SECONDS,
            ),
            None => {}
        }
        true
    }

    /// The point of the selected polyline or spline under screen point `pos`.
    pub(super) fn shape_point_at(&self, pos: egui::Pos2) -> Option<usize> {
        self.shape_handles()
            .into_iter()
            .filter_map(|(h, p)| match h {
                Handle::Point(i) => Some((i, self.view.to_screen(p).distance(pos))),
                _ => None,
            })
            .filter(|&(_, d)| d <= crate::view::PICK_TOLERANCE_PX)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The right-click menu on point `i` of the selected polyline or spline. True when an
    /// item was chosen.
    pub(super) fn point_menu_items(&mut self, ui: &mut egui::Ui, i: usize) -> bool {
        let picked = self.picked_points();
        let points: BTreeSet<usize> = if picked.contains(&i) {
            picked
        } else {
            BTreeSet::from([i])
        };
        let mut chosen = false;
        let label = t!(ui, "edit-menu-delete-points", count = points.len());
        if ui.button(label).clicked() {
            self.delete_points(&points);
            chosen = true;
        }
        let at = self
            .selected_shape()
            .and_then(|id| self.shape(id))
            .and_then(|s| match &s.geometry {
                Geometry::Polyline { points, .. } | Geometry::Spline { points, .. } => {
                    points.get(i).map(|p| (p[0], p[1]))
                }
                _ => None,
            });
        let starts = match (self.selected_shape(), at) {
            (Some(id), Some(p)) => self.starts_near(id, p),
            _ => Vec::new(),
        };
        if ui
            .add_enabled(
                !starts.is_empty(),
                egui::Button::new(t!(ui, "edit-menu-start-here")),
            )
            .on_hover_text(t!(ui, "edit-menu-start-here-hover"))
            .on_disabled_hover_text(t!(ui, "edit-menu-start-here-disabled-hover"))
            .clicked()
            && let Some(p) = at
        {
            self.start_cuts_at(&starts, p);
            chosen = true;
        }
        chosen
    }

    /// Points `points` of the selected polyline or spline deleted, one undo step. A
    /// polyline keeps at least 2 points (3 closed), a spline as many; more is refused with
    /// the reason in the status bar.
    pub(super) fn delete_points(&mut self, points: &BTreeSet<usize>) -> bool {
        let Some(shape) = self.selected_shape().and_then(|id| self.shape(id)).cloned() else {
            return false;
        };
        let (count, closed) = match &shape.geometry {
            Geometry::Polyline { points, closed, .. }
            | Geometry::Spline {
                ends: _,
                points,
                closed,
            } => (points.len(), *closed),
            _ => return false,
        };
        let least = if closed { 3 } else { 2 };
        if count.saturating_sub(points.len()) < least {
            self.set_status(
                t!(self, "edit-menu-points-least", least = least),
                STATUS_SECONDS,
            );
            return false;
        }
        let mut geometry = shape.geometry.clone();
        for &i in points.iter().rev() {
            if !chipload_job::edit::remove_point(&mut geometry, i) {
                return false;
            }
        }
        let Some(edit) = self.edit.as_mut() else {
            return false;
        };
        match chipload_pipeline::shapes::set_shape(&edit.job, shape.id, &shape.layer, geometry) {
            Ok(job) => {
                edit.adopt(job);
                self.clear_points();
                self.shape_draft = None;
                self.drawing_changed(&[shape.id]);
                self.set_status(
                    t!(self, "edit-menu-points-deleted", count = points.len()),
                    STATUS_SECONDS,
                );
                true
            }
            Err(err) => {
                self.error_report(Report::failed(
                    t!(self, "edit-menu-points-refused"),
                    err.message(),
                ));
                false
            }
        }
    }

    /// The start markers that point `p` of drawn shape `shape` can move: for each
    /// operation that cuts the shape's contour and has start markers, the one whose ring
    /// passes nearest `p`.
    pub(super) fn starts_near(&self, shape: u64, p: Point) -> Vec<usize> {
        let Some(edit) = self.edit.as_ref() else {
            return Vec::new();
        };
        let Some(contour) = chipload_pipeline::selection::contour_of_shape(&self.contours, shape)
        else {
            return Vec::new();
        };
        let mut best: std::collections::BTreeMap<usize, (usize, f64)> = Default::default();
        for (k, marker) in self.scene.start_markers.iter().enumerate() {
            let cuts = edit
                .job
                .operations
                .get(marker.operation)
                .is_some_and(|op| self.op_contours(op).contains(&contour));
            let Some((_, _, d)) =
                chipload_toolpath::start::nearest_on_ring(&marker.ring, p).filter(|_| cuts)
            else {
                continue;
            };
            let entry = best.entry(marker.operation).or_insert((k, d));
            if d < entry.1 {
                *entry = (k, d);
            }
        }
        best.into_values().map(|(k, _)| k).collect()
    }

    /// Start markers `markers` moved to point `p` (each onto its ring, as a drag leaves it),
    /// one undo step, and the toolpath generated again.
    pub(super) fn start_cuts_at(&mut self, markers: &[usize], p: Point) {
        for &k in markers {
            let Some(m) = self.scene.start_markers.get_mut(k) else {
                continue;
            };
            m.move_to(p);
            let (op, point, stored) = (m.operation, [m.at.0, m.at.1], m.stored);
            let Some(starts) = self
                .edit
                .as_mut()
                .and_then(|e| e.job.operations.get_mut(op))
                .and_then(|o| o.starts_mut())
            else {
                continue;
            };
            match stored.filter(|&s| s < starts.len()) {
                Some(s) => starts[s] = point,
                None => starts.push(point),
            }
        }
        self.commit();
        self.toolpath.undo_if_refused.clone_from(&self.edit);
        self.generate();
        self.set_status(t!(self, "edit-menu-started-here"), STATUS_SECONDS);
    }
}
