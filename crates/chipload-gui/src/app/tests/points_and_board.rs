// SPDX-License-Identifier: GPL-3.0-or-later
//! Editable points, the fillet's radius ready to type, the picked point marked in the
//! list, and the board's corner at the drawing's origin
//! (docs/specs/points-and-board-corner.md, issue #21).
use super::*;
use crate::app::modify::ModifyTool;

fn geometry(app: &ChiploadApp, id: u64) -> &chipload_job::Geometry {
    &app.edit
        .as_ref()
        .unwrap()
        .job
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == id)
        .unwrap()
        .geometry
}

#[test]
fn a_circle_gets_editable_points_in_one_undo_step() {
    let mut app = drawn_part();
    // S2 is the circle; S3, the triangle, is a polyline already.
    app.selection = CanvasSelection::Shapes([3].into());
    assert_eq!(app.points_to_make(), None);
    app.selection = CanvasSelection::Shapes([2].into());
    assert_eq!(app.points_to_make(), Some(2));
    app.make_editable_points(2);
    assert!(matches!(
        geometry(&app, 2),
        chipload_job::Geometry::Polyline { points, closed: true, .. } if points.len() == 4
    ));
    assert_eq!(app.points_to_make(), None, "points already");
    app.undo();
    assert!(matches!(
        geometry(&app, 2),
        chipload_job::Geometry::Circle { .. }
    ));
}

/// A spline converts to the polyline it is cut as, in one undo step
/// (docs/specs/spline-polyline-join-tangents.md §2).
#[test]
fn a_spline_converts_to_a_polyline_in_one_undo_step() {
    let mut app = ChiploadApp::default();
    assert!(app.open(&corpus("jobs/v42/spline.chipload")));
    app.selection = CanvasSelection::Shapes([2].into());
    assert_eq!(app.points_to_make(), Some(2));
    app.make_editable_points(2);
    assert!(matches!(
        geometry(&app, 2),
        chipload_job::Geometry::Polyline { points, closed: false, .. } if points.len() > 4
    ));
    app.undo();
    assert!(matches!(
        geometry(&app, 2),
        chipload_job::Geometry::Spline { .. }
    ));
}

#[test]
fn the_point_clicked_last_and_those_picked_are_marked() {
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([3].into());
    assert!(app.toggle_point(0));
    assert_eq!(app.marked_points(), ([0].into(), Some(0)));
    app.start_handle_drag(Handle::Point(2));
    assert_eq!(app.marked_points(), ([0, 2].into(), Some(2)));
    // Another shape selected: nothing marked.
    app.selection = CanvasSelection::Shapes([1].into());
    assert_eq!(app.marked_points(), (Default::default(), None));
}

#[test]
fn fillet_starts_with_the_keyboard_in_its_radius() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .build_eframe(|_| drawn_part());
    harness.run_steps(3);
    let before = harness.ctx.memory(|m| m.focused());
    harness.state_mut().start_modify(ModifyTool::Fillet);
    harness.run_steps(3);
    let field = harness.ctx.memory(|m| m.focused());
    assert!(
        field.is_some() && field != before,
        "the radius field has the keyboard"
    );
    // What is typed goes into it. (The window selects the value on focus; the headless
    // harness drops a field's selection, a clicked one too, so only the typing is tested.)
    harness.event(egui::Event::Text("7".into()));
    harness.run_steps(1);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_ne!(harness.state().canvas_tools.fillet_radius, 3.0);
    assert!(!harness.state().canvas_tools.focus_value, "once");
}

#[test]
fn the_board_corner_at_the_origin_makes_drawing_coordinates_the_boards() {
    let mut app = drawn_part();
    let edit = app.edit.as_mut().unwrap();
    let mut job = edit.job.clone();
    job.stock_mut().fit = None;
    job.stock_mut().origin = chipload_job::StockOrigin::BottomLeft;
    job.stock_mut().x = 600.0;
    job.stock_mut().y = 400.0;
    let ((x0, y0), (x1, y1)) = job.stock_bounds();
    assert_eq!((x0, y0, x1, y1), (0.0, 0.0, 600.0, 400.0));
    edit.adopt(job);
    app.commit();
}

/// Issue #24: a text's letters picked with a drawn shape (Ctrl+click on a selected text)
/// become a group when an operation is made, so the project still saves.
#[test]
fn a_text_picked_with_a_shape_is_grouped_for_the_operation() {
    let mut app = drawn_part();
    let text = app.place_text_at((20.0, 30.0)).unwrap();
    let letters: Vec<u64> = app
        .edit
        .as_ref()
        .unwrap()
        .job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.text() == Some(text))
        .map(|s| s.id)
        .collect();
    assert!(letters.len() > 1);
    // All letters but the first, and the rectangle S1.
    let mut picked: std::collections::BTreeSet<u64> = letters[1..].iter().copied().collect();
    picked.insert(1);
    app.selection = CanvasSelection::Shapes(picked);
    let index = app.add_operation(OpKind::Vcarve).expect("added");
    let job = &app.edit.as_ref().unwrap().job;
    assert!(job.validate().is_empty(), "{:?}", job.validate());
    let group = job.drawing.groups.last().expect("a group");
    assert_eq!(group.shapes, [1]);
    assert_eq!(group.texts, [text]);
    let select = job.operations[index].select();
    assert_eq!(select.group(), Some(group.id));
    assert_eq!(
        select.exclude,
        [letters[0]],
        "the letter not picked left out"
    );
    // One undo step takes the operation and the group away.
    app.undo();
    let job = &app.edit.as_ref().unwrap().job;
    assert!(job.drawing.groups.is_empty());
    assert_eq!(job.operations.len(), 2);
}

/// An open spline's form: its end directions, *Along what it meets* on the start, and
/// closing drops them with a word in the status line
/// (docs/specs/spline-polyline-join-tangents.md §4).
#[test]
fn a_splines_form_sets_its_end_directions() {
    use egui_kittest::kittest::Queryable;
    let mut app = ChiploadApp::default();
    assert!(app.open(&corpus("jobs/v45/spline_along.chipload")));
    // Its directions cleared, to set them again from the form.
    let job = &app.edit.as_ref().unwrap().job;
    let cleared = chipload_pipeline::spline_ends::set_ends(
        job,
        2,
        chipload_pipeline::spline_ends::Direction::Auto,
        chipload_pipeline::spline_ends::Direction::Auto,
    )
    .unwrap();
    app.edit.as_mut().unwrap().adopt(cleared);
    // The line, spline and line chain into one outline: the spline is the one clicked.
    app.selection = CanvasSelection::Shapes([2].into());
    app.clicked_shape = Some(2);
    app.focus = Focus::Selection;
    let along = app.spline_along(2);
    assert!(along.iter().all(Result::is_ok), "{along:?}");
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(420.0, 1400.0))
        .build_ui_state(|ui, app: &mut ChiploadApp| app.selection_section(ui), app);
    harness.run_steps(3);
    let buttons = harness.query_all_by_label("Along what it meets").count();
    assert_eq!(buttons, 2);
    harness
        .query_all_by_label("Along what it meets")
        .next()
        .unwrap()
        .click();
    harness.run_steps(3);
    let start = |app: &ChiploadApp| match geometry(app, 2) {
        chipload_job::Geometry::Spline { ends, .. } => ends.start,
        _ => None,
    };
    let got = start(harness.state()).unwrap();
    assert!((got - 0.6435011087932844).abs() < 1e-9, "{got}");
    // Closing drops them.
    harness.get_by_label("back to the first point").click();
    harness.run_steps(3);
    assert_eq!(start(harness.state()), None);
    let status = harness.state().status.as_ref().map(|s| s.0.clone());
    assert!(
        status.as_deref().is_some_and(|s| s.contains("no ends")),
        "{status:?}"
    );
}
