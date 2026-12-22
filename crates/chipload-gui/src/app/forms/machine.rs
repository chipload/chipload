// SPDX-License-Identifier: GPL-3.0-or-later
//! The machine's and the tools' forms.

use super::*;

/// The machine: closed by default, as it is set once. The library rows come first, then
/// safe Z and the depth allowed below the stock, then the machine's values
/// (docs/specs/linked-machine.md §3).
pub(super) fn machine_section(
    ui: &mut egui::Ui,
    job: &mut chipload_job::Job,
    library: Option<&Library>,
    look: SectionLook,
    request: &mut Option<LibraryRequest>,
    copies_request: &mut Option<JobRequest>,
) {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    let profile = library.and_then(|l| {
        let uid = job.machine.library_uid.as_deref()?;
        l.machines.find_uid(uid).cloned()
    });
    let mut summary = t!(
        ui,
        "forms-machine-summary",
        post = job.machine.post.as_str(),
        safe_z = format!("{} {len_unit}", len_in(units, job.machine.safe_z)),
        spindle = match job.machine.spindle {
            Spindle::Cw => "M3",
            Spindle::Ccw => "M4",
        }
    );
    if let Some(p) = &profile {
        summary = format!("{} · {summary}", p.name);
    }
    let same = profile
        .as_ref()
        .is_some_and(|p| p.machine_changes(&job.machine).is_empty());
    let edit_here = egui::Id::new("job-machine-edit-here");
    let editing = ui.data(|d| d.get_temp::<bool>(edit_here).unwrap_or(false));
    section_look(
        ui,
        "job-machine",
        &t!(ui, "forms-section-machine"),
        &summary,
        look,
        |ui| {
            library_rows(ui, request, LibraryRows::machine(job, library));
            safe_z_row(ui, &t!(ui, "forms-safe-z-job"), &mut job.machine);
            // The profile's machine values, greyed, under a heading of their own
            // (docs/specs/linked-machine.md decision 7).
            let linked = profile.is_some() && same && !editing;
            if linked {
                ui.add_space(4.0);
                ui.end_row();
                ui.label(crate::style::bold(ui, t!(ui, "forms-from-profile")));
                if ui
                    .button(t!(ui, "forms-edit-here"))
                    .on_hover_text(t!(ui, "forms-edit-here-hover"))
                    .clicked()
                {
                    ui.data_mut(|d| d.insert_temp(edit_here, true));
                }
                ui.end_row();
            }
            if linked {
                machine_text_rows(ui, &job.machine);
            } else if let Some(post) =
                machine_rows(ui, "job", &mut job.machine, library, profile.as_ref())
            {
                *copies_request = Some(JobRequest::Post(post));
            }
            post_copy_row(ui, &job.machine, library, copies_request);
        },
    );
}

/// "T2 endmill Ø3 mm "3 mm downcut"": a project tool as lists show it; a bull nose's corner
/// after its diameter, "Ø6 mm R1 mm".
pub(in crate::app) fn tool_label(
    lang: &impl crate::i18n::Lang,
    tool: &Tool,
    units: Units,
) -> String {
    let len_unit = chipload_pipeline::units::length_unit(units);
    let name = tool
        .name
        .as_deref()
        .map_or(String::new(), |n| format!(" \"{n}\""));
    let corner = match tool.corner_radius.filter(|_| tool.is_bull_nose()) {
        Some(r) => format!(" R{} {len_unit}", len_in(units, r)),
        None => String::new(),
    };
    format!(
        "T{} {} Ø{} {len_unit}{corner}{name}",
        tool.id,
        tool_kind_name(lang, tool.kind),
        len_in(units, tool.diameter)
    )
}

/// The operations (1-based numbers) that cut with tool `id`.
pub(in crate::app) fn tool_users(edit: &EditJob, id: i64) -> Vec<String> {
    let mut users = Vec::new();
    for (i, op) in edit.job.operations.iter().enumerate() {
        let at = chipload_job::OpRef::op(i);
        // A rest pass rests after a tool too: a pocket's own, or the pass before.
        let rests_after = match op {
            Operation::Pocket(p) => p.rest.is_some_and(|r| r.after_tool == id),
            _ => false,
        };
        if op.tool() == id || rests_after {
            users.push(at.to_string());
        }
        match op {
            Operation::Pocket(p) => {
                for (k, pass) in p.rest_passes.iter().enumerate() {
                    if pass.tool == id {
                        users.push(chipload_job::OpRef::pass(i, k).to_string());
                    }
                }
            }
            Operation::Vcarve(v) if v.floor.is_some_and(|f| f.tool == id) => {
                users.push(chipload_job::OpRef::pass(i, 0).to_string());
            }
            _ => {}
        }
    }
    users
}

/// The project's tools, each in a section of its own, and buttons to add one
/// (docs/specs/tool-per-operation.md §8, properties-for-tools-and-dxfs.md §2). A tool an
/// operation uses can't be removed.
pub(in crate::app) fn tools_form(
    ui: &mut egui::Ui,
    edit: &mut EditJob,
    library: Option<&Library>,
) -> Option<JobRequest> {
    let mut request = None;
    let title = t!(ui, "forms-tools");
    super::browser_row::title_line(ui, crate::icons::Icon::Tools, None, &title);
    ui.horizontal(|ui| {
        let names: Vec<String> = library
            .map(|l| l.tools.tools.iter().map(|t| t.name.clone()).collect())
            .unwrap_or_default();
        ui.add_enabled_ui(!names.is_empty(), |ui| {
            ComboBox::from_id_salt("add-library-tool")
                .selected_text(t!(ui, "forms-add-from-library"))
                .show_ui(ui, |ui| {
                    for name in names {
                        if ui.selectable_label(false, &name).clicked() {
                            request = Some(LibraryRequest::AddTool(name));
                        }
                    }
                });
        });
        let differ = library.is_some_and(|_| {
            (0..edit.job.tools.len()).any(|i| {
                matches!(
                    tool_link_of(edit, library, i),
                    Some(chipload_job::library::Link::Differs(..))
                )
            })
        });
        if differ
            && ui
                .button(t!(ui, "user-library-update-all"))
                .on_hover_text(t!(ui, "user-library-update-all-hover"))
                .clicked()
        {
            request = Some(LibraryRequest::UpdateAllTools);
        }
        if ui
            .button(t!(ui, "forms-new-tool"))
            .on_hover_text(t!(
                ui,
                "units-text-new-tool-hover",
                diameter = crate::units::text(ui.ctx(), chipload_pipeline::DEFAULT_TOOL_DIAMETER)
            ))
            .clicked()
        {
            let job = &mut edit.job;
            let id = job.tools.iter().map(|t| t.id).max().unwrap_or(0).max(0) + 1;
            job.tools.push(Tool {
                id,
                name: None,
                library_uid: None,
                kind: ToolType::Endmill,
                diameter: chipload_pipeline::DEFAULT_TOOL_DIAMETER,
                flutes: None,
                center_cutting: None,
                rpm: Some(chipload_pipeline::DEFAULT_RPM),
                angle: None,
                tip_diameter: None,
                corner_radius: None,
            });
        }
    });
    ui.add_space(4.0);
    let mut remove = None;
    let mut renumber = None;
    let numbers: Vec<i64> = edit.job.tools.iter().map(|t| t.id).collect();
    for index in 0..edit.job.tools.len() {
        let id = edit.job.tools[index].id;
        let users = tool_users(edit, id);
        let summary = match users.len() {
            0 => t!(ui, "forms-tool-not-used"),
            _ => t!(ui, "forms-tool-used-by", operations = users.join(", ")),
        };
        let title = tool_label(ui, &edit.job.tools[index], crate::units::display(ui.ctx()));
        let at = format!("tools.{index}");
        let marked = problems::has_problem_under(ui, &at);
        let link = tool_link_of(edit, library, index);
        let tool = &mut edit.job.tools[index];
        section_marked(
            ui,
            &format!("job-tool-{id}"),
            &title,
            &summary,
            marked,
            |ui| {
                let body = ToolBody {
                    at: &at,
                    users: &users,
                    numbers: &numbers,
                    library,
                    link,
                };
                match tool_body(ui, tool, body, &mut request) {
                    Some(ToolEdit::Remove) => remove = Some(index),
                    Some(ToolEdit::Number(to)) => renumber = Some((id, to)),
                    None => {}
                }
            },
        );
    }
    if let Some(index) = remove {
        edit.job.tools.remove(index);
    }
    if let Some((from, to)) = renumber {
        // Refused only for a number taken, which the form doesn't offer.
        let _ = edit.job.renumber_tool(from, to);
    }
    request.map(JobRequest::Library)
}

/// One tool alone (docs/specs/properties-for-tools-and-dxfs.md §2).
pub(in crate::app) fn tool_form(
    ui: &mut egui::Ui,
    edit: &mut EditJob,
    library: Option<&Library>,
    id: i64,
) -> Option<JobRequest> {
    let index = edit.job.tools.iter().position(|t| t.id == id)?;
    let users = tool_users(edit, id);
    let mut request = None;
    let icon = match edit.job.tools[index].kind {
        ToolType::Endmill => crate::icons::Icon::Endmill,
        ToolType::Drill => crate::icons::Icon::Drill,
        ToolType::Vbit => crate::icons::Icon::Vbit,
        ToolType::Ballnose => crate::icons::Icon::Ballnose,
    };
    super::browser_row::title_line(
        ui,
        icon,
        None,
        &tool_label(ui, &edit.job.tools[index], crate::units::display(ui.ctx())),
    );
    ui.weak(match users.len() {
        0 => t!(ui, "forms-tool-not-used-long"),
        _ => t!(ui, "forms-tool-cuts", operations = users.join(", ")),
    });
    let at = format!("tools.{index}");
    let link = tool_link_of(edit, library, index);
    let numbers: Vec<i64> = edit.job.tools.iter().map(|t| t.id).collect();
    let tool = &mut edit.job.tools[index];
    let mut change = None;
    crate::app::forms::card(ui, |ui| {
        Grid::new(("tool-form", id))
            .num_columns(2)
            .min_col_width(label_width(ui))
            .show(ui, |ui| {
                let body = ToolBody {
                    at: &at,
                    users: &users,
                    numbers: &numbers,
                    library,
                    link,
                };
                change = tool_body(ui, tool, body, &mut request);
            })
    });
    match change {
        Some(ToolEdit::Remove) => {
            edit.job.tools.remove(index);
            return Some(JobRequest::ToolRemoved);
        }
        Some(ToolEdit::Number(to)) if edit.job.renumber_tool(id, to).is_ok() => {
            return Some(JobRequest::ToolRenumbered(to));
        }
        _ => {}
    }
    request.map(JobRequest::Library)
}

/// How project tool `index` stands to its library tool, a speed from the setup's material
/// aside (docs/specs/tool-updates.md §4).
fn tool_link_of(
    edit: &EditJob,
    library: Option<&Library>,
    index: usize,
) -> Option<chipload_job::library::Link> {
    let l = library?;
    let tool = edit.job.tools.get(index)?;
    Some(chipload_pipeline::library::project_tool_link(
        &edit.job,
        &l.tools,
        &l.materials,
        tool,
    ))
}

/// What a tool's form says about the rest of the project: where its problems go, the
/// operations that use it, every tool's number, its library entry.
pub(super) struct ToolBody<'a> {
    at: &'a str,
    users: &'a [String],
    numbers: &'a [i64],
    library: Option<&'a Library>,
    link: Option<chipload_job::library::Link>,
}

/// What a tool's form asks of the project.
pub(super) enum ToolEdit {
    /// *Remove tool* was pressed.
    Remove,
    /// Another number, free (issue #17): the caller renumbers it, its operations following.
    Number(i64),
}

/// A tool's rows: its library line, its number, its values and *Remove tool*.
pub(super) fn tool_body(
    ui: &mut egui::Ui,
    tool: &mut Tool,
    body: ToolBody<'_>,
    request: &mut Option<LibraryRequest>,
) -> Option<ToolEdit> {
    let ToolBody {
        at,
        users,
        numbers,
        library,
        link,
    } = body;
    let salt = format!("job-tool-{}", tool.id);
    library_rows(ui, request, LibraryRows::tool(tool, library, link));
    let mut change = number_row(ui, &salt, tool.id, numbers).map(ToolEdit::Number);
    tool_rows(ui, &salt, at, tool);
    ui.label("");
    let button = ui.add_enabled(
        users.is_empty(),
        egui::Button::new(t!(ui, "forms-remove-tool")),
    );
    if users.is_empty() {
        if button.clicked() {
            change = Some(ToolEdit::Remove);
        }
    } else {
        button.on_disabled_hover_text(t!(
            ui,
            "forms-remove-tool-disabled",
            operations = users.join(", ")
        ));
    }
    ui.end_row();
    change
}

/// The tool's number, its T in the G-code. A number another tool has stays in the field,
/// marked, and isn't taken; a free one is returned.
fn number_row(ui: &mut egui::Ui, salt: &str, id: i64, numbers: &[i64]) -> Option<i64> {
    ui.label(t!(ui, "forms-tool-number"))
        .on_hover_text(t!(ui, "forms-tool-number-hover"));
    let key = egui::Id::new((salt, "number"));
    let mut number: i64 = ui.data(|d| d.get_temp(key)).unwrap_or(id);
    let mut free = None;
    ui.horizontal(|ui| {
        let range = chipload_job::TOOL_NUMBERS;
        ui.add(
            crate::units::number(ui, &mut number)
                .range(range)
                .prefix("T"),
        );
        if number == id {
            ui.data_mut(|d| d.remove::<i64>(key));
        } else if numbers.contains(&number) {
            ui.data_mut(|d| d.insert_temp(key, number));
            ui.colored_label(
                ui.visuals().error_fg_color,
                t!(ui, "forms-tool-number-taken", number = number),
            );
        } else {
            ui.data_mut(|d| d.remove::<i64>(key));
            free = Some(number);
        }
    });
    ui.end_row();
    free
}

/// A tool's type, in the app's language: `endmill`, `drill`, `V-bit`.
pub(in crate::app) fn tool_kind_name(lang: &impl crate::i18n::Lang, kind: ToolType) -> String {
    match kind {
        ToolType::Endmill => t!(lang, "names-tool-endmill"),
        ToolType::Drill => t!(lang, "names-tool-drill"),
        ToolType::Vbit => t!(lang, "names-tool-vbit"),
        ToolType::Ballnose => t!(lang, "names-tool-ballnose"),
    }
}

/// The machine values: post, spindle, max feed, tool changes and travel (safe Z and the
/// work zero are the job's: `safe_z_row`, `work_zero_rows`). Returns the post picked, if
/// another one was: the caller sets it (a user post is copied into a project, a profile
/// only names it). With `profile`, a row that differs from it gets a button that takes the
/// profile's value (docs/specs/linked-machine.md §3).
pub(in crate::app) fn machine_rows(
    ui: &mut egui::Ui,
    salt: &str,
    machine: &mut Machine,
    library: Option<&Library>,
    profile: Option<&MachineProfile>,
) -> Option<String> {
    let mut picked = None;
    let from = profile.map(MachineProfile::machine);
    let from = from.as_ref();
    ui.label(t!(ui, "forms-post"));
    ui.horizontal(|ui| {
        ComboBox::from_id_salt((salt, "post"))
            .selected_text(machine.post.clone())
            .show_ui(ui, |ui| {
                for name in chipload_pipeline::posts::builtin_posts() {
                    // The controllers it is for (docs/specs/more-posts.md §2).
                    let controllers = chipload_pipeline::posts::builtin_controllers(name);
                    let label = if controllers.is_empty() {
                        name.to_string()
                    } else {
                        format!("{name} · {}", controllers.join(", "))
                    };
                    if ui.selectable_label(machine.post == name, label).clicked() {
                        picked = Some(name.to_string());
                    }
                }
                let yours = library.map_or(&[][..], |l| l.user_posts.as_slice());
                if !yours.is_empty() {
                    ui.separator();
                }
                for (name, read) in yours {
                    let label = t!(ui, "forms-post-yours", name = name.as_str());
                    let response = ui.add_enabled(
                        read.is_ok(),
                        egui::Button::selectable(machine.post == *name, label),
                    );
                    if let Err(problem) = read {
                        response.on_disabled_hover_text(
                            problem.render(ui.lang(), crate::units::display(ui.ctx()).into()),
                        );
                    } else if response.clicked() {
                        picked = Some(name.clone());
                    }
                }
            })
            .response
            .on_hover_text(match library.and_then(|l| l.posts.as_deref()) {
                Some(dir) => t!(
                    ui,
                    "forms-post-folder-hover",
                    folder = dir.display().to_string()
                ),
                None => t!(ui, "forms-post-builtin-hover"),
            });
        if let Some(from) = from
            && from.post != machine.post
            && revert_mark(ui, profile, &from.post)
        {
            picked = Some(from.post.clone());
        }
    });
    ui.end_row();
    ui.label(t!(ui, "forms-gcode-units"))
        .on_hover_text(t!(ui, "forms-gcode-units-hover"));
    ui.horizontal(|ui| {
        let row = ComboBox::from_id_salt((salt, "gcode-units"))
            .selected_text(gcode_units_text(ui, machine.gcode_units))
            .show_ui(ui, |ui| {
                for units in [Units::Mm, Units::Inch] {
                    let text = gcode_units_text(ui, units);
                    ui.selectable_value(&mut machine.gcode_units, units, text);
                }
            });
        flag(row.response, ui, "machine.gcode_units");
        if let Some(from) = from
            && from.gcode_units != machine.gcode_units
            && revert_mark(ui, profile, &gcode_units_text(ui, from.gcode_units))
        {
            machine.gcode_units = from.gcode_units;
        }
    });
    ui.end_row();
    ui.label(t!(ui, "forms-spindle"));
    ui.horizontal(|ui| {
        ComboBox::from_id_salt((salt, "spindle"))
            .selected_text(spindle_text(ui, machine.spindle))
            .show_ui(ui, |ui| {
                for spindle in [Spindle::Cw, Spindle::Ccw] {
                    ui.selectable_value(&mut machine.spindle, spindle, spindle_text(ui, spindle));
                }
            });
        if let Some(from) = from
            && from.spindle != machine.spindle
            && revert_mark(ui, profile, &spindle_text(ui, from.spindle))
        {
            machine.spindle = from.spindle;
        }
    });
    ui.end_row();
    ui.label(t!(ui, "forms-max-feed"));
    ui.horizontal(|ui| {
        let mut set = machine.max_feed.is_some();
        if ui.checkbox(&mut set, "").changed() {
            machine.max_feed = set.then_some(5000.0);
        }
        if let Some(max) = &mut machine.max_feed {
            ui.add(feed(max));
        }
        if let Some(from) = from
            && from.max_feed != machine.max_feed
            && revert_mark(ui, profile, &max_feed_text(ui, from.max_feed))
        {
            machine.max_feed = from.max_feed;
        }
    });
    ui.end_row();
    // Only for a post that writes G64 P: its value is the default (issue #17).
    if let Some(default) = chipload_pipeline::posts::post_path_blend(machine) {
        ui.label(t!(ui, "forms-path-blend"))
            .on_hover_text(t!(ui, "forms-path-blend-hover"));
        ui.horizontal(|ui| {
            let mut set = machine.path_blend.is_some();
            if ui.checkbox(&mut set, "").changed() {
                machine.path_blend = set.then_some(default);
            }
            match &mut machine.path_blend {
                Some(blend) => {
                    let field = mm(blend).range(0.0..=chipload_job::MAX_PATH_BLEND_MM);
                    flag(ui.add(field.speed(0.001)), ui, "machine.path_blend");
                }
                None => {
                    ui.weak(path_blend_text(ui, None, default));
                }
            }
            if let Some(from) = from
                && from.path_blend != machine.path_blend
                && revert_mark(ui, profile, &path_blend_text(ui, from.path_blend, default))
            {
                machine.path_blend = from.path_blend;
            }
        });
        ui.end_row();
    }
    ui.label(t!(ui, "forms-tool-changes"))
        .on_hover_text(t!(ui, "forms-tool-changes-hover"));
    ui.horizontal(|ui| {
        ComboBox::from_id_salt((salt, "tool-change"))
            .selected_text(tool_change_name(ui, machine.tool_change))
            .show_ui(ui, |ui| {
                for change in [ToolChange::Files, ToolChange::Program] {
                    let name = tool_change_name(ui, change);
                    ui.selectable_value(&mut machine.tool_change, change, name);
                }
            });
        if let Some(from) = from
            && from.tool_change != machine.tool_change
            && revert_mark(ui, profile, &tool_change_name(ui, from.tool_change))
        {
            machine.tool_change = from.tool_change;
        }
    });
    ui.end_row();
    ui.label(t!(ui, "forms-travel"));
    ui.horizontal(|ui| {
        let mut set = machine.travel.is_some();
        if ui.checkbox(&mut set, "").changed() {
            machine.travel = set.then_some(Travel {
                x: 800.0,
                y: 600.0,
                z: 100.0,
            });
        }
        if let Some(from) = from
            && from.travel != machine.travel
            && revert_mark(ui, profile, &travel_text(ui, from.travel.as_ref()))
        {
            machine.travel = from.travel.clone();
        }
    });
    ui.end_row();
    // A row for each axis: side by side, three lengths run past a narrow panel's edge.
    if let Some(t) = &mut machine.travel {
        for (axis, value, path) in [
            ("X", &mut t.x, "machine.travel.x"),
            ("Y", &mut t.y, "machine.travel.y"),
            ("Z", &mut t.z, "machine.travel.z"),
        ] {
            ui.label(format!("    {axis}"));
            flag(ui.add(mm(value)), ui, path);
            ui.end_row();
        }
    }
    picked
}

/// The machine values as plain text, for a machine that is the same as its profile
/// (docs/specs/linked-machine.md §3).
pub(super) fn machine_text_rows(ui: &mut egui::Ui, machine: &Machine) {
    for (label, value) in [
        (t!(ui, "forms-post"), machine.post.clone()),
        (
            t!(ui, "forms-gcode-units"),
            gcode_units_text(ui, machine.gcode_units),
        ),
        (t!(ui, "forms-spindle"), spindle_text(ui, machine.spindle)),
        (
            t!(ui, "forms-max-feed"),
            max_feed_text(ui, machine.max_feed),
        ),
        (
            t!(ui, "forms-tool-changes"),
            tool_change_name(ui, machine.tool_change),
        ),
        (
            t!(ui, "forms-travel"),
            travel_text(ui, machine.travel.as_ref()),
        ),
    ]
    .into_iter()
    .chain(
        chipload_pipeline::posts::post_path_blend(machine).map(|default| {
            (
                t!(ui, "forms-path-blend"),
                path_blend_text(ui, machine.path_blend, default),
            )
        }),
    ) {
        ui.label(label);
        // Wrapped: a travel's three lengths run past a narrow panel's edge.
        ui.add(egui::Label::new(egui::RichText::new(value).weak()).wrap());
        ui.end_row();
    }
}

/// "mm (G21)" or "inch (G20)".
pub(super) fn gcode_units_text(ui: &egui::Ui, units: Units) -> String {
    match units {
        Units::Mm => t!(ui, "forms-gcode-mm"),
        Units::Inch => t!(ui, "forms-gcode-inch"),
    }
}

/// Safe Z: a job value, editable also while the machine is linked.
pub(in crate::app) fn safe_z_row(ui: &mut egui::Ui, label: &str, machine: &mut Machine) {
    ui.label(label).on_hover_text(t!(ui, "forms-safe-z-hover"));
    flag(
        ui.add(crate::units::length(&mut machine.safe_z).speed(0.1)),
        ui,
        "machine.safe_z",
    );
    ui.end_row();
}

/// A small button after a value that differs from the profile's: hover shows the
/// profile's value, a click asks to take it.
pub(super) fn revert_mark(
    ui: &mut egui::Ui,
    profile: Option<&MachineProfile>,
    value: &str,
) -> bool {
    let name = profile.map_or("", |p| p.name.as_str());
    super::header::icon_button(ui, crate::icons::Icon::Undo, "", true, false, 18.0)
        .on_hover_text(t!(ui, "forms-revert-hover", name = name, value = value))
        .clicked()
}

pub(super) fn spindle_text(ui: &egui::Ui, spindle: Spindle) -> String {
    match spindle {
        Spindle::Cw => t!(ui, "forms-spindle-cw"),
        Spindle::Ccw => t!(ui, "forms-spindle-ccw"),
    }
}

pub(super) fn max_feed_text(ui: &egui::Ui, max: Option<f64>) -> String {
    let units = crate::units::display(ui.ctx());
    let feed_unit = chipload_pipeline::units::feed_unit(units);
    max.map_or(t!(ui, "forms-max-feed-not-set"), |f| {
        format!("{} {feed_unit}", feed_in(units, f))
    })
}

/// The path blending: the machine's own, or the post's default marked as such.
pub(super) fn path_blend_text(ui: &egui::Ui, blend: Option<f64>, default: f64) -> String {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    match blend {
        Some(b) => format!("{} {len_unit}", len_in(units, b)),
        None => t!(
            ui,
            "forms-path-blend-default",
            value = format!("{} {len_unit}", len_in(units, default))
        ),
    }
}

pub(super) fn travel_text(ui: &egui::Ui, travel: Option<&Travel>) -> String {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    travel.map_or(t!(ui, "forms-travel-not-checked"), |t| {
        format!(
            "{} × {} × {} {len_unit}",
            len_in(units, t.x),
            len_in(units, t.y),
            len_in(units, t.z)
        )
    })
}

/// For a user post copied into the project: whether the file it came from has changed,
/// with Update (docs/specs/user-posts.md §2).
pub(super) fn post_copy_row(
    ui: &mut egui::Ui,
    machine: &Machine,
    library: Option<&Library>,
    request: &mut Option<JobRequest>,
) {
    let Some(copy) = &machine.custom_post else {
        return;
    };
    let file = library.and_then(|l| l.user_posts.iter().find(|(name, _)| *name == machine.post));
    ui.label("");
    match file.map(|(_, read)| read) {
        Some(Ok(read)) if read.config == copy.config && read.template == copy.template => {
            ui.label(RichText::new(t!(ui, "forms-post-yours-copied")).weak());
        }
        Some(Ok(_)) => {
            ui.horizontal(|ui| {
                ui.colored_label(ui.visuals().warn_fg_color, t!(ui, "forms-post-changed"));
                if ui
                    .button(t!(ui, "forms-post-update"))
                    .on_hover_text(t!(ui, "forms-post-update-hover"))
                    .clicked()
                {
                    *request = Some(JobRequest::Post(machine.post.clone()));
                }
            });
        }
        _ => {
            ui.label(RichText::new(t!(ui, "forms-post-file-missing")).weak());
        }
    }
    ui.end_row();
}

pub(super) fn tool_change_name(ui: &egui::Ui, change: ToolChange) -> String {
    match change {
        ToolChange::Files => t!(ui, "forms-tool-change-files"),
        ToolChange::Program => t!(ui, "forms-tool-change-program"),
    }
}

/// Type, diameter, spindle speed, flutes and centre cutting.
/// `at`: the tool's path in the project (`tools.0`), for its problems; empty elsewhere.
pub(in crate::app) fn tool_rows(ui: &mut egui::Ui, salt: &str, at: &str, tool: &mut Tool) {
    ui.label(t!(ui, "forms-tool-type"));
    ComboBox::from_id_salt((salt, "tool-type"))
        .selected_text(tool_kind_name(ui, tool.kind))
        .show_ui(ui, |ui| {
            for kind in [
                ToolType::Endmill,
                ToolType::Drill,
                ToolType::Vbit,
                ToolType::Ballnose,
            ] {
                let name = tool_kind_name(ui, kind);
                ui.selectable_value(&mut tool.kind, kind, name);
            }
        });
    // Only an end mill has a corner radius (docs/specs/corner-radius.md §2).
    if tool.kind != ToolType::Endmill {
        tool.corner_radius = None;
    }
    ui.end_row();
    ui.label(t!(ui, "forms-diameter"))
        .on_hover_text(t!(ui, "forms-diameter-hover"));
    flag(
        ui.add(mm(&mut tool.diameter))
            .on_hover_text(t!(ui, "forms-diameter-hover")),
        ui,
        &format!("{at}.diameter"),
    );
    ui.end_row();
    if tool.kind == ToolType::Endmill {
        corner_row(ui, at, tool);
    }
    ui.label(t!(ui, "forms-spindle-speed"));
    let mut rpm = tool.rpm.unwrap_or(0.0);
    let response = ui.add(
        crate::units::number(ui, &mut rpm)
            .speed(100.0)
            .range(0.0..=100_000.0)
            .suffix(" rpm"),
    );
    if flag(response, ui, &format!("{at}.rpm")).changed() {
        tool.rpm = (rpm > 0.0).then_some(rpm);
    }
    ui.end_row();
    // Ticked: the number of cutting edges, for the chip load; unticked: unknown.
    ui.label(t!(ui, "forms-flutes"))
        .on_hover_text(t!(ui, "forms-flutes-hover"));
    ui.horizontal(|ui| {
        let mut set = tool.flutes.is_some();
        if ui.checkbox(&mut set, "").changed() {
            tool.flutes = set.then_some(2);
        }
        if let Some(flutes) = &mut tool.flutes {
            flag(
                ui.add(crate::units::number(ui, flutes).range(1..=16)),
                ui,
                &format!("{at}.flutes"),
            );
        }
    });
    ui.end_row();
    ui.label(t!(ui, "forms-centre-cutting"));
    let cutting_name = |ui: &egui::Ui, cutting: Option<bool>| match cutting {
        Some(true) => t!(ui, "forms-yes"),
        Some(false) => t!(ui, "forms-no"),
        None => t!(ui, "forms-unknown"),
    };
    ComboBox::from_id_salt((salt, "center-cutting"))
        .selected_text(cutting_name(ui, tool.center_cutting))
        .show_ui(ui, |ui| {
            for cutting in [Some(true), Some(false), None] {
                let name = cutting_name(ui, cutting);
                ui.selectable_value(&mut tool.center_cutting, cutting, name);
            }
        });
    ui.end_row();
    // A tapered ball nose has a taper angle and a ball at its tip, kept as a V-bit's
    // angle and tip (docs/specs/stl-relief.md §8).
    if matches!(tool.kind, ToolType::Vbit | ToolType::Ballnose) {
        vbit_rows(ui, at, tool);
    }
}

/// An end mill's corner radius, a bull nose (docs/specs/corner-radius.md §5): unticked for
/// square corners.
fn corner_row(ui: &mut egui::Ui, at: &str, tool: &mut Tool) {
    ui.label(t!(ui, "forms-corner-radius"))
        .on_hover_text(t!(ui, "forms-corner-radius-hover"));
    ui.horizontal(|ui| {
        let mut set = tool.corner_radius.is_some();
        if ui.checkbox(&mut set, "").changed() {
            // A start that is valid for any tool: a tenth of its diameter.
            tool.corner_radius = set.then_some((tool.diameter / 10.0).max(0.1));
        }
        match &mut tool.corner_radius {
            Some(corner) => {
                flag(ui.add(mm(corner)), ui, &format!("{at}.corner_radius"));
            }
            None => {
                ui.weak(t!(ui, "forms-square"));
            }
        }
    });
    ui.end_row();
}

/// A V-bit's included angle (degrees here, radians in the file) and flat tip
/// (docs/specs/v-carve.md §2). Both can be left unset; V-carving needs the angle.
pub(super) fn vbit_rows(ui: &mut egui::Ui, at: &str, tool: &mut Tool) {
    ui.label(t!(ui, "forms-angle"))
        .on_hover_text(t!(ui, "forms-angle-hover"));
    let angle_row = ui.horizontal(|ui| {
        let mut set = tool.angle.is_some();
        if ui.checkbox(&mut set, "").changed() {
            tool.angle = set.then_some(60f64.to_radians());
        }
        if let Some(angle) = &mut tool.angle {
            let mut degrees = angle.to_degrees();
            if ui
                .add(
                    crate::units::number(ui, &mut degrees)
                        .speed(0.5)
                        .range(1.0..=179.0)
                        .suffix("°"),
                )
                .changed()
            {
                *angle = degrees.to_radians();
            }
        } else {
            ui.weak(t!(ui, "forms-unknown"));
        }
    });
    flag(angle_row.response, ui, &format!("{at}.angle"));
    ui.end_row();
    ui.label(t!(ui, "forms-tip"))
        .on_hover_text(t!(ui, "forms-tip-hover"));
    ui.horizontal(|ui| {
        let mut set = tool.tip_diameter.is_some();
        if ui.checkbox(&mut set, "").changed() {
            tool.tip_diameter = set.then_some(0.0);
        }
        match &mut tool.tip_diameter {
            Some(tip) => {
                flag(ui.add(mm(tip)), ui, &format!("{at}.tip_diameter"));
            }
            None => {
                ui.weak(t!(ui, "forms-pointed"));
            }
        }
    });
    ui.end_row();
}
