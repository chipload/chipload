// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn each_kind_is_drawn_by_clicks_and_selected() {
    let mut app = drawn_part();
    app.click(None, false);
    app.start_drawing(Tool::Circle);
    app.draw_click((200.0, 50.0), false);
    app.draw_click((203.0, 54.0), false);
    assert!(app.sketch().is_none());
    assert_eq!(app.selected_shape(), Some(4));
    assert_eq!(
        app.shape(4).unwrap().geometry,
        Geometry::Circle {
            center: [200.0, 50.0],
            radius: 5.0
        }
    );
    assert_eq!(app.shape(4).unwrap().layer, "0");
    app.commit(); // as the UI loop does after every finished edit

    app.start_drawing(Tool::Rectangle);
    app.draw_click((220.0, 10.0), false);
    app.draw_click((250.0, 30.0), false);
    assert!(matches!(
        app.shape(5).unwrap().geometry,
        Geometry::Rectangle {
            length: 30.0,
            width: 20.0,
            ..
        }
    ));
    app.commit();

    app.start_drawing(Tool::Polyline);
    for p in [(200.0, 100.0), (230.0, 100.0), (215.0, 120.0)] {
        app.draw_click(p, false);
    }
    app.draw_click((200.0, 100.0), true); // the first point: closes it
    assert!(matches!(
        app.shape(6).unwrap().geometry,
        Geometry::Polyline { closed: true, .. }
    ));
    app.commit();

    app.start_drawing(Tool::Polyline);
    app.draw_click((260.0, 100.0), false);
    app.draw_click((280.0, 100.0), false);
    app.finish_drawing();
    assert!(matches!(
        app.shape(7).unwrap().geometry,
        Geometry::Polyline { closed: false, .. }
    ));
    // A closed drawn shape is its own contour; the open one is an open contour.
    let contour = |id| {
        app.contours
            .iter()
            .find(|c| c.id == contour_of(&app, id))
            .unwrap()
    };
    assert!(contour(6).closed && !contour(7).closed);

    // Every addition is an undo step.
    app.commit();
    app.undo();
    assert!(app.shape(7).is_none() && app.shape(6).is_some());
    app.redo();
    assert!(app.shape(7).is_some());
}

#[test]
fn escape_cancels_and_a_new_shape_takes_the_selections_layer() {
    let mut app = drawn_part();
    app.start_drawing(Tool::Circle);
    app.draw_click((10.0, 10.0), false);
    app.cancel_drawing();
    assert!(app.sketch().is_none());
    assert_eq!(app.edit.as_ref().unwrap().job.drawing.shapes.len(), 3);
    // The circle S2 is on layer "drawn" and selected: the new shape goes there too.
    app.click(Some(contour_of(&app, 2)), false);
    app.start_drawing(Tool::Circle);
    app.draw_click((10.0, 10.0), false);
    app.draw_click((12.0, 10.0), false);
    assert_eq!(app.shape(4).unwrap().layer, "drawn");
}

#[test]
fn editing_the_selected_shape_moves_its_contour_and_operations_follow() {
    let mut app = drawn_part();
    assert!(app.generate_and_wait(), "{:?}", app.report);
    let before = first_cut(&app);
    // S2 is the circle the first operation (Holes) cuts first.
    app.click(Some(contour_of(&app, 2)), false);
    assert_eq!(app.selected_shape(), Some(2));
    let moved = Geometry::Circle {
        center: [70.0, 80.0],
        radius: 12.0,
    };
    app.set_selected_shape("drawn", moved.clone()).unwrap();
    assert_eq!(app.shape(2).unwrap().geometry, moved);
    // Still selected, though contours were recomputed.
    assert_eq!(app.selected_shape(), Some(2));
    // Refused values leave the project as it was.
    let err = app
        .set_selected_shape(
            "drawn",
            Geometry::Circle {
                center: [70.0, 80.0],
                radius: 0.0,
            },
        )
        .unwrap_err();
    assert!(err.contains("radius"), "{err}");
    assert_eq!(app.shape(2).unwrap().geometry, moved);
    app.commit();
    assert!(app.generate_and_wait(), "{:?}", app.report);
    assert!((first_cut(&app).0 - (before.0 - 5.0)).abs() < 1e-9);
}

#[test]
fn deleting_a_shape_flags_the_operations_using_it() {
    let mut app = drawn_part();
    app.click(Some(contour_of(&app, 2)), false);
    app.delete_selected_shape();
    assert!(app.shape(2).is_none());
    assert_eq!(app.error_ops, BTreeSet::from([0]));
    assert!(
        app.report
            .iter()
            .any(|l| l.contains("shape S2 no longer exists"))
    );
    app.commit();
    assert!(!app.generate_and_wait());
    app.undo();
    assert!(app.shape(2).is_some());
}

#[test]
fn the_selection_stays_on_its_shape_when_contours_are_renumbered() {
    let mut app = drawn_part();
    // Delete the rectangle S1 (contour #1): the triangle S3 becomes contour #2.
    app.click(Some(contour_of(&app, 1)), false);
    app.delete_selected_shape();
    app.commit();
    assert_eq!(contour_of(&app, 3), 2);
    app.click(Some(2), false);
    assert_eq!(app.selected_shape(), Some(3));
    // Undo brings S1 back as #1 and the triangle is #3 again. Contour #2 is now the
    // circle; a selection kept as contour numbers would have jumped to it.
    app.undo();
    assert_eq!(contour_of(&app, 3), 3);
    assert_eq!(app.selected_shape(), Some(3));
    assert_eq!(app.selected_ids(), BTreeSet::from([3]));
}

#[test]
fn a_selected_shape_that_is_deleted_drops_out_of_the_selection() {
    let mut app = drawn_part();
    app.click(Some(contour_of(&app, 2)), false);
    app.click(Some(contour_of(&app, 3)), true);
    // Delete S3 behind the selection's back (as Update from DXF could).
    let edit = app.edit.as_mut().unwrap();
    edit.job.drawing.shapes.retain(|s| s.id != 3);
    app.commit();
    app.refresh_drawing();
    assert_eq!(app.selected_ids(), BTreeSet::from([contour_of(&app, 2)]));
}

#[test]
fn imported_shapes_are_not_editable() {
    let mut app = lower_part();
    app.pick_alone(4);
    let id = app.selected_shape().unwrap();
    assert!(!app.shape(id).unwrap().is_drawn());
    let err = app
        .set_selected_shape(
            "x",
            Geometry::Circle {
                center: [0.0, 0.0],
                radius: 1.0,
            },
        )
        .unwrap_err();
    assert!(err.contains("imported from the DXF"), "{err}");
}

#[test]
fn plunges_are_counted_per_operation() {
    // The 35 x 24 mm pocket #5 needs several rings.
    let mut app = ChiploadApp::default();
    assert!(app.import_dxf(&corpus("dxf/messy_2.dxf"), None));
    select(&mut app, &[5]);
    app.add_operation(OpKind::Pocket).unwrap();
    select(&mut app, &[2]);
    app.add_operation(OpKind::Profile).unwrap();
    // Three depth passes, like the reported project.
    if let Some(Operation::Pocket(p)) = app.edit.as_mut().map(|e| &mut e.job.operations[0]) {
        p.end_depth = 3.0;
        p.step_down = 1.0;
    }
    app.commit();
    assert!(app.generate_and_wait(), "{:?}", app.report);
    let path = app.scene.toolpath.clone().unwrap();
    // Two operations, each with its own plunges.
    let ops: BTreeSet<Option<usize>> = path.starts.iter().map(|s| s.operation).collect();
    assert_eq!(ops, BTreeSet::from([Some(0), Some(1)]));
    assert!(path.starts.len() >= 2);
    // The pocket starts every depth at the same point: hovering it lists all of them.
    let first = path.starts[0].at;
    let same: Vec<usize> = (0..path.starts.len())
        .filter(|&i| path.starts[i].at == first)
        .collect();
    let pocket_total = path
        .starts
        .iter()
        .filter(|s| s.operation == Some(0))
        .count();
    let text = app.plunge_text(&same);
    assert_eq!(text, "Operation 1 (Pocket 1): plunge 1 of 1");
    // One plunge from safe Z: the rings are linked at depth, and the later passes move
    // back without a retract (docs/specs/pocket-stay-down.md).
    assert_eq!(pocket_total, 1, "{pocket_total}");
    assert!(text.ends_with(&format!(" of {pocket_total}")), "{text}");
}

#[test]
fn reordering_changes_the_cut_order() {
    let mut app = lower_part();
    assert!(app.generate_and_wait());
    let pocket_first = first_cut(&app);
    app.move_operation(1, 0);
    assert!(
        app.toolpath.result.is_none(),
        "editing clears the toolpath until F5"
    );
    assert!(app.generate_and_wait());
    let profile_first = first_cut(&app);
    assert_ne!(pocket_first, profile_first);
    // The outline profile starts on the outline, far from the bars in the middle.
    assert!(profile_first.1.abs() > 40.0, "{profile_first:?}");
}

#[test]
fn disabled_operations_are_not_cut() {
    let mut app = lower_part();
    assert!(app.generate_and_wait());
    let all = app.toolpath.result.as_ref().unwrap().program.moves.len();
    if let Operation::Pocket(p) = &mut app.edit.as_mut().unwrap().job.operations[0] {
        p.enabled = false;
    }
    app.commit();
    assert!(app.generate_and_wait());
    assert!(app.toolpath.result.as_ref().unwrap().program.moves.len() < all);
}

#[test]
fn undo_and_redo_restore_earlier_projects() {
    let mut app = lower_part();
    assert_eq!(app.edit.as_ref().unwrap().job.operations.len(), 2);
    app.undo();
    assert_eq!(app.edit.as_ref().unwrap().job.operations.len(), 1);
    app.undo();
    assert_eq!(app.edit.as_ref().unwrap().job.operations.len(), 0);
    app.redo();
    app.redo();
    assert_eq!(app.edit.as_ref().unwrap().job.operations.len(), 2);
    // A field edit is one step.
    let before = app.edit.as_ref().unwrap().job.operations[1].depths(&[]).1;
    if let Operation::Profile(p) = &mut app.edit.as_mut().unwrap().job.operations[1] {
        p.end_depth = 5.0;
    }
    app.commit();
    app.undo();
    let Operation::Profile(p) = &app.edit.as_ref().unwrap().job.operations[1] else {
        panic!("expected the profile");
    };
    assert_eq!(p.end_depth, before);
}

#[test]
fn incomplete_projects_say_what_is_missing() {
    let mut app = ChiploadApp::default();
    app.import_dxf(&corpus("dxf/messy_2.dxf"), None);
    // Nothing selected: the side can't be told and must be chosen.
    select(&mut app, &[]);
    app.add_operation(OpKind::Profile).unwrap();
    assert!(!app.generate_and_wait());
    assert!(
        app.report
            .iter()
            .any(|l| l.contains("choose the profile side"))
    );
    assert_eq!(app.error_ops, BTreeSet::from([0]));
    let dir = temp_dir("incomplete");
    assert!(!app.save_project(&dir.join("p.chipload")));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn selections_become_shape_or_layer_selectors() {
    let mut app = ChiploadApp::default();
    app.import_dxf(&corpus("dxf/messy_2.dxf"), None);
    app.select_layer("lower");
    assert_eq!(
        app.selector_json().as_deref(),
        Some("{\"layer\": \"lower\"}")
    );
    assert!(
        app.selection_lines()[1].contains("#7"),
        "the open centreline is named"
    );
    select(&mut app, &[4]);
    let json = app.selector_json().unwrap();
    assert!(json.starts_with("{\"shapes\": ["), "{json}");
}

#[test]
fn a_job_from_before_projects_is_refused_with_advice() {
    let dir = temp_dir("old-job");
    let job = dir.join("lower.json");
    std::fs::write(&job, r#"{"schema_version": 3}"#).unwrap();
    let mut app = ChiploadApp::default();
    assert!(!app.open(&job));
    assert!(app.edit.is_none());
    assert!(
        app.report.iter().any(|l| l.contains("Chipload 0.3.0")),
        "{:?}",
        app.report
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn updating_the_drawing_keeps_operations_and_can_be_undone() {
    let mut app = lower_part();
    let before = app.edit.clone();
    assert!(app.update_from(&corpus("dxf/messy_2.dxf"), None));
    assert!(app.report[0].contains("22 unchanged"), "{:?}", app.report);
    assert_eq!(app.edit, before, "same drawing: nothing changes");
    // A different drawing: the operations' shapes are gone, so they are flagged.
    assert!(app.update_from(&corpus("dxf/simple_part.dxf"), None));
    assert_eq!(app.error_ops, BTreeSet::from([0, 1]));
    assert!(!app.generate_and_wait());
    app.undo();
    assert_eq!(app.edit, before);
    assert!(app.generate_and_wait(), "{:?}", app.report);
}

#[test]
fn old_job_versions_are_saved_as_current_projects() {
    let mut app = ChiploadApp::default();
    let dir = temp_dir("old");
    std::fs::copy(
        corpus("jobs/v4/example_job.chipload"),
        dir.join("example.chipload"),
    )
    .unwrap();
    assert!(app.open(&dir.join("example.chipload")));
    let path = dir.join("again.chipload");
    assert!(app.save_project(&path));
    assert_eq!(
        raw_schema_version(&path),
        Some(chipload_job::CURRENT_VERSION)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn unitless_drawing_asks_for_units() {
    let mut app = ChiploadApp::default();
    assert!(!app.open(&corpus("dxf/messy.dxf")));
    assert!(matches!(
        app.dialogs.prompt,
        Some(Prompt::Units(_, UnitsFor::NewProject))
    ));
    assert!(app.import_dxf(&corpus("dxf/messy.dxf"), Some(Units::Mm)));
    assert!(!app.contours.is_empty());
    let source = app.edit.as_ref().unwrap().job.drawing.dxfs[0].clone();
    assert_eq!(source.units_from, chipload_job::UnitsFrom::User);
}

#[test]
fn clicks_select_and_toggle() {
    let mut app = ChiploadApp::default();
    app.import_dxf(&corpus("dxf/messy_2.dxf"), None);
    assert_eq!(app.selector_json(), None);
    // A click selects the whole DXF; Ctrl+click leaves a contour out (dxf-whole-on-canvas.md).
    app.click(Some(4), false);
    assert!(matches!(
        app.selection,
        CanvasSelection::Whole {
            of: Source::Dxf(_),
            ..
        }
    ));
    let all = app.selected_ids().len();
    app.click(Some(6), true);
    assert_eq!(app.selected_ids().len(), all - 1);
    assert!(!app.selected_ids().contains(&6));
    // A double-click picks one contour; Ctrl+click adds and takes away others.
    app.pick_alone(4);
    app.click(Some(6), true);
    assert_eq!(app.selected_ids(), BTreeSet::from([4, 6]));
    app.click(Some(6), true);
    assert_eq!(app.selected_ids(), BTreeSet::from([4]));
    app.click(None, false);
    assert_eq!(app.selection, CanvasSelection::Nothing);
}

#[test]
fn typed_values_draw_exact_shapes() {
    // docs/specs/drawing-input.md §2.
    let mut app = drawn_part();
    app.click(None, false);
    app.start_drawing(Tool::Polyline);
    let at = egui::pos2(0.0, 0.0);
    // The first point must be absolute.
    app.start_typing("@", at);
    app.canvas_tools.typed.as_mut().unwrap().text = "@5,5".into();
    app.apply_typed((0.0, 0.0));
    assert!(
        app.canvas_tools.typed.as_ref().unwrap().refused,
        "no last point yet"
    );
    assert!(app.sketch().unwrap().points.is_empty());
    // x,y, then a length towards the cursor, then length<angle, then back to the start.
    for (text, cursor) in [
        ("200,100", (0.0, 0.0)),
        ("30", (300.0, 100.0)),
        ("20<90", (0.0, 0.0)),
        ("200,100", (0.0, 0.0)),
    ] {
        app.start_typing(text, at);
        app.apply_typed(cursor);
    }
    assert!(app.sketch().is_none(), "typing the first point closes it");
    let id = app.selected_shape().unwrap();
    assert_eq!(
        app.shape(id).unwrap().geometry,
        Geometry::Polyline {
            closed: true,
            points: vec![[200.0, 100.0], [230.0, 100.0], [230.0, 120.0]],
            bulges: vec![0.0; 3],
            radii: Vec::new(),
        }
    );
    app.commit();
    // A circle: its typed distance is the radius.
    app.start_drawing(Tool::Circle);
    app.start_typing("50,50", at);
    app.apply_typed((0.0, 0.0));
    app.start_typing("12.5", at);
    app.apply_typed((60.0, 50.0));
    let id = app.selected_shape().unwrap();
    assert_eq!(
        app.shape(id).unwrap().geometry,
        Geometry::Circle {
            center: [50.0, 50.0],
            radius: 12.5
        }
    );
}

#[test]
fn enter_draws_with_the_last_tool_and_shift_holds_the_angle() {
    let mut app = drawn_part();
    app.view.scale = 10.0;
    assert_eq!(app.canvas_tools.last_tool, None);
    app.start_drawing(Tool::Rectangle);
    app.cancel_drawing();
    assert_eq!(app.canvas_tools.last_tool, Some(Tool::Rectangle));
    app.start_drawing(Tool::Polyline);
    app.draw_click((300.0, 300.0), false);
    // Shift: 15° steps from the last click, the length on the grid (1 mm at 10 px/mm).
    assert_eq!(
        app.drawing_point((310.4, 300.3), false, true),
        (310.0, 300.0)
    );
    assert_eq!(
        app.drawing_point((300.3, 287.6), false, true),
        (300.0, 288.0)
    );
    assert!(
        app.drag.snapped.unwrap().1.is_none(),
        "no snap while Shift is held"
    );
}

#[test]
fn a_polygon_is_its_centre_and_a_corner_with_the_sides_kept() {
    // docs/specs/drawing-input.md §5.
    let mut app = drawn_part();
    app.click(None, false);
    app.canvas_tools.polygon_sides = 8;
    app.start_drawing(Tool::Polygon);
    assert_eq!(app.sketch().unwrap().sides, 8);
    app.draw_click((200.0, 50.0), false);
    app.draw_click((200.0, 60.0), false);
    let id = app.selected_shape().unwrap();
    let Geometry::Polygon {
        center,
        radius,
        sides,
        angle,
        ..
    } = app.shape(id).unwrap().geometry
    else {
        panic!()
    };
    assert_eq!((center, radius, sides), ([200.0, 50.0], 10.0, 8));
    assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    // The next polygon starts with eight sides too.
    app.start_drawing(Tool::Polygon);
    assert_eq!(app.sketch().unwrap().sides, 8);
}

#[test]
fn a_star_is_drawn_with_the_polygon_tool_three_ways() {
    // docs/specs/star.md §5.
    use egui_kittest::kittest::Queryable;
    let mut app = drawn_part();
    app.click(None, false);
    app.canvas_tools.polygon_sides = 5;
    app.canvas_tools.star = true;
    app.canvas_tools.star_ratio = 0.5;
    // Its centre and a point.
    app.start_drawing(Tool::Polygon);
    app.draw_click((200.0, 50.0), false);
    app.draw_click((200.0, 70.0), false);
    let id = app.selected_shape().unwrap();
    assert!(matches!(
        app.shape(id).unwrap().geometry,
        Geometry::Polygon { radius, sides: 5, inner: Some(i), .. } if radius == 20.0 && i == 10.0
    ));
    // Its centre and an inner corner: that is the inner radius.
    app.start_drawing(Tool::PolygonSide);
    app.draw_click((300.0, 50.0), false);
    app.draw_click((300.0, 60.0), false);
    let id = app.selected_shape().unwrap();
    assert!(matches!(
        app.shape(id).unwrap().geometry,
        Geometry::Polygon { radius, inner: Some(i), .. } if radius == 20.0 && i == 10.0
    ));
    // Two points next to each other.
    app.start_drawing(Tool::PolygonEdge);
    app.draw_click((400.0, 50.0), false);
    app.draw_click((420.0, 50.0), false);
    let id = app.selected_shape().unwrap();
    let Geometry::Polygon {
        inner: Some(i),
        radius,
        ..
    } = app.shape(id).unwrap().geometry
    else {
        panic!()
    };
    assert!((i - radius / 2.0).abs() < 1e-9);
    // Its form names it and shows the inner radius and ratio.
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(400.0, 1200.0))
        .build_ui_state(|ui, app: &mut ChiploadApp| app.properties_panel(ui), app);
    harness.run();
    let title = format!("Star S{id}");
    assert!(harness.query_by_value(&title).is_some() || harness.query_by_label(&title).is_some());
    assert!(harness.query_by_value("Inner radius").is_some());
    assert!(harness.query_by_value("Ratio").is_some());
}

#[test]
fn a_length_label_takes_a_typed_length() {
    // docs/specs/drawing-input.md §6: the triangle S3's first side, 30 mm, made 40.
    use chipload_job::edit::Dimension;
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([3].into());
    app.start_typing_dimension(Dimension::Segment(0), 30.0, egui::pos2(0.0, 0.0));
    assert_eq!(app.canvas_tools.typed.as_ref().unwrap().text, "30");
    app.canvas_tools.typed.as_mut().unwrap().text = "40".into();
    app.apply_typed((0.0, 0.0));
    assert!(app.canvas_tools.typed.is_none());
    let Geometry::Polyline { points, .. } = &app.shape(3).unwrap().geometry else {
        panic!()
    };
    assert_eq!(points[..2], [[110.0, 65.0], [150.0, 65.0]]);
    // A length that can't be: the entry stays, refused.
    app.start_typing_dimension(Dimension::Segment(0), 40.0, egui::pos2(0.0, 0.0));
    app.canvas_tools.typed.as_mut().unwrap().text = "0".into();
    app.apply_typed((0.0, 0.0));
    assert!(app.canvas_tools.typed.as_ref().unwrap().refused);
}

#[test]
fn the_offset_tool_offsets_the_selection_to_the_cursor() {
    // docs/specs/drawing-editing.md §2: the circle S2 (r 12 at (75, 80)).
    use super::modify::ModifyTool;
    use chipload_pipeline::drawing_edit::OffsetSide;
    let mut app = drawn_part();
    app.view.scale = 10.0; // the grid is 1 mm
    app.start_modify(ModifyTool::Offset);
    // Nothing selected: a click on the circle selects it.
    let circle = contour_of(&app, 2);
    app.offset_click(Some(circle), (87.0, 80.0), false, false);
    assert_eq!(app.selected_drawn(), [2]);
    // 3.2 mm outside the circle: 3 mm on the grid.
    assert_eq!(
        app.offset_for_cursor((90.2, 80.0), false),
        Some((3.0, OffsetSide::Outside))
    );
    app.offset_click(None, (90.2, 80.0), false, false);
    assert_eq!(
        app.shape(4).unwrap().geometry,
        Geometry::Circle {
            center: [75.0, 80.0],
            radius: 15.0
        }
    );
    assert_eq!(app.selected_drawn(), [4], "the new shape is selected");
    app.commit();
    // Typed: 2 mm, inside (the cursor is inside the circle).
    app.start_typing("2", egui::pos2(0.0, 0.0));
    app.apply_typed((75.0, 80.0));
    assert!(app.canvas_tools.typed.is_none());
    assert!(matches!(
        app.shape(5).unwrap().geometry,
        Geometry::Circle { radius, .. } if radius == 13.0
    ));
    app.cancel_modify();
    assert!(app.modify().is_none());
}

#[test]
fn the_corner_tools_round_or_cut_the_clicked_corner() {
    // docs/specs/drawing-editing.md §3: the triangle S3 (110, 65), (140, 65), (125, 95).
    use super::modify::ModifyTool;
    let mut app = drawn_part();
    app.view.scale = 10.0;
    app.start_modify(ModifyTool::Fillet);
    app.canvas_tools.fillet_radius = 2.0;
    // A click on the triangle selects it; then a click by its first corner rounds it.
    app.modify_click(
        Some(contour_of(&app, 3)),
        (125.0, 65.0),
        false,
        (false, false),
    );
    assert_eq!(app.selected_drawn(), [3]);
    assert_eq!(app.corner_at((110.2, 65.1)).map(|c| c.1), Some(0));
    app.modify_click(None, (110.2, 65.1), false, (false, false));
    // The corner keeps its point and gets the radius (docs/specs/polyline-radii.md).
    let Geometry::Polyline { points, radii, .. } = &app.shape(3).unwrap().geometry else {
        panic!("a triangle with a rounded corner is a polyline")
    };
    assert_eq!((points.len(), radii.as_slice()), (3, &[2.0, 0.0, 0.0][..]));
    app.commit();
    // Chamfer, Shift: the two corners left are cut.
    app.start_modify(ModifyTool::Chamfer);
    app.canvas_tools.chamfer_distance = 1.0;
    app.modify_click(None, (0.0, 0.0), false, (false, true));
    let Geometry::Polyline { points, radii, .. } = &app.shape(3).unwrap().geometry else {
        panic!()
    };
    assert_eq!(points.len(), 5);
    assert_eq!(radii[0], 2.0, "the rounded corner stays rounded");
}

#[test]
fn trim_extend_and_break_work_on_the_shape_clicked() {
    // docs/specs/drawing-editing.md §4, on lines drawn away from the sample's shapes.
    use super::modify::ModifyTool;
    let mut app = drawn_part();
    let line = |app: &mut ChiploadApp, a: [f64; 2], b: [f64; 2]| {
        let id = app
            .add_drawn(Geometry::straight_polyline(false, vec![a, b]))
            .unwrap();
        app.commit();
        id
    };
    let a = line(&mut app, [200.0, 150.0], [240.0, 150.0]);
    let _wall = line(&mut app, [220.0, 140.0], [220.0, 160.0]);
    let short = line(&mut app, [200.0, 170.0], [210.0, 170.0]);
    let _far = line(&mut app, [230.0, 165.0], [230.0, 175.0]);
    let points = |app: &ChiploadApp, id: u64| match &app.shape(id).unwrap().geometry {
        Geometry::Polyline { points, .. } => points.clone(),
        other => panic!("{other:?}"),
    };
    // Trim: the part of A beyond the wall goes.
    app.start_modify(ModifyTool::Trim);
    let picked = Some(contour_of(&app, a));
    assert!(!app.on_shape_preview(picked, (230.0, 150.0)).0.is_empty());
    app.modify_click(picked, (230.0, 150.0), false, (false, false));
    assert_eq!(points(&app, a), [[200.0, 150.0], [220.0, 150.0]]);
    app.commit();
    // Extend: the short line's right end grows to the far line.
    app.start_modify(ModifyTool::Extend);
    app.modify_click(
        Some(contour_of(&app, short)),
        (209.0, 170.0),
        false,
        (false, false),
    );
    assert_eq!(points(&app, short), [[200.0, 170.0], [230.0, 170.0]]);
    app.commit();
    // Break: A splits in two at the point clicked; the first part keeps its id.
    app.start_modify(ModifyTool::Break);
    let before = app.edit.as_ref().unwrap().job.drawing.shapes.len();
    app.modify_click(
        Some(contour_of(&app, a)),
        (210.0, 150.3),
        false,
        (false, false),
    );
    assert_eq!(points(&app, a), [[200.0, 150.0], [210.0, 150.0]]);
    assert_eq!(
        app.edit.as_ref().unwrap().job.drawing.shapes.len(),
        before + 1
    );
}

#[test]
fn union_and_intersect_act_on_the_selection_and_subtract_on_the_shape_clicked() {
    // docs/specs/drawing-editing.md §5. S1 a rectangle round S2 (circle at 75,80 r 12).
    use super::modify::ModifyTool;
    let mut app = drawn_part();
    let circle = |app: &mut ChiploadApp, x: f64, r: f64| {
        let id = app
            .add_drawn(Geometry::Circle {
                center: [x, 80.0],
                radius: r,
            })
            .unwrap();
        app.commit();
        id
    };
    let kind = |app: &ChiploadApp, id: u64| app.shape(id).map(chipload_job::Shape::kind_name);
    // Union needs two shapes selected; S2 takes the joined outline, the other goes.
    let bump = circle(&mut app, 87.0, 5.0);
    app.selection = CanvasSelection::Shapes([2].into());
    assert!(!app.modify_ready(ModifyTool::Union));
    app.selection = CanvasSelection::Shapes([2, bump].into());
    assert!(app.modify_ready(ModifyTool::Union));
    app.start_modify(ModifyTool::Union);
    assert_eq!(kind(&app, 2), Some("polyline"));
    assert!(app.shape(bump).is_none());
    assert_eq!(app.modify(), None);
    app.commit();
    // Subtract: the selected circle cut out of the rectangle clicked; the tool ends.
    let notch = circle(&mut app, 160.0, 10.0);
    app.selection = CanvasSelection::Shapes([notch].into());
    app.start_modify(ModifyTool::Subtract);
    let picked = Some(contour_of(&app, 1));
    assert!(!app.on_shape_preview(picked, (40.0, 60.0)).0.is_empty());
    app.modify_click(picked, (40.0, 60.0), false, (false, false));
    assert_eq!(kind(&app, 1), Some("polyline"));
    assert!(app.shape(notch).is_none());
    assert_eq!(app.modify(), None);
}

#[test]
fn the_array_tools_preview_their_copies_and_create_them() {
    // docs/specs/drawing-editing.md §6: S2 a circle at 75,80.
    use super::modify::ModifyTool;
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([2].into());
    let count = |app: &ChiploadApp| app.edit.as_ref().unwrap().job.drawing.shapes.len();
    // A grid: three columns, the preview shows the two copies.
    app.start_modify(ModifyTool::Array);
    app.canvas_tools.array.columns = 3;
    app.canvas_tools.array.dx = 30.0;
    assert_eq!(app.array_outlines().len(), 2);
    assert!(app.create_array());
    assert_eq!(count(&app), 5);
    assert_eq!(app.modify(), None);
    app.commit();
    // Polar: a click sets the centre (snapped to the grid), four round it.
    app.selection = CanvasSelection::Shapes([2].into());
    app.start_modify(ModifyTool::PolarArray);
    app.modify_click(None, (100.0, 80.0), false, (false, false));
    assert_eq!(app.canvas_tools.array.center, (100.0, 80.0));
    app.canvas_tools.array.count = 4;
    assert_eq!(app.array_outlines().len(), 3);
    assert!(app.create_array());
    assert_eq!(count(&app), 8);
}

#[test]
fn the_selection_aligns_and_distributes_its_shapes() {
    // docs/specs/drawing-editing.md §7: S2 a circle at 75,80 r 12, S3 a triangle from
    // 110,65 to 140,95.
    use super::modify::Arrange;
    use chipload_pipeline::drawing_edit::AlignTo;
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([2, 3].into());
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Bottom)));
    assert!(matches!(
        app.shape(2).unwrap().geometry,
        Geometry::Circle { center, .. } if center == [75.0, 77.0]
    ));
    app.commit();
    // Distributing needs three; one shape aligns to the stock only.
    assert!(!app.arrange_selected(Arrange::Distribute(true)));
    app.selection = CanvasSelection::Shapes([2].into());
    assert!(!app.arrange_selected(Arrange::Align(AlignTo::Left)));
    app.canvas_tools.align_to_stock = true;
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Left)));
}

#[test]
fn the_shape_picked_first_stays_put_through_aligns_one_after_another() {
    // docs/specs/align-first.md, the user's report (2026-11-08): S3 (the triangle, 110,65
    // to 140,95) picked first, then S2 (the circle at 75,80 r 12) added: left, then
    // centre, and S3 never moves, though S2 has the lower id.
    use super::modify::Arrange;
    use chipload_pipeline::drawing_edit::AlignTo;
    let mut app = drawn_part();
    let bounds = |app: &ChiploadApp, id: u64| {
        chipload_pipeline::shapes::shapes_bounds(&app.edit.as_ref().unwrap().job, &[id]).unwrap()
    };
    let triangle = bounds(&app, 3);
    app.click(Some(contour_of(&app, 3)), false);
    app.track_first_picked();
    app.click(Some(contour_of(&app, 2)), true);
    assert_eq!(app.selection, CanvasSelection::Shapes([2, 3].into()));
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Left)));
    app.commit();
    assert_eq!(bounds(&app, 3), triangle);
    assert!((bounds(&app, 2).0.0 - 110.0).abs() < 1e-9);
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Centre)));
    app.commit();
    assert_eq!(bounds(&app, 3), triangle, "still S3 stays");
    let circle = bounds(&app, 2);
    assert!(((circle.0.0 + circle.1.0) / 2.0 - 125.0).abs() < 1e-9);
    // A selection made anew all at once (as a box drag makes it) has no first: the box
    // round them all.
    app.selection = CanvasSelection::Nothing;
    app.track_first_picked();
    app.selection = CanvasSelection::Shapes([2, 3].into());
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Bottom)));
    assert!(
        (bounds(&app, 2).0.1 - 65.0).abs() < 1e-9,
        "S2 down to S3's bottom"
    );
}

#[test]
fn svgs_open_and_a_file_in_pixels_asks_for_its_pixels_per_inch() {
    // docs/specs/svg-import.md §7, §10.
    let mut app = ChiploadApp::default();
    assert!(app.open(&corpus("svg/badge_layers.svg")));
    assert!(app.accept_new_project());
    assert_eq!(app.contours.len(), 3);
    // Dropped on the open project: a second drawing file, which asks first.
    assert!(app.drop_files(&[corpus("svg/pixels.svg")]));
    assert!(matches!(
        &app.dialogs.prompt,
        Some(Prompt::PxPerInch(_, UnitsFor::Add, typed)) if typed == "96"
    ));
    assert!(app.add_file_from(&corpus("svg/pixels.svg"), None, Some(96.0)));
    let files = &app.edit.as_ref().unwrap().job.drawing.dxfs;
    assert_eq!(files.len(), 2);
    assert_eq!(files[1].px_per_inch, Some(96.0));
    // Colours as layers: the red plate, the blue hole.
    let layers: BTreeSet<&str> = app
        .edit
        .as_ref()
        .unwrap()
        .job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.dxf() == Some(2))
        .map(|s| s.layer.as_str())
        .collect();
    assert_eq!(layers, BTreeSet::from(["#0000ff", "#ff0000"]));
}

#[test]
fn the_drawing_is_exported_as_a_dxf_with_its_choices() {
    // docs/specs/dxf-export.md §A6. S1 rectangle, S2 circle, S3 triangle.
    let mut app = drawn_part();
    app.ask_export_dxf();
    assert_eq!(app.dialogs.prompt, Some(Prompt::ExportDxf));
    let dir = std::env::temp_dir().join("chipload-gui-export-dxf");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("part.dxf");
    let read_back = |path: &Path| {
        chipload_dxf::shapes_from_dxf_bytes(&std::fs::read(path).unwrap(), "x", None, 1.0)
            .unwrap()
            .shapes
            .len()
    };
    assert!(app.export_dxf(&path));
    assert_eq!(read_back(&path), 3);
    // Only the selection.
    app.selection = CanvasSelection::Shapes([2].into());
    app.dxf_export.selection = true;
    assert!(app.export_dxf(&path));
    assert_eq!(read_back(&path), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn k_draws_construction_geometry_and_toggles_the_selection() {
    // docs/specs/dxf-export.md §B2.
    let mut app = drawn_part();
    app.start_drawing(Tool::Circle);
    app.toggle_construction();
    assert!(app.canvas_tools.construction_mode);
    let id = app
        .add_drawn(Geometry::Circle {
            center: [10.0, 10.0],
            radius: 3.0,
        })
        .unwrap();
    assert!(app.shape(id).unwrap().construction);
    app.commit();
    // No tool, a shape selected: K makes it construction, and again ordinary.
    app.end_tool();
    app.selection = CanvasSelection::Shapes([3].into());
    app.toggle_construction();
    assert!(app.shape(3).unwrap().construction);
    app.commit();
    app.toggle_construction();
    assert!(!app.shape(3).unwrap().construction);
}

#[test]
fn clicking_a_shape_shows_the_shape_not_the_open_operation() {
    // The user, 2026-10-28: with an operation open, a shape couldn't be picked for editing.
    let mut app = drawn_part();
    app.selection = CanvasSelection::Shapes([1].into());
    let op = app.add_operation(OpKind::Profile).unwrap();
    assert_eq!(app.focus, Focus::Op(op));
    app.click(Some(contour_of(&app, 2)), false);
    assert_eq!(app.focus, Focus::Selection);
    assert_eq!(app.selected_shape(), Some(2));
    // Opened again, the operation can take the picked shape with Use selection.
    app.focus = Focus::Op(op);
    assert_eq!(app.selection, CanvasSelection::Shapes([2].into()));
}

#[test]
fn a_new_project_without_operations_has_no_problem() {
    // The user, 2026-10-28: "of course there are no operations when I just started".
    let mut app = ChiploadApp::default();
    assert!(app.import_dxf(&corpus("dxf/simple_part.dxf"), None));
    assert!(app.problems.is_empty(), "{:?}", app.problems);
}

#[test]
fn without_operations_nothing_is_generated_and_nothing_is_said() {
    // The user, 2026-11-03: "We should not generate if there are no operations".
    let mut app = ChiploadApp::default();
    assert!(app.import_dxf(&corpus("dxf/simple_part.dxf"), None));
    assert!(!app.can_generate());
    assert!(!app.generate());
    assert!(
        !app.report.iter().any(|l| l.contains("no operations")),
        "{:?}",
        app.report
    );
    // Generated, then the last operation deleted: the old toolpath goes, quietly.
    select(&mut app, &[1]);
    app.add_operation(OpKind::Profile).unwrap();
    assert!(app.generate_and_wait(), "{:?}", app.report);
    app.edit.as_mut().unwrap().remove(0);
    app.commit();
    assert!(!app.generate());
    assert!(app.toolpath.result.is_none() && app.scene.toolpath.is_none());
    assert!(!app.report.iter().any(|l| l.contains("no operations")));
}

/// docs/specs/edit-and-simulate.md §5: a shape no operation selects changes nothing that is
/// cut, so the toolpath stands; one an operation selects, or one that moves a board that
/// fits its drawing or reaches outside the stock, needs a new one.
#[test]
fn a_shape_no_operation_selects_keeps_the_toolpath() {
    let mut app = drawn_part();
    assert!(app.generate_and_wait());
    let fresh = |app: &ChiploadApp| {
        app.toolpath.result.is_some()
            && app.toolpath.changed_at.is_none()
            && app.toolpath.running.is_none()
    };
    assert!(fresh(&app));
    // A circle on the stock that no operation cuts (they select shapes 1, 2 and 3).
    let circle = Geometry::Circle {
        center: [250.0, 180.0],
        radius: 5.0,
    };
    let id = app.add_drawn(circle.clone()).unwrap();
    app.commit();
    assert!(fresh(&app), "nothing to generate");
    // Undone: the same.
    app.undo();
    assert!(fresh(&app));
    app.redo();
    assert!(fresh(&app));
    // Now an operation cuts it: generated again.
    if let Operation::Profile(p) = &mut app.edit.as_mut().unwrap().job.operations[1] {
        p.select.shapes = Some(vec![1, id]);
    }
    app.commit();
    assert!(app.toolpath.result.is_none() && app.toolpath.changed_at.is_some());
    assert!(app.generate_and_wait());
    // A shape off the stock: the "outside the stock" note changes, so a new run.
    app.add_drawn(Geometry::Circle {
        center: [400.0, 100.0],
        radius: 5.0,
    });
    app.commit();
    assert!(app.toolpath.changed_at.is_some(), "outside the stock");
    // A board that fits its drawing grows with a new shape, and a zero on its corner moves.
    let mut app = drawn_part();
    let stock = app.edit.as_mut().unwrap().job.stock_mut();
    stock.origin = chipload_job::StockOrigin::Drawing;
    stock.fit = Some(10.0);
    app.commit();
    assert!(app.generate_and_wait());
    app.add_drawn(Geometry::Circle {
        center: [10.0, 210.0],
        radius: 30.0,
    });
    app.commit();
    assert!(app.toolpath.changed_at.is_some(), "the board grew");
}

#[test]
fn the_shapes_key_goes_through_its_variants_until_the_first_click() {
    let mut app = drawn_part();
    let tool = |app: &ChiploadApp| app.sketch().map(|s| s.tool);
    app.draw_shape(Tool::Rectangle);
    assert_eq!(tool(&app), Some(Tool::Rectangle));
    app.draw_shape(Tool::Rectangle);
    assert_eq!(tool(&app), Some(Tool::RectangleCentre));
    app.draw_shape(Tool::Rectangle);
    assert_eq!(tool(&app), Some(Tool::RectangleAligned));
    // After the first click the key leaves the rectangle being drawn alone.
    app.draw_click((200.0, 10.0), false);
    app.draw_shape(Tool::Rectangle);
    assert_eq!(tool(&app), Some(Tool::RectangleAligned));
    assert_eq!(app.sketch().unwrap().points.len(), 1);
    app.draw_click((240.0, 10.0), false);
    app.draw_click((230.0, 25.0), false);
    assert!(matches!(
        app.shape(app.selected_shape().unwrap()).unwrap().geometry,
        Geometry::Rectangle {
            length: 40.0,
            width: 15.0,
            ..
        }
    ));
    app.commit();
    // The variant stays the rectangle's: its button and key start it next time.
    assert_eq!(app.variant_in_use(Tool::Rectangle), Tool::RectangleAligned);
    app.draw_shape(Tool::Circle);
    app.draw_shape(Tool::Rectangle);
    assert_eq!(tool(&app), Some(Tool::RectangleAligned));
    // A shape with one way: its key starts it afresh, as before.
    app.draw_shape(Tool::Polyline);
    app.draw_click((200.0, 50.0), false);
    app.draw_shape(Tool::Polyline);
    assert_eq!(app.sketch().unwrap().points.len(), 0);
    // C goes round the circles the same way.
    app.draw_shape(Tool::Circle);
    assert_eq!(tool(&app), Some(Tool::Circle));
    app.draw_shape(Tool::Circle);
    app.draw_shape(Tool::Circle);
    assert_eq!(tool(&app), Some(Tool::CircleThreePoints));
    // A and N too.
    app.draw_shape(Tool::Arc);
    app.draw_shape(Tool::Arc);
    assert_eq!(tool(&app), Some(Tool::ArcCentre));
    app.draw_shape(Tool::Polygon);
    app.draw_shape(Tool::Polygon);
    app.draw_shape(Tool::Polygon);
    assert_eq!(tool(&app), Some(Tool::PolygonEdge));
}

#[test]
fn the_r_key_cycles_the_rectangles() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(|_| drawn_part());
    harness.run();
    harness.key_press(egui::Key::R);
    harness.run();
    assert_eq!(
        harness.state().sketch().map(|s| s.tool),
        Some(Tool::Rectangle)
    );
    harness.key_press(egui::Key::R);
    harness.run();
    assert_eq!(
        harness.state().sketch().map(|s| s.tool),
        Some(Tool::RectangleCentre)
    );
}

#[test]
fn the_b_key_draws_a_spline() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(|_| drawn_part());
    harness.run();
    harness.key_press(egui::Key::B);
    harness.run();
    assert_eq!(harness.state().sketch().map(|s| s.tool), Some(Tool::Spline));
    let app = harness.state_mut();
    for p in [(200.0, 10.0), (220.0, 30.0), (240.0, 15.0)] {
        app.draw_click(p, false);
    }
    app.finish_drawing();
    let id = app.selected_shape().unwrap();
    assert!(matches!(
        app.shape(id).unwrap().geometry,
        Geometry::Spline { closed: false, .. }
    ));
}

/// docs/specs/ellipse.md §2: E draws an ellipse by its box, E again by its centre; once
/// drawn, it is selected and shows its centre, axis and turn handles.
#[test]
fn the_e_key_draws_an_ellipse() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(|_| drawn_part());
    harness.run();
    harness.key_press(egui::Key::E);
    harness.run();
    assert_eq!(
        harness.state().sketch().map(|s| s.tool),
        Some(Tool::Ellipse)
    );
    harness.key_press(egui::Key::E);
    harness.run();
    assert_eq!(
        harness.state().sketch().map(|s| s.tool),
        Some(Tool::EllipseCentre)
    );
    let app = harness.state_mut();
    app.draw_click((300.0, 50.0), false);
    app.draw_click((340.0, 70.0), false);
    let id = app.selected_shape().unwrap();
    assert_eq!(
        app.shape(id).unwrap().geometry,
        Geometry::Ellipse {
            center: [300.0, 50.0],
            length: 80.0,
            width: 40.0,
            angle: 0.0,
        }
    );
    let handles: Vec<_> = chipload_job::edit::handles(&app.shape(id).unwrap().geometry, 5.0)
        .into_iter()
        .map(|(h, _)| h)
        .collect();
    use chipload_job::edit::Handle;
    assert_eq!(
        handles,
        [
            Handle::Center,
            Handle::Axis(0),
            Handle::Axis(1),
            Handle::Rotate
        ]
    );
}

#[test]
fn the_mirror_tool_mirrors_about_two_clicks_or_a_clicked_line() {
    // docs/specs/drawing-improvements.md §1. S2 is a circle r 12.
    use super::super::modify::ModifyTool;
    let mut app = drawn_part();
    let center = |app: &ChiploadApp, id: u64| match app.shape(id).unwrap().geometry {
        Geometry::Circle { center, .. } => center,
        _ => panic!("a circle"),
    };
    let was = center(&app, 2);
    let count = app.edit.as_ref().unwrap().job.drawing.shapes.len();
    app.start_modify(ModifyTool::Mirror);
    // Nothing selected: a click picks the shape.
    let circle = contour_of(&app, 2);
    app.mirror_click(Some(circle), (was[0] + 12.0, was[1]), false, (true, false));
    assert_eq!(app.selected_drawn(), [2]);
    // Two clicks on empty canvas: the vertical line x = 500, the circle copied across it.
    app.mirror_click(None, (500.0, 0.0), false, (true, false));
    assert_eq!(app.canvas_tools.mirror.from, Some((500.0, 0.0)));
    app.mirror_click(None, (500.0, 50.0), false, (true, false));
    assert!(app.modify().is_none(), "the tool ends after mirroring");
    let shapes = &app.edit.as_ref().unwrap().job.drawing.shapes;
    assert_eq!(shapes.len(), count + 1);
    let copy = shapes.last().unwrap().id;
    assert_eq!(center(&app, copy), [1000.0 - was[0], was[1]]);
    assert_eq!(center(&app, 2), was, "the original stays");
    // In place, about a line given straight to apply: ids kept, one undo step.
    app.canvas_tools.mirror.keep = false;
    app.selection = CanvasSelection::Shapes([2].into_iter().collect());
    assert!(app.apply_mirror((0.0, 100.0), (10.0, 100.0)));
    assert_eq!(center(&app, 2), [was[0], 200.0 - was[1]]);
    app.undo();
    assert_eq!(center(&app, 2), was);
    // A click on the body of a straight line (not on one of its points) mirrors about it.
    app.canvas_tools.mirror.keep = true;
    let line = app
        .add_drawn(chipload_job::Geometry::straight_polyline(
            false,
            vec![[300.0, -10.0], [300.0, 200.0]],
        ))
        .unwrap();
    app.commit();
    app.selection = CanvasSelection::Shapes([2].into_iter().collect());
    app.start_modify(ModifyTool::Mirror);
    let on_line = contour_of(&app, line);
    app.mirror_click(Some(on_line), (300.0, 33.3), false, (false, false));
    let shapes = &app.edit.as_ref().unwrap().job.drawing.shapes;
    let copy = shapes.last().unwrap().id;
    assert_eq!(center(&app, copy), [600.0 - was[0], was[1]]);
}

#[test]
fn fillet_rounds_a_corner_unselected_and_joins_two_lines_with_two_clicks() {
    // docs/specs/fillet-between-shapes.md §5, decision 7.
    use super::modify::ModifyTool;
    let mut app = drawn_part();
    app.view.scale = 10.0;
    app.start_modify(ModifyTool::Fillet);
    app.canvas_tools.fillet_radius = 2.0;
    // The triangle's corner, nothing selected first.
    assert_eq!(app.selected_drawn(), Vec::<u64>::new());
    app.modify_click(None, (110.2, 65.1), false, (false, false));
    let Geometry::Polyline { radii, .. } = &app.shape(3).unwrap().geometry else {
        panic!("the triangle, a polyline now");
    };
    assert_eq!(radii.as_slice(), &[2.0, 0.0, 0.0]);
    app.commit();
    // Two lines away from the sample's shapes.
    let line = |app: &mut ChiploadApp, a: [f64; 2], b: [f64; 2]| {
        let id = app
            .add_drawn(Geometry::straight_polyline(false, vec![a, b]))
            .unwrap();
        app.commit();
        id
    };
    let a = line(&mut app, [200.0, 150.0], [240.0, 150.0]);
    let b = line(&mut app, [220.0, 140.0], [220.0, 180.0]);
    app.start_modify(ModifyTool::Fillet);
    app.canvas_tools.fillet_radius = 2.0;
    // The first pick, then Esc forgets it; picked again, the second click joins them.
    app.modify_click(
        Some(contour_of(&app, a)),
        (235.0, 150.0),
        false,
        (false, false),
    );
    assert_eq!(app.canvas_tools.between.map(|p| p.0), Some(a));
    let (lines, _) = app.corner_tool_preview(Some(contour_of(&app, b)), (220.0, 170.0), false);
    assert!(
        !lines.is_empty(),
        "the round previewed before the second click"
    );
    assert!(app.forget_between_pick());
    assert!(app.canvas_tools.between.is_none());
    app.modify_click(
        Some(contour_of(&app, a)),
        (235.0, 150.0),
        false,
        (false, false),
    );
    app.modify_click(
        Some(contour_of(&app, b)),
        (220.0, 170.0),
        false,
        (false, false),
    );
    assert!(app.canvas_tools.between.is_none());
    assert!(app.shape(b).is_none(), "joined into the first");
    let Geometry::Polyline { points, radii, .. } = &app.shape(a).unwrap().geometry else {
        panic!("one polyline");
    };
    assert_eq!(points.len(), 3);
    assert_eq!(points[1], [220.0, 150.0]);
    assert_eq!(radii.as_slice(), &[0.0, 2.0, 0.0]);
    // One undo step brings both lines back.
    app.undo();
    assert!(app.shape(b).is_some());
}

#[test]
fn a_and_l_switch_a_polylines_sides_and_a_shapes_end_gives_the_first_arc_its_direction() {
    // docs/specs/polyline-tangent-arcs.md §3.
    let mut app = drawn_part();
    let line = app
        .add_drawn(Geometry::straight_polyline(
            false,
            vec![[200.0, 150.0], [240.0, 150.0]],
        ))
        .unwrap();
    app.commit();
    app.start_drawing(crate::draw::Tool::Polyline);
    // Before the first point A and L are the tools' keys.
    assert!(!app.set_polyline_arcs(true));
    // Started on the line's end: the first side can already be an arc, on along +X.
    app.draw_click((240.0, 150.0), false);
    assert!(app.set_polyline_arcs(true));
    let sketch = app.sketch().unwrap();
    assert_eq!(sketch.start_heading, Some(0.0));
    assert!(sketch.drawing_arc());
    app.draw_click((260.0, 170.0), false);
    assert!(app.set_polyline_arcs(false));
    app.draw_click((260.0, 200.0), false);
    app.finish_drawing();
    let id = app
        .edit
        .as_ref()
        .unwrap()
        .job
        .drawing
        .shapes
        .iter()
        .map(|s| s.id)
        .max()
        .unwrap();
    assert_ne!(id, line);
    let Geometry::Polyline { bulges, .. } = &app.shape(id).unwrap().geometry else {
        panic!("the new polyline");
    };
    assert!((bulges[0] - (2f64.sqrt() - 1.0)).abs() < 1e-9, "{bulges:?}");
    assert_eq!(bulges[1], 0.0);
}

#[test]
fn a_polyline_closed_by_another_is_still_edited_alone() {
    // The user, 2026-11-23: an open polyline closed by a second one chains into one
    // outline; the one clicked keeps its handles and form.
    let mut app = drawn_part();
    app.click(None, false);
    app.start_drawing(Tool::Polyline);
    for p in [(200.0, 100.0), (240.0, 100.0), (240.0, 130.0)] {
        app.draw_click(p, false);
    }
    app.finish_drawing();
    app.commit();
    app.start_drawing(Tool::Polyline);
    for p in [(240.0, 130.0), (200.0, 130.0), (200.0, 100.0)] {
        app.draw_click(p, false);
    }
    app.finish_drawing();
    app.commit();
    let (first, second) = (4, 5);
    let outline = contour_of(&app, first);
    assert_eq!(contour_of(&app, second), outline, "one outline");
    assert!(
        app.contours
            .iter()
            .find(|c| c.id == outline)
            .unwrap()
            .closed
    );
    // A click on the second's top line: the outline is selected, the second is edited.
    app.clicked_shape = app.shape_at(outline, (220.0, 130.5));
    app.click(Some(outline), false);
    assert_eq!(app.selected_shape(), Some(second));
    assert!(!app.shape_handles().is_empty());
    // And on the first's right side.
    app.clicked_shape = app.shape_at(outline, (239.5, 115.0));
    app.click(Some(outline), false);
    assert_eq!(app.selected_shape(), Some(first));
}

/// The circle and the ellipse share a ribbon button: the one drawn last shows, and its
/// arrow's menu offers both shapes' ways to draw.
#[test]
fn the_circle_and_ellipse_share_a_ribbon_button() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .build_eframe(|_| drawn_part());
    harness.run();
    assert!(harness.query_by_label("Circle").is_some());
    assert!(harness.query_by_label("Ellipse").is_none());
    harness.get_by_label("Circle").click_secondary();
    harness.run();
    harness.get_by_label("Centre and corner").click();
    harness.run();
    assert_eq!(
        harness.state().sketch().map(|s| s.tool),
        Some(Tool::EllipseCentre)
    );
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(harness.query_by_label("Ellipse").is_some());
    assert!(harness.query_by_label("Circle").is_none());
    harness.get_by_label("Ellipse").click();
    harness.run();
    assert_eq!(
        harness.state().sketch().map(|s| s.tool),
        Some(Tool::EllipseCentre),
        "the way it was drawn last"
    );
}

#[test]
fn a_negative_fillet_radius_coves_a_corner() {
    // docs/specs/coves-segments-anchors.md §1.3: the triangle's corner, a 2 mm cove.
    use super::modify::ModifyTool;
    let mut app = drawn_part();
    app.view.scale = 10.0;
    app.start_modify(ModifyTool::Fillet);
    app.canvas_tools.fillet_radius = -2.0;
    app.modify_click(None, (110.2, 65.1), false, (false, false));
    let shape = app.shape(3).unwrap();
    let Geometry::Polyline { radii, .. } = &shape.geometry else {
        panic!("the triangle, a polyline");
    };
    assert_eq!(radii.as_slice(), &[-2.0, 0.0, 0.0]);
    // The cove's arc is centred on the corner.
    assert!(shape.segments().iter().any(|s| matches!(
        s,
        chipload_job::PathSegment::Arc(a) if a.center == [110.0, 65.0] && (a.radius - 2.0).abs() < 1e-9
    )));
}
