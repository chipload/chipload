// SPDX-License-Identifier: GPL-3.0-or-later
//! A project tool's number changed in its form, its operations following (issue #17).
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::*;

fn harness() -> Harness<'static, ChiploadApp> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .build_eframe(|_| {
            let mut app = ChiploadApp::default();
            assert!(app.open(&corpus("jobs/v18/rest.chipload")));
            app.focus = Focus::Tool(1);
            app
        });
    harness.run_steps(6);
    harness
}

fn type_number(h: &mut Harness<'_, ChiploadApp>, from: &str, to: &str) {
    h.get_by_value(from).click();
    h.run_steps(2);
    // Editing, the field shows the bare number (one digit here), the cursor before it.
    h.key_press(egui::Key::Delete);
    h.event(egui::Event::Text(to.into()));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
}

#[test]
fn a_free_number_is_taken_and_the_operations_follow() {
    let mut h = harness();
    type_number(&mut h, "T1", "7");
    let job = &h.state().edit.as_ref().unwrap().job;
    assert_eq!(job.tools.iter().map(|t| t.id).collect::<Vec<_>>(), [7, 2]);
    let ids: Vec<Vec<i64>> = job.operations.iter().map(|o| o.tool_ids()).collect();
    assert_eq!(ids, [vec![7], vec![2, 7]]);
    // The form still shows the tool, under its new number.
    assert_eq!(h.state().focus, Focus::Tool(7));
}

#[test]
fn another_tools_number_is_marked_and_not_taken() {
    let mut h = harness();
    type_number(&mut h, "T1", "2");
    assert!(h.query_by_label("T2 is another tool's").is_some());
    let job = &h.state().edit.as_ref().unwrap().job;
    assert_eq!(job.tools.iter().map(|t| t.id).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(h.state().focus, Focus::Tool(1));
}
