// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn a_profiles_ramp_angle_draws_in_its_cut_settings() {
    let mut app = lower_part();
    let i = app
        .edit
        .as_ref()
        .unwrap()
        .job
        .operations
        .iter()
        .position(|e| matches!(e, Operation::Profile(_)))
        .unwrap();
    app.focus = Focus::Op(i);
    for angle in [chipload_job::DEFAULT_RAMP_ANGLE_RAD, 0.2] {
        if let Operation::Profile(p) = &mut app.edit.as_mut().unwrap().job.operations[i] {
            p.ramp_angle = angle;
        }
        app.commit();
        draw_properties(&mut app);
        let Operation::Profile(p) = &app.edit.as_ref().unwrap().job.operations[i] else {
            unreachable!()
        };
        assert_eq!(p.ramp_angle, angle);
    }
    // A ramp angle problem marks the Cut section.
    let fields = super::problems::section_fields("op-profile-cut");
    assert!(fields.contains(&"ramp_angle"));
}

#[test]
fn a_profile_cut_through_follows_the_stock_thickness() {
    // docs/specs/job-settings-layout.md §5.
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .build_eframe(|cc| {
            open_sections(&cc.egui_ctx);
            let mut app = lower_part();
            let i = app
                .edit
                .as_ref()
                .unwrap()
                .job
                .operations
                .iter()
                .position(|e| matches!(e, Operation::Profile(_)))
                .unwrap();
            app.focus = Focus::Op(i);
            app
        });
    harness.run_steps(4);
    let profile = |h: &Harness<'_, ChiploadApp>| {
        let edit = h.state().edit.as_ref().unwrap();
        let i = edit
            .job
            .operations
            .iter()
            .position(|e| matches!(e, Operation::Profile(_)))
            .unwrap();
        (
            edit.to_job().unwrap().operations[i].clone(),
            edit.job.stock().clone(),
        )
    };
    // A profile of an outline starts through (docs/specs/styles.md §2.1): off, then on.
    let stock = profile(&harness).1;
    assert_eq!(profile(&harness).0.through(), Some(stock.max_overcut));
    harness.get_by_label("Through").click();
    harness.run_steps(4);
    assert_eq!(profile(&harness).0.through(), None);
    harness.get_by_label("Through").click();
    harness.run_steps(4);
    let (op, stock) = profile(&harness);
    assert_eq!(op.through(), Some(stock.max_overcut));
    assert_eq!(op.depths(&[]).1, stock.thickness + stock.max_overcut);
    assert!(harness.query_by_label("Below stock").is_some());
    // A new thickness moves the end depth with it.
    harness
        .state_mut()
        .edit
        .as_mut()
        .unwrap()
        .job
        .stock_mut()
        .thickness = 12.0;
    harness.state_mut().commit();
    harness.run_steps(4);
    let (op, stock) = profile(&harness);
    assert_eq!(op.depths(&[]).1, 12.0 + stock.max_overcut);
    // Unticked, the depth stays where it was.
    harness.get_by_label("Through").click();
    harness.run_steps(4);
    let (op, stock) = profile(&harness);
    assert_eq!(op.through(), None);
    assert_eq!(op.depths(&[]).1, 12.0 + stock.max_overcut);
}

#[test]
fn an_operations_sections_start_folded_with_their_summaries() {
    // The user, 2026-11-03: the properties were overwhelming; the sections start folded.
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .build_eframe(|_| {
            let mut app = lower_part();
            app.focus = Focus::Op(1);
            app
        });
    harness.run_steps(4);
    assert!(
        harness.query_by_label_contains("Cut").is_some(),
        "its title"
    );
    assert!(harness.query_by_label("Direction").is_none(), "folded");
    harness.get_by_label_contains("Cut").click();
    harness.run_steps(4);
    assert!(harness.query_by_label("Direction").is_some(), "opened");
}

#[test]
fn a_profiles_passes_follow_its_step_down_and_set_it() {
    // Issue #32: the number of passes beside the step down, either one set from the other.
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 1400.0))
        .build_eframe(|cc| {
            open_sections(&cc.egui_ctx);
            let mut app = lower_part();
            let i = app
                .edit
                .as_ref()
                .unwrap()
                .job
                .operations
                .iter()
                .position(|e| matches!(e, Operation::Profile(_)))
                .unwrap();
            if let Operation::Profile(p) = &mut app.edit.as_mut().unwrap().job.operations[i] {
                p.start_depth = 0.0;
                p.through = None;
                p.end_depth = 9.0;
                p.step_down = 2.5;
                p.skin = None;
            }
            app.commit();
            app.focus = Focus::Op(i);
            app
        });
    harness.run_steps(4);
    let step = |h: &Harness<'_, ChiploadApp>| {
        let edit = h.state().edit.as_ref().unwrap();
        edit.job
            .operations
            .iter()
            .find_map(|e| match e {
                Operation::Profile(p) => Some(p.step_down),
                _ => None,
            })
            .unwrap()
    };
    let passes = |h: &Harness<'_, ChiploadApp>, n: &str| {
        h.query_all_by_role(egui::accesskit::Role::SpinButton)
            .any(|node| node.accesskit_node().value().as_deref() == Some(n))
    };
    // 9 mm at 2.5 mm: 4 passes of 2.25 mm.
    assert!(harness.query_by_label("  Passes").is_some());
    assert!(passes(&harness, "4"));
    let node = harness
        .query_all_by_role(egui::accesskit::Role::SpinButton)
        .find(|node| node.accesskit_node().value().as_deref() == Some("4"))
        .unwrap();
    node.focus();
    harness.run_steps(2);
    // The text cursor starts before the 4.
    harness.key_press(egui::Key::Delete);
    harness
        .query_all_by_role(egui::accesskit::Role::SpinButton)
        .find(|node| node.is_focused())
        .unwrap()
        .type_text("6");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(4);
    assert!((step(&harness) - 1.5).abs() < 1e-9, "{}", step(&harness));
    assert!(passes(&harness, "6"));
}
