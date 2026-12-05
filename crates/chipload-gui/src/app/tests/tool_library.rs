// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

mod library {
    use super::*;
    use chipload_job::ToolChange;
    use chipload_job::library::{
        Cutting, LibraryTool, MachineLibrary, MachineProfile, ToolLibrary, load_machines,
        load_tools, save_machines, save_tools, uid_for_name,
    };

    fn settings(name: &str) -> PathBuf {
        let dir = temp_dir(&format!("settings-{name}"));
        let _ = std::fs::remove_file(dir.join("tools.json"));
        let _ = std::fs::remove_file(dir.join("machines.json"));
        dir
    }

    fn upcut() -> LibraryTool {
        LibraryTool {
            name: "3 mm upcut".into(),
            uid: uid_for_name("3 mm upcut"),
            id: 2,
            kind: ToolType::Endmill,
            diameter: 3.0,
            flutes: Some(2),
            center_cutting: Some(true),
            rpm: Some(20000.0),
            cutting_data: vec![chipload_job::library::CuttingRow {
                material_uid: None,
                values: Cutting::uniform(800.0, 200.0, 0.75, 0.35),
            }],
            angle: None,
            tip_diameter: None,
            corner_radius: None,
        }
    }

    fn shapeoko() -> MachineProfile {
        MachineProfile {
            name: "Shapeoko".into(),
            uid: uid_for_name("Shapeoko"),
            post: "grbl".into(),
            gcode_units: chipload_job::Units::Mm,
            safe_z: 12.0,
            spindle: Spindle::Cw,
            max_feed: Some(5000.0),
            travel: Some(Travel {
                x: 830.0,
                y: 830.0,
                z: 95.0,
            }),
            path_blend: None,
            work_zero: WorkZero::Stock {
                corner: StockCorner::BottomLeft,
            },
            max_overcut: 0.3,
            tool_change: ToolChange::Files,
        }
    }

    /// Every machine value changed in a profile's form reaches the profile (seen
    /// 2026-10-31: the G-code units and tool changes didn't, so Save stayed greyed).
    #[test]
    fn a_profile_takes_every_machine_value_from_its_form() {
        let mut profile = shapeoko();
        let mut machine = profile.machine();
        machine.post = "linuxcnc".into();
        machine.gcode_units = chipload_job::Units::Inch;
        machine.safe_z = 20.0;
        machine.spindle = Spindle::Ccw;
        machine.max_feed = Some(3000.0);
        machine.travel = None;
        machine.tool_change = ToolChange::Program;
        library_entries::take_machine_values(&mut profile, machine.clone());
        assert_eq!(profile.machine(), machine);
    }

    /// An app with a library holding one tool and one machine, both the defaults.
    #[test]
    fn the_theme_is_kept_for_next_time() {
        let dir = settings("theme");
        let _ = std::fs::remove_file(dir.join("settings.json"));
        let mut app = ChiploadApp::default();
        app.set_settings_dir(Some(dir.clone()));
        assert_eq!(
            app.prefs.theme,
            Theme::System,
            "no settings yet: follow the system"
        );
        app.set_theme(Theme::Light);
        let mut again = ChiploadApp::default();
        again.set_settings_dir(Some(dir));
        assert_eq!(again.prefs.theme, Theme::Light);
    }

    #[test]
    fn export_writes_the_setup_sheet_unless_turned_off() {
        // docs/specs/setup-sheet.md §4
        let dir = settings("sheet");
        let _ = std::fs::remove_file(dir.join("settings.json"));
        let mut app = lower_part();
        app.set_settings_dir(Some(dir.clone()));
        assert!(app.prefs.setup_sheet, "on by default");
        assert!(app.generate_and_wait(), "{:?}", app.report);
        let out = temp_dir("sheet-export");
        let project = out.join("lower.chipload");
        assert!(app.save_project(&project));
        assert!(app.export_gcode(&out.join("lower.nc")));
        let sheet = std::fs::read_to_string(out.join("lower.html")).unwrap();
        assert!(sheet.contains("Setup sheet: lower.chipload"));
        assert!(sheet.contains("1. lower.nc"));
        assert!(
            app.status
                .as_ref()
                .unwrap()
                .0
                .contains("setup sheet lower.html")
        );

        // Turned off, and kept so for next time.
        app.set_setup_sheet(false);
        assert!(app.export_gcode(&out.join("again.nc")));
        assert!(out.join("again.nc").exists());
        assert!(!out.join("again.html").exists());
        let mut again = ChiploadApp::default();
        again.set_settings_dir(Some(dir));
        assert!(!again.prefs.setup_sheet);
        std::fs::remove_dir_all(&out).unwrap();
    }

    fn app_with_library(name: &str) -> (ChiploadApp, PathBuf) {
        let dir = settings(name);
        save_tools(
            &ToolLibrary {
                default_tool: Some("3 mm upcut".into()),
                tools: vec![upcut()],
                ..ToolLibrary::default()
            },
            &dir.join("tools.json"),
        )
        .unwrap();
        save_machines(
            &MachineLibrary {
                default_machine: Some("Shapeoko".into()),
                machines: vec![shapeoko()],
                ..MachineLibrary::default()
            },
            &dir.join("machines.json"),
        )
        .unwrap();
        let mut app = ChiploadApp::default();
        app.set_settings_dir(Some(dir.clone()));
        (app, dir)
    }

    fn settings_of(app: &ChiploadApp) -> &Job {
        &app.edit.as_ref().unwrap().job
    }

    #[test]
    fn tools_are_exported_and_imported_after_a_preview() {
        // docs/specs/library-import-export.md §6
        use super::library_transfer::ImportChoice;
        let (mut old, dir) = app_with_library("export");
        let file = dir.join("backup.json");
        assert!(old.export_library(LibraryKind::Tools, &file));
        assert!(old.user.library_state.message.is_some());

        let mut new = ChiploadApp::default();
        new.set_settings_dir(Some(settings("import-preview")));
        assert!(new.preview_library_import(LibraryKind::Tools, &file));
        let pending = new.user.library_state.import.as_ref().unwrap();
        assert!(!pending_differs(pending));
        // Cancel changes nothing; Import adds the tool and its default.
        assert!(!new.finish_library_import(ImportChoice::Cancel));
        assert!(new.user.library.tools.tools.is_empty());
        assert!(new.preview_library_import(LibraryKind::Tools, &file));
        assert!(new.finish_library_import(ImportChoice::Keep));
        assert_eq!(new.user.library.tools.tools, [upcut()]);
        assert_eq!(
            new.user.library.tools.default_tool.as_deref(),
            Some("3 mm upcut")
        );
        let (kind, text) = new.user.library_state.message.clone().unwrap();
        assert_eq!(kind, super::library_transfer::Transfer::Tools);
        assert!(text.contains("Added: 3 mm upcut"), "{text}");

        // A file with other values: kept, or replaced when asked.
        let mut wider = upcut();
        wider.diameter = 3.175;
        let other = dir.join("other.json");
        save_tools(
            &ToolLibrary {
                tools: vec![wider.clone()],
                ..ToolLibrary::default()
            },
            &other,
        )
        .unwrap();
        assert!(new.preview_library_import(LibraryKind::Tools, &other));
        assert!(pending_differs(
            new.user.library_state.import.as_ref().unwrap()
        ));
        assert!(new.finish_library_import(ImportChoice::Keep));
        assert_eq!(new.user.library.tools.tools, [upcut()]);
        assert!(new.preview_library_import(LibraryKind::Tools, &other));
        assert!(new.finish_library_import(ImportChoice::Replace));
        assert_eq!(new.user.library.tools.tools, [wider]);

        // The wrong kind of file is refused with a hint.
        assert!(!new.preview_library_import(LibraryKind::Machines, &file));
        let error = new.user.library_state.error.clone().unwrap();
        assert!(error.contains("import it as tools"), "{error}");
        assert!(new.user.library_state.import.is_none());
    }

    fn pending_differs(pending: &super::library_transfer::PendingImport) -> bool {
        pending
            .lines()
            .iter()
            .any(|l| l.english().starts_with("Differs"))
    }

    #[test]
    fn without_a_settings_folder_nothing_changes() {
        let mut app = ChiploadApp::default();
        assert!(app.library().is_none());
        assert!(app.import_dxf(&corpus("dxf/messy_2.dxf"), None));
        let job = settings_of(&app);
        assert!(job.machine.name.is_none() && job.tools[0].name.is_none());
        assert_eq!(
            job.tools[0].diameter,
            chipload_pipeline::DEFAULT_TOOL_DIAMETER
        );
        assert!(!app.save_to_library(SaveTarget::Machine, "Mine"));
    }

    #[test]
    fn a_new_project_starts_with_the_default_machine_and_tool() {
        let (mut app, _) = app_with_library("import");
        assert!(app.import_dxf(&corpus("dxf/messy_2.dxf"), None));
        let job = settings_of(&app);
        assert_eq!(job.machine, shapeoko().machine());
        assert_eq!(job.stock().max_overcut, 0.3);
        assert_eq!(job.tools, [upcut().tool(2)]);
        assert!(
            app.report
                .iter()
                .any(|l| l == "Started with machine: Shapeoko (default profile).")
        );
        // A new operation takes the tool's cutting values (nothing above to copy).
        select(&mut app, &[4]);
        let i = app.add_operation(OpKind::Pocket).unwrap();
        let Operation::Pocket(p) = &app.edit.as_ref().unwrap().job.operations[i] else {
            panic!()
        };
        assert_eq!((p.feed, p.step_down, p.stepover), (800.0, 0.75, 0.35));
        assert_eq!(p.tool, 2);
    }

    #[test]
    fn using_a_profile_and_a_library_tool_are_single_undo_steps() {
        // A project made without a library, then the library appears.
        let (_, dir) = app_with_library("use");
        let mut app = lower_part();
        app.set_settings_dir(Some(dir));
        let before = settings_of(&app).clone();

        assert!(app.use_machine_profile("shapeoko"));
        let job = settings_of(&app);
        assert_eq!(job.machine.name.as_deref(), Some("Shapeoko"));
        assert_eq!(job.machine.max_feed, Some(5000.0));
        // The project keeps its job values (the user, 2026-10-31: "work zero was reset if
        // I changed machine").
        assert_eq!(job.machine.safe_z, before.machine.safe_z);
        assert_eq!(job.work_zero(), before.work_zero());
        assert_eq!(job.stock().max_overcut, before.stock().max_overcut);
        assert!(
            !app.report.iter().any(|l| l.contains("safe Z")),
            "{:?}",
            app.report
        );

        // The project's one tool takes the library values and keeps its id, so the
        // operations still use it.
        let id = before.tools[0].id;
        assert!(app.use_library_tool(id, "3 mm upcut"));
        let job = settings_of(&app);
        assert_eq!(job.tools, [upcut().tool(id)]);
        assert!(
            app.report.iter().any(|l| l == "  diameter 6 mm -> 3 mm"),
            "{:?}",
            app.report
        );
        assert!(app.generate_and_wait(), "{:?}", app.report);

        app.undo();
        app.undo();
        assert_eq!(settings_of(&app), &before);
    }

    #[test]
    fn add_rest_pass_offers_library_tools_and_says_why_when_it_cannot() {
        // docs/specs/rest-passes.md §6: the entry is always there on a pocket, greyed out
        // with the reason when no endmill is smaller.
        let dir = settings("rest-menu");
        let mut app = lower_part();
        app.set_settings_dir(Some(dir.clone()));
        let mm = chipload_job::Units::Mm;
        match app.rest_menu(0, mm) {
            Some(RestMenu::Unavailable(why)) => {
                assert!(why.contains("No endmill smaller than T1 (6 mm)"), "{why}")
            }
            other => panic!("{other:?}"),
        }
        // Only pockets have it.
        assert_eq!(app.rest_menu(1, mm), None);
        // A smaller library tool is offered, and picking it copies it in: one undo step.
        save_tools(
            &ToolLibrary {
                tools: vec![upcut()],
                ..ToolLibrary::default()
            },
            &dir.join("tools.json"),
        )
        .unwrap();
        app.reload_library();
        assert_eq!(
            app.rest_menu(0, mm),
            Some(RestMenu::Tools {
                project: vec![],
                library: vec![("3 mm upcut".into(), 3.0)],
            })
        );
        let before = settings_of(&app).clone();
        let pocket = |app: &ChiploadApp| match &app.edit.as_ref().unwrap().job.operations[0] {
            Operation::Pocket(p) => p.clone(),
            other => panic!("{other:?}"),
        };
        assert!(app.add_rest_pass_from_library(0, "3 mm upcut"));
        assert_eq!(settings_of(&app).tools.len(), 2);
        let pass = &pocket(&app).rest_passes[0];
        assert_eq!((pass.tool, pass.feed), (2, 800.0), "the library's feed");
        assert_eq!(app.focus, Focus::RestPass(0, 0));
        // Now the chain ends with the 3 mm tool: nothing smaller.
        assert!(matches!(
            app.rest_menu(0, mm),
            Some(RestMenu::Unavailable(_))
        ));
        app.undo();
        assert_eq!(settings_of(&app).tools, before.tools);
        assert!(pocket(&app).rest_passes.is_empty());
        // Once in the project, it's listed as the project's, not twice.
        app.add_library_tool("3 mm upcut").unwrap();
        assert_eq!(
            app.rest_menu(0, mm),
            Some(RestMenu::Tools {
                project: vec![(2, 3.0)],
                library: vec![],
            })
        );
        // Dogbones: greyed out, with why.
        if let Operation::Pocket(p) = &mut app.edit.as_mut().unwrap().job.operations[0] {
            p.corners = Some(chipload_job::Corners::Dogbone { max_angle: 1.745 });
        }
        match app.rest_menu(0, mm) {
            Some(RestMenu::Unavailable(why)) => assert!(why.contains("dogbone"), "{why}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_operation_takes_a_library_tool_of_its_own() {
        // docs/specs/tool-per-operation.md §8.
        let dir = settings("op-tool");
        save_tools(
            &ToolLibrary {
                tools: vec![upcut()],
                ..ToolLibrary::default()
            },
            &dir.join("tools.json"),
        )
        .unwrap();
        let mut app = lower_part();
        app.set_settings_dir(Some(dir.clone()));
        let before = settings_of(&app).clone();
        let ops_before: Vec<Operation> = app.edit.as_ref().unwrap().job.operations.clone();
        // The pocket (operation 1) is cut with the 3 mm tool: copied in as tool 2, one
        // undo step, feeds kept.
        assert!(app.tool_from_library(0, "3 mm upcut"));
        let job = settings_of(&app);
        assert_eq!(job.tools.len(), 2);
        assert_eq!(job.tools[1], upcut().tool(2));
        let ops: Vec<Operation> = app.edit.as_ref().unwrap().job.operations.clone();
        assert_eq!((ops[0].tool(), ops[1].tool()), (2, 1));
        // Only the tool changed, and the helix made for the 6 mm tool now fits the 3 mm one
        // (docs/specs/styles.md §2.4).
        assert_eq!(ops[0].entry(), chipload_job::Entry::default_helix(3.0));
        let mut same = ops[0].clone();
        same.set_tool(ops_before[0].tool());
        if let (Operation::Pocket(a), Operation::Pocket(b)) = (&mut same, &ops_before[0]) {
            a.entry = b.entry;
        }
        assert_eq!(same, ops_before[0], "only the tool changed");
        assert!(app.generate_and_wait(), "{:?}", app.report);
        let files = &app.toolpath.result.as_ref().unwrap().files;
        assert_eq!(files.len(), 2);
        // Exported as one file per tool, named after the chosen file.
        let out = temp_dir("op-tool-export").join("part.nc");
        assert!(app.export_gcode(&out));
        assert!(out.with_file_name("part-1-T2.nc").exists());
        assert!(out.with_file_name("part-2-T1.nc").exists());
        // Again: the library tool is found in the project, not added twice.
        assert!(app.tool_from_library(1, "3 mm upcut"));
        assert_eq!(settings_of(&app).tools.len(), 2);
        // A new operation gets the tool of the last one.
        select(&mut app, &[2]);
        let new = app.add_operation(OpKind::Profile).unwrap();
        assert_eq!(app.edit.as_ref().unwrap().job.operations[new].tool(), 2);
        app.undo();
        app.undo();
        app.undo();
        assert_eq!(settings_of(&app), &before);
    }

    #[test]
    fn saving_to_the_library_names_the_project_values() {
        let dir = settings("save");
        let mut app = lower_part();
        app.set_settings_dir(Some(dir.clone()));
        assert!(app.save_to_library(SaveTarget::Machine, " Router "));
        assert!(app.save_to_library(SaveTarget::Tool(1), "6 mm"));
        let job = settings_of(&app);
        assert_eq!(job.machine.name.as_deref(), Some("Router"));
        assert_eq!(job.tools[0].name.as_deref(), Some("6 mm"));
        let machines = load_machines(&dir.join("machines.json")).unwrap();
        assert_eq!(
            machines.machines[0],
            MachineProfile::from_job("Router", &uid_for_name("Router"), job)
        );
        let tools = load_tools(&dir.join("tools.json")).unwrap();
        assert!(tools.tools[0].same_values(&job.tools[0]));

        // The project and the library agree: no "differs" note.
        let rows =
            |app: &ChiploadApp| user_library::LibraryRows::machine(settings_of(app), app.library());
        assert_eq!(rows(&app).note_text().unwrap(), "same as in your library");
        // A job value doesn't count; a machine value does.
        app.edit.as_mut().unwrap().job.machine.safe_z = 9.0;
        assert_eq!(rows(&app).note_text().unwrap(), "same as in your library");
        app.edit.as_mut().unwrap().job.machine.max_feed = Some(1234.0);
        assert!(
            rows(&app)
                .note_text()
                .unwrap()
                .starts_with("differs from your library: max feed 1234 mm/min ->"),
            "{:?}",
            rows(&app).note_text()
        );
        // Update from library takes the machine values back and keeps the job's.
        assert!(app.update_machine_from_library());
        let machine = &settings_of(&app).machine;
        assert_eq!(machine.safe_z, 9.0);
        assert_ne!(machine.max_feed, Some(1234.0));
        assert_eq!(rows(&app).note_text().unwrap(), "same as in your library");
    }

    #[test]
    fn library_entries_store_rename_and_refuse_duplicates() {
        let (mut app, dir) = app_with_library("windows");
        let renamed = LibraryTool {
            name: "3 mm".into(),
            ..upcut()
        };
        app.store_library_tool(renamed).unwrap();
        let tools = load_tools(&dir.join("tools.json")).unwrap();
        assert_eq!(tools.default_tool.as_deref(), Some("3 mm"));
        assert_eq!(app.user.library.tools.tools[0].name, "3 mm");

        let err = app
            .store_library_tool(LibraryTool {
                name: "3 MM".into(),
                uid: uid_for_name("another"),
                ..upcut()
            })
            .unwrap_err();
        assert!(err.contains("already a tool"), "{err}");
        let err = app
            .store_machine_profile(MachineProfile {
                max_overcut: -1.0,
                name: "Bad".into(),
                uid: uid_for_name("Bad"),
                ..shapeoko()
            })
            .unwrap_err();
        assert!(err.contains("max_overcut"), "{err}");
        assert_eq!(
            load_machines(&dir.join("machines.json"))
                .unwrap()
                .machines
                .len(),
            1
        );
        app.set_library_default(LibraryKind::Machines, "Shapeoko")
            .unwrap();
    }

    /// docs/specs/this-computer.md: the posts are listed, built in first, and Preferences
    /// keeps its settings.
    #[test]
    fn this_computer_lists_posts_and_keeps_preferences() {
        let (mut app, dir) = app_with_library("computer");
        let posts = app.post_list();
        assert_eq!(posts[0], ("grbl".to_string(), true, None));
        assert!(posts.iter().all(|(_, builtin, _)| *builtin));
        assert_eq!(app.post_problems(), 0);
        app.set_setup_sheet(false);
        let mut again = ChiploadApp::default();
        again.set_settings_dir(Some(dir));
        assert!(!again.prefs.setup_sheet);
        again.focus = Focus::Post(0);
        assert!(again.focus.is_library());
    }

    /// docs/specs/library-in-browser.md §5, §9.
    #[test]
    fn a_library_tool_is_edited_as_a_draft_and_saved() {
        let (mut app, dir) = app_with_library("draft");
        let uid = uid_for_name("3 mm upcut");
        app.show_library(LibraryKind::Tools, Some(&uid));
        assert_eq!(app.focus, Focus::LibraryTool(library_view::uid_key(&uid)));
        let mut draft = upcut();
        draft.diameter = 3.175;
        app.user
            .library_state
            .tool_drafts
            .insert(uid.clone(), draft);
        // Not written until saved.
        assert_eq!(
            load_tools(&dir.join("tools.json")).unwrap().tools[0].diameter,
            3.0
        );
        assert!(app.save_library_draft(LibraryKind::Tools, &uid));
        assert_eq!(
            load_tools(&dir.join("tools.json")).unwrap().tools[0].diameter,
            3.175
        );
        assert!(app.user.library_state.tool_drafts.is_empty());
        // A new entry is saved at once under a free name, and shown.
        let new = app.new_library_entry(LibraryKind::Tools).unwrap();
        assert_eq!(
            app.user.library.tools.find_uid(&new).unwrap().name,
            "New tool"
        );
        assert_eq!(app.focus, Focus::LibraryTool(library_view::uid_key(&new)));
        let new = app.new_library_entry(LibraryKind::Machines).unwrap();
        assert_eq!(
            app.user.library.machines.find_uid(&new).unwrap().name,
            "New machine"
        );
    }

    #[test]
    fn a_library_tool_added_to_the_project_is_linked_and_updates() {
        let (mut app, _dir) = app_with_library("link");
        assert!(app.import_dxf(&corpus("dxf/messy_2.dxf"), None));
        let uid = uid_for_name("3 mm upcut");
        let id = app.add_library_tool_uid(&uid).unwrap();
        assert_eq!(app.focus, Focus::Tool(id));
        let tool = settings_of(&app)
            .tools
            .iter()
            .find(|t| t.id == id)
            .unwrap()
            .clone();
        assert_eq!(tool.library_uid.as_deref(), Some(uid.as_str()));
        // The dropdown's name and the status line under it.
        let rows = |app: &ChiploadApp| {
            let tool = settings_of(app).tools.iter().find(|t| t.id == id).unwrap();
            let rows =
                user_library::LibraryRows::tool(tool, app.library(), app.project_tool_link(tool));
            let note = rows.note_text()?;
            Some(match rows.entry_name() {
                Some(name) => format!("{name}: {note}"),
                None => note,
            })
        };
        assert_eq!(rows(&app).unwrap(), "3 mm upcut: same as in your library");
        // Renamed and changed in the library: still linked, and it says what differs.
        let mut entry = upcut();
        entry.name = "Upcut 3".into();
        entry.rpm = Some(18000.0);
        app.store_library_tool(entry).unwrap();
        assert_eq!(
            rows(&app).unwrap(),
            "Upcut 3: differs from your library: rpm 20000 -> 18000"
        );
        assert!(app.use_library_tool(id, "Upcut 3"));
        assert_eq!(rows(&app).unwrap(), "Upcut 3: same as in your library");
        // Saved back: the linked entry takes the project's values, keeping its name.
        app.edit
            .as_mut()
            .unwrap()
            .job
            .tools
            .iter_mut()
            .find(|t| t.id == id)
            .unwrap()
            .rpm = Some(16000.0);
        assert!(app.save_to_linked(SaveTarget::Tool(id)));
        assert_eq!(
            app.user.library.tools.find_uid(&uid).unwrap().rpm,
            Some(16000.0)
        );
        assert_eq!(
            app.user.library.tools.find_uid(&uid).unwrap().name,
            "Upcut 3"
        );
        // Gone from the library.
        app.remove_from_library(LibraryKind::Tools, "Upcut 3")
            .unwrap();
        assert_eq!(
            rows(&app).unwrap(),
            "library tool \"Upcut 3\" is not in your library"
        );
    }

    #[test]
    fn a_broken_library_is_reported_and_the_project_still_starts() {
        let dir = settings("broken");
        std::fs::write(dir.join("machines.json"), "{\"schema_version\": 9}").unwrap();
        let mut app = ChiploadApp::default();
        app.set_settings_dir(Some(dir));
        assert!(app.import_dxf(&corpus("dxf/messy_2.dxf"), None));
        assert!(
            app.report
                .iter()
                .any(|l| l.contains("schema_version 9 is not supported")),
            "{:?}",
            app.report
        );
        assert!(settings_of(&app).machine.name.is_none());
    }

    /// Delete on a project tool (the key, or its Browser menu): one undo step; refused while
    /// an operation or a pass cuts with it (the user, 2026-11-03: "tools can not be deleted
    /// from the browser using the delete key or right click delete").
    #[test]
    fn delete_removes_a_project_tool_nothing_cuts_with() {
        let mut app = lower_part();
        let job = |app: &ChiploadApp| app.edit.as_ref().unwrap().job.clone();
        let used = job(&app).operations[0].tool();
        let mut spare = job(&app).tools[0].clone();
        spare.id = 9;
        app.edit.as_mut().unwrap().job.tools.push(spare);
        app.commit();
        let before = job(&app).tools.len();
        // In use: kept, and the status bar says by what.
        app.focus = Focus::Tool(used);
        app.delete_key();
        assert_eq!(job(&app).tools.len(), before);
        let status = app.status.as_ref().map(|(text, _)| text.clone());
        assert!(
            status.as_deref().is_some_and(|t| t.contains("1")),
            "{status:?}"
        );
        // A rest pass's tool counts too.
        if let Operation::Pocket(p) = &mut app.edit.as_mut().unwrap().job.operations[0] {
            let mut pass = p
                .rest_passes
                .first()
                .copied()
                .unwrap_or(chipload_job::ClearingPass {
                    tool: 9,
                    feed: p.feed,
                    plunge_feed: p.plunge_feed,
                    step_down: p.step_down,
                    stepover: p.stepover,
                    slot_feed: None,
                    slot_step_down: None,
                    entry: p.entry,
                    enabled: true,
                });
            pass.tool = 9;
            p.rest_passes = vec![pass];
        }
        assert_eq!(
            forms::tool_users(app.edit.as_ref().unwrap(), 9),
            ["1.1".to_string()]
        );
        if let Operation::Pocket(p) = &mut app.edit.as_mut().unwrap().job.operations[0] {
            p.rest_passes.clear();
        }
        app.commit();
        // Unused: gone, focus back on Tools, undone in one step.
        app.focus = Focus::Tool(9);
        app.delete_key();
        assert_eq!(job(&app).tools.len(), before - 1);
        assert!(job(&app).tool(9).is_none());
        assert_eq!(app.focus, Focus::Tools);
        app.undo();
        assert!(job(&app).tool(9).is_some());
    }

    #[test]
    fn delete_removes_a_library_tool_in_focus() {
        let (mut app, dir) = app_with_library("delete-key");
        let uid = upcut().uid;
        app.focus = Focus::LibraryTool(super::super::library_view::uid_key(&uid));
        app.delete_key();
        assert!(app.user.library.tools.find_uid(&uid).is_none());
        assert_eq!(app.focus, Focus::LibraryTools);
        assert!(dir.join("tools.json.bak").exists());
    }

    #[test]
    fn a_project_tools_menu_deletes_it() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .build_eframe(|_| {
                let mut app = lower_part();
                let mut spare = app.edit.as_ref().unwrap().job.tools[0].clone();
                spare.id = 9;
                spare.diameter = 3.175;
                app.edit.as_mut().unwrap().job.tools.push(spare);
                app.commit();
                app
            });
        // The project's Tools folder, opened.
        harness.ctx.data_mut(|d| {
            d.insert_persisted(egui::Id::new("browser-tools").with("folder-open"), true)
        });
        harness.run_steps(4);
        let row = harness.get_by_label_contains("T9").rect().center();
        harness.hover_at(row);
        harness.run_steps(1);
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: row,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.run_steps(1);
        }
        harness.run_steps(2);
        harness.get_all_by_label("Delete").last().unwrap().click();
        harness.run_steps(3);
        assert!(harness.state().edit.as_ref().unwrap().job.tool(9).is_none());
    }

    /// The Browser lists library tools by number, each with it (issue #17): tools numbered
    /// by kind stand together, whatever their names.
    #[test]
    fn library_tools_are_listed_by_number() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .build_eframe(move |_| {
                let (mut app, _) = app_with_library("by-number");
                let drill = LibraryTool {
                    name: "zz 5 mm drill".into(),
                    uid: uid_for_name("zz 5 mm drill"),
                    id: 1,
                    kind: ToolType::Drill,
                    ..upcut()
                };
                app.user.library.tools.tools.push(drill);
                app
            });
        harness.run_steps(4);
        // The Browser's Library folder, below the menu bar's Library.
        harness
            .get_all_by_label("Library")
            .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .unwrap()
            .click();
        harness.run_steps(3);
        let top = |label: &str| harness.get_by_label(label).rect().top();
        assert!(top("T1 zz 5 mm drill") < top("T2 3 mm upcut"));
    }

    #[test]
    fn the_delete_key_in_the_window_removes_a_library_tool() {
        use egui_kittest::Harness;
        let uid = upcut().uid;
        let key = super::super::library_view::uid_key(&uid);
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .build_eframe(move |_| {
                let (mut app, _) = app_with_library("delete-key-window");
                app.focus = Focus::LibraryTool(key);
                app
            });
        harness.run_steps(4);
        harness.key_press(egui::Key::Delete);
        harness.run_steps(3);
        assert!(harness.state().user.library.tools.find_uid(&uid).is_none());
    }

    /// A project whose tool differs from its library tool, opened (docs/specs/tool-updates.md
    /// §3): the app with the library, and the project's tool id.
    fn opened_with_a_differing_tool(name: &str) -> (ChiploadApp, i64) {
        let (mut app, dir) = app_with_library(name);
        let mut job = lower_part().edit.unwrap().job;
        let entry = upcut();
        let mut tool = entry.tool(job.tools[0].id);
        tool.diameter = 3.5;
        let id = tool.id;
        job.tools[0] = tool;
        let path = dir.join("differs.chipload");
        chipload_job::save_job(&job, &path).unwrap();
        assert!(app.open(&path));
        (app, id)
    }

    #[test]
    fn opening_a_project_lists_its_differing_tools_and_updates_them_all() {
        use super::super::report::Target;
        let (mut app, id) = opened_with_a_differing_tool("open-differs");
        let targets: Vec<_> = app.report.lines.iter().filter_map(|l| l.target).collect();
        assert_eq!(
            targets,
            [Target::Tool(id), Target::UpdateTools],
            "{:?}",
            app.report
        );
        let line = app
            .report
            .lines
            .iter()
            .find(|l| l.target == Some(Target::Tool(id)))
            .unwrap();
        assert!(line.text.contains("3.5"), "{}", line.text);
        assert!(app.update_tools_from_library(None));
        assert_eq!(settings_of(&app).tool(id).unwrap().diameter, 3.0);
        assert!(
            !app.update_tools_from_library(None),
            "nothing left to update"
        );
        app.undo();
        assert_eq!(settings_of(&app).tool(id).unwrap().diameter, 3.5);
    }

    #[test]
    fn a_saved_library_tool_offers_to_update_the_projects_copy() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let key = super::super::library_view::uid_key(&upcut().uid);
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1400.0, 900.0))
            .build_eframe(move |_| {
                let (mut app, _) = opened_with_a_differing_tool("offer");
                app.focus = Focus::LibraryTool(key);
                app
            });
        harness.run_steps(4);
        let id = harness.state().edit.as_ref().unwrap().job.tools[0].id;
        assert!(
            harness
                .query_by_label_contains(&format!("T{id} in this project differs"))
                .is_some()
        );
        harness.get_by_label("Update in this project").click();
        harness.run_steps(3);
        assert_eq!(settings_of(harness.state()).tool(id).unwrap().diameter, 3.0);
        assert!(harness.query_by_label("Update in this project").is_none());
    }
}
