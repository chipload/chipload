// SPDX-License-Identifier: GPL-3.0-or-later
//! Texts in the app (docs/specs/text.md §5, §8).
use chipload_core::chain::ShapeFrom;

use super::*;

/// A new project with a 60° V-bit as tool 2, and a text placed at (20, 30).
fn with_text() -> (ChiploadApp, u64) {
    let mut app = ChiploadApp::default();
    app.new_project();
    app.edit
        .as_mut()
        .unwrap()
        .job
        .tools
        .push(chipload_job::Tool {
            id: 2,
            name: None,
            library_uid: None,
            kind: ToolType::Vbit,
            diameter: 12.7,
            flutes: Some(2),
            center_cutting: Some(true),
            rpm: Some(18000.0),
            angle: Some(60.0_f64.to_radians()),
            tip_diameter: Some(0.2),
            corner_radius: None,
        });
    app.commit();
    app.start_text();
    assert!(app.placing_text());
    let id = app.place_text_at((20.0, 30.0)).unwrap();
    (app, id)
}

fn texts(app: &ChiploadApp) -> &[chipload_job::Text] {
    &app.edit.as_ref().unwrap().job.drawing.texts
}

#[test]
fn draw_text_places_a_text_opened_and_selected_as_one_undo_step() {
    let (mut app, id) = with_text();
    assert!(!app.placing_text());
    assert_eq!(texts(&app).len(), 1);
    assert_eq!((texts(&app)[0].x, texts(&app)[0].y), (20.0, 30.0));
    assert_eq!(app.focus, Focus::Text(id));
    assert_eq!(app.selection, CanvasSelection::whole(ShapeFrom::Text(id)));
    assert!(app.focus_text_field, "the text field takes the keyboard");
    // Its letters are contours on the canvas.
    let letters = app
        .contours
        .iter()
        .filter(|c| {
            c.parts
                .iter()
                .all(|p| p.segment.from == Some(ShapeFrom::Text(id)))
        })
        .count();
    assert!(letters >= 4, "T, e, x, t: {letters}");
    // The form and the Browser draw (and the field takes focus once).
    draw_properties(&mut app);
    assert!(!app.focus_text_field);
    draw_sidebar(&mut app);
    app.undo();
    assert!(texts(&app).is_empty());
    assert!(
        app.contours
            .iter()
            .all(|c| c.parts.iter().all(|p| p.segment.from.is_none()))
    );
}

#[test]
fn changing_a_text_writes_its_letters_again_as_one_undo_step() {
    let (mut app, id) = with_text();
    let before = app.contours.len();
    let mut text = texts(&app)[0].clone();
    text.text = "CHIPLOAD".into();
    text.height = 20.0;
    text.rotation = 30.0;
    assert!(app.set_text(id, &text));
    assert_eq!(texts(&app)[0].text, "CHIPLOAD");
    assert!(app.contours.len() > before, "more letters");
    app.undo();
    assert_eq!(texts(&app)[0].text, "Text");
    assert_eq!(app.contours.len(), before);
}

#[test]
fn clicking_a_letter_selects_the_text_and_a_v_carve_cuts_it() {
    let (mut app, id) = with_text();
    app.selection = CanvasSelection::Nothing;
    let letter = app
        .contours
        .iter()
        .find(|c| {
            c.parts
                .iter()
                .all(|p| p.segment.from == Some(ShapeFrom::Text(id)))
        })
        .unwrap()
        .id;
    app.click(Some(letter), false);
    assert_eq!(app.selection, CanvasSelection::whole(ShapeFrom::Text(id)));
    // Its properties open, as from its Browser row (the user, 2026-10-30).
    assert_eq!(app.focus, Focus::Text(id));
    draw_properties(&mut app);
    // Ctrl+click picks letters, not the text: the selection shows.
    app.click(Some(letter), true);
    assert_eq!(app.focus, Focus::Selection);
    app.click(Some(letter), false);
    let index = app.add_operation(OpKind::Vcarve).unwrap();
    let op = &app.edit.as_ref().unwrap().job.operations[index];
    assert_eq!(op.select().text(), Some(id));
    // Its form names the text, not "no geometry" (user report 2026-10-17).
    assert_eq!(
        crate::editor::geometry_summary(op, &app.contours, &crate::i18n::Language::En),
        format!("all of text {id}")
    );
    assert_eq!(op.tool(), 2, "the V-bit");
    assert!(app.generate_and_wait(), "{:?}", app.report);
    // Removing the text leaves the operation with nothing: a problem, not a silent cut.
    assert!(app.remove_text(id));
    assert!(texts(&app).is_empty());
    assert!(!app.problems.is_empty());
}

/// Issue #31: with the V-carve open, Ctrl+click on a letter leaves it out of the operation
/// at once, and again puts it back; Properties stay on the operation, and Ctrl+Z undoes it
/// (docs/specs/leave-out-shapes.md §5).
#[test]
fn ctrl_click_on_a_letter_leaves_it_out_of_the_open_operation_and_puts_it_back() {
    let (mut app, id) = with_text();
    let index = app.add_operation(OpKind::Vcarve).unwrap();
    app.focus = Focus::Op(index);
    app.selection = CanvasSelection::Nothing;
    let letter = app
        .contours
        .iter()
        .find(|c| {
            c.parts
                .iter()
                .all(|p| p.segment.from == Some(ShapeFrom::Text(id)))
        })
        .unwrap();
    let shapes: Vec<u64> = crate::editor::shapes_of(letter).into_iter().collect();
    let letter = letter.id;
    let exclude = |app: &ChiploadApp| {
        app.edit.as_ref().unwrap().job.operations[index]
            .select()
            .exclude
            .clone()
    };
    app.click(Some(letter), true);
    assert_eq!(exclude(&app), shapes);
    assert_eq!(
        app.focus,
        Focus::Op(index),
        "Properties stay on the operation"
    );
    assert_eq!(app.selection, CanvasSelection::Nothing);
    let op = &app.edit.as_ref().unwrap().job.operations[index];
    assert_eq!(op.select().text(), Some(id));
    assert!(
        crate::editor::geometry_summary(op, &app.contours, &crate::i18n::Language::En)
            .contains("1 left out")
    );
    assert!(app.generate_and_wait(), "{:?}", app.report);
    // Again: back in.
    app.click(Some(letter), true);
    assert!(exclude(&app).is_empty());
    assert_eq!(app.focus, Focus::Op(index));
    // Ctrl+Z: left out again.
    app.undo();
    assert_eq!(exclude(&app), shapes);
    // With the text's properties open instead, Ctrl+click goes on as before: the selection.
    app.focus = Focus::Text(id);
    app.click(Some(letter), true);
    assert_eq!(app.focus, Focus::Selection);
    assert_eq!(exclude(&app), shapes);
}

/// An operation on chosen shapes, not a whole source, isn't changed by Ctrl+click.
#[test]
fn ctrl_click_leaves_an_operation_on_chosen_shapes_alone() {
    let (mut app, id) = with_text();
    let letter = app
        .contours
        .iter()
        .find(|c| {
            c.parts
                .iter()
                .all(|p| p.segment.from == Some(ShapeFrom::Text(id)))
        })
        .unwrap()
        .id;
    let index = app.add_operation(OpKind::Vcarve).unwrap();
    let shapes =
        CanvasSelection::of_contours(&[letter].into_iter().collect(), &app.contours, &app.twins);
    let contours = app.contours.clone();
    app.edit
        .as_mut()
        .unwrap()
        .set_geometry(index, &shapes, &contours);
    app.commit();
    app.focus = Focus::Op(index);
    let before = app.edit.as_ref().unwrap().job.operations[index]
        .select()
        .clone();
    app.click(Some(letter), true);
    assert_eq!(
        app.edit.as_ref().unwrap().job.operations[index].select(),
        &before
    );
    assert_eq!(app.focus, Focus::Selection);
}

#[test]
fn dragging_a_texts_move_handle_moves_its_letters_as_one_undo_step() {
    use chipload_pipeline::box_handles::BoxHandle;
    let (mut app, id) = with_text();
    let handles = app.box_handle_points();
    assert_eq!(handles.len(), 6, "move, turn and four corners");
    let (_, center) = handles[0];
    let before = texts(&app)[0].clone();
    app.start_box_drag(BoxHandle::Move);
    app.drag_box_to((center.0 + 15.0, center.1 - 5.0), false);
    assert_eq!(
        texts(&app)[0],
        before,
        "nothing changes until the drag ends"
    );
    app.end_box_drag();
    let after = &texts(&app)[0];
    assert!((after.x - (before.x + 15.0)).abs() < 1e-9);
    assert!((after.y - (before.y - 5.0)).abs() < 1e-9);
    assert_eq!(app.selection, CanvasSelection::whole(ShapeFrom::Text(id)));
    app.undo();
    assert_eq!(texts(&app)[0], before);
}

#[test]
fn a_corner_drag_makes_a_text_taller() {
    use chipload_pipeline::box_handles::BoxHandle;
    let (mut app, _) = with_text();
    let handles = app.box_handle_points();
    // Upper-right corner (Size(2)) out by the box's own diagonal: twice the size.
    let (_, lower_left) = handles[2];
    let (_, upper_right) = handles[4];
    let to = (
        2.0 * upper_right.0 - lower_left.0,
        2.0 * upper_right.1 - lower_left.1,
    );
    app.start_box_drag(BoxHandle::Size(2));
    app.drag_box_to(to, false);
    app.end_box_drag();
    let text = &texts(&app)[0];
    assert!((text.height - 20.0).abs() < 1e-9, "{}", text.height);
    // The lower-left corner stays (the text's anchor is its corner).
    assert!((text.x - 20.0).abs() < 0.01 && (text.y - 30.0).abs() < 0.01);
}

/// A text whose font isn't on this computer (docs/specs/system-fonts.md §5): its letters
/// stay; new words are refused with the note; a move and another font are taken.
#[test]
fn a_text_without_its_font_keeps_its_letters_and_moves() {
    let (mut app, id) = with_text();
    // As if written elsewhere in a font this computer doesn't have.
    app.edit.as_mut().unwrap().job.drawing.texts[0].font = "No Such Font 42".into();
    app.commit();
    app.wait_for_fonts();
    assert_eq!(app.text_fonts.has("No Such Font 42"), Some(false));
    assert_eq!(app.text_fonts.has("FreeSans"), Some(true));
    let letters = |app: &ChiploadApp| {
        app.edit
            .as_ref()
            .unwrap()
            .job
            .drawing
            .shapes
            .iter()
            .filter(|s| s.text() == Some(id))
            .map(|s| s.id)
            .collect::<Vec<_>>()
    };
    let before = letters(&app);
    assert!(!before.is_empty());
    // The form and the Browser draw: the note, the locked fields, the row's mark.
    draw_properties(&mut app);
    draw_sidebar(&mut app);

    let mut words = texts(&app)[0].clone();
    words.text = "CHIPLOAD".into();
    assert!(!app.set_text(id, &words));
    assert!(
        app.report
            .iter()
            .any(|l| l.contains("is not on this computer")),
        "{:?}",
        app.report
    );
    assert_eq!(texts(&app)[0].text, "Text");

    let mut moved = texts(&app)[0].clone();
    moved.x += 25.0;
    moved.rotation = 90.0;
    assert!(app.set_text(id, &moved));
    assert_eq!(letters(&app), before, "the same letters, moved");

    let mut other = texts(&app)[0].clone();
    other.font = "FreeSerif".into();
    other.text = "CHIPLOAD".into();
    assert!(app.set_text(id, &other));
    assert_eq!(texts(&app)[0].font, "FreeSerif");
}

#[test]
fn the_font_lists_search_filters_and_a_picked_font_is_kept_as_recent() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 900.0))
        .build_eframe(|_| {
            let (mut app, id) = with_text();
            app.focus = Focus::Text(id);
            app
        });
    harness.run_steps(4);
    let open = |harness: &mut Harness<'_, ChiploadApp>, chosen: &str| {
        harness
            .query_all_by_role(egui::accesskit::Role::ComboBox)
            .find(|n| n.accesskit_node().value().as_deref() == Some(chosen))
            .expect("the font list")
            .click();
        harness.run_steps(3);
    };
    fn search<'h>(harness: &'h Harness<'_, ChiploadApp>) -> egui_kittest::Node<'h> {
        harness
            .query_all_by_role(egui::accesskit::Role::TextInput)
            .find(|n| n.accesskit_node().placeholder() == Some("Search"))
            .expect("the search field")
    }
    open(&mut harness, "FreeSans");
    assert!(harness.query_by_label("Recently used").is_none());
    assert!(search(&harness).is_focused(), "the search takes the keys");
    // Clicking into the search keeps the list open (it closed on any click before).
    search(&harness).click();
    harness.run_steps(3);
    search(&harness).type_text("mono");
    harness.run_steps(3);
    assert!(harness.query_by_label("FreeMono Bold").is_some());
    assert!(harness.query_by_label("Satisfy").is_none(), "filtered out");
    assert!(
        harness.query_by_label("Script").is_none(),
        "an empty style hides"
    );
    harness.get_by_label("FreeMono").click();
    harness.run_steps(4);
    assert_eq!(texts(harness.state())[0].font, "FreeMono");
    assert!(
        harness.query_by_label("FreeMono Bold").is_none(),
        "picking closes the list"
    );
    assert_eq!(harness.state().text_fonts.recent, ["FreeMono"]);
    // Opened again: the search is empty and the font is at the top.
    open(&mut harness, "FreeMono");
    harness.get_by_label("Recently used");
    assert_eq!(search(&harness).value().as_deref(), Some(""));
    assert!(harness.query_by_label("Satisfy").is_some());
}

/// Arabic words show in a text's field: the built-in Naskh is among the window's fallback
/// fonts (docs/specs/arabic-text.md §2), and Arabic is a group in the font list.
#[test]
fn the_window_can_show_arabic_words() {
    let fonts = crate::fonts::ui_fonts();
    assert!(fonts.font_data.contains_key("arabic"));
    let proportional = &fonts.families[&egui::FontFamily::Proportional];
    assert!(
        proportional.iter().any(|f| f == "arabic"),
        "{proportional:?}"
    );
    assert!(
        chipload_text::FONTS
            .iter()
            .filter(|f| f.style == chipload_text::Style::Arabic)
            .count()
            == 4
    );
}

#[test]
fn a_text_selected_whole_is_aligned_and_stays_a_text() {
    // Issue #32: Align takes a text without converting it.
    use super::modify::Arrange;
    use chipload_pipeline::drawing_edit::AlignTo;
    let (mut app, id) = with_text();
    let job = |app: &ChiploadApp| app.edit.as_ref().unwrap().job.clone();
    let letters = |app: &ChiploadApp| -> Vec<u64> {
        job(app)
            .drawing
            .shapes
            .iter()
            .filter(|s| s.text() == Some(id))
            .map(|s| s.id)
            .collect()
    };
    let bounds = |app: &ChiploadApp| {
        chipload_pipeline::shapes::shapes_bounds(&job(app), &letters(app)).unwrap()
    };
    // A new project's stock fits round the drawing: its box before the move.
    let stock = job(&app).stock_bounds();
    app.canvas_tools.align_to_stock = true;
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Left)));
    app.commit();
    assert!(
        (bounds(&app).0.0 - stock.0.0).abs() < 1e-6,
        "{:?}",
        bounds(&app)
    );
    assert_eq!(texts(&app).len(), 1, "still a text");
    assert_eq!(app.selection, CanvasSelection::whole(ShapeFrom::Text(id)));
    // With a drawn circle added to it: the circle lines up with the text, picked first,
    // and the text is still one unit.
    let (edited, circle) = chipload_pipeline::shapes::add_shape(
        &job(&app),
        "0",
        chipload_job::Geometry::Circle {
            center: [150.0, 100.0],
            radius: 10.0,
        },
    )
    .unwrap();
    app.edit.as_mut().unwrap().job = edited;
    app.commit();
    let mut picked: BTreeSet<u64> = letters(&app).into_iter().collect();
    picked.insert(circle);
    app.selection = CanvasSelection::Shapes(picked);
    app.canvas_tools.align_to_stock = false;
    let text_box = bounds(&app);
    assert!(app.arrange_selected(Arrange::Align(AlignTo::Right)));
    app.commit();
    assert_eq!(bounds(&app), text_box);
    let circle_box = chipload_pipeline::shapes::shapes_bounds(&job(&app), &[circle]).unwrap();
    assert!(
        (circle_box.1.0 - text_box.1.0).abs() < 1e-6,
        "{circle_box:?}"
    );
    assert_eq!(texts(&app).len(), 1);
}
