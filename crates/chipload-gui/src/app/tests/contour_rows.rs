// SPDX-License-Identifier: GPL-3.0-or-later
//! A drawing file's contours in the Browser, and the Report's issues that lead to them
//! (docs/specs/dxf-shapes-in-browser.md §7).
use super::*;
use crate::app::contour_rows::ContourRow;
use crate::view::Kind;

/// messy_2.dxf: 22 contours on layers lower and upper; 7 and 22 are open.
fn project() -> ChiploadApp {
    let mut app = ChiploadApp::default();
    assert!(app.import_dxf(&corpus("dxf/messy_2.dxf"), None));
    app
}

fn row(app: &ChiploadApp, id: usize) -> ContourRow {
    app.contour_rows
        .values()
        .flatten()
        .find(|r| r.id == id)
        .cloned()
        .unwrap()
}

#[test]
fn a_layer_with_an_open_contour_opens_to_its_contours_marked() {
    let mut app = project();
    let open = row(&app, 7);
    assert_eq!(open.kind, Kind::Open);
    assert!(matches!(
        open.issue,
        Some((chipload_dxf::Severity::Warning, _))
    ));
    let closed = app
        .contour_rows
        .values()
        .flatten()
        .find(|r| r.kind != Kind::Open)
        .unwrap();
    assert!(closed.issue.is_none());
    assert!(closed.size.0 > 0.0 && closed.size.1 > 0.0);
    // lower and upper have an open contour: they start open, a row per contour under each;
    // layer 0, all closed, stays closed.
    let rows = browser_rows(&mut app);
    let contour_rows: Vec<&(usize, String)> =
        rows.iter().filter(|(_, l)| l.starts_with('#')).collect();
    let on = |layer: &str| {
        app.contour_rows
            .iter()
            .filter(|((_, l), _)| l == layer)
            .map(|(_, r)| r.len())
            .sum::<usize>()
    };
    assert_eq!(contour_rows.len(), on("lower") + on("upper"), "{rows:?}");
    let zero = rows.iter().position(|(_, l)| l == "0").unwrap();
    assert_eq!(rows[zero + 1].1, "lower", "layer 0 closed");
    assert!(rows.iter().any(|(_, l)| l == "#7  open"), "{rows:?}");
    let layer = rows.iter().position(|(_, l)| l == "lower").unwrap();
    assert_eq!(rows[layer + 1].0, rows[layer].0 + 1, "under its layer");
}

#[test]
fn a_row_selects_its_contour_alone_and_ctrl_adds_and_takes_away() {
    let mut app = project();
    app.show_contour(7);
    assert_eq!(app.selected_ids(), BTreeSet::from([7]));
    assert_eq!(app.focus, Focus::Selection);
    app.click(Some(22), true);
    assert_eq!(app.selected_ids(), BTreeSet::from([7, 22]));
    app.click(Some(7), true);
    assert_eq!(app.selected_ids(), BTreeSet::from([22]));
}

#[test]
fn a_contour_off_the_screen_is_brought_into_view_and_a_point_zoomed_to() {
    let mut app = project();
    draw_canvas(&mut app);
    let rect = app.canvas_rect().unwrap();
    // Far away: the contour is off the screen.
    app.view.pan(egui::vec2(50_000.0, 0.0));
    let scale = app.view.scale;
    app.show_contour(7);
    let contour = app.contours.iter().find(|c| c.id == 7).unwrap();
    for p in contour.points() {
        assert!(rect.contains(app.view.to_screen(p)), "{p:?} off {rect:?}");
    }
    assert_eq!(
        app.view.scale, scale,
        "a contour of a normal size keeps the zoom"
    );
    // A place with no size: zoomed in until a millimetre fills about a third of the canvas.
    let at = contour.start();
    app.show_issue(None, Some(at));
    assert!(app.view.scale * 1.0 >= f64::from(rect.width().min(rect.height())) / 3.0 - 1e-6);
    let shown = app.view.to_screen(at);
    assert!((shown - rect.center()).length() < 1.0);
    assert_eq!(app.issue_mark, Some(at));
    // The contour ending there is picked; a click on the canvas ends the ring.
    assert_eq!(app.selected_ids(), BTreeSet::from([7]));
    app.click(None, false);
    assert_eq!(app.issue_mark, None);
}

#[test]
fn a_report_issue_leads_to_its_contour_and_opens_its_row() {
    let mut app = project();
    let facts = app.drawing_facts.clone().unwrap();
    let issue = facts
        .issue_lines
        .iter()
        .find(|i| i.contour == Some(22))
        .unwrap();
    // The issue is a line of its own, not also in the block of facts.
    assert!(!facts.lines.iter().any(|m| m.id == "pipeline-report-issue"));
    // Its layer closed by hand first: the Report opens it again.
    let ctx = egui::Context::default();
    let dxf = app.contour_rows.keys().next().unwrap().0;
    let key = chipload_job::Drawing::layer_key(&format!("dxf:{dxf}"), "upper");
    let folder = egui::Id::new(("browser-layer", &key)).with("folder-open");
    ctx.data_mut(|d| d.insert_persisted(folder, false));
    app.show_issue(issue.contour, issue.at);
    assert_eq!(app.selected_ids(), BTreeSet::from([22]));
    assert_eq!(app.reveal_contour, Some(22));
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.sidebar(ui));
    output.textures_delta.clear();
    assert!(ctx.data_mut(|d| d.get_persisted::<bool>(folder)) == Some(true));
    assert_eq!(app.reveal_contour, None, "revealed once");
}

/// §4: rows only built where they show. Release: `cargo test --release -p chipload-gui
/// browser_frame_with_ten_thousand_contours -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, not a check"]
fn browser_frame_with_ten_thousand_contours() {
    let app = project();
    let rows: Vec<ContourRow> = (1..=10_000)
        .map(|id| ContourRow {
            id,
            kind: Kind::Outer,
            size: (10.0, 5.0),
            issue: None,
        })
        .collect();
    let ctx = egui::Context::default();
    let frame = || {
        let start = std::time::Instant::now();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::ScrollArea::vertical()
                .max_height(600.0)
                .show(ui, |ui| {
                    app.contour_row_list(ui, &rows, 4, false);
                });
        });
        output.textures_delta.clear();
        start.elapsed()
    };
    frame();
    let took = (0..10).map(|_| frame()).min().unwrap();
    println!("a Browser frame with 10 000 contour rows: {took:?}");
    assert!(took.as_millis() < 20, "{took:?}");
}

/// Ctrl+click on a row does what Ctrl+click on the canvas does: with a profile on the whole
/// DXF open, the contour is left out of it (issue #31).
#[test]
fn ctrl_click_on_a_row_leaves_its_contour_out_of_the_open_operation() {
    let mut app = project();
    let dxf = app.contour_rows.keys().next().unwrap().0;
    app.select_group(&format!("dxf:{dxf}"));
    assert!(
        matches!(app.selection, CanvasSelection::Whole { .. }),
        "{:?}",
        app.selection
    );
    let index = app.add_operation(OpKind::Profile).unwrap();
    // The whole DXF, whatever the new operation took from the selection.
    let whole = CanvasSelection::whole(chipload_job::Source::Dxf(dxf));
    let contours = app.contours.clone();
    app.edit
        .as_mut()
        .unwrap()
        .set_geometry(index, &whole, &contours);
    app.commit();
    app.focus = Focus::Op(index);
    app.selection = CanvasSelection::Nothing;
    app.click(Some(5), true);
    let select = app.edit.as_ref().unwrap().job.operations[index]
        .select()
        .clone();
    let hole: Vec<u64> = crate::editor::shapes_of(app.contours.iter().find(|c| c.id == 5).unwrap())
        .into_iter()
        .collect();
    assert_eq!(select.exclude, hole, "{select:?} focus {:?}", app.focus);
    assert_eq!(app.focus, Focus::Op(index));
}
