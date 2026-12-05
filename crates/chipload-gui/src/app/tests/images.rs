// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use chipload_core::math;
use chipload_job::ImageTrace;

#[test]
fn an_imported_image_is_traced_selected_as_a_whole_and_v_carved() {
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/logo.png")));
    // No project was open: a new one was made for it.
    assert!(app.edit.is_some());
    let dialog = app.image_dialog.as_mut().unwrap();
    assert_eq!(dialog.draft.layer, "logo");
    dialog.draft.width = 80.0;
    assert!(app.apply_image());
    assert!(app.image_dialog.is_none());
    let job = &app.edit.as_ref().unwrap().job;
    assert_eq!(job.drawing.images.len(), 1);
    assert_eq!(
        job.drawing
            .shapes
            .iter()
            .filter(|s| s.image() == Some(1))
            .count(),
        4
    );
    assert_eq!(
        app.selection,
        CanvasSelection::whole(chipload_core::chain::ShapeFrom::Image(1))
    );
    let index = app.add_operation(OpKind::Vcarve).unwrap();
    let op = &app.edit.as_ref().unwrap().job.operations[index];
    assert_eq!(op.select().image(), Some(1), "the image itself");
    // One undo step takes the image away again (and one more the operation).
    app.undo();
    app.undo();
    assert!(app.edit.as_ref().unwrap().job.drawing.images.is_empty());
}

#[test]
fn clicked_traced_shapes_become_their_image_in_a_new_operation() {
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/logo.png")));
    app.image_dialog.as_mut().unwrap().draft.width = 80.0;
    assert!(app.apply_image());
    let first = app.edit.as_ref().unwrap().job.drawing.shapes[0].id;
    app.selection = CanvasSelection::Shapes([first].into());
    let index = app.add_operation(OpKind::Vcarve).unwrap();
    let select = app.edit.as_ref().unwrap().job.operations[index]
        .select()
        .clone();
    assert_eq!(
        (select.image(), select.layer.as_deref(), select.shapes),
        (Some(1), None, None)
    );
}

#[test]
fn an_image_is_changed_and_removed() {
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/logo.png")));
    app.image_dialog.as_mut().unwrap().draft.width = 80.0;
    assert!(app.apply_image());
    assert!(app.edit_image(1));
    app.image_dialog.as_mut().unwrap().draft.invert = true;
    assert!(app.apply_image());
    let job = &app.edit.as_ref().unwrap().job;
    assert!(job.drawing.images[0].invert);
    assert_eq!(
        job.drawing
            .shapes
            .iter()
            .filter(|s| s.image() == Some(1))
            .count(),
        5
    );
    assert!(app.remove_image(1));
    let job = &app.edit.as_ref().unwrap().job;
    assert!(job.drawing.images.is_empty() && job.drawing.shapes.is_empty());
    assert!(!app.edit_image(1));
}

#[test]
fn a_file_that_is_no_picture_is_refused() {
    let mut app = ChiploadApp::default();
    assert!(!app.import_image(&corpus("dxf/simple_part.dxf")));
    assert!(app.image_dialog.is_none());
}

#[test]
fn the_image_window_traces_its_preview_in_the_background() {
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/logo.png")));
    let ctx = egui::Context::default();
    app.wait_for_image_preview(&ctx);
    let dialog = app.image_dialog.as_mut().unwrap();
    let Some(Ok(preview)) = &dialog.preview else {
        panic!("a preview");
    };
    assert_eq!(preview.trace.paths.len(), 4);
    assert_eq!(
        (preview.black_white.width, preview.black_white.height),
        (80, 40)
    );
    // A changed setting is traced again.
    dialog.draft.invert = true;
    app.wait_for_image_preview(&ctx);
    let Some(Ok(preview)) = &app.image_dialog.as_ref().unwrap().preview else {
        panic!("a preview");
    };
    assert!(preview.trace.black_at_border);
}

#[test]
fn the_image_window_previews_centre_lines_and_imports_them() {
    // docs/specs/image-arcs-centrelines.md §6.
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/strokes.png")));
    let ctx = egui::Context::default();
    let dialog = app.image_dialog.as_mut().unwrap();
    assert!(dialog.draft.arcs, "new images fit arcs");
    dialog.draft.width = 60.0;
    dialog.draft.trace = chipload_job::ImageTrace::CentreLine;
    app.wait_for_image_preview(&ctx);
    let Some(Ok(preview)) = &app.image_dialog.as_ref().unwrap().preview else {
        panic!("a preview");
    };
    assert!(preview.trace.centre_lines);
    assert_eq!(preview.trace.paths.len(), 4);
    assert_eq!(preview.trace.dots, 1);
    assert!(app.apply_image());
    let job = &app.edit.as_ref().unwrap().job;
    assert_eq!(
        job.drawing.images[0].trace,
        chipload_job::ImageTrace::CentreLine
    );
    assert_eq!(
        job.drawing.shapes.iter().filter(|s| !s.closed()).count(),
        3,
        "the T's strokes"
    );
}

#[test]
fn a_hidden_toolpath_leaves_the_legend_and_the_plunges() {
    // docs/specs/drawing-sources.md §5.
    let mut app = ChiploadApp::default();
    assert!(app.open(&corpus("jobs/v7/leads.chipload")));
    let drawing_only = crate::view::legend(&app.scene, &crate::i18n::Language::En).len();
    assert!(app.generate_and_wait(), "{:?}", app.report);
    let plunge = app.scene.toolpath.as_ref().unwrap().starts[0].at;
    let at = app.view.to_screen(plunge);
    assert!(!app.scene.plunges_at(&app.view, at).is_empty());
    app.display.toolpath = false;
    app.scene.hide_toolpath = !app.display.toolpath;
    assert_eq!(
        crate::view::legend(&app.scene, &crate::i18n::Language::En).len(),
        drawing_only
    );
    assert!(app.scene.plunges_at(&app.view, at).is_empty());
    // The toolpath itself stays: showing it again needs no new generation.
    assert!(app.scene.toolpath.is_some() && app.toolpath.result.is_some());
}

#[test]
fn a_pictures_turn_handle_turns_it_in_steps() {
    use chipload_pipeline::box_handles::BoxHandle;
    let mut app = two_parts();
    app.selection = CanvasSelection::whole(chipload_core::chain::ShapeFrom::Image(1));
    let handles = app.box_handle_points();
    assert_eq!(handles.len(), 6);
    let (_, center) = handles[0];
    app.start_box_drag(BoxHandle::Turn);
    // Up and a little right of the centre: 80°, stepped to 75°.
    let a = 80f64.to_radians();
    app.drag_box_to(
        (
            center.0 + 30.0 * math::cos(a),
            center.1 + 30.0 * math::sin(a),
        ),
        false,
    );
    app.end_box_drag();
    let image = &app.edit.as_ref().unwrap().job.drawing.images[0];
    assert_eq!(image.rotation, 75.0);
    // Turned about its centre: the centre stays.
    let after = app.box_handle_points()[0].1;
    assert!((after.0 - center.0).abs() < 0.06 && (after.1 - center.1).abs() < 0.06);
}

/// docs/specs/background-pictures.md §2, §9: a picture imported untraced has no shapes, and
/// the Scale tool starts on it.
#[test]
fn a_background_picture_is_imported_and_the_scale_tool_starts_on_it() {
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/logo.png")));
    let dialog = app.image_dialog.as_mut().unwrap();
    assert!(dialog.colours.is_some(), "its colours, for the preview");
    dialog.draft.width = 80.0;
    dialog.draft.trace = ImageTrace::Untraced;
    assert!(app.apply_image());
    let job = &app.edit.as_ref().unwrap().job;
    assert_eq!(job.drawing.images[0].trace, ImageTrace::Untraced);
    assert!(job.drawing.shapes.is_empty());
    assert_eq!(
        app.selection,
        CanvasSelection::whole(chipload_core::chain::ShapeFrom::Image(1))
    );
    assert_eq!(app.modify(), Some(crate::app::modify::ModifyTool::Scale));
    // Its bottom edge, 0 to 80 mm, made 160 mm long: twice the size, (0, 0) staying.
    app.scale_click(None, (0.0, 0.0), false, (true, false));
    app.scale_click(None, (80.0, 0.0), false, (true, false));
    app.canvas_tools.typed.as_mut().unwrap().text = "160".into();
    app.apply_typed((0.0, 0.0));
    let image = &app.edit.as_ref().unwrap().job.drawing.images[0];
    assert_eq!((image.x, image.y, image.width), (0.0, 0.0, 160.0));
    assert!(app.edit.as_ref().unwrap().job.drawing.shapes.is_empty());
}

#[test]
fn a_background_picture_is_picked_by_its_edge_never_inside() {
    let mut app = ChiploadApp::default();
    assert!(app.import_image(&corpus("images/logo.png")));
    let dialog = app.image_dialog.as_mut().unwrap();
    dialog.draft.width = 80.0;
    dialog.draft.trace = ImageTrace::Untraced;
    assert!(app.apply_image());
    app.end_tool();
    app.sync_pictures(&egui::Context::default());
    // The logo is 80 × 40 mm, its corner at (0, 0).
    let edge = app.view.to_screen((40.0, 0.0));
    let inside = app.view.to_screen((40.0, 20.0));
    assert_eq!(app.background_edge_at(edge), Some(1));
    assert_eq!(app.background_edge_at(inside), None);
    assert_eq!(app.scene.pick(&app.view, inside), None, "no shapes to pick");
    // Traced, it is picked by its shapes as before, not its edge.
    assert!(app.edit_image(1));
    app.image_dialog.as_mut().unwrap().draft.trace = ImageTrace::Outline;
    assert!(app.apply_image());
    app.sync_pictures(&egui::Context::default());
    assert_eq!(app.background_edge_at(edge), None);
}
