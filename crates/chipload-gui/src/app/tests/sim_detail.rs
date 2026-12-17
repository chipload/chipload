// SPDX-License-Identifier: GPL-3.0-or-later
//! View > Simulation detail and the 3D view's detail patch (docs/specs/simulation-detail.md).
use super::*;
use chipload_job::library::SimDetail;

#[test]
fn fine_detail_is_remembered_and_simulates_in_finer_cells() {
    let settings = temp_dir("sim-detail-settings");
    let ctx = egui::Context::default();
    let mut app = ChiploadApp::default();
    app.set_settings_dir(Some(settings.clone()));
    assert!(app.open(&corpus("jobs/v18/holes.chipload")));
    app.set_show_simulation(true);
    assert!(app.generate_and_wait(), "{:?}", app.report);
    assert!(app.wait_for_simulation(&ctx));
    let normal = app.sim.simulation.as_ref().unwrap().cell;
    let fine_line = |app: &ChiploadApp| {
        app.report
            .lines
            .iter()
            .any(|l| l.text.trim() == "Detail: fine")
    };
    assert!(!fine_line(&app));
    // Fine starts a new simulation at once, in Fine's cells.
    app.set_sim_detail(SimDetail::Fine);
    assert!(app.simulating());
    assert!(app.wait_for_simulation(&ctx));
    let sim = app.sim.simulation.as_ref().unwrap();
    assert!(sim.cell < normal, "{} {normal}", sim.cell);
    assert_eq!(
        sim.cell,
        chipload_pipeline::simulate::fine_cell(sim.size.0, sim.size.1)
    );
    assert!(fine_line(&app), "{:?}", app.report);
    // Kept in the settings: another window simulates in Fine too.
    let saved =
        chipload_job::library::load_settings(&chipload_pipeline::library::settings_path(&settings))
            .unwrap();
    assert_eq!(saved.sim_detail, SimDetail::Fine);
    let mut other = ChiploadApp::default();
    other.set_settings_dir(Some(settings.clone()));
    assert_eq!(other.prefs.sim_detail, SimDetail::Fine);
    std::fs::remove_dir_all(&settings).unwrap();
}

#[test]
fn zoomed_in_in_3d_a_still_view_gets_a_finer_patch() {
    let ctx = egui::Context::default();
    let mut app = ChiploadApp::default();
    assert!(app.open(&corpus("jobs/v18/holes.chipload")));
    app.set_show_simulation(true);
    assert!(app.generate_and_wait(), "{:?}", app.report);
    assert!(app.wait_for_simulation(&ctx));
    let sim = app.sim.simulation.as_ref().unwrap();
    let centre = (
        sim.origin.0 + sim.columns as f64 * sim.cell / 2.0,
        sim.origin.1 + sim.rows as f64 * sim.cell / 2.0,
    );
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let look = |app: &mut ChiploadApp, scale: f64| {
        app.view = View {
            turn: 0.3,
            tilt: 0.6,
            scale,
            ..app.view
        };
        app.view.keep_at(centre, screen.center());
    };
    // Still for the wait: here, as if it had been still long enough.
    let settle = |app: &mut ChiploadApp| {
        app.sync_sim_patch(&ctx, screen);
        if let Some((_, _, since)) = &mut app.sim.still {
            *since -= std::time::Duration::from_secs(1);
        }
        app.sync_sim_patch(&ctx, screen);
    };
    look(&mut app, 40.0);
    // Moving: no patch yet.
    app.sync_sim_patch(&ctx, screen);
    assert!(app.scene.sim.as_ref().unwrap().patch.is_none());
    settle(&mut app);
    let layer = app.scene.sim.as_ref().unwrap();
    let patch = layer.patch.as_ref().expect("a patch where the view looks");
    assert!(patch.cell < layer.surface.cell);
    assert!(patch.columns * patch.rows <= simulation::SURFACE_CELLS);
    assert_eq!(patch.inner, [true; 4], "zoomed into the middle");
    assert!(app.sim.full_layer.as_ref().unwrap().patch.is_some());
    // Zoomed out over the whole board: the surface alone again.
    look(&mut app, 0.1);
    settle(&mut app);
    assert!(app.scene.sim.as_ref().unwrap().patch.is_none());
    // In top view, none is made.
    app.view_top();
    app.sim.patch_for = None;
    settle(&mut app);
    assert!(app.scene.sim.as_ref().unwrap().patch.is_none());
}
