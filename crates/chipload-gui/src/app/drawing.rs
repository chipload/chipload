// SPDX-License-Identifier: GPL-3.0-or-later
//! Drawing and editing shapes (docs/specs/drawing-tools.md).

use super::*;
use crate::draw::{EntryError, parse_entry};
use chipload_core::primitives::distance;
use chipload_core::tolerances::CHAIN_TOL_MM;

/// A value being typed while drawing, in a small entry beside the cursor
/// (docs/specs/drawing-input.md §2).
#[derive(Debug, Clone, PartialEq)]
pub struct Typed {
    pub text: String,
    /// Where the entry shows, on screen.
    pub at: egui::Pos2,
    /// The last Enter was refused: the text shows in red until it changes.
    pub refused: bool,
    /// The entry should take the keyboard (just opened, or refused).
    pub focus: bool,
    /// What the value is for.
    pub target: TypedTarget,
}

/// What a typed value is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypedTarget {
    /// A point for the drawing tool (docs/specs/drawing-input.md §2).
    Point,
    /// A length of the selected shape, its label clicked on the canvas (§6).
    Dimension(chipload_job::edit::Dimension),
    /// The offset tool's distance, to the cursor's side (drawing-editing.md §2).
    Offset,
    /// An exact value for a part of the Compass (docs/specs/compass.md §4).
    Compass(super::compass::CompassPart),
    /// The Scale tool's new length (docs/specs/scale-and-stretch.md §2).
    ScaleLength,
}

impl ChiploadApp {
    // -- drawing (docs/specs/drawing-tools.md)

    /// Whether shapes can be drawn: a project is open.
    pub fn can_draw(&self) -> bool {
        self.edit.is_some()
    }

    pub fn start_drawing(&mut self, tool: Tool) {
        if self.can_draw() {
            self.enter_edit_mode();
            self.enter_drawing_space();
            if self.display.three_d {
                self.view_top(); // drawing works in top view only
            }
            let mut sketch = Sketch::new(tool);
            sketch.sides = self.canvas_tools.polygon_sides;
            sketch.star = self
                .canvas_tools
                .star
                .then_some(self.canvas_tools.star_ratio);
            sketch.corner_radius = self.canvas_tools.polyline_radius;
            self.set_tool(ActiveTool::Draw(sketch));
            self.canvas_tools.last_tool = Some(tool);
            self.canvas_tools.variants.insert(tool.shape(), tool);
            if matches!(tool.shape(), Tool::Circle | Tool::Ellipse) {
                self.canvas_tools.round = tool.shape();
            }
        }
    }

    /// The way the shape's button and key draw it now: the variant last chosen, else the
    /// first (docs/specs/drawing-variants.md §3).
    pub fn variant_in_use(&self, shape: Tool) -> Tool {
        let shape = shape.shape();
        self.canvas_tools
            .variants
            .get(&shape)
            .copied()
            .unwrap_or(shape)
    }

    /// The shape's key or menu item: start its variant in use. Pressed again while that
    /// shape waits for its first click, it moves to the next variant; after the first click
    /// it does nothing, so no click is read anew (docs/specs/drawing-variants.md §4).
    pub fn draw_shape(&mut self, shape: Tool) {
        let shape = shape.shape();
        if shape.variants().len() > 1
            && let Some(sketch) = self.sketch()
            && sketch.tool.shape() == shape
        {
            if sketch.points.is_empty() {
                let next = sketch.tool.next_variant();
                self.start_drawing(next);
            }
            return;
        }
        self.start_drawing(self.variant_in_use(shape));
    }

    pub fn cancel_drawing(&mut self) {
        if self.sketch().is_some() {
            self.end_tool();
        }
    }

    /// Start typing a value while drawing, with its first character; the entry shows at
    /// `at` on screen.
    pub fn start_typing(&mut self, first: &str, at: egui::Pos2) {
        let target = if self.sketch().is_some() {
            TypedTarget::Point
        } else if self.modify() == Some(super::modify::ModifyTool::Offset) {
            TypedTarget::Offset
        } else {
            return;
        };
        self.canvas_tools.typed = Some(Typed {
            text: first.to_string(),
            at,
            refused: false,
            focus: true,
            target,
        });
    }

    /// A length label of the selected shape was clicked: the entry opens there with its
    /// value.
    pub fn start_typing_dimension(
        &mut self,
        dimension: chipload_job::edit::Dimension,
        value: f64,
        at: egui::Pos2,
    ) {
        let text = chipload_pipeline::units::length_number(value, self.prefs.units);
        self.canvas_tools.typed = Some(Typed {
            text,
            at,
            refused: false,
            focus: true,
            target: TypedTarget::Dimension(dimension),
        });
    }

    /// The point the typed value gives, with the cursor at `cursor` (for a plain
    /// distance's direction).
    pub(super) fn typed_target(&self, cursor: Point) -> Result<Point, EntryError> {
        let (Some(typed), Some(sketch)) = (&self.canvas_tools.typed, &self.sketch()) else {
            return Err(EntryError::Unreadable);
        };
        if typed.target != TypedTarget::Point {
            return Err(EntryError::Unreadable);
        }
        let entry = parse_entry(&typed.text, self.prefs.units)?;
        sketch.typed(entry, cursor)
    }

    /// Enter in the entry: the typed point is clicked. A value that can't be used leaves
    /// the entry open, in red, with the reason on the status bar.
    pub fn apply_typed(&mut self, cursor: Point) {
        match self.canvas_tools.typed.as_ref().map(|t| t.target) {
            Some(TypedTarget::Dimension(dimension)) => {
                self.apply_typed_dimension(dimension);
                return;
            }
            Some(TypedTarget::Offset) => {
                self.apply_typed_offset(cursor);
                return;
            }
            Some(TypedTarget::Compass(part)) => {
                self.apply_typed_compass(part);
                return;
            }
            Some(TypedTarget::ScaleLength) => {
                self.apply_typed_scale();
                return;
            }
            _ => {}
        }
        match self.typed_target(cursor) {
            Ok(p) => {
                self.canvas_tools.typed = None;
                // A typed point on a polyline's first point closes it, as a click there does.
                let on_first = self
                    .sketch()
                    .and_then(|s| s.points.first())
                    .is_some_and(|&first| distance(first, p) < CHAIN_TOL_MM);
                self.draw_click(p, on_first);
            }
            Err(why) => {
                if let Some(typed) = self.canvas_tools.typed.as_mut() {
                    typed.refused = true;
                    typed.focus = true;
                }
                self.set_status(why.text(self), STATUS_SECONDS);
            }
        }
    }

    /// While a polyline is being drawn (its first point placed): its next sides arcs or
    /// lines (keys A and L, docs/specs/polyline-tangent-arcs.md §3). Whether it was one.
    pub fn set_polyline_arcs(&mut self, arcs: bool) -> bool {
        match self.sketch_mut() {
            Some(sketch) if sketch.tool == Tool::Polyline && !sketch.points.is_empty() => {
                sketch.arcs = arcs;
                true
            }
            _ => false,
        }
    }

    /// The direction a polyline starting at `p` goes on in: from the end of an open drawn
    /// polyline there (or back from its start), so its first side can be an arc.
    fn heading_from_shape_at(&self, p: Point) -> Option<f64> {
        let job = &self.edit.as_ref()?.job;
        job.drawing
            .shapes
            .iter()
            .filter(|s| s.is_drawn() && !job.drawing.is_hidden(s))
            .find_map(|s| {
                let Geometry::Polyline {
                    closed: false,
                    points,
                    bulges,
                    ..
                } = &s.geometry
                else {
                    return None;
                };
                let n = points.len();
                if n < 2 {
                    return None;
                }
                let at = |i: usize| (points[i][0], points[i][1]);
                let bulge = |i: usize| bulges.get(i).copied().unwrap_or(0.0);
                if distance(at(n - 1), p) < CHAIN_TOL_MM {
                    Some(crate::draw::side_end(at(n - 2), at(n - 1), bulge(n - 2)))
                } else if distance(at(0), p) < CHAIN_TOL_MM {
                    // Back along its first side: the reverse of the way it leaves its start.
                    Some(crate::draw::side_start(at(0), at(1), bulge(0)) + std::f64::consts::PI)
                } else {
                    None
                }
            })
    }

    /// A click while drawing, at `p` (already on the grid). `on_first`: the click hit the
    /// polyline's first point on screen.
    pub fn draw_click(&mut self, p: Point, on_first: bool) {
        let start_heading = match self.sketch() {
            Some(s) if s.tool == Tool::Polyline && s.points.is_empty() => {
                self.heading_from_shape_at(p)
            }
            _ => None,
        };
        let Some(sketch) = self.sketch_mut() else {
            return;
        };
        if sketch.tool == Tool::Polyline && sketch.points.is_empty() {
            sketch.start_heading = start_heading;
        }
        let step = sketch.click(p, on_first);
        self.after_sketch_step(step);
    }

    /// Enter or double-click: finish a polyline open.
    pub fn finish_drawing(&mut self) {
        let Some(sketch) = self.sketch_mut() else {
            return;
        };
        let step = sketch.finish();
        self.after_sketch_step(step);
    }

    pub(super) fn after_sketch_step(&mut self, step: Step) {
        match step {
            Step::Continue => {}
            Step::Ignored(why) => {
                if let Some(why) = why {
                    self.set_status(why.text(self), STATUS_SECONDS);
                }
            }
            Step::Done(geometry) => {
                self.end_tool();
                self.add_drawn(geometry);
            }
        }
    }

    /// Enter on a typed length: the selected shape gets it, as one undo step; a value that
    /// can't be used leaves the entry open, in red, with the reason.
    fn apply_typed_dimension(&mut self, dimension: chipload_job::edit::Dimension) {
        let text = self
            .canvas_tools
            .typed
            .as_ref()
            .map(|t| t.text.clone())
            .unwrap_or_default();
        let shape = self.selected_shape().and_then(|id| self.shape(id)).cloned();
        let result = match (
            chipload_pipeline::units::parse_length(
                &crate::units::decimal_point(&text, crate::i18n::Lang::lang(self).decimal_comma()),
                self.prefs.units,
            ),
            shape,
        ) {
            (Some(value), Some(shape)) => {
                chipload_job::edit::with_dimension(&shape.geometry, dimension, value)
                    .and_then(|g| self.set_selected_shape(&shape.layer, g))
            }
            _ => Err(EntryError::Unreadable.text(self)),
        };
        match result {
            Ok(()) => self.canvas_tools.typed = None,
            Err(why) => {
                if let Some(typed) = self.canvas_tools.typed.as_mut() {
                    typed.refused = true;
                    typed.focus = true;
                }
                self.set_status(why, STATUS_SECONDS);
            }
        }
    }

    /// Add a drawn shape to the project and select it.
    pub fn add_drawn(&mut self, geometry: Geometry) -> Option<u64> {
        let layer = self.default_layer();
        let edit = self.edit.as_mut()?;
        match add_shape(&edit.job, &layer, geometry) {
            Ok((mut job, id)) => {
                if self.canvas_tools.construction_mode
                    && let Some(shape) = job.drawing.shapes.iter_mut().find(|s| s.id == id)
                {
                    shape.construction = true;
                }
                edit.job = job;
                self.drawing_changed(&[id]);
                let kind = kind_text(&*self, self.shape(id).map(|s| &s.geometry));
                self.set_status(
                    t!(self, "drawing-added", kind = kind, id = id, layer = layer),
                    STATUS_SECONDS,
                );
                Some(id)
            }
            Err(err) => {
                self.error_report(Report::failed(
                    t!(self, "drawing-add-failed"),
                    err.message(),
                ));
                None
            }
        }
    }

    /// A new shape's layer: the selection's, if it is all on one layer; else 0.
    pub(super) fn default_layer(&self) -> String {
        if let CanvasSelection::Layer(layer, _) = &self.selection {
            return layer.clone();
        }
        let ids = self.selected_ids();
        let layers: BTreeSet<String> = self
            .contours
            .iter()
            .filter(|c| ids.contains(&c.id))
            .flat_map(Contour::layers)
            .collect();
        match layers.len() {
            1 => layers.into_iter().next().unwrap_or_else(|| "0".into()),
            _ => "0".into(),
        }
    }

    pub fn shape(&self, id: u64) -> Option<&chipload_job::Shape> {
        self.edit
            .as_ref()?
            .job
            .drawing
            .shapes
            .iter()
            .find(|s| s.id == id)
    }

    /// The one shape the canvas selection consists of, if it is exactly one.
    pub fn selected_shape(&self) -> Option<u64> {
        if !matches!(self.selection, CanvasSelection::Shapes(_)) {
            return None;
        }
        let ids = self.selected_ids();
        let mut contours = self.contours.iter().filter(|c| ids.contains(&c.id));
        let (Some(only), None) = (contours.next(), contours.next()) else {
            return None;
        };
        let shapes = shapes_of(only);
        match shapes.len() {
            1 => shapes.into_iter().next(),
            // Several shapes chained into one outline (an open polyline closed by
            // another): the one clicked, so it can still be edited (the user,
            // 2026-11-23). The outline stays selected whole for operations.
            _ => self.clicked_shape.filter(|s| shapes.contains(s)),
        }
    }

    /// The drawn shape of contour `contour` nearest `at` (world mm).
    pub(super) fn shape_at(&self, contour: usize, at: Point) -> Option<u64> {
        let contour = self.contours.iter().find(|c| c.id == contour)?;
        contour
            .parts
            .iter()
            .filter_map(|p| {
                let near = chipload_draw::intersect::nearest_on(&p.segment.prim, at);
                let d = chipload_core::primitives::distance(near, at);
                p.segment.shape.map(|s| (d, s))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, s)| s)
    }

    /// Apply new values to the selected drawn shape. On failure the project is unchanged
    /// and the reason is returned (shown under the form).
    pub fn set_selected_shape(&mut self, layer: &str, geometry: Geometry) -> Result<(), String> {
        let lang = crate::i18n::Lang::lang(self);
        let units = self.prefs.units.into();
        let id = self
            .selected_shape()
            .ok_or_else(|| t!(lang, "drawing-no-shape-selected"))?;
        let edit = self
            .edit
            .as_mut()
            .ok_or_else(|| t!(lang, "drawing-no-project"))?;
        // With the operations, so their points on the shape follow it.
        let job = set_shape(&edit.job, id, layer, geometry)
            .map_err(|e| e.message().render(lang, units))?;
        edit.adopt(job);
        self.drawing_changed(&[id]);
        Ok(())
    }

    /// Name drawn shape `id` (trimmed; empty: no name). On failure the reason is returned.
    pub fn name_shape(&mut self, id: u64, name: &str) -> Result<(), String> {
        let lang = crate::i18n::Lang::lang(self);
        let units = self.prefs.units.into();
        let edit = self
            .edit
            .as_mut()
            .ok_or_else(|| t!(lang, "drawing-no-project"))?;
        let job = chipload_pipeline::shapes::name_shape(&edit.job, id, name)
            .map_err(|e| e.message().render(lang, units))?;
        edit.adopt(job);
        Ok(())
    }

    /// The drawn shapes in the selection (the ones Delete removes), and whether imported
    /// ones are selected too.
    pub fn deletable_shapes(&self) -> (Vec<u64>, bool) {
        let CanvasSelection::Shapes(ids) = &self.selection else {
            return (Vec::new(), false);
        };
        let Some(edit) = self.edit.as_ref() else {
            return (Vec::new(), false);
        };
        let mut drawn = Vec::new();
        let mut imported = false;
        for shape in edit
            .job
            .drawing
            .shapes
            .iter()
            .filter(|s| ids.contains(&s.id))
        {
            if shape.is_drawn() {
                drawn.push(shape.id);
            } else {
                imported = true;
            }
        }
        (drawn, imported)
    }

    /// The Delete key: what Properties shows goes. An operation or a rest pass picked in the
    /// Browser, or a text opened there, as its right-click Delete or Remove does (the user,
    /// 2026-10-31); otherwise the canvas selection. Parts and setups take their operations
    /// with them: right-click only.
    pub fn delete_key(&mut self) {
        match self.focus {
            Focus::Op(_) => self.delete_operation(),
            Focus::RestPass(i, k) => self.remove_rest_pass(i, k),
            // A pass cut before its operation, as *Remove* in its menu (the user, 2026-11-14).
            Focus::FloorPass(i) => self.remove_floor_pass(i),
            Focus::RoughingPass(i) => self.remove_roughing(i),
            Focus::SmoothingPass(i) => self.remove_smoothing(i),
            Focus::Text(id) => {
                self.remove_text(id);
            }
            Focus::Instance(part, id) => self.remove_instance(part, id),
            Focus::Tool(id) => {
                self.delete_project_tool(id);
            }
            // As *Delete* in its menu (the library has no undo; the file keeps a `.bak`).
            Focus::LibraryTool(_) | Focus::LibraryMachine(_) | Focus::LibraryStyle(_) => {
                self.delete_library_focus();
            }
            // Points picked on a polyline or spline go, not the shape
            // (docs/specs/editing-shortcuts.md §3).
            _ if !self.picked_points().is_empty() => {
                let picked = self.picked_points();
                self.delete_points(&picked);
            }
            // A whole group goes with its shapes and texts (docs/specs/shape-groups.md §2).
            _ if self.selected_group().is_some() => {
                self.delete_selected_group();
            }
            _ => self.delete_selected_shapes(),
        }
    }

    /// What Delete takes from a selection of shapes: the drawn ones, the texts whose letters
    /// are among them, and whether other imported shapes are (they stay).
    pub(super) fn deletion(&self) -> (Vec<u64>, BTreeSet<u64>, bool) {
        let CanvasSelection::Shapes(ids) = &self.selection else {
            return (Vec::new(), BTreeSet::new(), false);
        };
        let Some(edit) = self.edit.as_ref() else {
            return (Vec::new(), BTreeSet::new(), false);
        };
        let mut drawn = Vec::new();
        let mut texts = BTreeSet::new();
        let mut imported = false;
        for shape in edit
            .job
            .drawing
            .shapes
            .iter()
            .filter(|s| ids.contains(&s.id))
        {
            if shape.is_drawn() {
                drawn.push(shape.id);
            } else if let Some(text) = shape.text() {
                texts.insert(text);
            } else {
                imported = true;
            }
        }
        (drawn, texts, imported)
    }

    /// Remove texts `ids` and their letters, as one undo step (Delete on selected letters).
    fn remove_texts(&mut self, ids: &BTreeSet<u64>, imported: bool) {
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        let mut job = edit.job.clone();
        for &id in ids {
            match chipload_pipeline::texts::remove_text(&job, id) {
                Ok(out) => job = out,
                Err(err) => {
                    self.error_report(Report::of_error(err.message()));
                    return;
                }
            }
        }
        edit.job = job;
        self.drawing_changed(&[]);
        self.selection = CanvasSelection::Nothing;
        if matches!(self.focus, Focus::Text(id) if ids.contains(&id)) {
            self.focus = Focus::Job;
        }
        self.commit();
        let mut lines: Vec<String> = ids
            .iter()
            .map(|&id| t!(self, "texts-removed", id = id))
            .collect();
        if imported {
            lines.push(t!(self, "drawing-imported-kept"));
        }
        self.set_status(lines.join(" "), STATUS_SECONDS);
    }

    /// Delete the selected drawn shape.
    pub fn delete_selected_shape(&mut self) {
        self.delete_selected_shapes();
    }

    /// Delete what is selected (the Delete key): a text, a picture, a DXF or a 3D model
    /// selected as a
    /// whole goes as its Browser row's Remove does; otherwise the drawn shapes, and every
    /// text a selected letter belongs to (a box round a sign takes its words too), as one
    /// undo step. Operations that used a deleted shape are flagged. Other imported shapes
    /// stay: they change only with their file.
    pub fn delete_selected_shapes(&mut self) {
        // Selected whole, nothing left out (a group is deleted by `delete_key`).
        let whole = match &self.selection {
            CanvasSelection::Whole { of, left_out } if left_out.is_empty() => Some(*of),
            _ => None,
        };
        match whole {
            Some(Source::Text(id)) => {
                self.remove_text(id);
                return;
            }
            Some(Source::Image(id)) => {
                self.remove_image(id);
                return;
            }
            Some(Source::Dxf(id)) => {
                self.remove_dxf(id);
                return;
            }
            Some(Source::Model(id)) => {
                self.remove_model(id);
                return;
            }
            Some(Source::Group(_)) | None => {}
        }
        let (ids, texts, imported) = self.deletion();
        if ids.is_empty() && texts.is_empty() {
            if imported {
                self.error(vec![t!(self, "drawing-imported-not-deletable")]);
            }
            return;
        }
        if ids.is_empty() {
            self.remove_texts(&texts, imported);
            return;
        }
        // Texts along a shape that goes: ask whether they stay, straight, or go too
        // (docs/specs/text-along-shape.md §4).
        let followed: Vec<u64> = self
            .edit
            .as_ref()
            .map(|e| chipload_pipeline::texts::texts_following(&e.job, &ids))
            .unwrap_or_default()
            .into_iter()
            .filter(|t| !texts.contains(t))
            .collect();
        if !followed.is_empty() {
            self.dialogs.prompt = Some(super::Prompt::DeleteFollowed(Box::new(
                super::FollowedDeletion {
                    shapes: ids,
                    texts,
                    imported,
                    followed,
                },
            )));
            return;
        }
        self.delete_drawn(ids, texts, imported, false);
    }

    /// Delete drawn shapes `ids` and texts `texts` as one undo step; the texts that follow
    /// a deleted shape go straight where they are first when `straighten`.
    pub(super) fn delete_drawn(
        &mut self,
        ids: Vec<u64>,
        texts: BTreeSet<u64>,
        imported: bool,
        straighten: bool,
    ) {
        let fonts = self.font_source();
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        let mut job: Job = edit.job.clone();
        if straighten {
            match chipload_pipeline::texts::straighten_texts(&job, &ids, &*fonts) {
                Ok(out) => job = out,
                Err(err) => {
                    self.error_report(Report::of_error(err.message()));
                    return;
                }
            }
        }
        let mut flagged = Vec::new();
        for &id in &ids {
            match delete_shape(&job, id) {
                Ok((out, lines)) => {
                    job = out;
                    flagged.extend(lines);
                }
                Err(err) => {
                    self.error_report(Report::of_error(err.message()));
                    return;
                }
            }
        }
        for &text in &texts {
            match chipload_pipeline::texts::remove_text(&job, text) {
                Ok(out) => job = out,
                Err(err) => {
                    self.error_report(Report::of_error(err.message()));
                    return;
                }
            }
        }
        edit.adopt(job);
        self.error_ops = edit
            .job
            .operations
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                e.select()
                    .shapes
                    .as_ref()
                    .is_some_and(|used| used.iter().any(|u| ids.contains(u)))
            })
            .map(|(i, _)| i)
            .collect();
        self.selection = CanvasSelection::Nothing;
        self.shape_draft = None;
        self.drawing_changed(&[]);
        let names: Vec<String> = ids.iter().map(|id| format!("S{id}")).collect();
        let names = names.join(", ");
        let mut lines = vec![t!(
            self,
            "drawing-deleted-report",
            count = ids.len(),
            shapes = names.as_str()
        )];
        for &text in &texts {
            lines.push(t!(self, "texts-removed", id = text));
        }
        if imported {
            lines.push(t!(self, "drawing-imported-kept"));
        }
        lines.extend(flagged);
        self.set_report(Report::info(lines));
        self.set_status(
            t!(
                self,
                "drawing-deleted-status",
                count = ids.len(),
                shapes = names
            ),
            STATUS_SECONDS,
        );
    }

    /// The drawing changed: recompute contours now, so the canvas follows every edit, and
    /// select `shapes` if given. (The selection is kept as shape ids, so contour numbers
    /// changing doesn't disturb it.)
    pub(super) fn drawing_changed(&mut self, shapes: &[u64]) {
        self.refresh_drawing();
        if !shapes.is_empty() {
            self.selection = CanvasSelection::Shapes(shapes.iter().copied().collect());
            // The new or changed shapes are what Properties shows (one thing at a time).
            self.focus = Focus::Selection;
        }
    }
}

/// A drawn shape's kind in words: "circle", "slot", "ellipse"…; "shape" for anything else.
pub(super) fn kind_text(lang: &impl crate::i18n::Lang, geometry: Option<&Geometry>) -> String {
    match geometry {
        Some(g) if chipload_job::edit::is_slot(g) => t!(lang, "drawing-kind-slot"),
        Some(Geometry::Circle { .. }) => t!(lang, "drawing-kind-circle"),
        Some(Geometry::Rectangle { .. }) => t!(lang, "drawing-kind-rectangle"),
        Some(Geometry::Polyline { .. }) => t!(lang, "drawing-kind-polyline"),
        Some(Geometry::Polygon { inner: Some(_), .. }) => t!(lang, "drawing-kind-star"),
        Some(Geometry::Polygon { .. }) => t!(lang, "drawing-kind-polygon"),
        Some(Geometry::Spline { .. }) => t!(lang, "drawing-kind-spline"),
        Some(Geometry::Ellipse { .. }) => t!(lang, "drawing-kind-ellipse"),
        Some(Geometry::Path { .. }) | None => t!(lang, "drawing-shape"),
    }
}
