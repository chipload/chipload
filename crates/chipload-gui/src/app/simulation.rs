// SPDX-License-Identifier: GPL-3.0-or-later
//! The material-removal simulation in the canvas (docs/specs/simulation.md §4): computed on
//! a worker thread after each generation while it is switched on, shown as an image in top
//! view and a surface in 3D.

use chipload_pipeline::simulate::{
    DISPLAY_CELLS, History, Palette, Simulation, auto_cell, detail_cell, simulate_with_history,
};

use super::*;
use crate::view::{SimLayer, SimSurface};

/// The 3D surface's budget, cells (§4): the display grid's, which the playback's history
/// uses too.
pub(super) const SURFACE_CELLS: usize = DISPLAY_CELLS;

/// How long the 3D view must be still before its detail patch is made
/// (docs/specs/simulation-detail.md §3).
const PATCH_WAIT: std::time::Duration = std::time::Duration::from_millis(300);

/// The canvas's colours: the stock top a muted wood, the deepest cut dark, the spoilboard
/// warning red (the canvas is dark in both themes).
const CANVAS_PALETTE: Palette = Palette {
    top: [150, 132, 104],
    deep: [52, 42, 32],
    below: [190, 70, 60],
};

type Outcome = Result<Result<(Simulation, Option<History>), PipelineError>, String>;

/// A simulation in progress.
pub(super) struct SimRun {
    worker: super::worker::Worker<Result<(Simulation, Option<History>), PipelineError>>,
    /// The generation it is for: its result is shown only while that one is.
    serial: u64,
}

impl ChiploadApp {
    /// Simulate (on) or Edit (off) (docs/specs/edit-and-simulate.md §2, §3): the view
    /// bar's Simulate, View > Simulate, F6. Leaving Simulate keeps the simulation, hidden,
    /// for coming back; entering it computes one when there is none, and makes a toolpath
    /// first when there is none either.
    pub fn set_show_simulation(&mut self, on: bool) {
        if on == self.display.simulate {
            return;
        }
        // Each mode keeps its own view: this one's is put away, the other's comes back.
        let leaving = super::display::ModeView {
            three_d: self.display.three_d,
            toolpath: self.display.toolpath,
            drawing: self.show_drawing(),
            images: self.display.images,
        };
        // The first time, Simulate starts in 3D with only the simulation shown (the user,
        // 2026-11-15); Edit, left for the first time from Simulate, as Simulate was.
        let first = if on {
            super::display::ModeView {
                three_d: true,
                toolpath: false,
                drawing: false,
                images: false,
            }
        } else {
            leaving
        };
        let coming = self.display.other.replace(leaving).unwrap_or(first);
        self.display.simulate = on;
        self.display.toolpath = coming.toolpath;
        self.display.images = coming.images;
        if coming.three_d != self.display.three_d {
            if coming.three_d {
                self.view_3d();
            } else {
                self.view_top();
            }
        }
        if let Some(playback) = &mut self.playback {
            playback.shown = None; // redrawn from the history when shown again
        }
        if !on {
            self.stop_simulation();
            self.scene.sim = None;
            // Edit always shows the drawing: its shapes are what is worked on.
            self.drawing_hidden = None;
            return;
        }
        self.set_show_drawing(coming.drawing);
        if self.sim.simulation.is_some() {
            self.scene.sim.clone_from(&self.sim.full_layer);
        } else if self.toolpath.result.is_some() {
            self.start_simulation();
        } else if self.toolpath.running.is_none() && self.edit.is_some() {
            self.start_generation(false);
        }
    }

    /// Back to Edit: a drawing or editing tool, placing text or a Browser selection
    /// (docs/specs/edit-and-simulate.md decision 5).
    pub(super) fn enter_edit_mode(&mut self) {
        self.set_show_simulation(false);
    }

    /// How far the simulation being computed has got, 0 to 1; None when none is.
    pub fn simulation_progress(&self) -> Option<f64> {
        self.sim.run.as_ref().map(|r| r.worker.progress())
    }

    /// A simulation is being computed.
    pub fn simulating(&self) -> bool {
        self.sim.run.is_some()
    }

    /// Simulate the last generation's program on a worker thread, if switched on.
    pub(super) fn start_simulation(&mut self) {
        self.stop_simulation();
        if !self.display.simulate {
            return;
        }
        let (Some(result), Some(job)) = (&self.toolpath.result, &self.toolpath.job) else {
            return;
        };
        let (job, program, groups) = (job.clone(), result.program.clone(), result.groups.clone());
        let cell = detail_cell(&job, self.prefs.sim_detail);
        let spawned = super::worker::Worker::start("simulate", move |cancel| {
            simulate_with_history(&job, &program, &groups, cell, cancel)
        });
        let worker = match spawned {
            Ok(worker) => worker,
            Err(err) => {
                self.report.push(
                    Tone::Warning,
                    t!(self, "simulation-could-not-start", error = err.to_string()),
                );
                return;
            }
        };
        self.sim.run = Some(SimRun {
            worker,
            serial: self.sim.serial,
        });
    }

    pub(super) fn stop_simulation(&mut self) {
        if let Some(run) = self.sim.run.take() {
            run.worker.cancel();
        }
    }

    /// No simulation shown or running.
    pub(super) fn drop_simulation(&mut self) {
        self.stop_simulation();
        self.scene.sim = None;
        self.sim.texture = None;
        self.sim.playback_texture = None;
        self.sim.full_layer = None;
        self.sim.history = None;
        self.sim.simulation = None;
        if let Some(playback) = &mut self.playback {
            playback.shown = None;
        }
    }

    /// Show the worker's result if it has arrived. Returns whether one is still running.
    pub(super) fn poll_simulation(&mut self, ctx: &egui::Context) -> bool {
        let Some(run) = &self.sim.run else {
            return false;
        };
        let Some(outcome) = run.worker.poll() else {
            return true;
        };
        let outcome = outcome.map_err(|_| t!(self, "simulation-stopped-unexpectedly"));
        let serial = run.serial;
        self.sim.run = None;
        self.finish_simulation(ctx, serial, outcome);
        false
    }

    /// Wait for the simulation in progress and show it (tests, screenshots).
    #[cfg(test)]
    pub fn wait_for_simulation(&mut self, ctx: &egui::Context) -> bool {
        let Some(run) = self.sim.run.take() else {
            return false;
        };
        let outcome = run
            .worker
            .wait()
            .map_err(|_| t!(self, "simulation-stopped-unexpectedly"));
        self.finish_simulation(ctx, run.serial, outcome);
        self.sim.simulation.is_some()
    }

    fn finish_simulation(&mut self, ctx: &egui::Context, serial: u64, outcome: Outcome) {
        if serial != self.sim.serial || !self.display.simulate {
            return; // made for an older toolpath, or switched off meanwhile
        }
        let (sim, history) = match outcome {
            Ok(Ok(done)) => done,
            Ok(Err(PipelineError::Toolpath(chipload_toolpath::ToolpathError::Cancelled))) => {
                return;
            }
            Ok(Err(err)) => {
                self.report.push(
                    Tone::Warning,
                    t!(self, "simulation-failed", error = self.say(&err.message())),
                );
                return;
            }
            Err(panic) => {
                self.report
                    .push(Tone::Warning, t!(self, "simulation-failed", error = panic));
                return;
            }
        };
        self.show_simulation_layer(ctx, &sim);
        for line in sim.messages() {
            self.report.push_message(Tone::Info, line, None);
        }
        // Finer than Normal would be: Fine was asked for and gave it (simulation-detail §2).
        if sim.cell < auto_cell(sim.size.0, sim.size.1) {
            self.report.push(
                Tone::Info,
                format!("  {}", t!(self, "simulation-detail-fine")),
            );
        }
        if history.is_none() {
            self.report.push(
                Tone::Info,
                format!("  {}", t!(self, "simulation-too-long-to-play")),
            );
        }
        self.sim.history = history;
        if let Some(playback) = &mut self.playback {
            playback.shown = None; // redrawn from the history on the next frame
        }
        self.sim.simulation = Some(sim);
    }

    /// The finished simulation as the canvas shows it: the top view's picture and the 3D
    /// surface, turned over when the board is (docs/specs/two-sided.md §10.2).
    fn show_simulation_layer(&mut self, ctx: &egui::Context, sim: &Simulation) {
        let turn = self.shown_turn();
        let side = ctx.input(|i| i.max_texture_side);
        let image = sim.coarsened(sim.factor_for(usize::MAX, side));
        let texture = ctx.load_texture(
            "simulation",
            image_of(&image, turn),
            egui::TextureOptions::LINEAR,
        );
        let surface = surface_of(
            &sim.coarsened(sim.factor_for(SURFACE_CELLS, usize::MAX)),
            turn,
        );
        let max = (
            sim.origin.0 + sim.columns as f64 * sim.cell,
            sim.origin.1 + sim.rows as f64 * sim.cell,
        );
        let layer = SimLayer {
            texture: texture.id(),
            min: sim.origin,
            max,
            surface,
            patch: None,
        };
        self.sim.patch_for = None; // made again for this simulation once the view is still
        self.scene.sim = Some(layer.clone());
        self.sim.full_layer = Some(layer);
        self.sim.texture = Some(texture);
    }

    /// The 3D view's detail patch (docs/specs/simulation-detail.md §3): made once the view
    /// has been still for [`PATCH_WAIT`], for the finished simulation (not playback's stock).
    pub(super) fn sync_sim_patch(&mut self, ctx: &egui::Context, screen: egui::Rect) {
        let playing = self.playback.as_ref().is_some_and(|p| p.shown.is_some());
        if !self.display.simulate || self.view.is_top() || playing || self.sim.full_layer.is_none()
        {
            return;
        }
        let key = (self.view, screen);
        let now = Instant::now();
        match self.sim.still {
            Some((view, rect, since)) if (view, rect) == key => {
                let waited = now.saturating_duration_since(since);
                if waited < PATCH_WAIT {
                    ctx.request_repaint_after(PATCH_WAIT - waited);
                    return;
                }
            }
            _ => {
                self.sim.still = Some((key.0, key.1, now));
                ctx.request_repaint_after(PATCH_WAIT);
                return;
            }
        }
        if self.sim.patch_for == Some(key) {
            return;
        }
        self.sim.patch_for = Some(key);
        let patch = self.patch_now(screen);
        if let Some(full) = &mut self.sim.full_layer {
            full.patch.clone_from(&patch);
        }
        if let Some(shown) = &mut self.scene.sim {
            shown.patch = patch;
        }
    }

    /// The part of the simulation the 3D view shows in `screen`, in finer cells than the
    /// whole board's surface; None when it would be no finer, or shows the whole board.
    fn patch_now(&self, screen: egui::Rect) -> Option<SimSurface> {
        let sim = self.sim.simulation.as_ref()?;
        let turn = self.shown_turn();
        // Turned over, the board lies on the same rectangle.
        let board = (
            sim.origin,
            (
                sim.origin.0 + sim.columns as f64 * sim.cell,
                sim.origin.1 + sim.rows as f64 * sim.cell,
            ),
        );
        let area = crate::view::patch_area(&self.view, screen, board, sim.top, sim.bottom)?;
        let crop = match turn {
            Some(turn) => sim.cropped_turned(area.0, area.1, turn)?,
            None => sim.cropped(area.0, area.1)?,
        };
        let factor = crop.factor_for(SURFACE_CELLS, usize::MAX);
        if factor >= sim.factor_for(SURFACE_CELLS, usize::MAX) {
            return None;
        }
        let mut patch = surface_lying(&crop.coarsened(factor), turn.is_some());
        // Its edges inside the board get no walls: the board goes on there.
        let half = sim.cell / 2.0;
        let crop_max = (
            crop.origin.0 + crop.columns as f64 * crop.cell,
            crop.origin.1 + crop.rows as f64 * crop.cell,
        );
        patch.inner = [
            crop.origin.0 > board.0.0 + half,
            crop_max.0 < board.1.0 - half,
            crop.origin.1 > board.0.1 + half,
            crop_max.1 < board.1.1 - half,
        ];
        Some(patch)
    }

    /// How the board the canvas shows is turned over, if it is: for a setup that has a
    /// back or is one, when *Turn the board over* is on (docs/specs/two-sided.md §10.2). In
    /// Simulate only: the shapes are edited as drawn, from the front (decision 8).
    pub(super) fn shown_turn(&self) -> Option<chipload_job::Turn> {
        if !self.display.turned || !self.display.simulate {
            return None;
        }
        board_turn(&self.edit.as_ref()?.job)
    }

    /// *Turn over*: the other side of the board made the active setup, as clicking its
    /// setup does (the user, 2026-11-18): the back shown as it lies, back face up, its
    /// toolpath, simulation and export; or the front again.
    pub fn turn_over(&mut self) {
        let Some(job) = self.edit.as_ref().map(|e| &e.job) else {
            return;
        };
        let Some(id) = job.active_setup_id() else {
            return;
        };
        let other = match job.setup(id).and_then(|s| s.back_of) {
            Some(back) => Some(back.setup),
            None => job.back_of(id).map(|s| s.id),
        };
        if let Some(other) = other {
            self.activate_setup(other);
            if matches!(self.focus, Focus::Setup(_)) {
                self.focus = Focus::Setup(other);
            }
        }
    }
}

/// How the active setup's board turns over: its own turn for a back, its back's for a
/// front with one; None for a board with one side.
pub(super) fn board_turn(job: &chipload_job::Job) -> Option<chipload_job::Turn> {
    let id = job.active_setup_id()?;
    job.setup(id)?
        .back_of
        .or_else(|| job.back_of(id)?.back_of)
        .map(|b| b.turn)
}

/// A simulation's shaded image for a texture; with `turn`, of the board turned over.
pub(super) fn image_of(sim: &Simulation, turn: Option<chipload_job::Turn>) -> egui::ColorImage {
    let turned = turn.map(|t| sim.turned_over(t));
    let sim = turned.as_ref().unwrap_or(sim);
    egui::ColorImage::from_rgba_unmultiplied([sim.columns, sim.rows], &sim.shaded(CANVAS_PALETTE))
}

/// The surface of a (coarse) simulation: its heights and shaded colours; with `turn`, of
/// the board turned over, its points already as it lies.
pub(super) fn surface_of(sim: &Simulation, turn: Option<chipload_job::Turn>) -> SimSurface {
    let turned = turn.map(|t| sim.turned_over(t));
    surface_lying(turned.as_ref().unwrap_or(sim), turn.is_some())
}

/// The surface of a simulation already as the board lies; `raw` when turned over.
fn surface_lying(sim: &Simulation, raw: bool) -> SimSurface {
    let pixels = sim.shaded(CANVAS_PALETTE);
    // `shaded` runs from the top row (highest Y) down; the surface from the bottom row up.
    let mut colors = Vec::with_capacity(sim.columns * sim.rows);
    for j in 0..sim.rows {
        let row = sim.rows - 1 - j;
        for i in 0..sim.columns {
            let k = (row * sim.columns + i) * 4;
            colors.push(egui::Color32::from_rgb(
                pixels[k],
                pixels[k + 1],
                pixels[k + 2],
            ));
        }
    }
    let [r, g, b] = CANVAS_PALETTE.top;
    SimSurface {
        origin: sim.origin,
        cell: sim.cell,
        columns: sim.columns,
        rows: sim.rows,
        heights: sim.heights.clone(),
        floors: sim.floors.clone(),
        colors,
        // The board's sides a shade darker than its top.
        wall: egui::Color32::from_rgb(r, g, b).gamma_multiply(0.7),
        raw,
        inner: [false; 4],
    }
}
