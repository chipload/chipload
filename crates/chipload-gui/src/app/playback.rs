// SPDX-License-Identifier: GPL-3.0-or-later
//! The playback slider (docs/specs/playback.md): drag the program's progress back and forth
//! by time, see the moves done, the tool, and with the simulation on the stock as cut so
//! far.

use chipload_pipeline::estimate::{duration_message, move_seconds};
use chipload_toolpath::model::MoveKind;

/// A duration in the language of `lang`: "12 min 30 s".
fn duration(lang: &impl crate::i18n::Lang, units: chipload_job::Units, seconds: f64) -> String {
    duration_message(seconds).render(lang.lang(), units.into())
}

use super::*;
use crate::view::{Point3, Progress, ToolLook};

/// The play speeds, × the estimated time (decision 7).
pub(super) const SPEEDS: [f64; 3] = [1.0, 10.0, 100.0];

/// Where playback is in the last generated program.
pub struct Playback {
    /// When each move ends, seconds from the program's start.
    ends: Vec<f64>,
    /// Where the tool is after each move (None until every axis is known).
    positions: Vec<Option<Point3>>,
    /// The seconds shown.
    pub time: f64,
    pub speed: f64,
    /// Playing since this instant (the last frame's), if playing.
    playing: Option<Instant>,
    /// Slider marks: (time, label); operation starts (their number) and tool changes.
    pub marks: Vec<(f64, String)>,
    /// Where each operation's moves are: (moves, operation index, copy).
    spans: Vec<(std::ops::Range<usize>, usize, u32)>,
    /// The tool group of each move range: (moves, tool).
    tools: Vec<(std::ops::Range<usize>, chipload_job::Tool)>,
    kinds: Vec<(MoveKind, Option<f64>)>,
    /// The moves done, and how far along the next one, that the canvas shows the stock for;
    /// None: the end (the full image).
    pub(super) shown: Option<(usize, u16)>,
    /// A back setup's program: its tool cuts from below (docs/specs/two-sided.md §10.2).
    from_below: bool,
}

impl Playback {
    pub fn new(job: &Job, result: &RunResult) -> Self {
        let mut t = 0.0;
        let ends: Vec<f64> = move_seconds(job, &result.program)
            .into_iter()
            .map(|s| {
                t += s;
                t
            })
            .collect();
        let mut at: (Option<f64>, Option<f64>, Option<f64>) = (None, None, None);
        // A back's moves on its front's board, as the toolpath shows them.
        let positions = chipload_pipeline::shown_on_board(job, &result.program)
            .moves
            .iter()
            .map(|m| {
                at = (m.x.or(at.0), m.y.or(at.1), m.z.or(at.2));
                match at {
                    (Some(x), Some(y), Some(z)) => Some((x, y, z)),
                    _ => None,
                }
            })
            .collect();
        let start_of = |k: usize| if k == 0 { 0.0 } else { ends[k - 1] };
        let mut marks: Vec<(f64, String)> = Vec::new();
        let mut last_op = None;
        for span in &result.op_spans {
            if span.moves.is_empty() {
                continue;
            }
            let label = if last_op == Some(span.operation) {
                String::new()
            } else {
                (span.operation + 1).to_string()
            };
            last_op = Some(span.operation);
            marks.push((start_of(span.moves.start), label));
        }
        for group in result.groups.iter().skip(1) {
            marks.push((start_of(group.moves.start), format!("T{}", group.tool.id)));
        }
        marks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total = ends.last().copied().unwrap_or(0.0);
        Playback {
            ends,
            positions,
            time: total,
            speed: SPEEDS[1],
            playing: None,
            marks,
            spans: result
                .op_spans
                .iter()
                .map(|s| (s.moves.clone(), s.operation, s.copy))
                .collect(),
            tools: result
                .groups
                .iter()
                .map(|g| (g.moves.clone(), g.tool.clone()))
                .collect(),
            kinds: result
                .program
                .moves
                .iter()
                .map(|m| (m.kind, m.feed))
                .collect(),
            shown: None,
            from_below: chipload_pipeline::front_board_z(job).is_some(),
        }
    }

    pub fn total(&self) -> f64 {
        self.ends.last().copied().unwrap_or(0.0)
    }

    pub fn at_end(&self) -> bool {
        self.time >= self.total()
    }

    /// How many moves are done at the time shown.
    pub fn done(&self) -> usize {
        self.ends.partition_point(|&e| e <= self.time)
    }

    /// How far along the move under way the time shown is: 0 at its start, 1 at its end.
    pub fn along(&self) -> f64 {
        let k = self.done();
        let Some(&end) = self.ends.get(k) else {
            return 0.0;
        };
        let start = if k == 0 { 0.0 } else { self.ends[k - 1] };
        let span = end - start;
        if span > 0.0 {
            ((self.time - start) / span).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The tool's point on the move under way, between where it started and where it ends.
    pub fn tool_at(&self) -> Option<Point3> {
        let k = self.done();
        let to = (*self.positions.get(k)?)?;
        let from = if k == 0 { None } else { self.positions[k - 1] };
        let Some(from) = from else {
            return Some(to);
        };
        let f = self.along();
        Some((
            from.0 + (to.0 - from.0) * f,
            from.1 + (to.1 - from.1) * f,
            from.2 + (to.2 - from.2) * f,
        ))
    }

    /// The move the tool is on (or the last one, at the end).
    fn current(&self) -> usize {
        self.done().min(self.ends.len().saturating_sub(1))
    }

    pub fn set_time(&mut self, time: f64) {
        self.time = time.clamp(0.0, self.total());
    }

    /// One move on (+1) or back (−1): to the end of the next move, or of the one before.
    pub fn step_move(&mut self, forward: bool) {
        let t = self.time;
        let target = if forward {
            self.ends.iter().copied().find(|&e| e > t)
        } else {
            self.ends.iter().rev().copied().find(|&e| e < t)
        };
        self.set_time(target.unwrap_or(if forward { self.total() } else { 0.0 }));
    }

    /// To the next (or the previous) operation's or tool's mark.
    pub fn step_mark(&mut self, forward: bool) {
        let t = self.time;
        let target = if forward {
            self.marks.iter().map(|m| m.0).find(|&m| m > t)
        } else {
            self.marks.iter().rev().map(|m| m.0).find(|&m| m < t)
        };
        self.set_time(target.unwrap_or(if forward { self.total() } else { 0.0 }));
    }

    pub fn playing(&self) -> bool {
        self.playing.is_some()
    }

    pub fn play(&mut self, now: Instant) {
        if self.at_end() {
            self.time = 0.0;
        }
        self.playing = Some(now);
    }

    pub fn pause(&mut self) {
        self.playing = None;
    }

    /// Move on by the time since the last frame × the speed; stops at the end.
    pub fn tick(&mut self, now: Instant) {
        let Some(last) = self.playing else {
            return;
        };
        let dt = now.saturating_duration_since(last).as_secs_f64();
        self.set_time(self.time + dt * self.speed);
        self.playing = if self.at_end() { None } else { Some(now) };
    }

    /// The tool cutting at the current move, as the marker draws it.
    pub fn tool_look(&self) -> ToolLook {
        let k = self.current();
        let tool = self.tools.iter().find(|(moves, _)| moves.contains(&k));
        use chipload_core::cutter::Cutter;
        let Some((_, tool)) = tool else {
            return ToolLook {
                cutter: Cutter::Flat { radius: 1.0 },
                from_below: self.from_below,
            };
        };
        let radius = tool.diameter / 2.0;
        // A V-bit without its angle drawn at 90°.
        let fallback = match tool.kind {
            ToolType::Vbit => Cutter::Cone {
                radius,
                tip: 0.0,
                half_angle: std::f64::consts::FRAC_PI_4,
            },
            _ => Cutter::Flat { radius },
        };
        ToolLook {
            cutter: tool.cutter().unwrap_or(fallback),
            from_below: self.from_below,
        }
    }

    /// "12 min 30 s of 41 min · Operation 3 (Outline), copy 2 · X … Y … Z … mm, F 1800,
    /// cutting", lengths and the feed in `units`.
    pub fn readout(
        &self,
        job: Option<&Job>,
        units: chipload_job::Units,
        lang: &impl crate::i18n::Lang,
    ) -> String {
        let mut parts = vec![t!(
            lang,
            "playback-time-of",
            time = duration(lang, units, self.time),
            total = duration(lang, units, self.total())
        )];
        let k = self.current();
        if let Some((_, op, copy)) = self.spans.iter().find(|(moves, _, _)| moves.contains(&k)) {
            let name = job
                .and_then(|j| j.operations.get(*op))
                .map_or("", |o| o.name());
            let label =
                chipload_job::operation_label_message(*op, name).render(lang.lang(), units.into());
            parts.push(if *copy > 1 {
                t!(
                    lang,
                    "playback-operation-copy",
                    operation = label,
                    copy = *copy
                )
            } else {
                label
            });
        }
        if let Some((x, y, z)) = self
            .tool_at()
            .or_else(|| self.positions.last().copied().flatten())
        {
            let n = |mm: f64| crate::draw::fixed(mm, units);
            let at = format!(
                "X {} Y {} Z {} {}",
                n(x),
                n(y),
                n(z),
                chipload_pipeline::units::length_unit(units)
            );
            parts.push(match self.kinds.get(k) {
                Some((MoveKind::Rapid, _)) => t!(lang, "playback-rapid", position = at),
                Some((_, Some(feed))) => {
                    let feed = chipload_pipeline::units::feed_number(*feed, units);
                    t!(lang, "playback-cutting", position = at, feed = feed)
                }
                _ => at,
            });
        }
        parts.join(" · ")
    }
}

impl ChiploadApp {
    /// A new program: playback starts at the end, or keeps its time if the program is
    /// long enough (docs/specs/playback.md §7).
    pub(super) fn reset_playback(&mut self) {
        let (Some(result), Some(job)) = (&self.toolpath.result, &self.toolpath.job) else {
            self.playback = None;
            self.scene.progress = None;
            return;
        };
        let mut next = Playback::new(job, result);
        if let Some(old) = &self.playback
            && !old.at_end()
            && old.time <= next.total()
        {
            next.time = old.time;
        }
        self.playback = Some(next);
    }

    /// Set up what the user guide's screenshots show (docs/specs/user-guide.md §3), from
    /// comma-separated steps `generate`, `simulation`, `3d`,
    /// `half` (the playback half way), `notoolpath` (View > Show toolpath off), `image` (the
    /// first image's window, traced) and `drawing` (the last DXF hidden, the first one's
    /// placement window open), `select` (the first drawn shape selected, with operation 1
    /// open), `part` (the last part's properties), `explode` (the first DXF's explode dialog,
    /// joining ticked), `contour` (a contour with a warning picked from its Browser row).
    /// Run by the test `screenshots` (packaging/docs/screenshots.sh).
    #[cfg(test)]
    pub fn screenshot_setup(&mut self, ctx: &egui::Context, steps: &str) {
        let steps: Vec<&str> = steps.split(',').map(str::trim).collect();
        // The legend would cover part of the canvas.
        self.display.legend_open = false;
        // Only the shots that ask for it show the simulation (it is on at start).
        self.display.simulate = steps.contains(&"simulation");
        // The second setup active, its form open (docs/specs/setups.md §7).
        if steps.contains(&"setup2") {
            self.activate_setup(2);
            self.focus = Focus::Setup(2);
            // Fitted round both boards as they lie now.
            self.fit_pending = true;
        }
        // The active setup's form open (docs/specs/pieces.md §9).
        if steps.contains(&"setup")
            && let Some(id) = self.edited_job().and_then(|job| job.active_setup_id())
        {
            self.focus = Focus::Setup(id);
        }
        if steps.contains(&"generate") || steps.contains(&"simulation") {
            self.generate_and_wait();
        }
        if steps.contains(&"simulation") {
            self.wait_for_simulation(ctx);
        }
        if steps.contains(&"3d") {
            self.view_3d();
        }
        // Drawing a polyline with a value being typed (docs/specs/drawing-input.md §2).
        if steps.contains(&"typing") {
            self.start_drawing(Tool::Polyline);
            for p in [(20.0, 20.0), (80.0, 20.0)] {
                self.draw_click(p, false);
            }
            self.start_typing("40<120", egui::pos2(560.0, 300.0));
            if let Some(typed) = self.canvas_tools.typed.as_mut() {
                typed.focus = false;
            }
        }
        if steps.contains(&"notoolpath") {
            self.display.toolpath = false;
        }
        // The drawing hidden in Simulate, so the carved stock shows (the README's second
        // picture).
        if steps.contains(&"nodrawing") {
            self.set_show_drawing(false);
        }
        // The panels hidden, as P does: the canvas fills the window.
        if steps.contains(&"nopanels") {
            self.panels.toggle_hidden();
        }
        // The first pocket's first rest pass open (docs/specs/rest-passes.md).
        if steps.contains(&"pass") {
            self.focus = Focus::RestPass(0, 0);
        }
        // The first contour with an import warning picked from its Browser row, its layer
        // open (docs/specs/dxf-shapes-in-browser.md §8).
        if steps.contains(&"contour")
            && let Some(id) = self
                .contour_rows
                .values()
                .flatten()
                .find(|r| r.issue.is_some())
                .map(|r| r.id)
        {
            self.pick_alone(id);
            self.reveal_contour = Some(id);
        }
        // The first operation open, its form in Properties.
        if steps.contains(&"op") {
            self.focus = Focus::Op(0);
        }
        // The first V-carve's floor pass open (docs/specs/vcarve-wide-strokes.md).
        if steps.contains(&"floor") {
            self.focus = Focus::FloorPass(0);
        }
        // The first 3D model selected, its properties open (docs/specs/stl-relief.md §9).
        if steps.contains(&"model")
            && let Some(id) = self
                .edit
                .as_ref()
                .and_then(|e| e.job.drawing.models.first())
                .map(|m| m.id)
        {
            self.selection = CanvasSelection::whole(chipload_core::chain::ShapeFrom::Model(id));
            self.focus = Focus::Model(id);
        }
        // *Turn and cut…* on the first model, its top half kept (docs/specs/relief-wizard.md
        // §4).
        if steps.contains(&"turn-cut")
            && let Some(id) = self
                .edit
                .as_ref()
                .and_then(|e| e.job.drawing.models.first())
                .map(|m| m.id)
        {
            self.open_turn_cut(id);
            if let Some(Prompt::TurnCut(state)) = &mut self.dialogs.prompt {
                state.draft.keep = 0.5;
            }
        }
        // The pictures under traced shapes left out, so the cut shows (the README's picture).
        if steps.contains(&"noimages") {
            self.display.images = false;
        }
        let dxfs: Vec<u64> = self
            .edit
            .as_ref()
            .map(|e| e.job.drawing.dxfs.iter().map(|d| d.id).collect())
            .unwrap_or_default();
        if steps.contains(&"drawing")
            && let (Some(&first), Some(&last)) = (dxfs.first(), dxfs.last())
        {
            if last != first {
                self.toggle_hidden(&format!("dxf:{last}"));
            }
            self.focus = Focus::Dxf(first);
        }
        if steps.contains(&"explode")
            && let Some(&first) = dxfs.first()
        {
            self.dialogs.prompt = Some(super::Prompt::Explode {
                of: Source::Dxf(first),
                join: true,
                gap: chipload_job::explode::DEFAULT_JOIN_GAP_MM,
            });
        }
        let first_drawn = self.edit.as_ref().and_then(|e| {
            e.job
                .drawing
                .shapes
                .iter()
                .find(|s| s.is_drawn())
                .map(|s| s.id)
        });
        if steps.contains(&"select")
            && let Some(id) = first_drawn
        {
            self.selection = CanvasSelection::Shapes(BTreeSet::from([id]));
            self.focus = Focus::Job;
        }
        // Draw > Frame… round the first text: a rounded frame with a border, its preview on
        // the canvas and its values under Selection (docs/specs/shape-library.md §5).
        let first_text = self
            .edit
            .as_ref()
            .and_then(|e| e.job.drawing.texts.first().map(|t| t.id));
        if steps.contains(&"frame")
            && let Some(id) = first_text
        {
            self.selection = CanvasSelection::whole(chipload_core::chain::ShapeFrom::Text(id));
            self.start_frame();
            self.canvas_tools.frame.borders = 1;
        }
        // New sign… filled in: its values, the sign drawn and what it adds
        // (docs/specs/sign-maker.md §3).
        if steps.contains(&"new-sign") {
            self.start_sign();
            if let Some(Prompt::Sign(settings)) = self.dialogs.prompt.as_mut() {
                settings.words = "THE NÄSLUNDS".into();
                settings.font = "FreeSerif".into();
                settings.kind = chipload_pipeline::frames::FrameKind::Notched;
                settings.double = true;
                settings.edge = true;
            }
        }
        // The shape library's tab with a few entries: the sign itself, and frames in a
        // group (docs/specs/shape-library.md §5.1).
        if steps.contains(&"shapes") {
            self.screenshot_shape_library();
        }
        let last_part = self
            .edit
            .as_ref()
            .and_then(|e| e.job.parts.last().map(|p| p.id));
        if steps.contains(&"part")
            && let Some(id) = last_part
        {
            self.focus = Focus::Part(id);
        }
        // The first library tool, with the project's tool linked to it
        // (docs/specs/library-in-browser.md).
        if steps.contains(&"library")
            && let Some(uid) = self.user.library.tools.tools.first().map(|t| t.uid.clone())
        {
            self.add_library_tool_uid(&uid);
            self.show_library(user_library::LibraryKind::Tools, Some(&uid));
            ctx.data_mut(|d| {
                d.insert_persisted(egui::Id::new("browser-tools").with("folder-open"), true);
            });
        }
        // The project's machine from the first library profile, in Job settings
        // (docs/specs/linked-machine.md).
        if steps.contains(&"machine")
            && let Some(name) = self
                .user
                .library
                .machines
                .machines
                .first()
                .map(|m| m.name.clone())
        {
            self.use_machine_profile(&name);
            self.focus = Focus::Job;
        }
        // The README's picture: the canvas without the report under it, and an operation's
        // form in Properties (`op2`: the second operation) or a text's (`text1`).
        if steps.contains(&"noreport") {
            self.panels.fold(super::layout::Pane::Report);
        }
        if let Some(n) = steps
            .iter()
            .find_map(|s| s.strip_prefix("op"))
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|&n| n >= 1)
        {
            self.focus = Focus::Op(n - 1);
        }
        // `corner2`: a close-up of the focused operation's second corner, its menu open
        // (docs/specs/dogbone-per-corner.md §6).
        if let Some(k) = steps
            .iter()
            .find_map(|s| s.strip_prefix("corner"))
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|&n| n >= 1)
        {
            self.update_corner_markers();
            if let Some(marker) = self.scene.corner_markers.get(k - 1) {
                let (x, y) = marker.at;
                let z = self.view.top_z;
                self.fit_only = Some(vec![(x - 20.0, y - 12.0, z), (x + 20.0, y + 12.0, z)]);
                self.fit_pending = true;
                self.open_corner_menu(k - 1);
            }
        }
        // `text1`: text 1's properties (not selected, so its carving shows).
        if let Some(id) = steps
            .iter()
            .find_map(|s| s.strip_prefix("text"))
            .and_then(|n| n.parse::<u64>().ok())
        {
            self.focus = Focus::Text(id);
            // With "select" too: the text is selected, its handles showing.
            if steps.contains(&"select") {
                self.selection = CanvasSelection::whole(chipload_core::chain::ShapeFrom::Text(id));
            }
        }
        if steps.contains(&"half")
            && let Some(playback) = &mut self.playback
        {
            playback.set_time(playback.total() / 2.0);
        }
        let first_image = self
            .edit
            .as_ref()
            .and_then(|e| e.job.drawing.images.first().map(|i| i.id));
        if steps.contains(&"image")
            && let Some(id) = first_image
            && self.edit_image(id)
        {
            self.focus = Focus::Image(id);
            self.wait_for_image_preview(ctx);
        }
    }

    /// Put the playback's state into the scene: the progress, and the stock as cut so far
    /// (only when the moves done change).
    pub(super) fn sync_playback(&mut self, ctx: &egui::Context) {
        let Some(playback) = &mut self.playback else {
            self.scene.progress = None;
            return;
        };
        playback.tick(Instant::now());
        if playback.playing() {
            ctx.request_repaint();
        }
        if playback.at_end() {
            self.scene.progress = None;
            if playback.shown.take().is_some() {
                self.scene.sim.clone_from(&self.sim.full_layer);
            }
            return;
        }
        let done = playback.done();
        self.scene.progress = Some(Progress {
            done,
            tool_at: playback.tool_at(),
            tool: playback.tool_look(),
        });
        // The stock follows the tool along a move, not only from move to move
        // (docs/specs/playback.md §3), in steps of 1/256 of the move.
        let along = playback.along();
        let key = (done, (along * 256.0).floor() as u16);
        if playback.shown == Some(key) {
            return;
        }
        playback.shown = Some(key);
        self.show_stock_after(ctx, done, along);
    }

    /// The canvas's stock after `done` moves and the fraction `along` of the next, from the
    /// simulation's history.
    fn show_stock_after(&mut self, ctx: &egui::Context, done: usize, along: f64) {
        let (Some(history), Some(sim), Some(full)) = (
            &self.sim.history,
            &self.sim.simulation,
            &self.sim.full_layer,
        ) else {
            return;
        };
        let stock = history.at(done, along, &sim.numbers);
        let turn = self.shown_turn();
        let image = simulation::image_of(&stock, turn);
        let texture = match &mut self.sim.playback_texture {
            Some(texture) => {
                texture.set(image, egui::TextureOptions::LINEAR);
                texture.id()
            }
            None => {
                let texture =
                    ctx.load_texture("simulation-playback", image, egui::TextureOptions::LINEAR);
                let id = texture.id();
                self.sim.playback_texture = Some(texture);
                id
            }
        };
        self.scene.sim = Some(crate::view::SimLayer {
            texture,
            min: full.min,
            max: full.max,
            surface: simulation::surface_of(&stock, turn),
            patch: None,
        });
    }

    /// The bar under the canvas: play, speed, the slider with its marks, and where it is.
    pub(super) fn playback_bar(&mut self, ui: &mut egui::Ui) {
        let job = self.toolpath.job.clone();
        let Some(playback) = &mut self.playback else {
            return;
        };
        let now = Instant::now();
        // Keys, when no text field has them (docs/specs/playback.md §1).
        if !ui.ctx().egui_wants_keyboard_input() {
            ui.input(|i| {
                let shift = i.modifiers.shift;
                if i.key_pressed(Key::ArrowRight) {
                    playback.pause();
                    if shift {
                        playback.step_mark(true);
                    } else {
                        playback.step_move(true);
                    }
                }
                if i.key_pressed(Key::ArrowLeft) {
                    playback.pause();
                    if shift {
                        playback.step_mark(false);
                    } else {
                        playback.step_move(false);
                    }
                }
                if i.key_pressed(Key::Home) {
                    playback.pause();
                    playback.set_time(0.0);
                }
                if i.key_pressed(Key::End) {
                    playback.pause();
                    playback.set_time(playback.total());
                }
            });
        }
        ui.horizontal(|ui| {
            let play = if playback.playing() { "⏸" } else { "▶" };
            if ui
                .button(play)
                .on_hover_text(t!(ui, "playback-play-hover"))
                .clicked()
            {
                if playback.playing() {
                    playback.pause();
                } else {
                    playback.play(now);
                }
            }
            ComboBox::from_id_salt("playback-speed")
                .width(56.0)
                .selected_text(format!("×{}", playback.speed))
                .show_ui(ui, |ui| {
                    for speed in SPEEDS {
                        if ui
                            .selectable_label(playback.speed == speed, format!("×{speed}"))
                            .clicked()
                        {
                            playback.speed = speed;
                        }
                    }
                });
            let width = ui.available_width().max(100.0);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click_and_drag());
            let total = playback.total().max(f64::MIN_POSITIVE);
            let x_of = |t: f64| rect.left() + (t / total) as f32 * rect.width();
            if (response.dragged() || response.clicked())
                && let Some(p) = response.interact_pointer_pos()
            {
                playback.pause();
                let f = f64::from(((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0));
                playback.set_time(f * total);
            }
            let painter = ui.painter_at(rect.expand(2.0));
            let visuals = ui.visuals();
            let track_y = rect.bottom() - 7.0;
            painter.line_segment(
                [
                    egui::pos2(rect.left(), track_y),
                    egui::pos2(rect.right(), track_y),
                ],
                egui::Stroke::new(3.0, visuals.widgets.inactive.bg_fill),
            );
            let here = x_of(playback.time);
            painter.line_segment(
                [egui::pos2(rect.left(), track_y), egui::pos2(here, track_y)],
                egui::Stroke::new(3.0, visuals.selection.bg_fill),
            );
            for (t, label) in &playback.marks {
                let x = x_of(*t);
                painter.line_segment(
                    [egui::pos2(x, track_y - 5.0), egui::pos2(x, track_y + 4.0)],
                    egui::Stroke::new(1.0, visuals.text_color()),
                );
                if !label.is_empty() {
                    painter.text(
                        egui::pos2(x + 2.0, rect.top()),
                        egui::Align2::LEFT_TOP,
                        label,
                        egui::FontId::proportional(10.0),
                        visuals.weak_text_color(),
                    );
                }
            }
            painter.circle_filled(
                egui::pos2(here, track_y),
                6.0,
                visuals.selection.stroke.color,
            );
        });
        ui.label(
            RichText::new(playback.readout(job.as_ref(), crate::units::display(ui.ctx()), ui))
                .small(),
        );
    }
}

#[cfg(test)]
impl ChiploadApp {
    /// Fill the settings folder's shape library for the guide's picture and show it.
    fn screenshot_shape_library(&mut self) {
        use chipload_pipeline::frames::{FrameKind, FrameSize, NewFrame, add_frame};
        use chipload_pipeline::shape_library::{entry_from, save, shapes_dir};
        let (Some(dir), Some(edit)) = (self.user.settings_dir.clone(), self.edit.as_ref()) else {
            return;
        };
        let dir = shapes_dir(&dir);
        let job = edit.job.clone();
        let all: Vec<u64> = job.drawing.shapes.iter().map(|s| s.id).collect();
        if let Ok(entry) = entry_from(&job, &all, &[]) {
            let _ = save(&dir, "Welcome sign", &entry, true);
        }
        let blank = chipload_pipeline::empty_project();
        for (kind, name, borders) in [
            (FrameKind::Oval, "Oval", 1),
            (FrameKind::Arched, "Arched top", 2),
            (FrameKind::Plaque, "Plaque", 1),
            (FrameKind::Notched, "Notched", 1),
            (FrameKind::Chamfered, "Chamfered", 0),
        ] {
            let mut frame = NewFrame::new(
                kind,
                FrameSize::Fixed {
                    width: 200.0,
                    height: 100.0,
                    center: None,
                },
            );
            frame.borders = borders;
            if let Ok(done) = add_frame(&blank, &frame)
                && let Ok(entry) = entry_from(&done.job, &done.new_ids, &[])
            {
                let _ = save(&dir, &format!("Frames/{name}"), &entry, true);
            }
        }
        self.selection = CanvasSelection::Shapes(all.into_iter().collect());
        self.focus = Focus::Selection;
        self.panels.show(super::layout::Pane::Shapes);
    }
}
