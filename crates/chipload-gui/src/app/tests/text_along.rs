// SPDX-License-Identifier: GPL-3.0-or-later
//! Texts along a drawn shape in the window (docs/specs/text-along-shape.md §5, §8).
use chipload_core::chain::ShapeFrom;
use chipload_job::Geometry;
use chipload_pipeline::box_handles::BoxHandle;

use super::*;

/// A new project with a drawn ellipse, 120 by 60 about (100, 80); its id.
fn with_ellipse() -> (ChiploadApp, u64) {
    let mut app = ChiploadApp::default();
    app.new_project();
    let edit = app.edit.as_mut().unwrap();
    let geometry = Geometry::Ellipse {
        center: [100.0, 80.0],
        length: 120.0,
        width: 60.0,
        angle: 0.0,
    };
    let (job, id) = chipload_pipeline::shapes::add_shape(&edit.job, "0", geometry).unwrap();
    edit.job = job;
    app.drawing_changed(&[]);
    app.commit();
    (app, id)
}

fn texts(app: &ChiploadApp) -> &[chipload_job::Text] {
    &app.edit.as_ref().unwrap().job.drawing.texts
}

#[test]
fn t_with_a_shape_selected_puts_a_new_text_along_it() {
    let (mut app, shape) = with_ellipse();
    app.selection = CanvasSelection::Shapes([shape].into());
    app.start_text();
    assert!(!app.placing_text(), "no click needed");
    let text = &texts(&app)[0];
    let along = text.along.expect("along the ellipse");
    assert_eq!(along.shape, shape);
    // Halfway along the ellipse as drawn: its top, the words reading left to right
    // (reversed, as the ellipse runs leftwards there).
    assert!((text.x - 100.0).abs() < 0.5 && (text.y - 110.0).abs() < 0.1);
    assert!(along.reversed);
    assert_eq!(app.focus, Focus::Text(text.id));
    assert!(app.focus_text_field);
    app.undo();
    assert!(texts(&app).is_empty(), "one undo step");
}

#[test]
fn the_texts_form_shows_the_line_choice_and_the_shape() {
    use egui_kittest::kittest::Queryable;
    let (mut app, shape) = with_ellipse();
    app.selection = CanvasSelection::Shapes([shape].into());
    app.start_text();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(400.0, 1200.0))
        .build_ui_state(|ui, app: &mut ChiploadApp| app.properties_panel(ui), app);
    harness.run();
    // The Line combo shows "Along a shape"; the shape's fields follow.
    assert!(harness.query_by_value("Along a shape").is_some());
    assert!(harness.query_by_value("S1 (ellipse)").is_some());
    assert!(harness.query_by_value("Reversed").is_some());
}

#[test]
fn right_click_puts_selected_texts_along_the_selected_shape() {
    use egui_kittest::kittest::Queryable;
    let (mut app, shape) = with_ellipse();
    app.start_text();
    let id = app.place_text_at((100.0, 150.0)).unwrap();
    let letters: BTreeSet<u64> = app
        .edit
        .as_ref()
        .unwrap()
        .job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.text() == Some(id))
        .map(|s| s.id)
        .chain([shape])
        .collect();
    app.selection = CanvasSelection::Shapes(letters);
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(
            |ui, app: &mut ChiploadApp| {
                app.text_along_item(ui);
            },
            app,
        );
    harness.run();
    harness.get_by_label("Text along this shape").click();
    harness.run();
    let app = harness.state();
    let text = &texts(app)[0];
    assert_eq!(text.along.map(|a| a.shape), Some(shape));
    // Over the top of the ellipse, at the point nearest where it was, reading rightwards.
    assert!(text.along.unwrap().reversed);
    // Its point stays where its letters' middle was; the letters sit on the top.
    assert!((text.y - 155.0).abs() < 1.0, "{}", text.y);
    let top = app
        .edit
        .as_ref()
        .unwrap()
        .job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.text() == Some(id))
        .flat_map(|s| s.segments())
        .map(|g| g.to_primitive().bounds().1.1)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(top > 110.0 && top < 120.0, "{top}");
}

#[test]
fn right_click_on_a_shape_alone_offers_a_new_text_along_it() {
    use egui_kittest::kittest::Queryable;
    let (mut app, shape) = with_ellipse();
    app.selection = CanvasSelection::Shapes([shape].into());
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(
            |ui, app: &mut ChiploadApp| {
                app.text_along_item(ui);
            },
            app,
        );
    harness.run();
    harness.get_by_label("New text along this shape").click();
    harness.run();
    assert_eq!(texts(harness.state()).len(), 1);
}

#[test]
fn the_move_handle_slides_a_text_along_its_shape_and_it_has_no_turn_handle() {
    let (mut app, shape) = with_ellipse();
    app.selection = CanvasSelection::Shapes([shape].into());
    app.start_text();
    let id = texts(&app)[0].id;
    app.selection = CanvasSelection::whole(ShapeFrom::Text(id));
    let handles = app.box_handle_points();
    assert!(handles.iter().all(|(h, _)| *h != BoxHandle::Turn));
    let (_, center) = handles
        .iter()
        .copied()
        .find(|(h, _)| *h == BoxHandle::Move)
        .unwrap();
    let before = texts(&app)[0].clone();
    app.start_box_drag(BoxHandle::Move);
    app.drag_box_to((center.0, center.1 + 10.0), false);
    app.end_box_drag();
    let after = &texts(&app)[0];
    assert_ne!((after.x, after.y), (before.x, before.y), "it moved");
    assert_eq!(after.along.map(|a| a.shape), Some(shape), "still along it");
    app.undo();
    assert_eq!(texts(&app)[0], before);
}

#[test]
fn deleting_a_followed_shape_asks_whether_its_texts_go_straight_or_go_too() {
    let (mut app, shape) = with_ellipse();
    app.selection = CanvasSelection::Shapes([shape].into());
    app.start_text();
    let id = texts(&app)[0].id;
    // Asked first; nothing goes yet.
    app.selection = CanvasSelection::Shapes([shape].into());
    app.delete_selected_shapes();
    assert!(matches!(
        app.dialogs.prompt,
        Some(Prompt::DeleteFollowed(ref d)) if d.followed == [id]
    ));
    assert!(app.shape(shape).is_some());
    // Kept, straight: the text stays where it was.
    let Some(Prompt::DeleteFollowed(deletion)) = app.dialogs.prompt.take() else {
        panic!()
    };
    let (shapes, kept, imported) = (deletion.shapes.clone(), deletion.texts.clone(), false);
    app.delete_drawn(shapes.clone(), kept.clone(), imported, true);
    assert!(app.shape(shape).is_none());
    assert_eq!(texts(&app).len(), 1);
    assert_eq!(texts(&app)[0].along, None);
    // Undone, then deleted too: the text goes with it.
    app.undo();
    assert!(texts(&app)[0].along.is_some());
    let mut with_texts = kept;
    with_texts.extend(deletion.followed.iter().copied());
    app.delete_drawn(shapes, with_texts, imported, false);
    assert!(texts(&app).is_empty());
    assert!(app.shape(shape).is_none());
}
