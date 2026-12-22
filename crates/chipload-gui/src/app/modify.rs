// SPDX-License-Identifier: GPL-3.0-or-later
//! Editing tools on drawn shapes (docs/specs/drawing-editing.md): the tool being used, its
//! preview and its clicks. The geometry is `chipload_pipeline::drawing_edit`.

use chipload_pipeline::PipelineError;
use chipload_pipeline::drawing_edit::{
    ARRAY_MOST, AlignTo, AlignWith, Combine, Corners, Cut, Edited, OffsetSide, Polar, align_shapes,
    arrange_units_in, array_grid, array_linear, array_polar, break_shape, combine_shapes,
    cut_shape_corners, distribute_shapes, extend_shape, nearer_end, nearest_drawn, nearest_point,
    offset_at, offset_shapes, trim_preview, trim_shape,
};

use super::*;
use crate::icons::Icon;
use chipload_pipeline::shapes::set_construction;

/// An editing tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifyTool {
    /// Offset the selected shapes to the cursor's side (§2).
    Offset,
    /// Round a corner of the selected shape (Shift: every corner) (§3).
    Fillet,
    /// Cut a corner of the selected shape straight across (Shift: every corner) (§3).
    Chamfer,
    /// Remove the piece of a shape under the cursor, between crossings (§4).
    Trim,
    /// Grow an open shape's straight end to the next shape ahead (§4).
    Extend,
    /// Split a shape at the point under the cursor (§4).
    Break,
    /// Join the selected shapes into one, at once (§5).
    Union,
    /// Cut the selected shapes out of the shape clicked (§5).
    Subtract,
    /// Keep what the selected shapes share, at once (§5).
    Intersect,
    /// The selection mirrored about a line of two clicks or a straight side
    /// (docs/specs/drawing-improvements.md §1).
    Mirror,
    /// The selection scaled so a length measured by two clicks becomes a length typed or
    /// clicked (docs/specs/scale-and-stretch.md §2).
    Scale,
    /// Copies of the selection in a grid, set under Selection (§6).
    Array,
    /// Copies of the selection round a centre clicked on the canvas (§6).
    PolarArray,
    /// Copies of the selection in a line, any direction: from the Compass's right-drag
    /// (docs/specs/compass.md §6).
    LinearArray,
    /// A frame round the selection, or to a size, set under Selection
    /// (docs/specs/shape-library.md §5).
    Frame,
}

/// An align or distribute button (§7).
#[derive(Debug, Clone, Copy)]
pub(super) enum Arrange {
    Align(AlignTo),
    /// Along X (true) or Y.
    Distribute(bool),
}

/// The array tools' values, kept for the session (§6).
#[derive(Debug, Clone, PartialEq)]
pub struct ArraySettings {
    pub columns: u32,
    pub rows: u32,
    /// Spacing, mm.
    pub dx: f64,
    pub dy: f64,
    /// A polar array's count, centre (mm), sweep (degrees) and whether copies turn.
    pub count: u32,
    pub center: Point,
    pub angle_deg: f64,
    pub rotate: bool,
    /// A linear array's count and its step from one copy to the next, mm.
    pub line_count: u32,
    pub step: Point,
}

impl Default for ArraySettings {
    fn default() -> Self {
        Self {
            columns: 3,
            rows: 1,
            dx: 20.0,
            dy: 20.0,
            count: 6,
            center: (0.0, 0.0),
            angle_deg: 360.0,
            rotate: true,
            line_count: 2,
            step: (20.0, 0.0),
        }
    }
}

/// The array the preview shows, kept until the settings, the tool or the shapes change.
#[derive(Debug, Clone, Default)]
pub(super) struct ArrayPreview {
    key: String,
    pub lines: Vec<Vec<Point>>,
}

impl ModifyTool {
    /// The tools that work on the shape under the cursor, with no selection first.
    pub fn on_shape_under_cursor(self) -> bool {
        matches!(
            self,
            ModifyTool::Trim | ModifyTool::Extend | ModifyTool::Break | ModifyTool::Subtract
        )
    }
}

/// The offset the cursor asks for, and its preview, kept until either changes.
#[derive(Debug, Clone, Default)]
pub(super) struct OffsetPreview {
    key: Option<(Vec<u64>, u64, OffsetSide, Corners, u32)>,
    pub lines: Vec<Vec<Point>>,
}

impl ChiploadApp {
    pub fn start_modify(&mut self, tool: ModifyTool) {
        if !self.can_draw() {
            return;
        }
        self.enter_edit_mode();
        // Union and intersect need no click: they act on the selection.
        match tool {
            ModifyTool::Union => {
                self.combine_selected(Combine::Union);
                return;
            }
            ModifyTool::Intersect => {
                self.combine_selected(Combine::Intersect);
                return;
            }
            _ => {}
        }
        if self.display.three_d {
            self.view_top();
        }
        self.canvas_tools.mirror.from = None;
        self.canvas_tools.scale = super::scale_tool::ScaleSettings::default();
        self.set_tool(ActiveTool::Modify(tool));
        // Its value ready to type over before the click on a corner.
        self.canvas_tools.focus_value = matches!(tool, ModifyTool::Fillet | ModifyTool::Chamfer);
        if matches!(
            tool,
            ModifyTool::Array
                | ModifyTool::PolarArray
                | ModifyTool::LinearArray
                | ModifyTool::Frame
        ) {
            // Its values and Create are under Selection: show it.
            self.focus = Focus::Selection;
        }
    }

    pub fn cancel_modify(&mut self) {
        if self.modify().is_some() {
            self.end_tool();
        }
    }

    /// The drawn shapes selected (none when imported ones are among them).
    pub(super) fn selected_drawn(&self) -> Vec<u64> {
        let (ids, imported) = self.deletable_shapes();
        if imported { Vec::new() } else { ids }
    }

    /// The offset the cursor at `at` asks for: its distance from the nearest selected
    /// shape, on the grid unless `free` (Alt), and the side it is on.
    pub fn offset_for_cursor(&self, at: Point, free: bool) -> Option<(f64, OffsetSide)> {
        let job = &self.edit.as_ref()?.job;
        let (d, side) = offset_at(job, &self.selected_drawn(), at)?;
        let d = if free {
            d
        } else {
            let step = grid_step(self.view.scale, self.prefs.units);
            crate::draw::snap((d, 0.0), step, self.prefs.units).0
        };
        (d > 0.0).then_some((d, side))
    }

    /// The outlines the offset would add, for the preview.
    pub(super) fn offset_outlines(&mut self, d: f64, side: OffsetSide) -> Vec<Vec<Point>> {
        let ids = self.selected_drawn();
        let key = (
            ids.clone(),
            d.to_bits(),
            side,
            self.canvas_tools.offset_corners,
            self.canvas_tools.offset_count,
        );
        if self.canvas_tools.offset_preview.key.as_ref() != Some(&key) {
            let lines = self
                .edit
                .as_ref()
                .and_then(|e| {
                    offset_shapes(
                        &e.job,
                        &ids,
                        d,
                        Some(side),
                        self.canvas_tools.offset_corners,
                        self.canvas_tools.offset_count,
                    )
                    .ok()
                })
                .map(|edited| {
                    edited
                        .job
                        .drawing
                        .shapes
                        .iter()
                        .filter(|s| edited.new_ids.contains(&s.id))
                        .flat_map(|s| crate::draw::outline(&s.geometry))
                        .collect()
                })
                .unwrap_or_default();
            self.canvas_tools.offset_preview = OffsetPreview {
                key: Some(key),
                lines,
            };
        }
        self.canvas_tools.offset_preview.lines.clone()
    }

    /// Offset the selected shapes by `d` to `side`, as one undo step; the new shapes are
    /// selected, and the status bar says which operations now cut them.
    pub fn apply_offset(&mut self, d: f64, side: OffsetSide) -> bool {
        let ids = self.selected_drawn();
        let Some(edit) = self.edit.as_mut() else {
            return false;
        };
        let job = edit.job.clone();
        let result = offset_shapes(
            &job,
            &ids,
            d,
            Some(side),
            self.canvas_tools.offset_corners,
            self.canvas_tools.offset_count,
        );
        match result {
            Ok(edited) => {
                edit.adopt(edited.job);
                self.drawing_changed(&edited.new_ids);
                self.selection = CanvasSelection::Shapes(edited.new_ids.iter().copied().collect());
                let units = self.prefs.units.into();
                let mut text = t!(
                    self,
                    "modify-offset-done",
                    count = edited.new_ids.len(),
                    distance = chipload_pipeline::units::length_text(d, self.prefs.units)
                );
                for note in &edited.notes {
                    text.push(' ');
                    text.push_str(&note.render(self.prefs.language, units));
                }
                self.set_status(text, STATUS_SECONDS);
                true
            }
            Err(err) => {
                let text = err
                    .message()
                    .render(self.prefs.language, self.prefs.units.into());
                self.set_status(text, STATUS_SECONDS);
                false
            }
        }
    }

    /// Enter on a typed offset distance: to the side the cursor at `cursor` is on.
    pub(super) fn apply_typed_offset(&mut self, cursor: Point) {
        let text = self
            .canvas_tools
            .typed
            .as_ref()
            .map(|t| t.text.clone())
            .unwrap_or_default();
        let text =
            crate::units::decimal_point(&text, crate::i18n::Lang::lang(self).decimal_comma());
        let value = chipload_pipeline::units::parse_length(&text, self.prefs.units);
        let side = self.offset_for_cursor(cursor, true).map(|(_, side)| side);
        let applied = match (value, side) {
            (Some(d), Some(side)) => self.apply_offset(d, side),
            _ => {
                self.set_status(
                    crate::draw::EntryError::Unreadable.text(self),
                    STATUS_SECONDS,
                );
                false
            }
        };
        if applied {
            self.canvas_tools.typed = None;
        } else if let Some(typed) = self.canvas_tools.typed.as_mut() {
            typed.refused = true;
            typed.focus = true;
        }
    }

    /// The cut the fillet or chamfer tool makes.
    pub(super) fn corner_cut(&self) -> Option<Cut> {
        match self.modify()? {
            ModifyTool::Fillet => Some(Cut::Fillet(self.canvas_tools.fillet_radius)),
            ModifyTool::Chamfer => Some(Cut::Chamfer(self.canvas_tools.chamfer_distance)),
            _ => None,
        }
    }

    /// The selected shape as the corner tool would leave it, for the preview: the corner
    /// at the cursor, or with `all` every corner.
    pub(super) fn corner_preview(&self, at: Point, all: bool) -> Vec<Vec<Point>> {
        let (Some(cut), Some(edit)) = (self.corner_cut(), self.edit.as_ref()) else {
            return Vec::new();
        };
        let target = if all {
            self.all_corners_shape(at).map(|id| (id, None))
        } else {
            self.corner_at(at).map(|(id, k, _)| (id, Some(k)))
        };
        let Some((id, corner)) = target else {
            return Vec::new();
        };
        cut_shape_corners(&edit.job, id, corner, cut)
            .ok()
            .and_then(|job| job.drawing.shapes.into_iter().find(|s| s.id == id))
            .map(|s| crate::draw::outline(&s.geometry))
            .unwrap_or_default()
    }

    /// Fillet or chamfer corner `corner` (None: every corner) of shape `id`, as one undo step.
    pub fn apply_corner_cut(&mut self, id: u64, corner: Option<usize>) -> bool {
        let Some(cut) = self.corner_cut() else {
            return false;
        };
        let Some(edit) = self.edit.as_mut() else {
            return false;
        };
        let job = edit.job.clone();
        match cut_shape_corners(&job, id, corner, cut) {
            Ok(job) => {
                edit.adopt(job);
                self.shape_draft = None;
                self.drawing_changed(&[id]);
                true
            }
            Err(err) => {
                let text = err
                    .message()
                    .render(self.prefs.language, self.prefs.units.into());
                self.set_status(text, STATUS_SECONDS);
                false
            }
        }
    }

    /// A click while an editing tool is active: on a drawn shape that isn't selected it
    /// selects it (Ctrl: adds it); otherwise the tool works at the cursor. `all` (Shift):
    /// a corner tool does every corner.
    pub fn modify_click(
        &mut self,
        picked: Option<usize>,
        at: Point,
        toggle: bool,
        keys: (bool, bool),
    ) {
        let (free, all) = keys;
        match self.modify() {
            Some(ModifyTool::Offset) => self.offset_click(picked, at, toggle, free),
            Some(ModifyTool::Fillet | ModifyTool::Chamfer) => self.corner_click(picked, at, all),
            Some(tool @ (ModifyTool::Trim | ModifyTool::Extend | ModifyTool::Break)) => {
                if let Some(id) = self.drawn_under(picked, at) {
                    self.apply_on_shape(tool, id, at);
                } else if picked.is_none() {
                    // Empty space clears the selection, as without a tool (the user,
                    // 2026-10-29: the trimmed shape stayed selected); with nothing
                    // selected it ends the tool, as Esc does (the user, the same day).
                    if self.selection == CanvasSelection::Nothing {
                        self.cancel_modify();
                    } else {
                        self.click(None, toggle);
                    }
                }
            }
            Some(ModifyTool::Mirror) => self.mirror_click(picked, at, toggle, (free, all)),
            Some(ModifyTool::Scale) => self.scale_click(picked, at, toggle, (free, all)),
            Some(ModifyTool::Subtract) => {
                if let Some(base) = self.drawn_under(picked, at)
                    && self.combine(Combine::Subtract, &self.subtract_ids(base))
                {
                    self.cancel_modify();
                }
            }
            Some(ModifyTool::PolarArray) => {
                self.canvas_tools.array.center = self.snap_world(at, free, false)
            }
            // A frame goes round what is selected: a click on a shape picks it (Ctrl adds),
            // its values staying under Selection. Empty space, where the previewed frame is
            // drawn too, changes nothing: the frame mustn't jump (the user, 2026-10-31).
            Some(ModifyTool::Frame) => {
                if picked.is_some() {
                    self.click(picked, toggle);
                    self.focus = Focus::Selection;
                }
            }
            Some(
                ModifyTool::Union
                | ModifyTool::Intersect
                | ModifyTool::Array
                | ModifyTool::LinearArray,
            )
            | None => {}
        }
    }

    /// The drawn shape of contour `picked` nearest `at` (a contour may join several).
    pub fn drawn_under(&self, picked: Option<usize>, at: Point) -> Option<u64> {
        let contour = self.contours.iter().find(|c| Some(c.id) == picked)?;
        let ids: Vec<u64> = shapes_of(contour).into_iter().collect();
        nearest_drawn(&self.edit.as_ref()?.job, &ids, at)
    }

    /// The project with the operations, as the editing operations take it (so points on a
    /// shape follow it).
    pub(super) fn job_with_operations(&self) -> Option<chipload_job::Job> {
        let edit = self.edit.as_ref()?;
        let job = edit.job.clone();
        Some(job)
    }

    /// Take an editing operation's result into the project, as one undo step: the drawing,
    /// the operations' points that followed, the changed and new shapes. Refused: the
    /// reason on the status bar.
    pub(super) fn take_edit(
        &mut self,
        result: Result<Edited, PipelineError>,
        changed: &[u64],
    ) -> bool {
        match result {
            Ok(edited) => {
                let Some(edit) = self.edit.as_mut() else {
                    return false;
                };
                edit.adopt(edited.job);
                let mut ids = changed.to_vec();
                ids.extend(&edited.new_ids);
                // Pieces joined after a trim: the joined shape, the others gone.
                if let Some(kept) = edited.joined {
                    ids.retain(|id| edit.job.drawing.shapes.iter().any(|s| s.id == *id));
                    if !ids.contains(&kept) {
                        ids.push(kept);
                    }
                }
                self.shape_draft = None;
                self.drawing_changed(&ids);
                let units = self.prefs.units.into();
                let notes: Vec<String> = edited
                    .notes
                    .iter()
                    .map(|n| n.render(self.prefs.language, units))
                    .collect();
                if !notes.is_empty() {
                    self.set_status(notes.join(" "), STATUS_SECONDS);
                }
                true
            }
            Err(err) => {
                let text = err
                    .message()
                    .render(self.prefs.language, self.prefs.units.into());
                self.set_status(text, STATUS_SECONDS);
                false
            }
        }
    }

    /// Trim, extend or break drawn shape `id` at `at`, as one undo step.
    pub fn apply_on_shape(&mut self, tool: ModifyTool, id: u64, at: Point) -> bool {
        let Some(job) = self.job_with_operations() else {
            return false;
        };
        let result = match tool {
            ModifyTool::Trim => trim_shape(&job, id, at),
            ModifyTool::Break => break_shape(&job, id, at),
            ModifyTool::Extend => match nearer_end(&job, id, at) {
                Some(end) => extend_shape(&job, id, end),
                None => {
                    self.set_status(t!(self, "modify-extend-closed"), STATUS_SECONDS);
                    return false;
                }
            },
            _ => return false,
        };
        self.take_edit(result, &[id])
    }

    /// What trim, extend or break would do at `at` on the shape of contour `picked`: the
    /// trimmed piece, the extended shape, or the break point marked.
    pub(super) fn on_shape_preview(
        &self,
        picked: Option<usize>,
        at: Point,
    ) -> (Vec<Vec<Point>>, Option<Point>) {
        let (Some(tool), Some(id), Some(job)) = (
            self.modify(),
            self.drawn_under(picked, at),
            self.edit.as_ref(),
        ) else {
            return (Vec::new(), None);
        };
        let job = &job.job;
        match tool {
            ModifyTool::Trim => (
                trim_preview(job, id, at)
                    .map(|g| crate::draw::outline(&g))
                    .unwrap_or_default(),
                None,
            ),
            ModifyTool::Extend => {
                let lines = nearer_end(job, id, at)
                    .and_then(|end| extend_shape(job, id, end).ok())
                    .and_then(|edited| edited.job.drawing.shapes.into_iter().find(|s| s.id == id))
                    .map(|s| crate::draw::outline(&s.geometry))
                    .unwrap_or_default();
                (lines, None)
            }
            ModifyTool::Break => (Vec::new(), nearest_point(job, id, at)),
            ModifyTool::Subtract => {
                let ids = self.subtract_ids(id);
                let lines = combine_shapes(job, Combine::Subtract, &ids)
                    .map(|edited| {
                        edited
                            .job
                            .drawing
                            .shapes
                            .iter()
                            .filter(|s| ids.contains(&s.id) || edited.new_ids.contains(&s.id))
                            .flat_map(|s| crate::draw::outline(&s.geometry))
                            .collect()
                    })
                    .unwrap_or_default();
                (lines, None)
            }
            _ => (Vec::new(), None),
        }
    }

    /// Whether `tool` can start: union and intersect need two drawn shapes selected,
    /// subtract one (the shapes to cut out); the others pick their shape themselves.
    pub fn modify_ready(&self, tool: ModifyTool) -> bool {
        match tool {
            ModifyTool::Union | ModifyTool::Intersect => self.selected_drawn().len() >= 2,
            ModifyTool::Subtract
            | ModifyTool::Array
            | ModifyTool::PolarArray
            | ModifyTool::LinearArray => !self.selected_drawn().is_empty(),
            _ => true,
        }
    }

    /// The shapes a subtraction from `base` takes: the base, then the selected drawn shapes
    /// cut out of it.
    fn subtract_ids(&self, base: u64) -> Vec<u64> {
        std::iter::once(base)
            .chain(self.selected_drawn().into_iter().filter(|&id| id != base))
            .collect()
    }

    /// Union or intersect the selected drawn shapes, as one undo step.
    pub fn combine_selected(&mut self, op: Combine) -> bool {
        let ids = self.selected_drawn();
        if ids.len() < 2 {
            self.set_status(t!(self, "modify-combine-pick"), STATUS_SECONDS);
            return false;
        }
        self.combine(op, &ids)
    }

    /// Combine drawn shapes `ids` (for a subtraction the first is cut), as one undo step;
    /// the shapes left are selected.
    fn combine(&mut self, op: Combine, ids: &[u64]) -> bool {
        let Some(job) = self.job_with_operations() else {
            return false;
        };
        if ids.len() < 2 {
            self.set_status(t!(self, "modify-combine-pick"), STATUS_SECONDS);
            return false;
        }
        let result = combine_shapes(&job, op, ids);
        let left: Vec<u64> = match &result {
            Ok(edited) => ids
                .iter()
                .copied()
                .filter(|id| edited.job.drawing.shapes.iter().any(|s| s.id == *id))
                .collect(),
            Err(_) => Vec::new(),
        };
        self.take_edit(result, &left)
    }

    /// The array the tool would make of the selection now.
    fn array_result(&self, job: &chipload_job::Job) -> Option<Result<Edited, PipelineError>> {
        let ids = self.selected_drawn();
        if ids.is_empty() {
            return None;
        }
        let a = &self.canvas_tools.array;
        Some(match self.modify()? {
            ModifyTool::Array => array_grid(job, &ids, a.columns, a.rows, (a.dx, a.dy)),
            ModifyTool::LinearArray => array_linear(job, &ids, a.line_count, a.step),
            ModifyTool::PolarArray => array_polar(
                job,
                &ids,
                Polar {
                    count: a.count,
                    center: a.center,
                    angle_deg: a.angle_deg,
                    rotate: a.rotate,
                },
            ),
            _ => return None,
        })
    }

    /// The copies the array tool would add, for the preview.
    pub(super) fn array_outlines(&mut self) -> Vec<Vec<Point>> {
        let ids = self.selected_drawn();
        let shapes: Vec<_> = ids.iter().map(|&id| self.shape(id)).collect();
        let key = format!("{:?}{:?}{shapes:?}", self.modify(), self.canvas_tools.array);
        if self.canvas_tools.array_preview.key != key {
            let lines = self
                .edit
                .as_ref()
                .and_then(|edit| self.array_result(&edit.job))
                .and_then(Result::ok)
                .map(|edited| {
                    edited
                        .job
                        .drawing
                        .shapes
                        .iter()
                        .filter(|s| edited.new_ids.contains(&s.id))
                        .flat_map(|s| crate::draw::outline(&s.geometry))
                        .collect()
                })
                .unwrap_or_default();
            self.canvas_tools.array_preview = ArrayPreview { key, lines };
        }
        self.canvas_tools.array_preview.lines.clone()
    }

    /// Add the array's copies, as one undo step; the originals and the copies are
    /// selected and the tool ends.
    pub fn create_array(&mut self) -> bool {
        let ids = self.selected_drawn();
        let Some(job) = self.job_with_operations() else {
            return false;
        };
        let Some(result) = self.array_result(&job) else {
            self.set_status(t!(self, "modify-array-pick"), STATUS_SECONDS);
            return false;
        };
        let done = self.take_edit(result, &ids);
        if done {
            self.cancel_modify();
        }
        done
    }

    /// Under Selection while an array tool is active: its values and Create.
    pub(super) fn array_form(&mut self, ui: &mut egui::Ui) {
        let (polar, linear) = match self.modify() {
            Some(ModifyTool::Array) => (false, false),
            Some(ModifyTool::PolarArray) => (true, false),
            Some(ModifyTool::LinearArray) => (false, true),
            _ => return,
        };
        let a = &mut self.canvas_tools.array;
        egui::Grid::new("array-form").num_columns(2).show(ui, |ui| {
            if linear {
                ui.label(t!(ui, "array-count"));
                ui.add(egui::DragValue::new(&mut a.line_count).range(2..=ARRAY_MOST));
                ui.end_row();
                ui.label(t!(ui, "array-step"))
                    .on_hover_text(t!(ui, "array-step-hover"));
                ui.horizontal(|ui| {
                    ui.add(crate::units::length(&mut a.step.0));
                    ui.add(crate::units::length(&mut a.step.1));
                });
                ui.end_row();
            } else if polar {
                ui.label(t!(ui, "array-count"));
                ui.add(egui::DragValue::new(&mut a.count).range(2..=ARRAY_MOST));
                ui.end_row();
                ui.label(t!(ui, "array-center"));
                ui.horizontal(|ui| {
                    ui.add(crate::units::length(&mut a.center.0));
                    ui.add(crate::units::length(&mut a.center.1));
                });
                ui.end_row();
                ui.label(t!(ui, "array-angle"));
                ui.add(
                    crate::units::number(ui, &mut a.angle_deg)
                        .range(-360.0..=360.0)
                        .suffix("°"),
                )
                .on_hover_text(t!(ui, "array-angle-hover"));
                ui.end_row();
                ui.label("");
                ui.checkbox(&mut a.rotate, t!(ui, "array-rotate"));
                ui.end_row();
            } else {
                ui.label(t!(ui, "array-columns"));
                ui.add(egui::DragValue::new(&mut a.columns).range(1..=ARRAY_MOST));
                ui.end_row();
                ui.label(t!(ui, "array-rows"));
                ui.add(egui::DragValue::new(&mut a.rows).range(1..=ARRAY_MOST));
                ui.end_row();
                ui.label(t!(ui, "array-dx"));
                ui.add(crate::units::length(&mut a.dx));
                ui.end_row();
                ui.label(t!(ui, "array-dy"));
                ui.add(crate::units::length(&mut a.dy));
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            if ui.button(t!(ui, "array-create")).clicked() {
                self.create_array();
            }
            if ui.button(t!(ui, "common-cancel")).clicked() {
                self.cancel_modify();
            }
        });
    }

    /// The selected shapes Align and Distribute take: drawn shapes, and whole groups with
    /// their texts' letters. None when the selection can't be lined up.
    fn arrange_ids(&self) -> Option<Vec<u64>> {
        match &self.selection {
            CanvasSelection::Shapes(ids) => Some(ids.iter().copied().collect()),
            // A group picked whole: the shapes of its contours, less those left out.
            CanvasSelection::Whole {
                of: Source::Group(_),
                ..
            } => {
                let picked = self.selected_ids();
                let shapes: BTreeSet<u64> = self
                    .contours
                    .iter()
                    .filter(|c| picked.contains(&c.id))
                    .flat_map(shapes_of)
                    .collect();
                Some(with_twins(shapes, &self.twins).into_iter().collect())
            }
            // A text picked whole: its letters, all of them, so it lines up as one and
            // stays a text (issue #32).
            CanvasSelection::Whole {
                of: Source::Text(id),
                left_out,
            } if left_out.is_empty() => {
                let job = &self.edit.as_ref()?.job;
                let letters: Vec<u64> = job
                    .drawing
                    .shapes
                    .iter()
                    .filter(|s| s.text() == Some(*id))
                    .map(|s| s.id)
                    .collect();
                (!letters.is_empty()).then_some(letters)
            }
            _ => None,
        }
    }

    /// The selected shapes Align and Distribute take, the first picked first when it is
    /// one unit, and how many units they make; a contour's shapes or a group are one unit
    /// (docs/specs/arrange-whole.md). Also whether the first unit is the one picked first
    /// (docs/specs/align-first.md). None when the selection can't be lined up.
    fn arrange_selection(&self) -> Option<ArrangeSelection> {
        let job = &self.edit.as_ref()?.job;
        let mut ids = self.arrange_ids()?;
        let units = arrange_units_in(job, &self.contours, &self.twins, &ids).ok()?;
        if units.is_empty() {
            return None;
        }
        let first = self.align_first.first.as_ref().and_then(|first| {
            let holds = |u: &chipload_pipeline::drawing_edit::ArrangeUnit| {
                first.iter().any(|s| u.shapes.contains(s))
            };
            let mut holding = units.iter().filter(|u| holds(u));
            let unit = holding.next()?;
            holding.next().is_none().then(|| unit.shapes.clone())
        });
        let first_picked = first.is_some();
        if let Some(first) = first {
            ids.sort_by_key(|id| !first.contains(id));
        }
        Some(ArrangeSelection {
            ids,
            units: units.len(),
            first_picked,
        })
    }

    /// Each frame: note which shapes were picked first (docs/specs/align-first.md §3). A
    /// selection made anew is first as a whole; shapes added to it come after; when the
    /// first are taken out of it, none is first.
    pub(super) fn track_first_picked(&mut self) {
        let current: BTreeSet<u64> = self.arrange_ids().unwrap_or_default().into_iter().collect();
        let track = &mut self.align_first;
        if current.is_empty() {
            track.first = None;
        } else if track.seen.is_disjoint(&current) {
            track.first = Some(current.clone());
        } else if track.first.as_ref().is_some_and(|f| !f.is_subset(&current)) {
            track.first = None;
        }
        track.seen = current;
    }

    /// Align or distribute the selected shapes (§7), as one undo step.
    pub(super) fn arrange_selected(&mut self, arrange: Arrange) -> bool {
        self.track_first_picked();
        let Some(selection) = self.arrange_selection() else {
            return false;
        };
        let ids = selection.ids;
        let Some(job) = self.job_with_operations() else {
            return false;
        };
        let with = if self.canvas_tools.align_to_stock {
            AlignWith::Stock
        } else if selection.first_picked {
            AlignWith::First
        } else {
            AlignWith::All
        };
        let result = match arrange {
            Arrange::Align(to) => align_shapes(&job, &ids, to, with),
            Arrange::Distribute(horizontal) => distribute_shapes(&job, &ids, horizontal),
        }
        .map(|job| Edited {
            job,
            new_ids: Vec::new(),
            notes: Vec::new(),
            joined: None,
        });
        // A text picked whole stays picked whole: it is still a text (issue #32).
        let text = match &self.selection {
            CanvasSelection::Whole {
                of: of @ Source::Text(_),
                ..
            } => Some(*of),
            _ => None,
        };
        let taken = self.take_edit(result, &ids);
        if taken && let Some(of) = text {
            self.selection = CanvasSelection::whole(of);
        }
        taken
    }

    /// Under Selection, with drawn shapes selected: align them to each other or the
    /// stock, and distribute three or more (§7).
    pub(super) fn arrange_ui(&mut self, ui: &mut egui::Ui) {
        let Some(ArrangeSelection {
            units: count,
            first_picked,
            ..
        }) = self.arrange_selection()
        else {
            return;
        };
        if !self.can_draw() {
            return;
        }
        let mut clicked = None;
        let side = 22.0;
        egui::Grid::new("selection-arrange")
            .num_columns(2)
            .show(ui, |ui| {
                let reference = if self.canvas_tools.align_to_stock {
                    t!(ui, "arrange-stock-hover")
                } else if first_picked {
                    t!(ui, "arrange-first-hover")
                } else {
                    t!(ui, "arrange-all-hover")
                };
                ui.label(t!(ui, "arrange-align")).on_hover_text(reference);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let enabled = count >= 2 || self.canvas_tools.align_to_stock;
                    for (icon, to, hover) in [
                        (Icon::AlignLeft, AlignTo::Left, t!(ui, "arrange-left")),
                        (Icon::AlignCentre, AlignTo::Centre, t!(ui, "arrange-centre")),
                        (Icon::AlignRight, AlignTo::Right, t!(ui, "arrange-right")),
                        (Icon::AlignTop, AlignTo::Top, t!(ui, "arrange-top")),
                        (Icon::AlignMiddle, AlignTo::Middle, t!(ui, "arrange-middle")),
                        (Icon::AlignBottom, AlignTo::Bottom, t!(ui, "arrange-bottom")),
                    ] {
                        if super::header::icon_button(ui, icon, &hover, enabled, false, side)
                            .clicked()
                        {
                            clicked = Some(Arrange::Align(to));
                        }
                    }
                });
                ui.end_row();
                ui.label("");
                ui.checkbox(
                    &mut self.canvas_tools.align_to_stock,
                    t!(ui, "arrange-stock"),
                )
                .on_hover_text(t!(ui, "arrange-stock-hover"));
                ui.end_row();
                ui.label(t!(ui, "arrange-distribute"));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (icon, horizontal, hover) in [
                        (Icon::DistributeAcross, true, t!(ui, "arrange-across")),
                        (Icon::DistributeUp, false, t!(ui, "arrange-up")),
                    ] {
                        if super::header::icon_button(ui, icon, &hover, count >= 3, false, side)
                            .clicked()
                        {
                            clicked = Some(Arrange::Distribute(horizontal));
                        }
                    }
                });
                ui.end_row();
            });
        if let Some(arrange) = clicked {
            self.arrange_selected(arrange);
        }
    }

    /// Key K: with a drawing tool, whether it draws construction geometry next; otherwise the
    /// selected drawn shapes become construction geometry, or ordinary shapes again
    /// (docs/specs/dxf-export.md §B2).
    pub fn toggle_construction(&mut self) {
        if self.sketch().is_some() || self.selected_drawn().is_empty() {
            self.canvas_tools.construction_mode = !self.canvas_tools.construction_mode;
            let text = if self.canvas_tools.construction_mode {
                t!(self, "modify-construction-on")
            } else {
                t!(self, "modify-construction-off")
            };
            self.set_status(text, STATUS_SECONDS);
        } else {
            self.toggle_selected_construction();
        }
    }

    /// The selected drawn shapes as construction geometry (when any isn't yet) or as ordinary
    /// shapes, as one undo step; operations that name them are listed.
    pub fn toggle_selected_construction(&mut self) -> bool {
        let ids = self.selected_drawn();
        let make = !ids
            .iter()
            .all(|&id| self.shape(id).is_some_and(|s| s.construction));
        self.set_selected_construction(&ids, make)
    }

    fn set_selected_construction(&mut self, ids: &[u64], on: bool) -> bool {
        let Some(job) = self.job_with_operations() else {
            return false;
        };
        let result = set_construction(&job, ids, on).map(|(job, notes)| Edited {
            job,
            new_ids: Vec::new(),
            notes,
            joined: None,
        });
        self.take_edit(result, ids)
    }

    /// Under Selection, with drawn shapes selected: whether they are construction geometry.
    pub(super) fn construction_ui(&mut self, ui: &mut egui::Ui) {
        let ids = self.selected_drawn();
        if ids.is_empty() || !self.can_draw() {
            return;
        }
        let mut on = ids
            .iter()
            .all(|&id| self.shape(id).is_some_and(|s| s.construction));
        if ui
            .checkbox(&mut on, t!(ui, "menu-construction"))
            .on_hover_text(t!(ui, "menu-construction-hover"))
            .changed()
        {
            self.set_selected_construction(&ids, on);
        }
    }

    /// Whether contour `picked` is a drawn shape outside the selection.
    fn picks_unselected_drawn(&self, picked: Option<usize>) -> bool {
        let ids = self.selected_ids();
        picked.is_some_and(|p| !ids.contains(&p))
            && picked
                .and_then(|id| self.contours.iter().find(|c| c.id == id))
                .is_some_and(|c| {
                    let shapes = shapes_of(c);
                    !shapes.is_empty()
                        && shapes
                            .iter()
                            .all(|&s| self.shape(s).is_some_and(chipload_job::Shape::is_drawn))
                })
    }

    /// A click while the offset tool is active: on a drawn shape that isn't selected, it
    /// selects it (Ctrl: adds it); anywhere else, with shapes selected, it offsets them to
    /// the cursor.
    pub fn offset_click(&mut self, picked: Option<usize>, at: Point, toggle: bool, free: bool) {
        if self.picks_unselected_drawn(picked) {
            self.click(picked, toggle);
            return;
        }
        if let Some((d, side)) = self.offset_for_cursor(at, free) {
            self.apply_offset(d, side);
        }
    }

    /// The status bar while an editing tool is active.
    pub(super) fn modify_status(&self, at: Option<Point>, free: bool) -> Option<String> {
        let tool = self.modify()?;
        Some(match tool {
            ModifyTool::Offset if self.selected_drawn().is_empty() => {
                t!(self, "modify-offset-pick")
            }
            ModifyTool::Offset => match at.and_then(|p| self.offset_for_cursor(p, free)) {
                Some((d, side)) => t!(
                    self,
                    "modify-offset-status",
                    distance = chipload_pipeline::units::length_text(d, self.prefs.units),
                    side = side_word(self, side)
                ),
                None => t!(self, "modify-offset-pick"),
            },
            ModifyTool::Fillet | ModifyTool::Chamfer if self.canvas_tools.between.is_some() => {
                match &self.canvas_tools.between_why {
                    Some(why) => why.clone(),
                    None => t!(self, "modify-between-second"),
                }
            }
            ModifyTool::Fillet => t!(self, "modify-fillet-status"),
            ModifyTool::Chamfer => t!(self, "modify-chamfer-status"),
            ModifyTool::Trim => t!(self, "modify-trim-status"),
            ModifyTool::Extend => t!(self, "modify-extend-status"),
            ModifyTool::Break => t!(self, "modify-break-status"),
            ModifyTool::Subtract if self.selected_drawn().is_empty() => {
                t!(self, "modify-combine-pick")
            }
            ModifyTool::Subtract => t!(self, "modify-subtract-status"),
            ModifyTool::Mirror if self.selected_drawn().is_empty() => {
                t!(self, "modify-mirror-pick")
            }
            ModifyTool::Mirror if self.canvas_tools.mirror.from.is_none() => {
                t!(self, "modify-mirror-first")
            }
            ModifyTool::Mirror => t!(self, "modify-mirror-second"),
            ModifyTool::Scale if self.canvas_tools.scale.first.is_some() => {
                if self.canvas_tools.scale.second.is_some() {
                    t!(self, "modify-scale-third")
                } else {
                    t!(self, "modify-scale-second")
                }
            }
            ModifyTool::Scale if self.selection == CanvasSelection::Nothing => {
                t!(self, "modify-scale-pick")
            }
            ModifyTool::Scale => t!(self, "modify-scale-first"),
            ModifyTool::Array | ModifyTool::PolarArray | ModifyTool::LinearArray
                if self.selected_drawn().is_empty() =>
            {
                t!(self, "modify-array-pick")
            }
            ModifyTool::Array | ModifyTool::LinearArray => t!(self, "modify-array-status"),
            ModifyTool::PolarArray => t!(self, "modify-polar-status"),
            ModifyTool::Frame if self.framed_shape_ids().is_empty() => {
                t!(self, "modify-frame-size-status")
            }
            ModifyTool::Frame => t!(self, "modify-frame-status"),
            ModifyTool::Union | ModifyTool::Intersect => return None,
        })
    }

    /// The fillet's or chamfer's field, added next, given the keyboard once after the tool
    /// started.
    fn focus_value_field(&mut self, ui: &mut egui::Ui) {
        if std::mem::take(&mut self.canvas_tools.focus_value) {
            crate::units::focus_next(ui);
        }
    }

    /// While the offset tool is active: its corners and how many, on the status bar.
    pub(super) fn offset_fields(&mut self, ui: &mut egui::Ui) {
        match self.modify() {
            Some(ModifyTool::Fillet) => {
                ui.label(t!(ui, "modify-fillet-radius"));
                // 0 makes a rounded corner sharp again (docs/specs/fillet-between-shapes.md
                // decision 8); below 0 a cove (docs/specs/coves-segments-anchors.md §1.3).
                self.focus_value_field(ui);
                ui.add(crate::units::length(&mut self.canvas_tools.fillet_radius))
                    .on_hover_text(t!(ui, "modify-fillet-radius-hover"));
                ui.separator();
                return;
            }
            Some(ModifyTool::Chamfer) => {
                ui.label(t!(ui, "modify-chamfer-distance"));
                self.focus_value_field(ui);
                ui.add(
                    crate::units::length(&mut self.canvas_tools.chamfer_distance)
                        .range(0.001..=f64::MAX),
                );
                ui.separator();
                return;
            }
            Some(ModifyTool::Offset) => {}
            _ => return,
        }
        egui::ComboBox::from_id_salt("offset-corners")
            .selected_text(match self.canvas_tools.offset_corners {
                Corners::Round => t!(ui, "modify-corners-round"),
                Corners::Sharp => t!(ui, "modify-corners-sharp"),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.canvas_tools.offset_corners,
                    Corners::Round,
                    t!(ui, "modify-corners-round"),
                );
                ui.selectable_value(
                    &mut self.canvas_tools.offset_corners,
                    Corners::Sharp,
                    t!(ui, "modify-corners-sharp"),
                );
            })
            .response
            .on_hover_text(t!(ui, "modify-corners-hover"));
        ui.label(t!(ui, "modify-offset-count"));
        ui.add(egui::DragValue::new(&mut self.canvas_tools.offset_count).range(1..=100));
        ui.separator();
    }
}

fn side_word(lang: &impl crate::i18n::Lang, side: OffsetSide) -> String {
    match side {
        OffsetSide::Outside => t!(lang, "modify-side-outside"),
        OffsetSide::Inside => t!(lang, "modify-side-inside"),
        OffsetSide::Left => t!(lang, "modify-side-left"),
        OffsetSide::Right => t!(lang, "modify-side-right"),
    }
}

/// The selection as Align and Distribute take it.
struct ArrangeSelection {
    /// Its shapes, the first picked first.
    ids: Vec<u64>,
    /// How many units they make.
    units: usize,
    /// Whether the first unit is the one picked first: the others line up with it.
    first_picked: bool,
}

/// Which shapes were picked first, for Align (docs/specs/align-first.md).
#[derive(Debug, Default)]
pub(super) struct FirstPicked {
    /// The shapes selected at the last look.
    seen: BTreeSet<u64>,
    /// Those that came into the selection first; None when no shape came first.
    first: Option<BTreeSet<u64>>,
}
