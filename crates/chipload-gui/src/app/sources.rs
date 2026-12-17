// SPDX-License-Identifier: GPL-3.0-or-later
//! The Browser's Drawing folder (docs/specs/drawing-sources.md §4, browser-and-layout.md
//! §2): the project's DXFs with their layers, its images and its drawn shapes by kind, each
//! to select, hide, and for DXFs and images to place, update, edit or remove.

use std::collections::BTreeMap;

use chipload_core::chain::ShapeFrom;
use chipload_job::Drawing;

use super::browser_row::Row;
use super::*;
use crate::icons::Icon;

/// One group of the Browser's Drawing folder.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Group {
    /// Its `drawing.hidden` key: `dxf:1`, `image:2`, `drawn:circle`, …
    pub key: String,
    pub title: String,
    pub kind: GroupKind,
    pub shapes: usize,
    /// Its layers with their shape counts (DXFs only; an image has one layer).
    pub layers: Vec<(String, usize)>,
    /// Drawn shapes only: per layer, each shape's id and name, in the drawing's order
    /// (docs/specs/drawn-shapes-box.md §4).
    pub members: Vec<(String, Vec<Member>)>,
    /// A group of drawn shapes and texts only: its texts, each a group of its own, listed
    /// in it and not again under Drawing.
    pub texts: Vec<Group>,
}

/// A drawn shape in a group: its id and name.
pub(super) type Member = (u64, Option<String>);

/// A drawn shape's icon, by its kind.
fn kind_icon(shape: &chipload_job::Shape) -> Icon {
    match shape.geometry {
        chipload_job::Geometry::Circle { .. } => Icon::Circle,
        chipload_job::Geometry::Rectangle { .. } => Icon::Rectangle,
        chipload_job::Geometry::Polyline { .. } => Icon::Polyline,
        chipload_job::Geometry::Polygon { .. } => Icon::Polygon,
        chipload_job::Geometry::Spline { .. } => Icon::Spline,
        chipload_job::Geometry::Ellipse { .. } => Icon::Ellipse,
        chipload_job::Geometry::Path { .. } => Icon::Paths,
    }
}

/// Groups with more shapes than this start closed.
const OPEN_GROUP_MOST: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GroupKind {
    Dxf(u64),
    Image(u64),
    Text(u64),
    /// A 3D model's outline (docs/specs/stl-relief.md §9).
    Model(u64),
    Drawn,
    /// A group of drawn shapes and texts, by id (docs/specs/shape-groups.md §5).
    Shapes(u64),
}

/// A project changed by exploding or joining, with its report, or why not.
type ShapesChange = Result<
    (chipload_job::Job, chipload_pipeline::explode::ShapesReport),
    chipload_pipeline::PipelineError,
>;

/// What a click in the panel asks for, done after drawing it.
enum PanelAction {
    Toggle(String),
    /// Only the layers of this name shown, or (when that is so) every layer
    /// (docs/specs/editing-shortcuts.md §5).
    OnlyLayer(String),
    SelectGroup(String),
    SelectLayer(String, Option<ShapeFrom>),
    /// A drawing file's contour, from its row: alone and shown, or (Ctrl) as Ctrl+click on
    /// the canvas (docs/specs/dxf-shapes-in-browser.md §2.1).
    PickContour(usize, bool),
    Place(u64),
    Update(u64),
    UpdatePath(u64),
    RemoveDxf(u64),
    Explode(Source),
    EditImage(u64),
    RemoveImage(u64),
    OpenModel(u64),
    RemoveModel(u64),
    NewRelief(u64),
    AddModel,
    RemoveText(u64),
    /// A drawn shape's row: select it (or the shapes of a layer), rename, copy, delete it.
    SelectShapes(Vec<u64>),
    RenameShape(u64),
    CopyShape(u64),
    DeleteShape(u64),
    AddDxf,
    AddImage,
    AddText,
    /// A group's row: ungroup it, or delete it with its shapes and texts.
    Ungroup(u64),
    DeleteGroup(u64),
}

impl ChiploadApp {
    /// The panel's groups, in the project's order: DXFs, images, then drawn shapes.
    pub(super) fn drawing_groups(&self) -> Vec<Group> {
        let Some(edit) = &self.edit else {
            return Vec::new();
        };
        let drawing = &edit.job.drawing;
        let mut counts: BTreeMap<String, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
        // A grouped drawn shape is listed under its group, not again under its kind.
        let grouped =
            |shape: &chipload_job::Shape| shape.is_drawn() && drawing.group_of(shape.id).is_some();
        for shape in drawing.shapes.iter().filter(|s| !grouped(s)) {
            let entry = counts.entry(Drawing::group_key(shape)).or_default();
            entry.0 += 1;
            *entry.1.entry(shape.layer.clone()).or_default() += 1;
        }
        let mut groups = Vec::new();
        let mut push = |key: String, title: String, kind: GroupKind| {
            let (shapes, layers) = counts.get(&key).cloned().unwrap_or_default();
            if shapes == 0 && kind == GroupKind::Drawn {
                return;
            }
            let layers = match kind {
                GroupKind::Dxf(_) => layers.into_iter().collect(),
                _ => Vec::new(),
            };
            let mut members: Vec<(String, Vec<Member>)> = Vec::new();
            if kind == GroupKind::Drawn && key.starts_with("drawn:") {
                let mut by_layer: BTreeMap<String, Vec<Member>> = BTreeMap::new();
                for shape in drawing
                    .shapes
                    .iter()
                    .filter(|s| Drawing::group_key(s) == key && !grouped(s))
                {
                    by_layer
                        .entry(shape.layer.clone())
                        .or_default()
                        .push((shape.id, shape.name.clone()));
                }
                members = by_layer.into_iter().collect();
            }
            groups.push(Group {
                key,
                title,
                kind,
                shapes,
                layers,
                members,
                texts: Vec::new(),
            });
        };
        for dxf in &drawing.dxfs {
            push(
                format!("dxf:{}", dxf.id),
                dxf.name.clone(),
                GroupKind::Dxf(dxf.id),
            );
        }
        for image in &drawing.images {
            push(
                format!("image:{}", image.id),
                t!(
                    self,
                    "sources-image-title",
                    file = image.file.as_str(),
                    id = image.id
                ),
                GroupKind::Image(image.id),
            );
        }
        for model in &drawing.models {
            push(
                format!("model:{}", model.id),
                t!(
                    self,
                    "sources-model-title",
                    name = model.name.as_str(),
                    id = model.id
                ),
                GroupKind::Model(model.id),
            );
        }
        for text in &drawing.texts {
            let mut title = t!(
                self,
                "sources-text-title",
                text = chipload_pipeline::texts::text_label(text),
                id = text.id
            );
            // Its font isn't on this computer: its properties say what that means
            // (docs/specs/system-fonts.md §5).
            if self.text_fonts.has(&text.font) == Some(false) {
                title.push_str(" ⚠");
            }
            push(format!("text:{}", text.id), title, GroupKind::Text(text.id));
        }
        for (key, title) in [
            ("drawn:rectangle", t!(self, "sources-rectangles")),
            ("drawn:circle", t!(self, "sources-circles")),
            ("drawn:polyline", t!(self, "sources-polylines")),
            ("drawn:polygon", t!(self, "sources-polygons")),
            ("drawn:spline", t!(self, "sources-splines")),
            ("drawn:ellipse", t!(self, "sources-ellipses")),
            ("paths", t!(self, "sources-other-paths")),
        ] {
            push(key.into(), title, GroupKind::Drawn);
        }
        // The groups of drawn shapes and texts, after the shapes by kind; a grouped text is
        // listed in its group, as its drawn shapes are.
        let mut shape_groups = Vec::new();
        for g in &drawing.groups {
            let shapes: Vec<Member> = drawing
                .shapes
                .iter()
                .filter(|s| g.shapes.contains(&s.id))
                .map(|s| (s.id, s.name.clone()))
                .collect();
            let (texts, rest): (Vec<Group>, Vec<Group>) = groups
                .into_iter()
                .partition(|t| matches!(t.kind, GroupKind::Text(id) if g.texts.contains(&id)));
            groups = rest;
            let letters: usize = texts.iter().map(|t| t.shapes).sum();
            shape_groups.push(Group {
                key: format!("group:{}", g.id),
                title: g.name.clone(),
                kind: GroupKind::Shapes(g.id),
                shapes: shapes.len() + letters,
                layers: Vec::new(),
                members: if shapes.is_empty() {
                    Vec::new()
                } else {
                    vec![(String::new(), shapes)]
                },
                texts,
            });
        }
        groups.extend(shape_groups);
        groups
    }

    /// Whether a group or layer key is hidden.
    pub(super) fn is_hidden_key(&self, key: &str) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|e| e.job.drawing.hidden.iter().any(|h| h == key))
    }

    /// Hide or show a group or layer, as one undo step.
    pub fn toggle_hidden(&mut self, key: &str) {
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        let hidden = &mut edit.job.drawing.hidden;
        if let Some(at) = hidden.iter().position(|h| h == key) {
            hidden.remove(at);
        } else {
            hidden.push(key.to_string());
        }
        self.commit();
        self.refresh_drawing();
    }

    /// Alt+click on a layer's eye (docs/specs/editing-shortcuts.md §5): only the layers
    /// named `layer` shown, in every DXF, picture, text and kind of drawn shape, and the
    /// groups holding them; when that is so already, every layer shown. One undo step.
    pub fn show_only_layer(&mut self, layer: &str) {
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        let (_, hidden) = only_layer(&edit.job.drawing, layer);
        edit.job.drawing.hidden = hidden;
        self.commit();
        self.refresh_drawing();
    }

    /// Whether only the layers named `layer` are shown.
    pub(super) fn only_layer_shown(&self, layer: &str) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|e| only_layer(&e.job.drawing, layer).0)
    }

    /// Select a group: a DXF or image as a whole, drawn shapes by their ids.
    #[cfg(test)]
    pub fn select_group(&mut self, key: &str) {
        self.selection = self.group_selection(key);
    }

    /// Remove DXF `id` and its shapes, as one undo step.
    pub fn remove_dxf(&mut self, id: u64) -> bool {
        self.commit();
        let Some(edit) = &self.edit else {
            return false;
        };
        let job = match edit.to_job() {
            Ok(job) => job,
            Err(problems) => {
                self.error_report(Report::of_problems(
                    &t!(self, "sources-project-incomplete"),
                    &problems,
                ));
                return false;
            }
        };
        match chipload_pipeline::dxfs::remove_dxf(&job, id) {
            Ok((removed, lines)) => {
                // The "side not chosen" marks stay: operations aren't added or removed.
                if let Some(edit) = self.edit.as_mut() {
                    edit.adopt(removed);
                }
                self.commit();
                self.refresh_drawing();
                self.set_report(Report::of_messages(lines));
                true
            }
            Err(err) => {
                self.error_report(Report::failed(
                    t!(self, "sources-remove-dxf-failed"),
                    err.message(),
                ));
                false
            }
        }
    }

    /// Ask how to explode a DXF, picture or text (docs/specs/explode-and-join.md §5,
    /// explode-pictures-and-texts.md §6).
    pub(super) fn ask_explode(&mut self, of: Source) {
        self.dialogs.prompt = Some(Prompt::Explode {
            of,
            join: false,
            gap: chipload_job::explode::DEFAULT_JOIN_GAP_MM,
        });
    }

    /// Ask for the gap to join the selected drawn shapes, or every drawn shape when none
    /// is selected.
    pub(super) fn ask_join(&mut self) {
        let (ids, _) = self.deletable_shapes();
        self.dialogs.prompt = Some(Prompt::Join {
            ids,
            gap: chipload_job::explode::DEFAULT_JOIN_GAP_MM,
        });
    }

    /// Explode DXF `id` into drawn shapes, then join ends closer than `join` mm if given
    /// (docs/specs/explode-and-join.md), as one undo step. The new shapes are selected.
    pub fn explode_dxf(&mut self, id: u64, join: Option<f64>) -> bool {
        let done = self.changed_job(|job| chipload_pipeline::explode::explode_dxf(job, id, join));
        let failed = t!(self, "sources-explode-failed");
        let exploded = self.after_shapes_change(done, failed);
        if exploded && self.focus == Focus::Dxf(id) {
            self.focus = Focus::Job;
        }
        exploded
    }

    /// Explode `of` into drawn shapes (a DXF then joined with gap `join` if given), as one
    /// undo step. The new shapes are selected.
    pub fn explode(&mut self, of: Source, join: Option<f64>) -> bool {
        let done = match of {
            Source::Dxf(id) => return self.explode_dxf(id, join),
            Source::Image(id) => {
                self.changed_job(|job| chipload_pipeline::explode::explode_image(job, id))
            }
            Source::Text(id) => {
                self.changed_job(|job| chipload_pipeline::explode::explode_text(job, id))
            }
            // A model's outline stays tied to its model.
            Source::Group(_) | Source::Model(_) => return false,
        };
        let failed = t!(self, "sources-explode-failed");
        let exploded = self.after_shapes_change(done, failed);
        if exploded && matches!(self.focus, Focus::Image(_) | Focus::Text(_)) {
            self.focus = Focus::Job;
        }
        exploded
    }

    /// Join drawn shapes `ids` (none: every drawn shape) whose ends are closer than `gap` mm,
    /// as one undo step. The joined shapes are selected.
    pub fn join_shapes(&mut self, ids: &[u64], gap: f64) -> bool {
        let done = self.changed_job(|job| chipload_pipeline::explode::join_shapes(job, ids, gap));
        let failed = t!(self, "sources-join-failed");
        self.after_shapes_change(done, failed)
    }

    /// The project as `change` leaves it, or why not; None without a complete project (the
    /// report says why).
    fn changed_job(
        &mut self,
        change: impl FnOnce(&chipload_job::Job) -> ShapesChange,
    ) -> Option<ShapesChange> {
        self.commit();
        let edit = self.edit.as_ref()?;
        match edit.to_job() {
            Ok(job) => Some(change(&job)),
            Err(problems) => {
                self.error_report(Report::of_problems(
                    &t!(self, "sources-project-incomplete"),
                    &problems,
                ));
                None
            }
        }
    }

    /// Take the changed project as one undo step and show its report, or the error under
    /// `failed` (a text id).
    fn after_shapes_change(&mut self, done: Option<ShapesChange>, failed: String) -> bool {
        if self.edit.is_none() {
            return false;
        }
        match done {
            Some(Ok((job, report))) => {
                // The "side not chosen" marks stay: operations aren't added or removed.
                if let Some(edit) = self.edit.as_mut() {
                    edit.adopt(job);
                }
                self.commit();
                self.drawing_changed(&report.shapes);
                self.set_report(Report::of_messages(report.messages));
                true
            }
            Some(Err(err)) => {
                self.error_report(Report::failed(failed, err.message()));
                false
            }
            None => false,
        }
    }

    /// The selection a group's row makes: a DXF or image as a whole (so an operation made
    /// from it follows its updates and retracing), drawn shapes by their ids.
    pub(super) fn group_selection(&self, key: &str) -> CanvasSelection {
        let source = key
            .strip_prefix("dxf:")
            .and_then(|id| id.parse().ok())
            .map(ShapeFrom::Dxf)
            .or_else(|| {
                key.strip_prefix("image:")
                    .and_then(|id| id.parse().ok())
                    .map(ShapeFrom::Image)
            })
            .or_else(|| {
                key.strip_prefix("text:")
                    .and_then(|id| id.parse().ok())
                    .map(ShapeFrom::Text)
            })
            .or_else(|| {
                key.strip_prefix("model:")
                    .and_then(|id| id.parse().ok())
                    .map(ShapeFrom::Model)
            });
        if let Some(source) = source {
            return CanvasSelection::whole(source);
        }
        if let Some(id) = key.strip_prefix("group:").and_then(|id| id.parse().ok()) {
            return CanvasSelection::whole(Source::Group(id));
        }
        let Some(edit) = &self.edit else {
            return CanvasSelection::Nothing;
        };
        let shapes: BTreeSet<u64> = edit
            .job
            .drawing
            .shapes
            .iter()
            .filter(|s| Drawing::group_key(s) == key)
            .map(|s| s.id)
            .collect();
        CanvasSelection::Shapes(shapes)
    }

    /// Select what a row stands for; with Ctrl, add its contours to the selection.
    pub(super) fn select_row(&mut self, selection: CanvasSelection, add: bool) {
        self.enter_edit_mode();
        if !add || self.selection == CanvasSelection::Nothing {
            self.selection = selection;
            return;
        }
        let mut ids = self.selected_ids();
        ids.extend(selection.ids(&self.contours, self.edit.as_ref().map(|e| &e.job.drawing)));
        self.selection = CanvasSelection::of_contours(&ids, &self.contours, &self.twins);
    }

    /// Drawing: each DXF with its layers, each image, and the drawn shapes by kind
    /// (docs/specs/browser-and-layout.md §2), with an eye to hide them.
    pub(super) fn drawing_rows(&mut self, ui: &mut egui::Ui) {
        let groups = self.drawing_groups();
        self.open_to_revealed(ui);
        let mut hovered = None;
        let shapes: usize = groups.iter().map(|g| g.shapes).sum();
        let row = Row::new(
            egui::Id::new("browser-drawing"),
            1,
            t!(ui, "sources-drawing"),
        )
        .icon_tinted(Icon::Drawing, crate::style::Tint::Shapes)
        .trailing(shapes.to_string());
        let (open, folder_row) = super::browser_row::folder(ui, row, true);
        let mut action: Option<PanelAction> = None;
        folder_row
            .response
            .on_hover_text(t!(ui, "sources-drawing-hover"))
            .context_menu(|ui| {
                let adding = self.dxf_count() > 0;
                if ui
                    .add_enabled(adding, egui::Button::new(t!(ui, "sources-add-dxf")))
                    .on_hover_text(t!(ui, "sources-add-dxf-hover"))
                    .on_disabled_hover_text(t!(ui, "sources-add-dxf-disabled-hover"))
                    .clicked()
                {
                    action = Some(PanelAction::AddDxf);
                }
                if ui
                    .button(t!(ui, "sources-import-image"))
                    .on_hover_text(t!(ui, "sources-import-image-hover"))
                    .clicked()
                {
                    action = Some(PanelAction::AddImage);
                }
                if ui
                    .button(t!(ui, "sources-add-model"))
                    .on_hover_text(t!(ui, "sources-add-model-hover"))
                    .clicked()
                {
                    action = Some(PanelAction::AddModel);
                }
                if ui
                    .button(t!(ui, "sources-add-text"))
                    .on_hover_text(t!(ui, "sources-add-text-hover"))
                    .clicked()
                {
                    action = Some(PanelAction::AddText);
                }
            });
        if open {
            if groups.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(4.0 + 3.0 * 14.0);
                    ui.weak(t!(ui, "sources-no-shapes"));
                });
            }
            for group in &groups {
                self.group_rows(ui, group, 2, &mut action, &mut hovered);
            }
        }
        self.hovered_contour = hovered;
        self.reveal_contour = None;
        let add = ui.input(|i| i.modifiers.command);
        match action {
            Some(PanelAction::Toggle(key)) => self.toggle_hidden(&key),
            Some(PanelAction::OnlyLayer(layer)) => self.show_only_layer(&layer),
            Some(PanelAction::SelectGroup(key)) => {
                let selection = self.group_selection(&key);
                self.select_row(selection, add);
                // A DXF or picture shows its properties too
                // (docs/specs/properties-for-tools-and-dxfs.md §3, §3b).
                self.focus = source_focus(&key).unwrap_or(Focus::Selection);
            }
            Some(PanelAction::SelectLayer(layer, from)) => {
                self.select_row(CanvasSelection::Layer(layer, from), add);
                self.focus = Focus::Selection;
            }
            // As Ctrl+click on the canvas: with an operation open, in or out of it (#31).
            Some(PanelAction::PickContour(id, true)) => self.click(Some(id), true),
            Some(PanelAction::PickContour(id, false)) => self.show_contour(id),
            Some(PanelAction::Place(dxf)) => self.focus = Focus::Dxf(dxf),
            Some(PanelAction::Update(dxf)) => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(t!(ui, "sources-dxf-filter"), DRAWING_FILES)
                    .pick_file()
                {
                    self.update_dxf_from(Some(dxf), &path, None);
                }
            }
            Some(PanelAction::UpdatePath(dxf)) => {
                self.dialogs.prompt =
                    Some(Prompt::Path(PathPurpose::UpdateDxf(dxf), String::new()));
            }
            Some(PanelAction::RemoveDxf(dxf)) => {
                self.remove_dxf(dxf);
            }
            Some(PanelAction::Explode(of)) => self.ask_explode(of),
            Some(PanelAction::EditImage(image)) => {
                self.focus = Focus::Image(image);
                self.edit_image(image);
            }
            Some(PanelAction::RemoveImage(image)) => {
                self.remove_image(image);
            }
            Some(PanelAction::OpenModel(model)) => self.focus = Focus::Model(model),
            Some(PanelAction::RemoveModel(model)) => {
                self.remove_model(model);
            }
            Some(PanelAction::NewRelief(model)) => self.new_relief(model),
            Some(PanelAction::AddModel) => self.add_model_dialog(),
            Some(PanelAction::RemoveText(text)) => {
                self.remove_text(text);
            }
            Some(PanelAction::SelectShapes(ids)) => {
                self.select_row(CanvasSelection::Shapes(ids.into_iter().collect()), add);
                // The shapes are what Properties shows, alone (one thing at a time).
                self.focus = Focus::Selection;
            }
            Some(PanelAction::RenameShape(id)) => {
                self.selection = CanvasSelection::Shapes(BTreeSet::from([id]));
                self.focus = Focus::Selection;
                self.grab_shape_name = true;
            }
            Some(PanelAction::CopyShape(id)) => {
                self.selection = CanvasSelection::Shapes(BTreeSet::from([id]));
                if let Some(text) = self.copy_selected_shapes() {
                    ui.ctx().copy_text(text);
                }
            }
            Some(PanelAction::DeleteShape(id)) => {
                self.selection = CanvasSelection::Shapes(BTreeSet::from([id]));
                self.delete_selected_shapes();
            }
            Some(PanelAction::AddDxf) => self.ask_add_dxf(),
            Some(PanelAction::AddImage) => self.import_image_dialog(),
            Some(PanelAction::AddText) => self.start_text(),
            Some(PanelAction::Ungroup(id)) => {
                self.selection = CanvasSelection::whole(Source::Group(id));
                self.ungroup_selected();
            }
            Some(PanelAction::DeleteGroup(id)) => {
                self.selection = CanvasSelection::whole(Source::Group(id));
                self.delete_selected_group();
            }
            None => {}
        }
    }

    /// One group's row at `depth`, and a DXF's layers under it when it is open; a group of
    /// shapes and texts opens to its texts and shapes.
    fn group_rows(
        &self,
        ui: &mut egui::Ui,
        group: &Group,
        depth: usize,
        action: &mut Option<PanelAction>,
        hovered: &mut Option<usize>,
    ) {
        let hidden = self.is_hidden_key(&group.key);
        let icon = match (group.kind, group.key.as_str()) {
            (GroupKind::Dxf(_), _) => Icon::Dxf,
            (GroupKind::Image(_), _) => Icon::Image,
            (GroupKind::Text(_), _) => Icon::Text,
            (GroupKind::Model(_), _) => Icon::Model,
            (GroupKind::Drawn, "drawn:circle") => Icon::Circle,
            (GroupKind::Drawn, "drawn:rectangle") => Icon::Rectangle,
            (GroupKind::Drawn, "drawn:polyline") => Icon::Polyline,
            (GroupKind::Drawn, "drawn:polygon") => Icon::Polygon,
            (GroupKind::Drawn, "drawn:spline") => Icon::Spline,
            (GroupKind::Drawn, _) => Icon::Paths,
            (GroupKind::Shapes(_), _) => Icon::Frame,
        };
        let id = egui::Id::new(("browser-group", &group.key));
        let open_id = id.with("folder-open");
        let has_layers =
            !group.layers.is_empty() || !group.members.is_empty() || !group.texts.is_empty();
        let open_first = group.members.is_empty() || group.shapes <= OPEN_GROUP_MOST;
        let open = has_layers && super::browser_row::folder_open(ui, open_id, open_first);
        let shape_group = matches!(group.kind, GroupKind::Shapes(_));
        let mut row = Row::new(id, depth, &group.title);
        // A group has no eye of its own: its shapes show and hide by their layers.
        if !shape_group {
            row = row.eye(!hidden);
        }
        let mut row = row
            .icon_tinted(icon, crate::style::Tint::Shapes)
            .trailing(group.shapes.to_string())
            .dim(hidden)
            .selected(match (&self.selection, self.group_selection(&group.key)) {
                // Some of it left out: still its row (docs/specs/leave-out-shapes.md §5).
                (CanvasSelection::Whole { of, .. }, CanvasSelection::Whole { of: whole, .. }) => {
                    *of == whole
                }
                (selection, whole) => *selection == whole,
            });
        if has_layers {
            row = row.folder(open);
        }
        let out = row.show(ui);
        if out.toggled {
            super::browser_row::toggle_folder(ui, open_id, open_first);
        }
        if out.eye {
            *action = Some(PanelAction::Toggle(group.key.clone()));
        } else if out.response.double_clicked() {
            match group.kind {
                GroupKind::Dxf(dxf) => *action = Some(PanelAction::Place(dxf)),
                GroupKind::Image(image) => *action = Some(PanelAction::EditImage(image)),
                GroupKind::Model(model) => *action = Some(PanelAction::OpenModel(model)),
                GroupKind::Text(_) | GroupKind::Drawn | GroupKind::Shapes(_) => {}
            }
        } else if out.response.clicked() {
            *action = Some(PanelAction::SelectGroup(group.key.clone()));
        }
        let hover = match group.kind {
            GroupKind::Dxf(_) => t!(ui, "sources-dxf-hover"),
            GroupKind::Image(_) => t!(ui, "sources-image-hover"),
            GroupKind::Text(_) => t!(ui, "sources-text-hover"),
            GroupKind::Model(_) => t!(ui, "sources-model-hover"),
            GroupKind::Drawn => t!(ui, "sources-drawn-hover"),
            GroupKind::Shapes(_) => t!(ui, "groups-row-hover"),
        };
        out.response.on_hover_text(hover).context_menu(|ui| {
            if ui.button(t!(ui, "sources-select")).clicked() {
                *action = Some(PanelAction::SelectGroup(group.key.clone()));
            }
            if let GroupKind::Shapes(id) = group.kind {
                if ui.button(t!(ui, "groups-ungroup")).clicked() {
                    *action = Some(PanelAction::Ungroup(id));
                }
                if ui
                    .button(t!(ui, "groups-delete"))
                    .on_hover_text(t!(ui, "groups-delete-hover"))
                    .clicked()
                {
                    *action = Some(PanelAction::DeleteGroup(id));
                }
                return;
            }
            if ui
                .button(if hidden {
                    t!(ui, "sources-show")
                } else {
                    t!(ui, "sources-hide")
                })
                .clicked()
            {
                *action = Some(PanelAction::Toggle(group.key.clone()));
            }
            match group.kind {
                GroupKind::Dxf(dxf) => {
                    ui.separator();
                    if ui
                        .button(t!(ui, "sources-place"))
                        .on_hover_text(t!(ui, "sources-place-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::Place(dxf));
                    }
                    if ui.button(t!(ui, "sources-update-from-dxf")).clicked() {
                        *action = Some(PanelAction::Update(dxf));
                    }
                    if ui.button(t!(ui, "sources-update-from-path")).clicked() {
                        *action = Some(PanelAction::UpdatePath(dxf));
                    }
                    if ui
                        .button(t!(ui, "sources-explode"))
                        .on_hover_text(t!(ui, "sources-explode-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::Explode(Source::Dxf(dxf)));
                    }
                    ui.separator();
                    if ui
                        .button(t!(ui, "common-remove"))
                        .on_hover_text(t!(ui, "sources-remove-dxf-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::RemoveDxf(dxf));
                    }
                }
                GroupKind::Model(model) => {
                    ui.separator();
                    if ui
                        .button(t!(ui, "sources-model-new-relief"))
                        .on_hover_text(t!(ui, "sources-model-new-relief-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::NewRelief(model));
                    }
                    if ui.button(t!(ui, "sources-model-properties")).clicked() {
                        *action = Some(PanelAction::OpenModel(model));
                    }
                    ui.separator();
                    if ui
                        .button(t!(ui, "common-remove"))
                        .on_hover_text(t!(ui, "sources-remove-model-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::RemoveModel(model));
                    }
                }
                GroupKind::Image(image) => {
                    ui.separator();
                    if ui
                        .button(t!(ui, "sources-trace-settings"))
                        .on_hover_text(t!(ui, "sources-trace-settings-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::EditImage(image));
                    }
                    if ui
                        .button(t!(ui, "sources-explode"))
                        .on_hover_text(t!(ui, "sources-explode-image-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::Explode(Source::Image(image)));
                    }
                    ui.separator();
                    if ui
                        .button(t!(ui, "common-remove"))
                        .on_hover_text(t!(ui, "sources-remove-image-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::RemoveImage(image));
                    }
                }
                GroupKind::Text(text) => {
                    ui.separator();
                    if ui
                        .button(t!(ui, "sources-explode"))
                        .on_hover_text(t!(ui, "sources-explode-text-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::Explode(Source::Text(text)));
                    }
                    ui.separator();
                    if ui
                        .button(t!(ui, "common-remove"))
                        .on_hover_text(t!(ui, "sources-remove-text-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::RemoveText(text));
                    }
                }
                GroupKind::Drawn | GroupKind::Shapes(_) => {}
            }
        });
        if !open {
            return;
        }
        if shape_group {
            for text in &group.texts {
                self.group_rows(ui, text, depth + 1, action, hovered);
            }
            // Its drawn shapes straight under it: a group has no layers of its own.
            for (_, shapes) in &group.members {
                for (id, name) in shapes {
                    let shape = self.shape(*id);
                    let icon = shape.map_or(Icon::Paths, kind_icon);
                    let dim = shape.is_some_and(|s| {
                        self.edit
                            .as_ref()
                            .is_some_and(|e| e.job.drawing.is_hidden(s))
                    });
                    self.shape_row(ui, depth + 1, *id, name.as_deref(), icon, dim, action);
                }
            }
            return;
        }
        if !group.members.is_empty() {
            self.drawn_member_rows(ui, group, icon, hidden, action);
            return;
        }
        let from = match group.kind {
            GroupKind::Dxf(dxf) => Some(ShapeFrom::Dxf(dxf)),
            GroupKind::Image(image) => Some(ShapeFrom::Image(image)),
            GroupKind::Text(text) => Some(ShapeFrom::Text(text)),
            GroupKind::Model(model) => Some(ShapeFrom::Model(model)),
            GroupKind::Drawn | GroupKind::Shapes(_) => None,
        };
        for (layer, count) in &group.layers {
            let key = Drawing::layer_key(&group.key, layer);
            let layer_hidden = self.is_hidden_key(&key);
            let selection = CanvasSelection::Layer(layer.clone(), from);
            // A drawing file's layer opens to its contours, open at first when an import
            // issue is about one of them (docs/specs/dxf-shapes-in-browser.md §2).
            let contours = match group.kind {
                GroupKind::Dxf(dxf) => self.contour_rows.get(&(dxf, layer.clone())),
                _ => None,
            };
            let issues =
                contours.map_or(0, |rows| rows.iter().filter(|r| r.issue.is_some()).count());
            let id = egui::Id::new(("browser-layer", &key));
            let open_id = id.with("folder-open");
            let open =
                contours.is_some() && super::browser_row::folder_open(ui, open_id, issues > 0);
            let trailing = match issues {
                0 => count.to_string(),
                n => format!("⚠ {n}   {count}"),
            };
            let mut row = Row::new(id, depth + 1, layer)
                .eye(!layer_hidden)
                .icon_tinted(Icon::Layer, crate::style::Tint::Shapes)
                .trailing(trailing)
                .dim(hidden || layer_hidden)
                .selected(self.selection == selection);
            if contours.is_some() {
                row = row.folder(open);
            }
            let out = row.show(ui);
            if out.toggled {
                super::browser_row::toggle_folder(ui, open_id, issues > 0);
            }
            if open && let Some(rows) = contours {
                let (click, hover) =
                    self.contour_row_list(ui, rows, depth + 2, hidden || layer_hidden);
                match click {
                    Some(super::contour_rows::ContourClick::Pick(id, ctrl)) => {
                        *action = Some(PanelAction::PickContour(id, ctrl));
                    }
                    Some(super::contour_rows::ContourClick::Layer) => {
                        *action = Some(PanelAction::SelectLayer(layer.clone(), from));
                    }
                    None => {}
                }
                if hover.is_some() {
                    *hovered = hover;
                }
            }
            if out.eye && ui.input(|i| i.modifiers.alt) {
                *action = Some(PanelAction::OnlyLayer(layer.clone()));
            } else if out.eye {
                *action = Some(PanelAction::Toggle(key.clone()));
            } else if out.response.clicked() {
                *action = Some(PanelAction::SelectLayer(layer.clone(), from));
            }
            out.response
                .on_hover_text(t!(ui, "sources-layer-hover"))
                .context_menu(|ui| {
                    if ui.button(t!(ui, "sources-select")).clicked() {
                        *action = Some(PanelAction::SelectLayer(layer.clone(), from));
                    }
                    if ui
                        .button(if layer_hidden {
                            t!(ui, "sources-show")
                        } else {
                            t!(ui, "sources-hide")
                        })
                        .clicked()
                    {
                        *action = Some(PanelAction::Toggle(key.clone()));
                    }
                    let only = if self.only_layer_shown(layer) {
                        t!(ui, "sources-show-all-layers")
                    } else {
                        t!(ui, "sources-show-only-layer")
                    };
                    if ui
                        .button(only)
                        .on_hover_text(t!(ui, "sources-show-only-layer-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::OnlyLayer(layer.clone()));
                    }
                });
        }
    }
}

impl ChiploadApp {
    /// A drawn group's shapes: a row each, under a folder per layer, one layer too
    /// (docs/specs/drawn-shapes-box.md §4).
    fn drawn_member_rows(
        &self,
        ui: &mut egui::Ui,
        group: &Group,
        icon: Icon,
        hidden: bool,
        action: &mut Option<PanelAction>,
    ) {
        for (layer, shapes) in &group.members {
            let key = Drawing::layer_key(&group.key, layer);
            let layer_hidden = self.is_hidden_key(&key);
            let ids: Vec<u64> = shapes.iter().map(|(id, _)| *id).collect();
            let id = egui::Id::new(("browser-drawn-layer", &key));
            let open_id = id.with("folder-open");
            let open_first = shapes.len() <= OPEN_GROUP_MOST;
            let open = super::browser_row::folder_open(ui, open_id, open_first);
            let selected = matches!(&self.selection, CanvasSelection::Shapes(s)
                if s.len() == ids.len() && ids.iter().all(|i| s.contains(i)));
            let out = Row::new(id, 3, layer)
                .eye(!layer_hidden)
                .icon_tinted(Icon::Layer, crate::style::Tint::Shapes)
                .trailing(shapes.len().to_string())
                .dim(hidden || layer_hidden)
                .selected(selected)
                .folder(open)
                .show(ui);
            if out.toggled {
                super::browser_row::toggle_folder(ui, open_id, open_first);
            }
            if out.eye && ui.input(|i| i.modifiers.alt) {
                *action = Some(PanelAction::OnlyLayer(layer.clone()));
            } else if out.eye {
                *action = Some(PanelAction::Toggle(key.clone()));
            } else if out.response.clicked() {
                *action = Some(PanelAction::SelectShapes(ids.clone()));
            }
            out.response
                .on_hover_text(t!(ui, "sources-drawn-layer-hover"))
                .context_menu(|ui| {
                    if ui.button(t!(ui, "sources-select")).clicked() {
                        *action = Some(PanelAction::SelectShapes(ids.clone()));
                    }
                    if ui
                        .button(if layer_hidden {
                            t!(ui, "sources-show")
                        } else {
                            t!(ui, "sources-hide")
                        })
                        .clicked()
                    {
                        *action = Some(PanelAction::Toggle(key.clone()));
                    }
                    let only = if self.only_layer_shown(layer) {
                        t!(ui, "sources-show-all-layers")
                    } else {
                        t!(ui, "sources-show-only-layer")
                    };
                    if ui
                        .button(only)
                        .on_hover_text(t!(ui, "sources-show-only-layer-hover"))
                        .clicked()
                    {
                        *action = Some(PanelAction::OnlyLayer(layer.clone()));
                    }
                });
            if open {
                for (id, name) in shapes {
                    let dim = hidden || layer_hidden;
                    self.shape_row(ui, 4, *id, name.as_deref(), icon, dim, action);
                }
            }
        }
    }

    /// One drawn shape's row: its name (its id beside it), or its id.
    #[allow(clippy::too_many_arguments)]
    fn shape_row(
        &self,
        ui: &mut egui::Ui,
        depth: usize,
        id: u64,
        name: Option<&str>,
        icon: Icon,
        dim: bool,
        action: &mut Option<PanelAction>,
    ) {
        let label = format!("S{id}");
        // A slot is a rectangle with half-circle ends: it shows as one.
        let icon = if self
            .shape(id)
            .is_some_and(|s| chipload_job::edit::is_slot(&s.geometry))
        {
            Icon::Slot
        } else {
            icon
        };
        let mut row = Row::new(
            egui::Id::new(("browser-shape", id)),
            depth,
            name.unwrap_or(&label),
        )
        .icon_tinted(icon, crate::style::Tint::Shapes)
        .dim(dim)
        .selected(matches!(&self.selection, CanvasSelection::Shapes(s) if s.contains(&id)));
        if name.is_some() {
            row = row.trailing(label);
        }
        let out = row.show(ui);
        if out.response.clicked() {
            *action = Some(PanelAction::SelectShapes(vec![id]));
        }
        out.response
            .on_hover_text(t!(ui, "sources-shape-hover"))
            .context_menu(|ui| {
                if ui.button(t!(ui, "sources-select")).clicked() {
                    *action = Some(PanelAction::SelectShapes(vec![id]));
                }
                if ui.button(t!(ui, "sources-rename")).clicked() {
                    *action = Some(PanelAction::RenameShape(id));
                }
                if ui.button(t!(ui, "sources-copy-shape")).clicked() {
                    *action = Some(PanelAction::CopyShape(id));
                }
                ui.separator();
                if ui.button(t!(ui, "sources-delete-shape")).clicked() {
                    *action = Some(PanelAction::DeleteShape(id));
                }
            });
    }
}

/// The properties a group's row shows: a DXF's, a picture's or a text's.
fn source_focus(key: &str) -> Option<Focus> {
    if let Some(id) = key.strip_prefix("dxf:").and_then(|id| id.parse().ok()) {
        return Some(Focus::Dxf(id));
    }
    if let Some(id) = key.strip_prefix("image:").and_then(|id| id.parse().ok()) {
        return Some(Focus::Image(id));
    }
    if let Some(id) = key.strip_prefix("model:").and_then(|id| id.parse().ok()) {
        return Some(Focus::Model(id));
    }
    key.strip_prefix("text:")
        .and_then(|id| id.parse().ok())
        .map(Focus::Text)
}

/// The ids of the contours hidden in `drawing`: those whose every shape is hidden.
pub(super) fn hidden_contours(drawing: &Drawing, contours: &[Contour]) -> BTreeSet<usize> {
    if drawing.hidden.is_empty() {
        return BTreeSet::new();
    }
    let hidden: BTreeSet<u64> = drawing
        .shapes
        .iter()
        .filter(|s| drawing.is_hidden(s))
        .map(|s| s.id)
        .collect();
    contours
        .iter()
        .filter(|c| {
            c.parts
                .iter()
                .all(|p| p.segment.shape.is_some_and(|s| hidden.contains(&s)))
        })
        .map(|c| c.id)
        .collect()
}

/// Whether only the layers named `layer` are shown in `drawing`, and the hidden keys that
/// toggle it: every other layer hidden (and the groups holding `layer` shown), or, when
/// that is so already, every layer shown. Other hidden keys stay as they are.
fn only_layer(drawing: &Drawing, layer: &str) -> (bool, Vec<String>) {
    let pairs: std::collections::BTreeSet<(String, String)> = drawing
        .shapes
        .iter()
        .map(|s| (Drawing::group_key(s), s.layer.clone()))
        .collect();
    let key = |(g, l): &(String, String)| Drawing::layer_key(g, l);
    let others: Vec<String> = pairs.iter().filter(|p| p.1 != layer).map(key).collect();
    let mine: Vec<String> = pairs.iter().filter(|p| p.1 == layer).map(key).collect();
    let parents: Vec<String> = pairs
        .iter()
        .filter(|p| p.1 == layer)
        .map(|p| p.0.clone())
        .collect();
    let hidden = &drawing.hidden;
    let is_hidden = |k: &String| hidden.contains(k);
    let already = !mine.is_empty()
        && others.iter().all(is_hidden)
        && !mine.iter().any(is_hidden)
        && !parents.iter().any(is_hidden);
    let toggled = if already {
        hidden
            .iter()
            .filter(|k| !others.contains(k) && !mine.contains(k))
            .cloned()
            .collect()
    } else {
        let mut out: Vec<String> = hidden
            .iter()
            .filter(|k| !mine.contains(k) && !parents.contains(k))
            .cloned()
            .collect();
        for k in others {
            if !out.contains(&k) {
                out.push(k);
            }
        }
        out
    };
    (already, toggled)
}
