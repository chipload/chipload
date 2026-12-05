// SPDX-License-Identifier: GPL-3.0-or-later
//! The user's library in the Browser and in Properties (docs/specs/library-in-browser.md
//! §4, §5): a second root above the project with the library's tools and machine profiles,
//! and their forms. Edits stay a draft until *Save*, which writes the library file.

use chipload_job::library::same_name;
use eframe::egui::Id;

use super::browser::tool_icon;
use super::browser_row::{Row, folder, title_line, toggle_folder};
use super::library_entries::{
    library_header, library_message, machine_entry_form, machine_summary, tool_entry_form,
    tool_summary,
};
use super::library_transfer::import_preview;
use super::user_library::LibraryKind;
use super::*;
use crate::icons::Icon;

/// A library tool dragged onto the project's tools, by uid.
#[derive(Debug, Clone)]
pub(super) struct DraggedTool(pub String);

/// A uid (16 hex digits) as the number a `Focus` holds.
pub(super) fn uid_key(uid: &str) -> u64 {
    u64::from_str_radix(uid, 16).unwrap_or(0)
}

/// The uid of a `Focus` number.
pub(super) fn key_uid(key: u64) -> String {
    format!("{key:016x}")
}

const ROOT: &str = "browser-library";
const TOOLS: &str = "browser-library-tools";
const MACHINES: &str = "browser-library-machines";

/// What a click in the library asks for, done after it is drawn.
enum Act {
    Focus(Focus),
    /// Copy the library tool with this uid into the project.
    AddTool(String),
    /// Copy the machine profile with this uid into the project.
    UseMachine(String),
    Default(LibraryKind, String),
    Delete(LibraryKind, String),
    New(LibraryKind),
    Import(LibraryKind),
    Export(LibraryKind),
    /// Write the draft of the entry with this uid.
    Save(LibraryKind, String),
    /// Drop the draft of the entry with this uid.
    Revert(LibraryKind, String),
    /// Give project tool `id` its library tool's values (docs/specs/tool-updates.md §2).
    UpdateProjectTool(i64),
}

fn folder_menu(ui: &mut egui::Ui, kind: LibraryKind, act: &mut Option<Act>) {
    let new = match kind {
        LibraryKind::Tools => t!(ui, "library-view-new-tool"),
        LibraryKind::Machines => t!(ui, "library-view-new-machine"),
    };
    if ui.button(new).clicked() {
        *act = Some(Act::New(kind));
    }
    if ui.button(t!(ui, "library-view-import")).clicked() {
        *act = Some(Act::Import(kind));
    }
    if ui.button(t!(ui, "library-view-export")).clicked() {
        *act = Some(Act::Export(kind));
    }
}

impl ChiploadApp {
    /// The Library root of the Browser (docs/specs/this-computer.md §2, named *This computer*
    /// until 2026-11-14), and Preferences below it.
    pub(super) fn library_tree(&mut self, ui: &mut egui::Ui) {
        if let Some(kind) = self.user.library_state.reveal.take() {
            let sub = match kind {
                LibraryKind::Tools => TOOLS,
                LibraryKind::Machines => MACHINES,
            };
            ui.data_mut(|d| {
                d.insert_persisted(Id::new(ROOT).with("folder-open"), true);
                d.insert_persisted(Id::new(sub).with("folder-open"), true);
            });
        }
        let root = Row::new(Id::new(ROOT), 0, t!(ui, "library-view-this-computer"))
            .icon(Icon::Library)
            .alert(!self.user.library.problems.is_empty() || self.post_problems() > 0);
        let (open, out) = folder(ui, root, false);
        out.response
            .on_hover_text(t!(ui, "library-view-this-computer-hover"));
        let mut act = None;
        if open {
            self.library_rows(ui, &mut act);
        }
        // Preferences are not part of the library: a row of their own below it (the user,
        // 2026-11-14).
        let preferences = Row::new(
            Id::new(ROOT).with("preferences"),
            0,
            t!(ui, "library-view-preferences"),
        )
        .icon(Icon::Settings)
        .selected(self.focus == Focus::Preferences)
        .show(ui);
        if preferences
            .response
            .on_hover_text(t!(ui, "library-view-preferences-hover"))
            .clicked()
        {
            act = Some(Act::Focus(Focus::Preferences));
        }
        if let Some(act) = act {
            self.library_act(act);
        }
    }

    /// The Library folder's contents: tools, machines, materials, styles and posts.
    fn library_rows(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        if self.user.settings_dir.is_none() {
            Row::new(
                Id::new(ROOT).with("none"),
                1,
                t!(ui, "library-view-no-settings-folder"),
            )
            .dim(true)
            .show(ui)
            .response
            .on_hover_text(t!(
                ui,
                "library-view-no-settings-folder-hover",
                var = chipload_pipeline::library::CONFIG_DIR_VAR
            ));
        } else {
            self.library_tool_rows(ui, act);
            self.library_machine_rows(ui, act);
            self.library_material_rows(ui);
            self.library_style_rows(ui);
        }
        if let Some(focus) = self.post_rows(ui) {
            *act = Some(Act::Focus(focus));
        }
    }

    /// A Library folder's row; returns whether it is open.
    fn library_folder(
        &self,
        ui: &mut egui::Ui,
        kind: LibraryKind,
        count: usize,
        act: &mut Option<Act>,
    ) -> bool {
        let (key, label, icon, focus, hover) = match kind {
            LibraryKind::Tools => (
                TOOLS,
                t!(ui, "library-view-tools"),
                Icon::Tools,
                Focus::LibraryTools,
                t!(ui, "library-view-tools-hover"),
            ),
            LibraryKind::Machines => (
                MACHINES,
                t!(ui, "library-view-machines"),
                Icon::Machine,
                Focus::LibraryMachines,
                t!(ui, "library-view-machines-hover"),
            ),
        };
        let id = Id::new(key);
        let open_id = id.with("folder-open");
        let open = super::browser_row::folder_open(ui, open_id, true);
        let out = Row::new(id, 1, label)
            .folder(open)
            .icon(icon)
            .trailing(count.to_string())
            .selected(self.focus == focus)
            .show(ui);
        if out.toggled {
            toggle_folder(ui, open_id, true);
        }
        let response = out.response.on_hover_text(hover);
        if response.clicked() {
            *act = Some(Act::Focus(focus));
        }
        response.context_menu(|ui| folder_menu(ui, kind, act));
        open
    }

    fn library_tool_rows(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        // By number, so tools numbered by kind (drills 1xxx, end mills 2xxx…) stand together
        // (issue #17); the file keeps its own order.
        let mut tools = self.user.library.tools.tools.clone();
        tools.sort_by(|a, b| a.id.cmp(&b.id).then_with(|| a.name.cmp(&b.name)));
        if !self.library_folder(ui, LibraryKind::Tools, tools.len(), act) {
            return;
        }
        let default = self.user.library.tools.default_tool.clone();
        let has_job = self.edit.is_some();
        for tool in &tools {
            let is_default = default.as_deref().is_some_and(|d| same_name(d, &tool.name));
            let draft = self.user.library_state.tool_drafts.contains_key(&tool.uid);
            let label = format!("T{} {}", tool.id, tool.name);
            let row = Row::new(Id::new(("browser-library-tool", &tool.uid)), 2, &label)
                .icon(tool_icon(tool.kind))
                .trailing(leaf_note(
                    ui,
                    &tool_summary(self, tool, self.prefs.units),
                    is_default,
                    draft,
                ))
                .selected(self.focus == Focus::LibraryTool(uid_key(&tool.uid)))
                .draggable()
                .show(ui);
            row.response
                .dnd_set_drag_payload(DraggedTool(tool.uid.clone()));
            let response = row
                .response
                .on_hover_text(t!(ui, "library-view-tool-hover"));
            if response.clicked() {
                *act = Some(Act::Focus(Focus::LibraryTool(uid_key(&tool.uid))));
            }
            response.context_menu(|ui| {
                if ui
                    .add_enabled(
                        has_job,
                        egui::Button::new(t!(ui, "library-view-add-to-project")),
                    )
                    .clicked()
                {
                    *act = Some(Act::AddTool(tool.uid.clone()));
                }
                if ui
                    .add_enabled(
                        !is_default,
                        egui::Button::new(t!(ui, "library-view-make-default")),
                    )
                    .clicked()
                {
                    *act = Some(Act::Default(LibraryKind::Tools, tool.name.clone()));
                }
                if ui.button(t!(ui, "common-delete")).clicked() {
                    *act = Some(Act::Delete(LibraryKind::Tools, tool.name.clone()));
                }
            });
        }
    }

    fn library_machine_rows(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let machines = self.user.library.machines.machines.clone();
        if !self.library_folder(ui, LibraryKind::Machines, machines.len(), act) {
            return;
        }
        let default = self.user.library.machines.default_machine.clone();
        let has_job = self.edit.is_some();
        for machine in &machines {
            let is_default = default
                .as_deref()
                .is_some_and(|d| same_name(d, &machine.name));
            let draft = self
                .user
                .library_state
                .machine_drafts
                .contains_key(&machine.uid);
            let row = Row::new(
                Id::new(("browser-library-machine", &machine.uid)),
                2,
                &machine.name,
            )
            .icon(Icon::Machine)
            .trailing(leaf_note(
                ui,
                &machine_summary(machine, self.prefs.units),
                is_default,
                draft,
            ))
            .selected(self.focus == Focus::LibraryMachine(uid_key(&machine.uid)))
            .show(ui);
            if row.response.clicked() {
                *act = Some(Act::Focus(Focus::LibraryMachine(uid_key(&machine.uid))));
            }
            row.response.context_menu(|ui| {
                if ui
                    .add_enabled(
                        has_job,
                        egui::Button::new(t!(ui, "library-view-use-in-project")),
                    )
                    .clicked()
                {
                    *act = Some(Act::UseMachine(machine.uid.clone()));
                }
                if ui
                    .add_enabled(
                        !is_default,
                        egui::Button::new(t!(ui, "library-view-make-default")),
                    )
                    .clicked()
                {
                    *act = Some(Act::Default(LibraryKind::Machines, machine.name.clone()));
                }
                if ui.button(t!(ui, "common-delete")).clicked() {
                    *act = Some(Act::Delete(LibraryKind::Machines, machine.name.clone()));
                }
            });
        }
    }

    /// Properties for a library focus.
    pub(super) fn library_properties(&mut self, ui: &mut egui::Ui) {
        let mut act = None;
        match self.focus {
            Focus::LibraryTools => self.library_folder_form(ui, LibraryKind::Tools, &mut act),
            Focus::LibraryMachines => {
                self.library_folder_form(ui, LibraryKind::Machines, &mut act);
            }
            Focus::LibraryTool(key) => self.library_tool_form(ui, &key_uid(key), &mut act),
            Focus::LibraryMachine(key) => {
                self.library_machine_form(ui, &key_uid(key), &mut act);
            }
            Focus::LibraryMaterials | Focus::LibraryMaterial(_) => self.material_properties(ui),
            Focus::LibraryStyles | Focus::LibraryStyle(_) => self.style_properties(ui),
            Focus::Preferences => self.preferences_form(ui),
            Focus::Posts => self.posts_form(ui),
            Focus::Post(k) => self.post_form(ui, k as usize),
            _ => {}
        }
        if let Some(error) = &self.user.library_state.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if let Some(act) = act {
            self.library_act(act);
        }
    }

    fn library_folder_form(&mut self, ui: &mut egui::Ui, kind: LibraryKind, act: &mut Option<Act>) {
        let dir = self.user.settings_dir.clone();
        let (title, icon, path, count, about) = match kind {
            LibraryKind::Tools => (
                t!(ui, "library-view-tool-library"),
                Icon::Tools,
                dir.as_deref().map(chipload_pipeline::library::tools_path),
                self.user.library.tools.tools.len(),
                t!(ui, "library-view-tool-library-about"),
            ),
            LibraryKind::Machines => (
                t!(ui, "library-view-machines"),
                Icon::Machine,
                dir.as_deref()
                    .map(chipload_pipeline::library::machines_path),
                self.user.library.machines.machines.len(),
                t!(ui, "library-view-machines-about"),
            ),
        };
        title_line(ui, icon, None, &title);
        library_header(ui, path.as_deref(), &self.user.library.problems);
        ui.label(match kind {
            LibraryKind::Tools => t!(ui, "library-view-tool-count", count = count),
            LibraryKind::Machines => t!(ui, "library-view-machine-count", count = count),
        });
        ui.weak(about);
        ui.add_space(4.0);
        ui.add_enabled_ui(path.is_some(), |ui| {
            ui.horizontal_wrapped(|ui| folder_menu(ui, kind, act));
        });
        let choice = import_preview(ui, self.user.library_state.import.as_ref(), kind.into());
        library_message(ui, self.user.library_state.message.as_ref(), kind.into());
        if let Some(choice) = choice {
            self.finish_library_import(choice);
        }
    }

    fn library_tool_form(&mut self, ui: &mut egui::Ui, uid: &str, act: &mut Option<Act>) {
        let Some(stored) = self.user.library.tools.find_uid(uid).cloned() else {
            let title = t!(ui, "library-view-library-tool");
            title_line(ui, Icon::Tools, None, &title);
            ui.weak(t!(ui, "library-view-tool-gone"));
            return;
        };
        let mut draft = self
            .user
            .library_state
            .tool_drafts
            .get(uid)
            .cloned()
            .unwrap_or_else(|| stored.clone());
        title_line(ui, tool_icon(stored.kind), None, &stored.name);
        ui.weak(t!(ui, "library-view-entry-about"));
        ui.add_space(4.0);
        tool_entry_form(ui, &mut draft, &self.user.library.materials);
        let changed = draft != stored;
        if changed {
            self.user
                .library_state
                .tool_drafts
                .insert(uid.to_string(), draft);
        } else {
            self.user.library_state.tool_drafts.remove(uid);
        }
        save_buttons(ui, LibraryKind::Tools, uid, changed, act);
        let is_default = self
            .user
            .library
            .tools
            .default_tool
            .as_deref()
            .is_some_and(|d| same_name(d, &stored.name));
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.edit.is_some() && !changed,
                    egui::Button::new(t!(ui, "library-view-add-to-project")),
                )
                .on_hover_text(t!(ui, "library-view-add-to-project-hover"))
                .on_disabled_hover_text(t!(ui, "library-view-entry-disabled-hover"))
                .clicked()
            {
                *act = Some(Act::AddTool(uid.to_string()));
            }
            entry_buttons(ui, LibraryKind::Tools, &stored.name, is_default, act);
        });
        if let Some(edit) = &self.edit {
            let users: Vec<String> = edit
                .job
                .tools
                .iter()
                .filter(|t| t.library_uid.as_deref() == Some(uid))
                .map(|t| format!("T{}", t.id))
                .collect();
            if !users.is_empty() {
                ui.weak(t!(
                    ui,
                    "library-view-project-copies",
                    tools = users.join(", ")
                ));
            }
            // A copy in the project with other values: an offer to update it
            // (docs/specs/tool-updates.md §2), once the library tool is saved.
            if !self.user.library_state.tool_drafts.contains_key(uid) {
                for tool in edit
                    .job
                    .tools
                    .iter()
                    .filter(|t| t.library_uid.as_deref() == Some(uid))
                {
                    let Some(chipload_job::library::Link::Differs(_, changes)) =
                        self.project_tool_link(tool)
                    else {
                        continue;
                    };
                    let text = t!(
                        ui,
                        "library-view-project-tool-differs",
                        tool = tool.id,
                        changes = self.changes_text(&changes)
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label(text);
                        if ui
                            .button(t!(ui, "library-view-update-in-project"))
                            .on_hover_text(t!(ui, "library-view-update-in-project-hover"))
                            .clicked()
                        {
                            *act = Some(Act::UpdateProjectTool(tool.id));
                        }
                    });
                }
            }
        }
    }

    fn library_machine_form(&mut self, ui: &mut egui::Ui, uid: &str, act: &mut Option<Act>) {
        let Some(stored) = self.user.library.machines.find_uid(uid).cloned() else {
            let title = t!(ui, "library-view-machine-profile");
            title_line(ui, Icon::Machine, None, &title);
            ui.weak(t!(ui, "library-view-profile-gone"));
            return;
        };
        let mut draft = self
            .user
            .library_state
            .machine_drafts
            .get(uid)
            .cloned()
            .unwrap_or_else(|| stored.clone());
        title_line(ui, Icon::Machine, None, &stored.name);
        ui.weak(t!(ui, "library-view-entry-about"));
        ui.add_space(4.0);
        machine_entry_form(ui, &mut draft, &self.user.library);
        let changed = draft != stored;
        if changed {
            self.user
                .library_state
                .machine_drafts
                .insert(uid.to_string(), draft);
        } else {
            self.user.library_state.machine_drafts.remove(uid);
        }
        save_buttons(ui, LibraryKind::Machines, uid, changed, act);
        let is_default = self
            .user
            .library
            .machines
            .default_machine
            .as_deref()
            .is_some_and(|d| same_name(d, &stored.name));
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.edit.is_some() && !changed,
                    egui::Button::new(t!(ui, "library-view-use-in-project")),
                )
                .on_hover_text(t!(ui, "library-view-use-in-project-hover"))
                .on_disabled_hover_text(t!(ui, "library-view-entry-disabled-hover"))
                .clicked()
            {
                *act = Some(Act::UseMachine(uid.to_string()));
            }
            entry_buttons(ui, LibraryKind::Machines, &stored.name, is_default, act);
        });
        if let Some(edit) = &self.edit
            && edit.job.machine.library_uid.as_deref() == Some(uid)
        {
            ui.weak(t!(ui, "library-view-project-machine"));
        }
    }

    /// Delete the library tool or machine profile in focus, as its menu's *Delete* does (the
    /// Delete key).
    pub(super) fn delete_library_focus(&mut self) {
        if let Focus::LibraryStyle(key) = self.focus {
            self.delete_style(&key_uid(key));
            return;
        }
        let found = match self.focus {
            Focus::LibraryTool(key) => {
                let uid = key_uid(key);
                self.user
                    .library
                    .tools
                    .find_uid(&uid)
                    .map(|t| (LibraryKind::Tools, t.name.clone()))
            }
            Focus::LibraryMachine(key) => {
                let uid = key_uid(key);
                self.user
                    .library
                    .machines
                    .machines
                    .iter()
                    .find(|m| m.uid == uid)
                    .map(|m| (LibraryKind::Machines, m.name.clone()))
            }
            _ => None,
        };
        if let Some((kind, name)) = found {
            self.library_act(Act::Delete(kind, name));
        }
    }

    fn library_act(&mut self, act: Act) {
        self.user.library_state.error = None;
        match act {
            Act::Focus(focus) => {
                self.reload_library();
                self.focus = focus;
            }
            Act::AddTool(uid) => {
                self.add_library_tool_uid(&uid);
            }
            Act::UseMachine(uid) => {
                if let Some(name) = self
                    .user
                    .library
                    .machines
                    .find_uid(&uid)
                    .map(|m| m.name.clone())
                {
                    self.use_machine_profile(&name);
                }
            }
            Act::Default(kind, name) => {
                if let Err(err) = self.set_library_default(kind, &name) {
                    self.user.library_state.error = Some(err);
                }
            }
            Act::Delete(kind, name) => match self.remove_from_library(kind, &name) {
                Ok(()) => {
                    self.focus = match kind {
                        LibraryKind::Tools => Focus::LibraryTools,
                        LibraryKind::Machines => Focus::LibraryMachines,
                    };
                    let status = t!(self, "library-view-deleted", name = name);
                    self.set_status(status, STATUS_SECONDS);
                }
                Err(err) => self.user.library_state.error = Some(err),
            },
            Act::New(kind) => {
                self.new_library_entry(kind);
            }
            Act::UpdateProjectTool(id) => {
                self.update_tools_from_library(Some(id));
            }
            Act::Import(kind) => {
                self.focus = match kind {
                    LibraryKind::Tools => Focus::LibraryTools,
                    LibraryKind::Machines => Focus::LibraryMachines,
                };
                self.import_library_dialog(kind.into());
            }
            Act::Export(kind) => {
                self.focus = match kind {
                    LibraryKind::Tools => Focus::LibraryTools,
                    LibraryKind::Machines => Focus::LibraryMachines,
                };
                self.export_library_dialog(kind.into());
            }
            Act::Save(kind, uid) => {
                self.save_library_draft(kind, &uid);
            }
            Act::Revert(LibraryKind::Tools, uid) => {
                self.user.library_state.tool_drafts.remove(&uid);
            }
            Act::Revert(LibraryKind::Machines, uid) => {
                self.user.library_state.machine_drafts.remove(&uid);
            }
        }
    }

    /// Write the draft of library entry `uid` into the library file.
    pub fn save_library_draft(&mut self, kind: LibraryKind, uid: &str) -> bool {
        let result = match kind {
            LibraryKind::Tools => {
                let Some(mut entry) = self.user.library_state.tool_drafts.get(uid).cloned() else {
                    return false;
                };
                entry.name = entry.name.trim().to_string();
                self.store_library_tool(entry)
            }
            LibraryKind::Machines => {
                let Some(mut profile) = self.user.library_state.machine_drafts.get(uid).cloned()
                else {
                    return false;
                };
                profile.name = profile.name.trim().to_string();
                self.store_machine_profile(profile)
            }
        };
        match result {
            Ok(()) => {
                match kind {
                    LibraryKind::Tools => {
                        self.user.library_state.tool_drafts.remove(uid);
                    }
                    LibraryKind::Machines => {
                        self.user.library_state.machine_drafts.remove(uid);
                    }
                }
                let status = t!(self, "library-view-saved");
                self.set_status(status, STATUS_SECONDS);
                true
            }
            Err(err) => {
                self.user.library_state.error = Some(err);
                false
            }
        }
    }

    /// Copy the library tool `uid` into the project (*Add to project*, or a drop on the
    /// project's Tools); returns its id there.
    pub fn add_library_tool_uid(&mut self, uid: &str) -> Option<i64> {
        self.reload_library();
        let name = self.user.library.tools.find_uid(uid)?.name.clone();
        let id = self.add_library_tool(&name)?;
        self.focus = Focus::Tool(id);
        Some(id)
    }
}

/// A leaf's right end: its summary, *default*, and *unsaved* while it has a draft.
fn leaf_note(ui: &egui::Ui, summary: &str, is_default: bool, draft: bool) -> String {
    let mut parts = vec![summary.to_string()];
    if is_default {
        parts.push(t!(ui, "library-view-note-default"));
    }
    if draft {
        parts.push(t!(ui, "library-view-note-unsaved"));
    }
    parts.join(" · ")
}

fn save_buttons(
    ui: &mut egui::Ui,
    kind: LibraryKind,
    uid: &str,
    changed: bool,
    act: &mut Option<Act>,
) {
    ui.horizontal(|ui| {
        if ui
            .add_enabled(changed, egui::Button::new(t!(ui, "common-save")))
            .on_hover_text(t!(ui, "library-view-save-hover"))
            .clicked()
        {
            *act = Some(Act::Save(kind, uid.to_string()));
        }
        if ui
            .add_enabled(changed, egui::Button::new(t!(ui, "library-view-revert")))
            .on_hover_text(t!(ui, "library-view-revert-hover"))
            .clicked()
        {
            *act = Some(Act::Revert(kind, uid.to_string()));
        }
        if changed {
            ui.colored_label(ui.visuals().warn_fg_color, t!(ui, "library-view-not-saved"));
        }
    });
}

fn entry_buttons(
    ui: &mut egui::Ui,
    kind: LibraryKind,
    name: &str,
    is_default: bool,
    act: &mut Option<Act>,
) {
    if ui
        .add_enabled(
            !is_default,
            egui::Button::new(t!(ui, "library-view-make-default")),
        )
        .on_hover_text(t!(ui, "library-view-make-default-hover"))
        .on_disabled_hover_text(t!(ui, "library-view-make-default-hover"))
        .clicked()
    {
        *act = Some(Act::Default(kind, name.to_string()));
    }
    if ui
        .button(t!(ui, "common-delete"))
        .on_hover_text(t!(ui, "library-view-delete-hover"))
        .clicked()
    {
        *act = Some(Act::Delete(kind, name.to_string()));
    }
}
