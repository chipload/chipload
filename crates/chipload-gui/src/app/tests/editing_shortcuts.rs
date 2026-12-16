// SPDX-License-Identifier: GPL-3.0-or-later
//! Quicker editing on the canvas (docs/specs/editing-shortcuts.md, issue #21): the
//! right-click menu's Cut, Layer and Properties, points deleted and a cut started at one,
//! one layer shown, and placing by a point of the box.
use super::*;

fn drawing(app: &ChiploadApp) -> &chipload_job::Drawing {
    &app.edit.as_ref().unwrap().job.drawing
}

fn shape(app: &ChiploadApp, id: u64) -> &chipload_job::Shape {
    drawing(app).shapes.iter().find(|s| s.id == id).unwrap()
}

/// S3 of the drawn part: the closed triangle (110, 65) (140, 65) (125, 95).
fn triangle_points(app: &ChiploadApp) -> usize {
    match &shape(app, 3).geometry {
        chipload_job::Geometry::Polyline { points, .. } => points.len(),
        _ => panic!("a polyline"),
    }
}

#[test]
fn cut_takes_the_shapes_away_and_paste_brings_them_back() {
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([2].into());
    let ctx = egui::Context::default();
    app.cut_selection(&ctx);
    assert!(!drawing(&app).shapes.iter().any(|s| s.id == 2), "cut");
    assert_eq!(app.clipboard.shapes.len(), 1, "kept for pasting");
    app.cursor = Some((300.0, 300.0));
    assert!(app.paste(None));
    assert_eq!(drawing(&app).shapes.len(), 3);
}

#[test]
fn the_selection_moves_to_a_layer_existing_or_new() {
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([2, 3].into());
    app.move_to_layer("Engrave");
    assert_eq!(shape(&app, 2).layer, "Engrave");
    assert_eq!(shape(&app, 3).layer, "Engrave");
    assert_eq!(shape(&app, 1).layer, "drawn", "not selected");
    app.undo();
    assert_eq!(shape(&app, 2).layer, "drawn");
    // An empty name is refused and changes nothing.
    app.selection = CanvasSelection::Shapes([2].into());
    app.move_to_layer("  ");
    assert_eq!(shape(&app, 2).layer, "drawn");
}

#[test]
fn delete_with_points_picked_deletes_the_points_not_the_shape() {
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([3].into());
    // A closed triangle keeps 3 points: deleting one is refused.
    assert!(app.toggle_point(0));
    app.delete_key();
    assert_eq!(triangle_points(&app), 3);
    assert!(
        drawing(&app).shapes.iter().any(|s| s.id == 3),
        "the shape stays"
    );
    // Refused, the point stays picked; let go of it.
    assert!(app.clear_points());
    // With a point inserted first, Del takes the picked point.
    let mut geometry = shape(&app, 3).geometry.clone();
    chipload_job::edit::insert_point_after(&mut geometry, 0);
    let job =
        chipload_pipeline::shapes::set_shape(&app.edit.as_ref().unwrap().job, 3, "drawn", geometry)
            .unwrap();
    app.edit.as_mut().unwrap().adopt(job);
    app.commit();
    assert_eq!(triangle_points(&app), 4);
    app.selection = CanvasSelection::Shapes([3].into());
    assert!(app.toggle_point(1));
    assert_eq!(app.picked_points().len(), 1, "{:?}", app.focus);
    app.delete_key();
    assert_eq!(triangle_points(&app), 3, "{:?} {:?}", app.focus, app.report);
    assert!(app.picked_points().is_empty());
}

#[test]
fn a_cut_starts_at_a_point_of_its_contour() {
    let mut app = drawn_part();
    assert!(app.generate_and_wait(), "{:?}", app.report);
    // The triangle's top corner, (125, 95): operation 1 cuts it.
    let starts = app.starts_near(3, (125.0, 95.0));
    assert_eq!(starts.len(), 1, "{starts:?}");
    let marker = app.scene.start_markers[starts[0]].clone();
    assert_eq!(marker.operation, 0);
    app.start_cuts_at(&starts, (125.0, 95.0));
    assert!(app.wait_for_generation(), "{:?}", app.report);
    let stored = app.edit.as_ref().unwrap().job.operations[0]
        .starts()
        .to_vec();
    assert_eq!(stored.len(), 1);
    let (x, y) = (stored[0][0], stored[0][1]);
    // On the tool-centre ring, near the corner (inside by the tool's radius).
    assert!(
        (x - 125.0).abs() < 6.0 && (y - 95.0).abs() < 8.0,
        "{stored:?}"
    );
    // The rectangle, cut by operation 2 alone: only its marker.
    let other = app.starts_near(1, (500.0, 500.0));
    assert!(
        other
            .iter()
            .all(|&k| app.scene.start_markers[k].operation == 1),
        "{other:?}"
    );
}

#[test]
fn alt_click_shows_one_layer_everywhere_and_again_shows_all() {
    let mut app = ChiploadApp::default();
    assert!(app.open(&corpus("jobs/v21/two_dxfs.chipload")));
    // A drawn circle on layer HOLES too.
    let job = app.edit.as_ref().unwrap().job.clone();
    let (job, circle) = chipload_pipeline::shapes::add_shape(
        &job,
        "HOLES",
        chipload_job::Geometry::Circle {
            center: [400.0, 50.0],
            radius: 5.0,
        },
    )
    .unwrap();
    app.edit.as_mut().unwrap().adopt(job);
    app.commit();
    app.show_only_layer("HOLES");
    let d = drawing(&app);
    for s in &d.shapes {
        assert_eq!(
            d.is_hidden(s),
            s.layer != "HOLES",
            "S{} on {}",
            s.id,
            s.layer
        );
    }
    assert!(!d.is_hidden(shape(&app, circle)));
    assert!(app.only_layer_shown("HOLES"));
    // Again: every layer shown.
    app.show_only_layer("HOLES");
    let d = drawing(&app);
    assert!(d.shapes.iter().all(|s| !d.is_hidden(s)));
    assert!(!app.only_layer_shown("HOLES"));
    // A layer hidden by hand first is shown by Alt+click on it.
    let key = chipload_job::Drawing::layer_key("dxf:1", "HOLES");
    app.toggle_hidden(&key);
    app.show_only_layer("HOLES");
    assert!(!app.is_hidden_key(&key));
}

#[test]
fn position_takes_the_chosen_point_of_the_box() {
    use crate::shape_form::PlaceEdit;
    use chipload_pipeline::anchors::BoxAnchor;
    // The box (10, 20)–(50, 40): its top right at (60, 70) moves the corner by (10, 30).
    let bounds = ((10.0, 20.0), (50.0, 40.0));
    let (ax, ay) = BoxAnchor::TopRight.point(bounds);
    assert_eq!((ax, ay), (50.0, 40.0));
    let edit = PlaceEdit::CornerTo(10.0 + 60.0 - ax, 20.0 + 70.0 - ay);
    let (from, to, scale, degrees) = edit.transform(bounds);
    assert_eq!((to.0 - from.0, to.1 - from.1), (10.0, 30.0));
    assert_eq!((scale, degrees), (1.0, 0.0));
    assert_eq!(BoxAnchor::Centre.point(bounds), (30.0, 30.0));
}

#[test]
fn keep_proportions_links_a_rectangles_length_and_width() {
    use crate::shape_form::linked;
    // A 40 × 20 rectangle: a length of 60 makes the width 30, a width of 10 the length 20.
    assert_eq!(linked((40.0, 20.0), (60.0, 20.0), true), (60.0, 30.0));
    assert_eq!(linked((40.0, 20.0), (40.0, 10.0), false), (20.0, 10.0));
    // Nothing typed, or a zero side: as it is.
    assert_eq!(linked((40.0, 20.0), (40.0, 20.0), false), (40.0, 20.0));
    assert_eq!(linked((0.0, 20.0), (5.0, 20.0), true), (5.0, 20.0));
}

#[test]
fn the_right_click_menu_offers_cut_layer_and_properties_and_a_points_items() {
    use egui_kittest::kittest::Queryable;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .build_eframe(|_| drawn_part());
    harness.run_steps(4);
    let press = |harness: &mut egui_kittest::Harness<'_, ChiploadApp>,
                 pos: egui::Pos2,
                 button: egui::PointerButton| {
        harness.hover_at(pos);
        harness.run_steps(1);
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.run_steps(1);
        }
        harness.run_steps(2);
    };
    // The triangle's middle of its bottom side, then its top corner.
    let side = harness.state().view.to_screen((125.0, 65.0));
    press(&mut harness, side, egui::PointerButton::Primary);
    assert_eq!(harness.state().selected_shape(), Some(3));
    press(&mut harness, side, egui::PointerButton::Secondary);
    for label in ["Cut", "Layer", "Properties"] {
        assert!(
            harness.query_all_by_label_contains(label).count() > 0,
            "{label}"
        );
    }
    // A click on the shape closes the menu and keeps it selected.
    press(&mut harness, side, egui::PointerButton::Primary);
    press(&mut harness, side, egui::PointerButton::Primary);
    assert_eq!(harness.state().selected_shape(), Some(3));
    let corner = harness.state().view.to_screen((125.0, 95.0));
    press(&mut harness, corner, egui::PointerButton::Secondary);
    assert!(harness.query_by_label("Delete point").is_some());
    assert!(harness.query_by_label("Start the cut here").is_some());
}

/// The anchor picker is one widget: each of its nine squares can be clicked, the bottom row
/// too, which a form row used to hide (docs/specs/coves-segments-anchors.md §3.1).
#[test]
fn every_square_of_the_anchor_picker_can_be_clicked() {
    let mut harness = egui_kittest::Harness::new_ui_state(
        |ui, state: &mut (usize, egui::Rect)| {
            let response = crate::shape_form::anchor_picker(ui, &mut state.0);
            state.1 = response.rect;
        },
        (6, egui::Rect::NOTHING),
    );
    harness.run();
    let rect = harness.state().1;
    assert!(rect.height() >= 20.0, "about two lines high: {rect:?}");
    for k in [8, 0, 4, 6, 2] {
        let (col, row) = ((k % 3) as f32, (k / 3) as f32);
        let at = rect.min + egui::vec2(3.5 + col * 10.0, 3.5 + row * 10.0);
        harness.hover_at(at);
        harness.run();
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.run();
        }
        assert_eq!(harness.state().0, k);
    }
}

/// A shape's form places it by a point of its box; the middle square is the shape's own
/// centre: a pentagon's isn't its box's middle (docs/specs/coves-segments-anchors.md §3.2).
#[test]
fn the_middle_square_is_the_shapes_own_centre() {
    use crate::shape_form::{anchor_point, geometry_box};
    use chipload_pipeline::anchors::BoxAnchor;
    let pentagon = chipload_job::Geometry::Polygon {
        center: [0.0, 0.0],
        radius: 10.0,
        sides: 5,
        angle: std::f64::consts::FRAC_PI_2,
        radii: Vec::new(),
        inner: None,
    };
    let bounds = geometry_box(&pentagon).unwrap();
    let middle = BoxAnchor::Centre.point(bounds);
    assert!(
        middle.1.abs() > 0.5,
        "the box's middle is lower: {middle:?}"
    );
    assert_eq!(
        anchor_point(BoxAnchor::Centre, bounds, Some((0.0, 0.0))),
        (0.0, 0.0)
    );
    assert_eq!(
        anchor_point(BoxAnchor::BottomLeft, bounds, Some((0.0, 0.0))),
        bounds.0
    );
}
