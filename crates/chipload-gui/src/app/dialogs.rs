// SPDX-License-Identifier: GPL-3.0-or-later
//! File dialogs, typed-path prompts, the About window and the window title.

use super::*;

/// Where the user guide is published; None until the repository is public
/// (docs/specs/user-guide.md §5).
const USER_GUIDE_URL: Option<&str> = None;

impl ChiploadApp {
    /// Help > User guide (docs/specs/user-guide.md §6): the published guide once there is
    /// one; until then, where to find it.
    pub(super) fn open_user_guide(&mut self, ctx: &egui::Context) {
        match USER_GUIDE_URL {
            Some(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
            None => self.set_report(super::report::Report::info([t!(
                self,
                "dialogs-user-guide"
            )])),
        }
    }

    // -- dialogs

    pub(super) fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(t!(self, "dialogs-filter-projects"), PROJECT_FILES)
            .add_filter(t!(self, "dialogs-filter-import"), IMPORT_FILES)
            .pick_file()
        {
            self.open(&path);
        }
    }

    /// File > Import…: a new project from a drawing file or an STL model.
    pub(super) fn import_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(t!(self, "dialogs-filter-import"), IMPORT_FILES)
            .pick_file()
        {
            self.import_any(&path);
        }
    }

    /// A new project from `path`: an STL model goes into an empty project, anything else is
    /// imported as a drawing.
    pub(super) fn import_any(&mut self, path: &Path) -> bool {
        if super::dropping::dropped_kind(path) == Some(super::dropping::Dropped::Model) {
            self.new_project();
            return self.add_model_from(path);
        }
        self.ask_import_file(path, None, None)
    }

    pub(super) fn ask_new(&mut self) {
        if self.guard(Pending::New) {
            self.ask_new_project();
        }
    }

    /// *New* (File menu, the ribbon, Ctrl+N): with a project open, the start screen's
    /// choices in a dialog, which can be cancelled back to the project (the user,
    /// 2026-11-23); without one, the start screen shows them already: a new project.
    pub(super) fn ask_new_choice(&mut self) {
        if self.edit.is_some() {
            self.dialogs.prompt = Some(Prompt::Start);
        } else {
            self.ask_new();
        }
    }

    /// The start screen's choices over the open project; each choice asks about unsaved
    /// changes as it does from the start screen.
    fn start_prompt(&mut self, ctx: &egui::Context) {
        let mut picked = false;
        let mut cancel = false;
        // The start screen's card, as it looks there (the user, 2026-11-23).
        let card = super::panels::start_card(&ctx.global_style().visuals);
        let modal = egui::Modal::new(egui::Id::new("new-start"))
            .frame(card)
            .show(ctx, |ui| {
                ui.set_max_width(super::panels::START_WIDTH);
                picked = self.start_choices(ui);
                ui.add_space(16.0);
                let wide = egui::vec2(super::panels::START_WIDTH, 32.0);
                cancel = ui
                    .add(egui::Button::new(t!(ui, "common-cancel")).min_size(wide))
                    .clicked();
            });
        if picked {
            // The choice has set what comes next (its dialog, or none).
            if matches!(self.dialogs.prompt, Some(Prompt::Start)) {
                self.dialogs.prompt = None;
            }
        } else if cancel || modal.should_close() {
            self.dialogs.prompt = None;
        } else {
            self.dialogs.prompt = Some(Prompt::Start);
        }
    }

    pub(super) fn ask_open(&mut self) {
        if self.guard(Pending::OpenDialog) {
            self.open_dialog();
        }
    }

    pub(super) fn ask_import(&mut self) {
        if self.guard(Pending::ImportDialog) {
            self.import_dialog();
        }
    }

    pub(super) fn ask_update(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(t!(self, "dialogs-filter-dxf"), DRAWING_FILES)
            .pick_file()
        {
            self.update_from(&path, None);
        }
    }

    /// File > Add DXF to project… (docs/specs/drawing-sources.md §2).
    pub(super) fn ask_add_dxf(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(t!(self, "dialogs-filter-dxf"), DRAWING_FILES)
            .pick_file()
        {
            self.add_dxf_from(&path, None);
        }
    }

    /// Save the project, asking where when it has no file yet (or `save_as`). True when it
    /// was saved: not when the dialog was cancelled or saving failed.
    pub(super) fn ask_save(&mut self, save_as: bool) -> bool {
        if self.edit.is_none() {
            return false;
        }
        let current = self
            .file
            .path
            .clone()
            .filter(|p| p.extension().is_some_and(|e| e == PROJECT_EXTENSION));
        if !save_as && let Some(path) = current {
            return self.save_project(&path);
        }
        let suggested = self.default_project_path();
        let filter = t!(self, "dialogs-filter-projects");
        match save_dialog(&suggested, &filter, PROJECT_EXTENSION) {
            Some(path) => self.save_project(&path),
            None => false,
        }
    }

    pub(super) fn ask_export(&mut self) {
        if self.toolpath.result.is_none() {
            self.error(vec![t!(self, "app-generate-before-export")]);
            return;
        }
        let asks = std::mem::take(&mut self.toolpath.export_asks);
        if !asks && let Some(path) = self.remembered_export() {
            self.export_gcode(&path);
            return;
        }
        let suggested = self
            .remembered_export()
            .unwrap_or_else(|| self.default_export_path());
        if let Some(path) = save_dialog(&suggested, "G-code", "nc") {
            self.export_and_remember(&path);
        }
    }

    /// Export to `path` and, when written, remember it as the project's export file, so
    /// the next Ctrl+E writes there without asking (docs/specs/fewer-clicks.md §5). An
    /// untitled project remembers nothing.
    pub fn export_and_remember(&mut self, path: &Path) -> bool {
        if !self.export_gcode(path) {
            return false;
        }
        if let Some(project) = self.file.path.as_ref().map(|p| p.display().to_string()) {
            let gcode = path.display().to_string();
            self.prefs.exports.insert(project.clone(), gcode.clone());
            self.change_settings(|settings| settings.set_export(&project, &gcode));
        }
        true
    }

    /// The file the saved project was last exported to, while its folder is there.
    pub(super) fn remembered_export(&self) -> Option<PathBuf> {
        let project = self.file.path.as_ref()?.display().to_string();
        let path = PathBuf::from(self.prefs.exports.get(&project)?);
        let folder = path.parent()?;
        (folder.as_os_str().is_empty() || folder.is_dir()).then_some(path)
    }

    /// A part's right-click menu: *Export G-code of this part…* (docs/specs/part-export.md).
    pub(super) fn ask_export_part(&mut self, id: u64) {
        let Some(name) = self
            .edit
            .as_ref()
            .and_then(|e| e.job.part(id))
            .map(|p| p.name.clone())
        else {
            return;
        };
        let suggested = self.default_part_export_path(id, &name);
        if let Some(path) = save_dialog(&suggested, "G-code", "nc") {
            self.export_part(id, &path);
        }
    }

    /// A setup's right-click menu: *Export G-code of this setup…* (docs/specs/setups.md
    /// §7).
    pub(super) fn ask_export_setup(&mut self, id: u64) {
        if self.edit.as_ref().and_then(|e| e.job.setup(id)).is_none() {
            return;
        }
        let suggested = self.default_export_path();
        if let Some(path) = save_dialog(&suggested, "G-code", "nc") {
            self.export_setup(id, &path);
        }
    }

    pub(super) fn copy_selector(&mut self, ctx: &egui::Context) {
        if let Some(text) = self.selector_json() {
            ctx.copy_text(text);
            self.set_status(t!(self, "dialogs-selector-copied"), STATUS_SECONDS);
        }
    }

    pub(super) fn about(&mut self, ctx: &egui::Context) {
        let mut open = self.dialogs.about_open;
        egui::Window::new(t!(ctx, "dialogs-about-title"))
            .id(egui::Id::new("about-chipload"))
            .open(&mut open)
            .default_size([640.0, 520.0])
            .show(ctx, |ui| {
                ui.label(chipload_pipeline::notices::short_notice());
                if cfg!(target_os = "linux") {
                    ui.label(t!(ui, "dialogs-about-appimage"));
                }
                ui.separator();
                egui::CollapsingHeader::new("GNU General Public License v3.0").show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("license-text")
                        .max_height(300.0)
                        .show(ui, |ui| {
                            ui.monospace(chipload_pipeline::notices::LICENSE);
                        });
                });
                egui::CollapsingHeader::new(t!(ui, "dialogs-third-party"))
                    .id_salt("third-party-licences")
                    .default_open(true)
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .id_salt("third-party-text")
                            .max_height(300.0)
                            .show(ui, |ui| {
                                ui.monospace(chipload_pipeline::notices::THIRD_PARTY);
                            });
                    });
            });
        self.dialogs.about_open = open;
    }

    pub(super) fn prompts(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.dialogs.prompt.clone() else {
            return;
        };
        match prompt {
            Prompt::Units(path, purpose) => {
                egui::Window::new(t!(ctx, "dialogs-units-title"))
                    .id(egui::Id::new("drawing-units"))
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(t!(ui, "dialogs-units-unknown", file = file_name(&path)));
                        ui.label(t!(ui, "dialogs-units-question"));
                        ui.horizontal(|ui| {
                            let inch = t!(ui, "dialogs-inch");
                            for (label, units) in [("mm", Units::Mm), (inch.as_str(), Units::Inch)]
                            {
                                if ui.button(label).clicked() {
                                    match purpose {
                                        UnitsFor::NewProject => {
                                            self.ask_import_file(&path, Some(units), None);
                                        }
                                        UnitsFor::Update(id) => {
                                            self.update_dxf_from(id, &path, Some(units));
                                        }
                                        UnitsFor::Add => {
                                            self.add_dxf_from(&path, Some(units));
                                        }
                                    }
                                }
                            }
                            if ui.button(t!(ui, "common-cancel")).clicked() {
                                self.dialogs.prompt = None;
                                self.error(vec![t!(ui, "dialogs-units-cancelled")]);
                            }
                        });
                    });
            }
            Prompt::ExportDxf => self.export_dxf_prompt(ctx),
            Prompt::Inlay(settings) => self.inlay_prompt(ctx, settings),
            Prompt::Sign(settings) => self.sign_prompt(ctx, settings),
            Prompt::TwoSided(settings) => self.two_sided_prompt(ctx, settings),
            Prompt::TurnCut(state) => self.turn_cut_prompt(ctx, state),
            Prompt::Relief(wizard) => self.relief_prompt(ctx, wizard),
            Prompt::NewProject(dialog) => self.new_project_prompt(ctx, *dialog),
            Prompt::Start => self.start_prompt(ctx),
            Prompt::PxPerInch(path, purpose, mut typed) => {
                let mut chosen = None;
                egui::Window::new(t!(ctx, "dialogs-px-title"))
                    .id(egui::Id::new("drawing-px-per-inch"))
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(t!(ui, "dialogs-px-unknown", file = file_name(&path)));
                        ui.label(t!(ui, "dialogs-px-question"));
                        ui.horizontal(|ui| {
                            if ui.button(t!(ui, "dialogs-px-96")).clicked() {
                                chosen = Some(96.0);
                            }
                            if ui.button(t!(ui, "dialogs-px-72")).clicked() {
                                chosen = Some(72.0);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(t!(ui, "dialogs-px-other"));
                            ui.add(egui::TextEdit::singleline(&mut typed).desired_width(60.0));
                            let value = typed
                                .trim()
                                .replace(',', ".")
                                .parse::<f64>()
                                .ok()
                                .filter(|v| v.is_finite() && *v > 0.0);
                            if ui
                                .add_enabled(
                                    value.is_some(),
                                    egui::Button::new(t!(ui, "dialogs-px-use")),
                                )
                                .clicked()
                            {
                                chosen = value;
                            }
                        });
                        if ui.button(t!(ui, "common-cancel")).clicked() {
                            self.dialogs.prompt = None;
                            self.error(vec![t!(ui, "dialogs-px-cancelled")]);
                        }
                    });
                match chosen {
                    Some(px) => match purpose {
                        UnitsFor::NewProject => {
                            self.ask_import_file(&path, None, Some(px));
                        }
                        UnitsFor::Update(id) => {
                            self.update_file_from(id, &path, None, Some(px));
                        }
                        UnitsFor::Add => {
                            self.add_file_from(&path, None, Some(px));
                        }
                    },
                    None => {
                        if let Some(Prompt::PxPerInch(_, _, text)) = self.dialogs.prompt.as_mut() {
                            *text = typed;
                        }
                    }
                }
            }
            Prompt::Discard(action) => {
                // In the middle of the window, over a dimmed app, so it can't be missed.
                let mut answer: Option<Unsaved> = None;
                let modal = egui::Modal::new(egui::Id::new("unsaved-changes")).show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.label(crate::style::bold(
                        ui,
                        egui::RichText::new(t!(ui, "dialogs-unsaved-title")).heading(),
                    ));
                    ui.add_space(4.0);
                    ui.label(t!(ui, "dialogs-unsaved-body"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let accent = ui.visuals().selection.bg_fill;
                        let on_accent = ui.visuals().selection.stroke.color;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(t!(ui, "common-save")).color(on_accent),
                                )
                                .fill(accent),
                            )
                            .on_hover_text(t!(ui, "dialogs-save-hover"))
                            .clicked()
                        {
                            answer = Some(Unsaved::Save);
                        }
                        if ui
                            .button(t!(ui, "dialogs-dont-save"))
                            .on_hover_text(t!(ui, "dialogs-dont-save-hover"))
                            .clicked()
                        {
                            answer = Some(Unsaved::Discard);
                        }
                        if ui.button(t!(ui, "common-cancel")).clicked() {
                            answer = Some(Unsaved::Cancel);
                        }
                    });
                });
                if modal.should_close() && answer.is_none() {
                    answer = Some(Unsaved::Cancel);
                }
                match answer {
                    Some(Unsaved::Save) => {
                        self.dialogs.prompt = None;
                        // Cancelled or failed: stay, with the changes (an error says why).
                        if self.ask_save(false) {
                            self.run_pending(action, ctx);
                        }
                    }
                    Some(Unsaved::Discard) => {
                        self.dialogs.prompt = None;
                        self.file.saved.clone_from(&self.edit); // nothing left to protect
                        self.run_pending(action, ctx);
                    }
                    Some(Unsaved::Cancel) => self.dialogs.prompt = None,
                    None => {}
                }
            }
            Prompt::ChangedOnDisk => self.changed_on_disk_prompt(ctx),
            Prompt::Path(purpose, text) => self.path_prompt(ctx, purpose, text),
            Prompt::LibraryName(kind, text) => self.library_name_prompt(ctx, kind, text),
            Prompt::StyleName(i, text) => self.style_name_prompt(ctx, i, text),
            Prompt::Explode { of, join, gap } => self.explode_prompt(ctx, of, join, gap),
            Prompt::Join { ids, gap } => self.join_prompt(ctx, ids, gap),
            Prompt::DeleteFollowed(deletion) => self.delete_followed_prompt(ctx, deletion),
        }
    }

    /// Deleting shapes that texts follow (docs/specs/text-along-shape.md §4): the texts
    /// stay, on a straight line where they are, or go too.
    fn delete_followed_prompt(
        &mut self,
        ctx: &egui::Context,
        deletion: Box<super::FollowedDeletion>,
    ) {
        let names: Vec<String> = self
            .edit
            .as_ref()
            .map(|e| {
                deletion
                    .followed
                    .iter()
                    .filter_map(|id| e.job.drawing.texts.iter().find(|t| t.id == *id))
                    .map(chipload_pipeline::texts::text_label)
                    .collect()
            })
            .unwrap_or_default();
        let names = names.join(", ");
        // Some(true): straight; Some(false): delete them; None: no answer yet.
        let mut answer: Option<Option<bool>> = None;
        let modal = egui::Modal::new(egui::Id::new("delete-followed")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(crate::style::bold(
                ui,
                egui::RichText::new(t!(
                    ui,
                    "dialogs-followed-title",
                    count = deletion.followed.len()
                ))
                .heading(),
            ));
            ui.add_space(4.0);
            ui.label(t!(
                ui,
                "dialogs-followed-body",
                count = deletion.followed.len(),
                texts = names.as_str()
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if accent_button(ui, &t!(ui, "dialogs-followed-straighten"))
                    .on_hover_text(t!(ui, "dialogs-followed-straighten-hover"))
                    .clicked()
                {
                    answer = Some(Some(true));
                }
                if ui
                    .button(t!(ui, "dialogs-followed-delete"))
                    .on_hover_text(t!(ui, "dialogs-followed-delete-hover"))
                    .clicked()
                {
                    answer = Some(Some(false));
                }
                if ui.button(t!(ui, "common-cancel")).clicked() {
                    answer = Some(None);
                }
            });
        });
        if modal.should_close() && answer.is_none() {
            answer = Some(None);
        }
        let Some(choice) = answer else {
            self.dialogs.prompt = Some(Prompt::DeleteFollowed(deletion));
            return;
        };
        self.dialogs.prompt = None;
        let super::FollowedDeletion {
            shapes,
            mut texts,
            imported,
            followed,
        } = *deletion;
        match choice {
            Some(true) => self.delete_drawn(shapes, texts, imported, true),
            Some(false) => {
                texts.extend(followed);
                self.delete_drawn(shapes, texts, imported, false);
            }
            None => {}
        }
    }

    /// Explode a DXF, picture or text into drawn shapes (docs/specs/explode-and-join.md §5,
    /// explode-pictures-and-texts.md §6): what it does, and for a DXF whether to join close
    /// ends too.
    fn explode_prompt(&mut self, ctx: &egui::Context, of: Source, mut join: bool, mut gap: f64) {
        let name = self
            .edit
            .as_ref()
            .and_then(|e| {
                let drawing = &e.job.drawing;
                match of {
                    Source::Dxf(id) => drawing
                        .dxfs
                        .iter()
                        .find(|d| d.id == id)
                        .map(|d| d.name.clone()),
                    Source::Image(id) => drawing
                        .images
                        .iter()
                        .find(|i| i.id == id)
                        .map(|i| i.file.clone()),
                    Source::Text(id) => drawing
                        .texts
                        .iter()
                        .find(|t| t.id == id)
                        .map(chipload_pipeline::texts::text_label),
                    Source::Model(id) => drawing
                        .models
                        .iter()
                        .find(|m| m.id == id)
                        .map(|m| m.name.clone()),
                    Source::Group(_) => None,
                }
            })
            .unwrap_or_default();
        let mut answer: Option<bool> = None;
        let modal = egui::Modal::new(egui::Id::new("explode-dxf")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(crate::style::bold(
                ui,
                egui::RichText::new(t!(ui, "dialogs-explode-title", name = name.as_str()))
                    .heading(),
            ));
            ui.add_space(4.0);
            ui.label(match of {
                Source::Image(_) => t!(ui, "dialogs-explode-image-body"),
                Source::Text(_) => t!(ui, "dialogs-explode-text-body"),
                Source::Dxf(_) | Source::Group(_) | Source::Model(_) => {
                    t!(ui, "dialogs-explode-body")
                }
            });
            ui.add_space(8.0);
            // Traced outlines and letters are closed already (spec decision 4).
            if let Source::Dxf(_) = of {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut join, t!(ui, "dialogs-explode-join"));
                    ui.add_enabled(join, gap_field(&mut gap));
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if accent_button(ui, &t!(ui, "dialogs-explode")).clicked() {
                    answer = Some(true);
                }
                if ui.button(t!(ui, "common-cancel")).clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                self.dialogs.prompt = None;
                self.explode(of, join.then_some(gap));
            }
            Some(false) => self.dialogs.prompt = None,
            None => self.dialogs.prompt = Some(Prompt::Explode { of, join, gap }),
        }
    }

    /// Join close ends of drawn shapes (§5): the gap, then *Join*.
    fn join_prompt(&mut self, ctx: &egui::Context, ids: Vec<u64>, mut gap: f64) {
        let mut answer: Option<bool> = None;
        let modal = egui::Modal::new(egui::Id::new("join-ends")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(crate::style::bold(
                ui,
                egui::RichText::new(t!(ui, "dialogs-join-title")).heading(),
            ));
            ui.add_space(4.0);
            ui.label(if ids.is_empty() {
                t!(ui, "dialogs-join-body-all")
            } else {
                t!(ui, "dialogs-join-body", count = ids.len())
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(t!(ui, "dialogs-join-gap"));
                ui.add(gap_field(&mut gap));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if accent_button(ui, &t!(ui, "dialogs-join")).clicked() {
                    answer = Some(true);
                }
                if ui.button(t!(ui, "common-cancel")).clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                self.dialogs.prompt = None;
                self.join_shapes(&ids, gap);
            }
            Some(false) => self.dialogs.prompt = None,
            None => self.dialogs.prompt = Some(Prompt::Join { ids, gap }),
        }
    }

    /// The project's file changed while there are unsaved changes
    /// (docs/specs/reload-changed-file.md §4): in the middle, as for unsaved changes.
    fn changed_on_disk_prompt(&mut self, ctx: &egui::Context) {
        let name = self.file.path.as_deref().map(file_name).unwrap_or_default();
        let mut load: Option<bool> = None;
        let modal = egui::Modal::new(egui::Id::new("changed-on-disk")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(crate::style::bold(
                ui,
                egui::RichText::new(t!(ui, "dialogs-changed-title", file = name.as_str()))
                    .heading(),
            ));
            ui.add_space(4.0);
            ui.label(t!(ui, "dialogs-changed-body"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let accent = ui.visuals().selection.bg_fill;
                let on_accent = ui.visuals().selection.stroke.color;
                let load_it = RichText::new(t!(ui, "dialogs-load-it")).color(on_accent);
                if ui
                    .add(egui::Button::new(load_it).fill(accent))
                    .on_hover_text(t!(ui, "dialogs-load-it-hover"))
                    .clicked()
                {
                    load = Some(true);
                }
                if ui
                    .button(t!(ui, "dialogs-keep-mine"))
                    .on_hover_text(t!(ui, "dialogs-keep-mine-hover"))
                    .clicked()
                {
                    load = Some(false);
                }
            });
        });
        if modal.should_close() && load.is_none() {
            load = Some(false);
        }
        match load {
            Some(true) => self.load_from_disk(),
            Some(false) => self.keep_mine(),
            None => {}
        }
    }

    pub(super) fn path_prompt(
        &mut self,
        ctx: &egui::Context,
        purpose: PathPurpose,
        mut text: String,
    ) {
        let (title, label) = match purpose {
            PathPurpose::Open => (
                t!(ctx, "dialogs-path-open-title"),
                t!(ctx, "dialogs-path-open"),
            ),
            PathPurpose::Save => (
                t!(ctx, "dialogs-path-save-title"),
                t!(ctx, "dialogs-path-save"),
            ),
            PathPurpose::Export => (
                t!(ctx, "dialogs-path-export-title"),
                t!(ctx, "dialogs-path-export"),
            ),
            PathPurpose::ExportDxf => (
                t!(ctx, "dialogs-export-dxf-title"),
                t!(ctx, "dialogs-path-export-dxf"),
            ),
            PathPurpose::Update => (
                t!(ctx, "dialogs-path-update-title"),
                t!(ctx, "dialogs-path-update"),
            ),
            PathPurpose::Image => (
                t!(ctx, "dialogs-path-image-title"),
                t!(ctx, "dialogs-path-image"),
            ),
            PathPurpose::AddDxf => (
                t!(ctx, "dialogs-path-add-dxf-title"),
                t!(ctx, "dialogs-path-add-dxf"),
            ),
            PathPurpose::Model => (
                t!(ctx, "dialogs-path-model-title"),
                t!(ctx, "dialogs-path-model"),
            ),
            PathPurpose::UpdateDxf(_) => (
                t!(ctx, "dialogs-path-update-dxf-title"),
                t!(ctx, "dialogs-path-update-dxf"),
            ),
        };
        let mut done = false;
        let mut chosen: Option<PathBuf> = None;
        egui::Window::new(title).collapsible(false).show(ctx, |ui| {
            ui.label(label);
            ui.add(TextEdit::singleline(&mut text).desired_width(460.0));
            ui.horizontal(|ui| {
                if ui.button(t!(ui, "common-ok")).clicked() {
                    chosen = Some(PathBuf::from(text.trim()));
                    done = true;
                }
                if ui.button(t!(ui, "common-cancel")).clicked() {
                    done = true;
                }
            });
        });
        self.dialogs.prompt = (!done).then_some(Prompt::Path(purpose, text));
        let Some(path) = chosen else {
            return;
        };
        match purpose {
            PathPurpose::Open => {
                if self.guard(Pending::Open(path.clone())) {
                    self.open(&path);
                }
            }
            PathPurpose::Save => {
                self.save_project(&path);
            }
            PathPurpose::Export => {
                self.export_and_remember(&path);
            }
            PathPurpose::ExportDxf => {
                self.export_dxf(&path);
            }
            PathPurpose::Update => {
                self.update_from(&path, None);
            }
            PathPurpose::Image => {
                self.import_image(&path);
            }
            PathPurpose::AddDxf => {
                self.add_dxf_from(&path, None);
            }
            PathPurpose::Model => {
                self.add_model_from(&path);
            }
            PathPurpose::UpdateDxf(id) => {
                self.update_dxf_from(Some(id), &path, None);
            }
        }
    }

    pub(super) fn update_title(&mut self, ctx: &egui::Context) {
        let mut parts = vec!["Chipload".to_string()];
        if self.edit.is_some() {
            let name = self
                .file
                .path
                .as_deref()
                .map_or_else(|| t!(self, "dialogs-title-new-project"), file_name);
            parts.push(if self.dirty() {
                format!("{name} *")
            } else {
                name
            });
        }
        let title = parts.join(" — ");
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

/// What the unsaved-changes question was answered.
enum Unsaved {
    Save,
    Discard,
    Cancel,
}

pub(super) fn save_dialog(suggested: &Path, filter: &str, ext: &str) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new().add_filter(filter, &[ext]);
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    if let Some(dir) = suggested.parent().filter(|d| !d.as_os_str().is_empty()) {
        dialog = dialog.set_directory(dir);
    }
    dialog.save_file()
}

/// The gap a join closes, in the display units, 0.001 to 1 mm.
fn gap_field(gap: &mut f64) -> crate::units::Field<'_> {
    crate::units::length(gap)
        .range(chipload_core::tolerances::CHAIN_TOL_MM..=chipload_job::explode::MAX_JOIN_GAP_MM)
        .speed(0.001)
}

/// The dialog's main button, in the accent colour.
pub(super) fn accent_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let accent = ui.visuals().selection.bg_fill;
    let on_accent = ui.visuals().selection.stroke.color;
    ui.add(egui::Button::new(RichText::new(text).color(on_accent)).fill(accent))
}
