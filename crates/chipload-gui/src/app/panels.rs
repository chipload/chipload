// SPDX-License-Identifier: GPL-3.0-or-later
//! The side panels' contents: the selected shape's editor, the properties panel and the
//! start screen. The Browser is in browser.rs.

use super::forms::{JobRequest, OpFormRequest, StockDepths, ToolChoice};

use super::*;
use chipload_job::find_tool;

impl ChiploadApp {
    /// The selection section's shape part: the editor for a drawn shape, facts for an
    /// imported one.
    pub(super) fn selected_shape_ui(&mut self, ui: &mut egui::Ui) {
        let Some(id) = self.selected_shape() else {
            self.shape_draft = None;
            return;
        };
        let Some(shape) = self.shape(id).cloned() else {
            return;
        };
        if !shape.is_drawn() {
            for line in imported_lines(&shape, ui) {
                ui.label(line);
            }
            return;
        }
        // Start from the stored shape unless the user is fixing values that were refused.
        let keep = self
            .shape_draft
            .as_ref()
            .is_some_and(|d| d.id == id && d.error.is_some());
        if !keep {
            self.shape_draft = Some(ShapeDraft::of(&shape));
        }
        let Some(mut draft) = self.shape_draft.take() else {
            return;
        };
        draft.grab_name |= std::mem::take(&mut self.grab_shape_name);
        // The points picked or last clicked on the canvas, marked in the point list.
        let (marked, last) = self.marked_points();
        ui.data_mut(|d| d.insert_temp(crate::shape_form::marked_points_id(id), (marked, last)));
        let along = self.spline_along(id);
        let action = ui
            .add_enabled_ui(self.can_draw(), |ui| shape_form(ui, &mut draft, &along))
            .inner;
        if action == ShapeAction::Delete {
            self.delete_selected_shape();
            return;
        }
        // Closed, a spline has no ends: its directions went (spline-polyline-join-tangents.md
        // §4).
        if let (
            Geometry::Spline {
                closed: false,
                ends,
                ..
            },
            Geometry::Spline { closed: true, .. },
        ) = (&shape.geometry, &draft.geometry)
            && !ends.is_auto()
        {
            self.set_status(t!(self, "shape-form-directions-dropped"), STATUS_SECONDS);
        }
        if draft.differs_from(&shape) {
            draft.error = self
                .set_selected_shape(&draft.layer.clone(), draft.geometry.clone())
                .err();
        }
        if draft.error.is_none() && draft.name_differs_from(&shape) {
            draft.error = self.name_shape(id, &draft.name.clone()).err();
        }
        self.shape_draft = Some(draft);
    }

    /// For open spline `id`, the direction at its first and last point that continues what
    /// meets it there, or why there is none (shown on the disabled button).
    pub(super) fn spline_along(&self, id: u64) -> [Result<f64, String>; 2] {
        use chipload_pipeline::spline_ends::{End, along};
        let lang = crate::i18n::Lang::lang(self);
        let units = self.prefs.units.into();
        let Some(edit) = self.edit.as_ref() else {
            return [Err(String::new()), Err(String::new())];
        };
        [End::Start, End::End]
            .map(|end| along(&edit.job, id, end).map_err(|e| e.message().render(lang, units)))
    }

    /// Position and Turn for several selected drawn shapes together, about the box round
    /// them (docs/specs/drawn-shapes-box.md §3); one shape has them in its own form.
    pub(super) fn selected_shapes_place_ui(&mut self, ui: &mut egui::Ui) {
        let (ids, imported) = self.deletable_shapes();
        if imported || ids.len() < 2 || !self.can_draw() {
            return;
        }
        let Some(bounds) = self
            .edit
            .as_ref()
            .and_then(|e| chipload_pipeline::shapes::drawn_box(&e.job, &ids))
        else {
            return;
        };
        let edit = crate::app::forms::card(ui, |ui| {
            egui::Grid::new("selection-place")
                .num_columns(2)
                .show(ui, |ui| {
                    crate::shape_form::place_rows(ui, egui::Id::new("selection-place"), bounds)
                })
                .inner
        });
        if let Some(edit) = edit {
            if let Some((middle, fx, fy)) = edit.stretch(bounds) {
                self.stretch_shapes(&ids, middle, fx, fy);
            } else {
                let (from, to, scale, degrees) = edit.transform(bounds);
                self.transform_shapes(&ids, from, to, scale, degrees);
            }
        }
    }

    /// Right: the selected operation's fields, or the project settings.
    pub(super) fn properties_panel(&mut self, ui: &mut egui::Ui) {
        if self.focus.is_library() {
            self.library_properties(ui);
            return;
        }
        if self.edit.is_none() {
            ui.weak(t!(ui, "panels-no-project"));
            return;
        }
        forms::set_form_width(ui);
        self.problems_strip(ui);
        // One thing at a time (the user, 2026-10-28): what is picked on the canvas, or the
        // Browser's item.
        if self.focus == Focus::Selection {
            if self.selected_ids().is_empty() {
                ui.weak(t!(ui, "panels-nothing-selected"));
                // An array tool waits for shapes: its values and Cancel stay at hand.
                self.array_form(ui);
                // A frame with nothing selected is drawn to a size.
                self.frame_form(ui);
            } else {
                self.selection_section(ui);
            }
            return;
        }
        problems::set_form_problems(ui, self.form_problem_map(self.focus));
        let selected = self.selected_ids().len();
        let selection_text = self.selection_lines().join("\n");
        let floor_hint = match self.focus {
            Focus::FloorPass(i) => self.floor_hint(i),
            _ => None,
        };
        let Some(edit) = self.edit.as_mut() else {
            return;
        };
        let focus = self.focus;
        // A text just placed: its text field takes the keyboard, once.
        let grab = std::mem::take(&mut self.focus_text_field);
        let contours = &self.contours;
        let library = self.user.settings_dir.as_ref().map(|_| &self.user.library);
        let mut op_request = OpFormRequest::default();
        let mut request = None;
        // The library's materials, each with its values for the open operation's tool.
        let materials = match (focus, library) {
            (Focus::Op(i), Some(library)) => edit.job.operations.get(i).map(|e| {
                library
                    .materials
                    .materials
                    .iter()
                    .map(|m| {
                        (
                            chipload_pipeline::materials::material_ref(m),
                            chipload_pipeline::materials::tool_values(
                                &edit.job,
                                &library.tools,
                                Some(m),
                                e.tool(),
                            ),
                        )
                    })
                    .collect()
            }),
            _ => None,
        };
        let cutting = match focus {
            Focus::Op(i) => edit
                .job
                .operations
                .get(i)
                .and_then(|e| self_tool_cutting(library, &edit.job.tools, e.tool())),
            _ => None,
        };
        ui.scope(|ui| match focus {
            // Shown above, alone.
            Focus::Selection => {}
            Focus::Job => request = job_form(ui, edit, library),
            Focus::WorkZero => request = forms::work_zero_form(ui, edit),
            Focus::Part(id) => request = forms::part_form(ui, edit, id, library),
            Focus::Instance(part, id) => request = forms::instance_form(ui, edit, part, id),
            Focus::Stock => {
                if std::mem::take(&mut self.focus_thickness) {
                    ui.data_mut(|d| d.insert_temp(egui::Id::new(forms::FOCUS_THICKNESS), true));
                }
                request = forms::stock_form(ui, edit, library);
            }
            Focus::Setup(id) => request = forms::setup_form(ui, edit, id),
            Focus::Tools => request = forms::tools_form(ui, edit, library),
            Focus::Tool(id) => request = forms::tool_form(ui, edit, library, id),
            Focus::Dxf(id) => request = forms::dxf_form(ui, edit, id),
            Focus::Image(id) => request = forms::image_form(ui, edit, id),
            Focus::Model(id) => request = forms::model_form(ui, edit, id),
            Focus::Text(id) => {
                request = forms::text_form(ui, edit, id, grab, &self.text_fonts);
            }
            Focus::RestPass(i, k) => request = forms::rest_pass_form(ui, edit, i, k),
            Focus::FloorPass(i) => {
                request = forms::floor_pass_form(ui, edit, i, floor_hint.as_ref());
            }
            Focus::RoughingPass(i) => request = forms::roughing_pass_form(ui, edit, i),
            Focus::SmoothingPass(i) => request = forms::smoothing_pass_form(ui, edit, i),
            // Drawn by `library_properties` above.
            Focus::LibraryTools
            | Focus::LibraryTool(_)
            | Focus::LibraryMachines
            | Focus::LibraryMachine(_)
            | Focus::LibraryMaterials
            | Focus::LibraryMaterial(_)
            | Focus::LibraryStyles
            | Focus::LibraryStyle(_)
            | Focus::Preferences
            | Focus::Posts
            | Focus::Post(_) => {}
            Focus::Op(i) => {
                let choice = ToolChoice {
                    selected,
                    selection_text: &selection_text,
                    tools: &edit.job.tools,
                    library: library
                        .map(|l| l.tools.tools.iter().map(|t| t.name.clone()).collect()),
                    cutting,
                    materials,
                    style: false,
                };
                let stock = StockDepths {
                    thickness: edit.job.stock().thickness,
                    max_overcut: edit.job.stock().max_overcut,
                };
                let mut side_chosen = edit.side_chosen(i);
                if let Some(op) = edit.job.operations.get_mut(i) {
                    op_request = op_form(ui, i, op, &mut side_chosen, contours, choice, stock);
                }
                if side_chosen {
                    edit.choose_side(i);
                }
            }
        });
        let counted = match focus {
            Focus::Op(i) => Some(chipload_job::OpRef::op(i)),
            Focus::RestPass(i, k) => Some(chipload_job::OpRef::pass(i, k)),
            Focus::FloorPass(i) | Focus::RoughingPass(i) => Some(chipload_job::OpRef::pass(i, 0)),
            Focus::SmoothingPass(i) => Some(chipload_job::OpRef::pass(i, 1)),
            _ => None,
        };
        if let Some(at) = counted {
            let statistics = self.statistics_of(at);
            forms::statistics_section(ui, "op-statistics", &statistics);
        }
        // A part's: its operations' summed (docs/specs/part-statistics.md §3.1).
        if let Focus::Part(id) = focus {
            let statistics = self.part_statistics(id);
            forms::statistics_section(ui, "part-statistics", &statistics);
        }
        // An operation can be kept as a style (docs/specs/styles.md §3.1).
        if let Focus::Op(i) = focus
            && self.user.settings_dir.is_some()
        {
            ui.add_space(6.0);
            if ui
                .button(t!(ui, "styles-save-as"))
                .on_hover_text(t!(ui, "styles-save-as-hover"))
                .clicked()
            {
                self.ask_style_name(i);
            }
        }
        // The map was for this form only (library windows draw the same rows).
        problems::set_form_problems(ui, std::collections::BTreeMap::new());
        if op_request.use_selection {
            self.use_selection();
        }
        if let (Some(name), Focus::Op(i)) = (op_request.tool_from_library, focus) {
            self.tool_from_library(i, &name);
            self.follow_op_material(i);
        }
        if let (true, Focus::Op(i)) = (op_request.tool_changed, focus) {
            self.follow_op_material(i);
        }
        if let Some((model, depth)) = op_request.relief_depth {
            self.set_model_depth(model, depth);
        }
        if let (true, Focus::Op(i)) = (op_request.save_to_material, focus) {
            self.save_op_to_material(i);
        }
        match request {
            Some(JobRequest::Library(request)) => self.library_request(request),
            Some(JobRequest::UseMaterial(uid)) => {
                self.use_material(uid.as_deref());
            }
            Some(JobRequest::OpenOperation(i)) => self.focus = Focus::Op(i),
            Some(JobRequest::ActivateSetup(id)) => self.activate_setup(id),
            Some(JobRequest::RemoveSetup(id)) => self.remove_setup(id),
            Some(JobRequest::SetBoard(id, change)) => self.set_board(id, change),
            // The wizard, for the back's front: the pins' size, depth, tool and zero.
            Some(JobRequest::AddDowels(id)) => {
                let front = self
                    .edit
                    .as_ref()
                    .and_then(|e| e.job.front_of(id))
                    .map(|s| s.id);
                if let Some(front) = front {
                    self.start_two_sided_for(front);
                }
            }
            Some(JobRequest::RemoveDowels(id)) => self.remove_dowels(id),
            Some(JobRequest::PlaceDowels(id)) => self.place_dowels_again(id),
            Some(JobRequest::AddBack(front)) => self.start_two_sided_for(front),
            Some(JobRequest::OpenSetup(id)) => self.focus = Focus::Setup(id),
            Some(JobRequest::FrontStock(front)) => {
                self.activate_setup(front);
                self.focus = Focus::Stock;
            }
            Some(JobRequest::FrontZero(front)) => {
                self.activate_setup(front);
                self.focus = Focus::WorkZero;
            }
            Some(JobRequest::RemoveRestPass(i, k)) => self.remove_rest_pass(i, k),
            Some(JobRequest::RemoveFloorPass(i)) => self.remove_floor_pass(i),
            Some(JobRequest::RemoveRoughingPass(i)) => self.remove_roughing(i),
            Some(JobRequest::AddSmoothingPass(i)) => {
                self.add_smoothing(i);
            }
            Some(JobRequest::RemoveSmoothingPass(i)) => self.remove_smoothing(i),
            Some(JobRequest::CopiesGrid(part, grid, gap)) => self.set_copies_grid(part, grid, gap),
            Some(JobRequest::PartStock(part, stock)) => self.set_part_stock(part, stock),
            Some(JobRequest::MoveToStockBoard(part)) => self.move_to_stock_board(part),
            Some(JobRequest::Activate(part)) => self.activate_part(part),
            Some(JobRequest::Post(name)) => {
                self.choose_project_post(&name);
            }
            Some(JobRequest::Place(dxf, how)) => {
                self.place_dxf(Some(dxf), how);
            }
            Some(JobRequest::ToolRemoved) => self.focus = Focus::Tools,
            Some(JobRequest::ToolRenumbered(id)) => self.focus = Focus::Tool(id),
            Some(JobRequest::UpdateDxf(dxf)) => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(t!(self, "panels-dxf-filter"), DRAWING_FILES)
                    .pick_file()
                {
                    self.update_dxf_from(Some(dxf), &path, None);
                }
            }
            Some(JobRequest::ExplodeDxf(dxf)) => self.ask_explode(Source::Dxf(dxf)),
            Some(JobRequest::RemoveDxf(dxf)) if self.remove_dxf(dxf) => {
                self.focus = Focus::Job;
            }
            Some(JobRequest::TraceSettings(image)) => {
                self.edit_image(image);
            }
            Some(JobRequest::ImagePlace(image, place)) => {
                self.set_image_place(image, &place);
            }
            Some(JobRequest::RemoveImage(image)) if self.remove_image(image) => {
                self.focus = Focus::Job;
            }
            Some(JobRequest::TextChange(id, text)) => {
                self.set_text(id, &text);
            }
            Some(JobRequest::RemoveText(id)) => {
                self.remove_text(id);
            }
            Some(JobRequest::ModelChange(id, model)) => {
                self.set_model(id, &model);
            }
            Some(JobRequest::RemoveModel(id)) => {
                self.remove_model(id);
            }
            Some(JobRequest::NewRelief(id)) => self.new_relief(id),
            Some(JobRequest::TurnCut(id)) => self.open_turn_cut(id),
            Some(JobRequest::RemoveDxf(_) | JobRequest::RemoveImage(_)) | None => {}
        }
    }
}

/// A project tool's cutting values from the library: only when the tool came from the
/// library and still has its values (as `ChiploadApp::tool_cutting`).
fn self_tool_cutting(
    library: Option<&chipload_pipeline::library::Library>,
    tools: &[chipload_job::Tool],
    id: i64,
) -> Option<chipload_job::library::Cutting> {
    let tool = find_tool(tools, id)?;
    chipload_job::library::linked_cutting(&library?.tools, tool, None)
}

impl ChiploadApp {
    /// With no project open, the canvas offers the ways to start one, and recent projects.
    pub(super) fn start_screen(&mut self, ui: &mut egui::Ui) {
        // The canvas's own background, so the window doesn't change colour on opening.
        ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            crate::view::Palette::of(ui.visuals().dark_mode).background,
        );
        ui.add_space((ui.available_height() * 0.18).max(16.0));
        ui.vertical_centered(|ui| {
            start_card(ui.visuals()).show(ui, |ui| {
                ui.set_max_width(START_WIDTH);
                self.start_choices(ui);
                ui.add_space(16.0);
                ui.label(
                    RichText::new(format!("⚠ {}", t!(ui, "panels-danger")))
                        .small()
                        .color(ui.visuals().warn_fg_color),
                );
            });
        });
    }

    /// The ways to start a project, and the recent ones: the start screen's, and *New*'s
    /// with a project open (the user, 2026-11-23). True when one was picked.
    pub(super) fn start_choices(&mut self, ui: &mut egui::Ui) -> bool {
        let mut picked = false;
        ui.label(crate::style::bold(
            ui,
            RichText::new("Chipload").heading().size(28.0),
        ));
        ui.weak(t!(ui, "panels-tagline"));
        ui.add_space(16.0);
        let wide = egui::vec2(START_WIDTH, 32.0);
        if ui
            .add(egui::Button::new(t!(ui, "panels-new-project")).min_size(wide))
            .on_hover_text(t!(ui, "panels-new-project-hover"))
            .clicked()
        {
            picked = true;
            self.ask_new();
        }
        if ui
            .add(egui::Button::new(t!(ui, "panels-new-sign")).min_size(wide))
            .on_hover_text(t!(ui, "panels-new-sign-hover"))
            .clicked()
        {
            picked = true;
            self.new_sign_project();
        }
        if ui
            .add(egui::Button::new(t!(ui, "panels-import-dxf")).min_size(wide))
            .on_hover_text(t!(ui, "panels-import-dxf-hover"))
            .clicked()
        {
            picked = true;
            self.ask_import();
        }
        if ui
            .add(egui::Button::new(t!(ui, "panels-open-project")).min_size(wide))
            .on_hover_text(
                super::shortcuts::binding(super::shortcuts::Action::Open)
                    .map(|b| super::shortcuts::keys_text(&b.keys))
                    .unwrap_or_default(),
            )
            .clicked()
        {
            picked = true;
            self.ask_open();
        }
        let recent: Vec<String> = self
            .prefs
            .recent
            .iter()
            .take(START_RECENT)
            .cloned()
            .collect();
        if !recent.is_empty() {
            ui.add_space(16.0);
            ui.label(crate::style::bold(ui, t!(ui, "panels-recent")));
            for path in &recent {
                let name = file_name(Path::new(path));
                if ui
                    .add(egui::Button::new(name).frame(false))
                    .on_hover_text(path)
                    .clicked()
                {
                    picked = true;
                    self.open_recent(path);
                }
            }
        }
        picked
    }
}

/// The start screen's card, also round *New*'s choices with a project open.
pub(super) fn start_card(visuals: &egui::Visuals) -> egui::Frame {
    egui::Frame::new()
        .fill(visuals.panel_fill)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(8.0)
        .inner_margin(24.0)
}

/// Width of the start screen's card.
pub(super) const START_WIDTH: f32 = 320.0;
/// Recent projects shown on the start screen (all are under File > Open recent).
const START_RECENT: usize = 6;
