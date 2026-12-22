// SPDX-License-Identifier: GPL-3.0-or-later
//! Material-removal simulation (docs/specs/simulation.md §7).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use chipload_core::math;
use chipload_job::migrations::migrate;
use chipload_job::{Job, Spindle, parse_job};
use chipload_pipeline::Cancel;
use chipload_pipeline::simulate::{
    DISPLAY_CELLS, History, PRINT_PALETTE, Simulation, simulate, simulate_with_history,
};
use chipload_toolpath::ToolGroup;
use chipload_toolpath::model::{Move, Program};
use serde_json::{Value, json};

const CELL: f64 = 0.1;

/// A 60 × 40 × 10 mm stock, Z0 on top, with one tool.
fn job(tool: Value) -> Job {
    parse_job(
        migrate(json!({
            "schema_version": 21, // written as v21 JSON: migrated into one part
            "drawing": {"shapes": [], "next_shape_id": 1, "dxfs": []},
            "stock": {"x": 60, "y": 40, "thickness": 10, "origin": "bottom_left",
                      "max_overcut": 1.0},
            "machine": {"post": "grbl", "safe_z": 5, "spindle": "cw", "tool_change": "files"},
            "tools": [tool],
            "operations": [{"type": "profile", "select": {"layer": "L"}, "side": "outside",
                "direction": "climb", "tool": 1, "start_depth": 0, "end_depth": 2,
                "clearance": 0, "step_down": 2, "feed": 1000, "plunge_feed": 300,
                "entry": {"type": "plunge"}}],
        }))
        .unwrap(),
        "test.json",
    )
    .unwrap()
}

fn endmill(diameter: f64) -> Value {
    json!({"id": 1, "type": "endmill", "diameter": diameter, "rpm": 18000})
}

fn run(job: &Job, moves: Vec<Move>) -> Simulation {
    let program = Program {
        tool_id: 1,
        tool_diameter: job.tools[0].diameter,
        rpm: 18000.0,
        spindle: Spindle::Cw,
        safe_z: 5.0,
        moves,
        comments: Vec::new(),
    };
    let groups = vec![ToolGroup {
        tool: job.tools[0].clone(),
        operations: vec![chipload_job::OpRef::op(0)],
        moves: 0..program.moves.len(),
    }];
    simulate(job, &program, &groups, Some(CELL), &Cancel::new()).unwrap()
}

/// The height at the cell whose centre is nearest to (x, y).
fn at(sim: &Simulation, x: f64, y: f64) -> f64 {
    let i = ((x - sim.origin.0) / sim.cell).floor() as usize;
    let j = ((y - sim.origin.1) / sim.cell).floor() as usize;
    sim.height(i, j)
}

fn plunge(x: f64, y: f64, z: f64) -> Vec<Move> {
    vec![
        Move::rapid_z(5.0),
        Move::rapid_xy((x, y)),
        Move::feed_z(z, 300.0),
        Move::rapid_z(5.0),
    ]
}

#[test]
fn a_plunge_makes_a_round_hole_of_the_tool() {
    let sim = run(&job(endmill(6.0)), plunge(20.0, 20.0, -3.0));
    assert_eq!(at(&sim, 20.0, 20.0), -3.0);
    assert_eq!(at(&sim, 22.9, 20.0), -3.0);
    // Outside the tool's radius plus a cell: untouched.
    assert_eq!(at(&sim, 23.2, 20.0), 0.0);
    assert_eq!(at(&sim, 20.0, 16.8), 0.0);
    // πr²·depth = 84.8 mm³, within a cell's width round the edge.
    let volume = sim.numbers.removed_cm3 * 1000.0;
    let ring = 2.0 * std::f64::consts::PI * 3.0 * CELL * 3.0;
    assert!((volume - 84.823).abs() < ring, "{volume}");
    assert_eq!(sim.numbers.deepest, Some(-3.0));
    assert_eq!(sim.numbers.below_bottom, None);
}

#[test]
fn a_slot_has_the_tools_width_and_a_flat_floor() {
    let mut moves = plunge(10.0, 20.0, -2.0);
    moves.insert(3, Move::feed_xy((50.0, 20.0), 1000.0));
    let sim = run(&job(endmill(6.0)), moves);
    for x in [10.0, 25.0, 40.0, 50.0] {
        assert_eq!(at(&sim, x, 20.0), -2.0, "{x}");
        assert_eq!(at(&sim, x, 22.95), -2.0);
        assert_eq!(at(&sim, x, 23.1), 0.0);
    }
}

#[test]
fn a_ramp_leaves_a_sloping_floor() {
    let moves = vec![
        Move::rapid_z(5.0),
        Move::rapid_xy((10.0, 20.0)),
        Move::feed_z(0.0, 300.0),
        Move::feed_xyz((50.0, 20.0), -4.0, 1000.0),
        Move::rapid_z(5.0),
    ];
    let sim = run(&job(endmill(2.0)), moves);
    // Under the tool's front edge the lowest point is where the edge passed lowest: the
    // floor at x is the ramp's Z at x + r (the tool covers x until its centre is r past it).
    for x in [20.05, 30.05, 40.05] {
        let want = -4.0 * ((x + 1.0 - 10.0) / 40.0);
        assert!(
            (at(&sim, x, 20.0) - want).abs() < 0.02,
            "{x}: {}",
            at(&sim, x, 20.0)
        );
    }
}

#[test]
fn a_v_bit_groove_is_as_wide_as_its_cone() {
    // 90° V-bit, 2 mm deep: 4 mm wide at the top.
    let vbit = json!({"id": 1, "type": "vbit", "diameter": 12.7, "angle": std::f64::consts::FRAC_PI_2,
                      "rpm": 18000});
    let mut moves = plunge(10.0, 20.0, -2.0);
    moves.insert(3, Move::feed_xy((50.0, 20.0), 1000.0));
    let sim = run(&job(vbit), moves);
    // The cell the axis runs along (its lower edge) shows the tip's depth; the one beside
    // it the cone's, at its centre.
    assert_eq!(at(&sim, 30.0, 20.05), -2.0);
    assert!((at(&sim, 30.0, 19.95) - -1.95).abs() < 0.01);
    assert!(at(&sim, 30.0, 21.95) < 0.0);
    assert_eq!(at(&sim, 30.0, 22.05), 0.0);
}

/// A groove narrower than a cell still shows, straight or round (issue #34: a V-bit
/// 0.01 mm deep cuts 0.02 mm wide, between the cells' centres).
#[test]
fn a_groove_narrower_than_a_cell_still_shows() {
    let vbit = json!({"id": 1, "type": "vbit", "diameter": 0.2, "angle": std::f64::consts::FRAC_PI_2,
                      "rpm": 18000});
    // Along a line between cell centres, and on a slant.
    let mut moves = plunge(10.03, 20.03, -0.01);
    moves.insert(3, Move::feed_xy((50.03, 20.03), 1000.0));
    moves.insert(4, Move::feed_xy((60.07, 31.11), 1000.0));
    let sim = run(&job(vbit), moves);
    for x in [12.0, 30.0, 49.0] {
        assert!((at(&sim, x, 20.03) + 0.01).abs() < 1e-6, "{x}");
    }
    let mut x = 50.5;
    while x < 60.0 {
        let y = 20.03 + (x - 50.03) * (31.11 - 20.03) / (60.07 - 50.03);
        assert!((at(&sim, x, y) + 0.01).abs() < 1e-6, "{x}, {y}");
        x += 0.37;
    }
    // Only along it.
    assert_eq!(at(&sim, 30.0, 20.25), 0.0);
}

#[test]
fn a_drill_leaves_a_cone_at_the_bottom() {
    let drill = json!({"id": 1, "type": "drill", "diameter": 8, "rpm": 6000});
    let sim = run(&job(drill), plunge(20.0, 20.0, -6.0));
    assert!((at(&sim, 20.05, 20.05) - -6.0).abs() < 0.1);
    // 118°: the side rises cot(59°) = 0.6 mm per mm out.
    let slope = 1.0 / math::tan(59.0f64.to_radians());
    let h = at(&sim, 23.05, 20.05);
    let want = -6.0 + slope * 3.05;
    assert!((h - want).abs() < 0.1, "{h} vs {want}");
    assert!(sim.numbers.drill_point_assumed);
    assert!(sim.lines().iter().any(|l| l.contains("118° point")));
}

#[test]
fn rapids_cut_nothing_and_cells_only_go_down() {
    let moves = vec![
        Move::rapid_z(5.0),
        Move::rapid_xy((20.0, 20.0)),
        Move::rapid_z(-1.0),
        Move::rapid_xy((40.0, 20.0)),
    ];
    let sim = run(&job(endmill(6.0)), moves);
    assert!(sim.heights.iter().all(|&h| h == 0.0));
    assert_eq!(sim.numbers.deepest, None);
    // Deep, then shallow over the same place: the deep cut stays.
    let mut moves = plunge(20.0, 20.0, -3.0);
    moves.extend(plunge(20.0, 20.0, -1.0));
    let sim = run(&job(endmill(6.0)), moves);
    assert_eq!(at(&sim, 20.0, 20.0), -3.0);
}

#[test]
fn a_cut_below_the_stock_is_reported() {
    let sim = run(&job(endmill(6.0)), plunge(20.0, 20.0, -10.5));
    assert!((sim.numbers.below_bottom.unwrap() - 0.5).abs() < 1e-9);
    assert!(
        sim.lines()
            .iter()
            .any(|l| l.contains("0.500 mm below the stock bottom"))
    );
}

#[test]
fn the_same_input_gives_the_same_heights_and_image() {
    let mut moves = plunge(10.0, 20.0, -2.0);
    moves.insert(3, Move::feed_xyz((50.0, 30.0), -3.0, 1000.0));
    let a = run(&job(endmill(6.0)), moves.clone());
    let b = run(&job(endmill(6.0)), moves);
    assert_eq!(a, b);
    assert_eq!(a.heights_hash(), b.heights_hash());
    assert_eq!(a.png(PRINT_PALETTE).unwrap(), b.png(PRINT_PALETTE).unwrap());
    // One pixel per cell.
    assert_eq!(a.shaded(PRINT_PALETTE).len(), 600 * 400 * 4);
}

#[test]
fn a_cell_size_out_of_range_or_too_fine_is_refused() {
    let job = job(endmill(6.0));
    let program = Program {
        tool_id: 1,
        tool_diameter: 6.0,
        rpm: 18000.0,
        spindle: Spindle::Cw,
        safe_z: 5.0,
        moves: Vec::new(),
        comments: Vec::new(),
    };
    for cell in [0.01, 20.0] {
        let err = simulate(&job, &program, &[], Some(cell), &Cancel::new()).unwrap_err();
        assert!(
            err.to_string().contains("cell size must be between"),
            "{err}"
        );
    }
    let mut big = job.clone();
    big.stock_mut().x = 2000.0;
    big.stock_mut().y = 1000.0;
    let err = simulate(&big, &program, &[], Some(0.1), &Cancel::new()).unwrap_err();
    assert!(err.to_string().contains("use a larger cell"), "{err}");
}

// -- history for playback (docs/specs/playback.md §8)

/// A program of plunges, slots and ramps at various depths, from a seed.
fn wandering(seed: u64) -> Vec<Move> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };
    let mut moves = vec![Move::rapid_z(5.0), Move::rapid_xy((30.0, 20.0))];
    for _ in 0..40 {
        let p = (5.0 + next() * 50.0, 5.0 + next() * 30.0);
        let z = -next() * 6.0;
        match (next() * 3.0) as u32 {
            0 => moves.push(Move::feed_xyz(p, z, 1000.0)),
            1 => moves.push(Move::feed_xy(p, 1000.0)),
            _ => {
                moves.push(Move::rapid_z(5.0));
                moves.push(Move::rapid_xy(p));
                moves.push(Move::feed_z(z, 300.0));
            }
        }
    }
    moves.push(Move::rapid_z(5.0));
    moves
}

fn with_history(job: &Job, moves: &[Move], cell: f64) -> (Simulation, History) {
    let (program, groups) = program_of(job, moves.to_vec());
    let (sim, history) =
        simulate_with_history(job, &program, &groups, Some(cell), &Cancel::new()).unwrap();
    (sim, history.unwrap())
}

fn program_of(job: &Job, moves: Vec<Move>) -> (Program, Vec<ToolGroup>) {
    let program = Program {
        tool_id: 1,
        tool_diameter: job.tools[0].diameter,
        rpm: 18000.0,
        spindle: Spindle::Cw,
        safe_z: 5.0,
        moves,
        comments: Vec::new(),
    };
    let groups = vec![ToolGroup {
        tool: job.tools[0].clone(),
        operations: vec![chipload_job::OpRef::op(0)],
        moves: 0..program.moves.len(),
    }];
    (program, groups)
}

#[test]
fn the_history_gives_the_stock_after_any_move() {
    let vbit = json!({"id": 1, "type": "vbit", "diameter": 6, "angle": 1.0, "rpm": 18000});
    for (tool, cell) in [(endmill(4.0), 0.1), (endmill(4.0), 0.05), (vbit, 0.1)] {
        let job = job(tool);
        let moves = wandering(7);
        let (sim, history) = with_history(&job, &moves, cell);
        let factor = sim.factor_for(DISPLAY_CELLS, usize::MAX);
        assert_eq!((history.columns, history.rows), {
            let c = sim.coarsened(factor);
            (c.columns, c.rows)
        });
        for done in [0, 1, 5, 17, 40, 77, moves.len()] {
            let done = done.min(moves.len());
            let (program, groups) = program_of(&job, moves[..done].to_vec());
            let fresh = simulate(&job, &program, &groups, Some(cell), &Cancel::new())
                .unwrap()
                .coarsened(factor);
            assert_eq!(
                history.heights_after(done),
                fresh.heights,
                "cell {cell}, after {done} moves"
            );
        }
        // At the end: the display grid of the full simulation.
        assert_eq!(
            history.heights_after(moves.len()),
            sim.coarsened(factor).heights
        );
        // Each cell's entries in move order, going down.
        for c in 0..history.columns * history.rows {
            let run = history.cell_entries(c);
            for w in run.windows(2) {
                assert!(w[0].step < w[1].step && w[0].z > w[1].z, "{w:?}");
            }
        }
        // Part of the way along a move lies between before it and after it.
        for done in [1, 17, 40] {
            let done = done.min(moves.len() - 1);
            assert_eq!(
                history.heights_at(done, 1.0),
                history.heights_after(done + 1)
            );
            let (before, part) = (history.heights_after(done), history.heights_at(done, 0.5));
            assert!(before.iter().zip(&part).all(|(b, p)| p <= b));
        }
        assert!(!history.is_empty());
    }
}

/// A long straight slot cuts the stock as the tool goes along it, not all at once at its
/// end (docs/specs/playback.md §3).
#[test]
fn a_long_move_is_cut_as_the_tool_goes() {
    let job = job(endmill(4.0));
    let moves = vec![
        Move::rapid_z(5.0),
        Move::rapid_xy((5.0, 20.0)),
        Move::feed_z(-2.0, 300.0),
        Move::feed_xy((55.0, 20.0), 1000.0),
        Move::rapid_z(5.0),
    ];
    let (_, history) = with_history(&job, &moves, CELL);
    let height_at = |heights: &[f32], x: f64| {
        let i = ((x - history.origin.0) / history.cell) as usize;
        let j = ((20.0 - history.origin.1) / history.cell) as usize;
        f64::from(heights[j * history.columns + i])
    };
    // Halfway along the slot (x 30): cut behind the tool, not yet ahead of it.
    let half = history.heights_at(3, 0.5);
    assert!(height_at(&half, 20.0) < -1.9, "behind the tool");
    assert!(
        height_at(&half, 31.0) < -1.9,
        "under the tool's leading half"
    );
    assert!(height_at(&half, 40.0) > -0.01, "ahead of the tool");
    // Each cell reached is cut no later than the move's end.
    let quarter = history.heights_at(3, 0.25);
    for c in 0..history.columns * history.rows {
        assert!(half[c] <= quarter[c]);
    }
}

/// The per-frame work while dragging the playback slider (docs/specs/playback.md §4), on a
/// 600 × 400 mm sheet with a long program. Printed, not asserted (machines differ): run
/// with `cargo test --release -p chipload-pipeline --test simulate -- --ignored --nocapture`.
#[test]
#[ignore]
fn playback_frame_timing() {
    let mut job = job(endmill(6.0));
    job.stock_mut().x = 600.0;
    job.stock_mut().y = 400.0;
    // Rows of cuts over the whole sheet in three depth passes: about 10 000 moves.
    let mut moves = vec![Move::rapid_z(5.0), Move::rapid_xy((10.0, 10.0))];
    for pass in 1..=3 {
        moves.push(Move::feed_z(-2.0 * f64::from(pass), 300.0));
        for row in 0..80 {
            let y = 10.0 + f64::from(row) * 4.8;
            for step in 0..42 {
                let x = if row % 2 == 0 {
                    10.0 + f64::from(step) * 14.0
                } else {
                    584.0 - f64::from(step) * 14.0
                };
                moves.push(Move::feed_xy((x, y), 2000.0));
            }
        }
    }
    let (program, groups) = program_of(&job, moves);
    let started = std::time::Instant::now();
    let (sim, history) =
        simulate_with_history(&job, &program, &groups, None, &Cancel::new()).unwrap();
    let history = history.unwrap();
    println!(
        "{} moves; simulation with history: {:.0} ms; cells {} ({} × {}); display {} × {}; \
         {} history entries ({:.0} MB)",
        program.moves.len(),
        started.elapsed().as_secs_f64() * 1000.0,
        sim.cell,
        sim.columns,
        sim.rows,
        history.columns,
        history.rows,
        history.len(),
        history.len() as f64 * 8.0 / 1e6
    );
    let frames = 20;
    let started = std::time::Instant::now();
    for f in 0..frames {
        let stock = history.after(program.moves.len() * f / frames, &sim.numbers);
        let pixels = stock.shaded(PRINT_PALETTE);
        assert!(!pixels.is_empty());
    }
    println!(
        "per frame (heights + shading): {:.1} ms",
        started.elapsed().as_secs_f64() * 1000.0 / frames as f64
    );
}

/// A 40 × 30 mm rectangle pocketed 2 mm deep with a 12 mm endmill, then, with `rest`,
/// rest machined with a 3 mm one (docs/specs/rest-machining.md §8).
fn rest_job(rest: bool) -> Job {
    let pocket = |tool: i64, rest: Value| {
        json!({"type": "pocket", "select": {"layer": "L"}, "tool": tool,
            "start_depth": 0, "end_depth": 2, "clearance": 0, "step_down": 2,
            "stepover": 0.4, "direction": "climb", "feed": 1000, "plunge_feed": 300,
            "strategy": {"type": "rings"}, "entry": {"type": "plunge"},
            "round_corners": false, "corners": null, "rest": rest})
    };
    let mut operations = vec![pocket(1, Value::Null)];
    if rest {
        operations.push(pocket(2, json!({"after_tool": 1})));
    }
    parse_job(
        migrate(json!({
            "schema_version": 21, // written as v21 JSON: migrated into one part
            "drawing": {"shapes": [{"id": 1, "layer": "L", "kind": "rectangle",
                "center": [30, 20], "length": 40, "width": 30, "angle": 0}],
                "next_shape_id": 2, "dxfs": []},
            "stock": {"x": 60, "y": 40, "thickness": 10, "origin": "bottom_left",
                      "max_overcut": 1.0},
            "machine": {"post": "grbl", "safe_z": 5, "spindle": "cw", "tool_change": "program"},
            "tools": [
                {"id": 1, "diameter": 12.0, "rpm": 18000, "center_cutting": true},
                {"id": 2, "diameter": 3.0, "rpm": 18000, "center_cutting": true},
            ],
            "operations": operations,
        }))
        .unwrap(),
        "test.json",
    )
    .unwrap()
}

/// Whether the cell centre (x, y) lies where a tool of radius `r` can't reach in the
/// pocket's corners (the fillet of radius r a square corner keeps), with `slack` mm round it.
fn in_corner_fillet(x: f64, y: f64, r: f64, slack: f64) -> bool {
    let (x0, x1, y0, y1) = (10.0, 50.0, 5.0, 35.0);
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        .into_iter()
        .any(|(cx, cy)| {
            let (dx, dy) = ((x - cx).abs(), (y - cy).abs());
            if dx >= r + slack || dy >= r + slack {
                return false;
            }
            // Outside the circle the tool's edge follows in the corner.
            math::hypot(dx - r, dy - r) > r - slack
        })
}

#[test]
fn rest_machining_cuts_the_floor_into_the_small_tool_s_corners() {
    let simulated = |rest: bool| {
        let job = rest_job(rest);
        let result = chipload_pipeline::run_job(&job).unwrap();
        simulate(
            &job,
            &result.program,
            &result.groups,
            Some(CELL),
            &Cancel::new(),
        )
        .unwrap()
    };
    let with = simulated(true);
    let without = simulated(false);
    let mut standing_before = 0;
    for j in 0..with.rows {
        for i in 0..with.columns {
            let x = with.origin.0 + (i as f64 + 0.5) * CELL;
            let y = with.origin.1 + (j as f64 + 0.5) * CELL;
            if !(10.0..50.0).contains(&x) || !(5.0..35.0).contains(&y) {
                continue;
            }
            if in_corner_fillet(x, y, 1.5, 2.0 * CELL) {
                continue;
            }
            assert_eq!(with.height(i, j), -2.0, "({x:.2}, {y:.2}) is not cut");
            if without.height(i, j) > -2.0 {
                standing_before += 1;
                assert!(in_corner_fillet(x, y, 6.0, 2.0 * CELL), "({x:.2}, {y:.2})");
            }
        }
    }
    // The 12 mm tool alone leaves its corners: 4 · r²(1 − π/4) ≈ 30.9 mm², less the
    // 3 mm tool's, in cells of 0.01 mm².
    assert!(standing_before > 2500, "{standing_before} cells");
}

/// A chamfer (docs/specs/chamfer.md §8): 2 mm wide with a 90° V-bit with a 0.2 mm flat
/// round the golden box side (X 40 … 160, Y 40 … 120): as deep as the width at the line,
/// half that halfway in, untouched at the width into the part.
#[test]
fn a_chamfer_is_as_deep_as_wide_at_the_line_and_ends_at_its_width() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/jobs/v36/chamfer.chipload");
    let mut job = chipload_job::load_job(&path).unwrap();
    job.operations.retain(|op| op.name() == "Box edge");
    let contours = chipload_pipeline::load_drawing(&job).unwrap().contours;
    let plan = chipload_toolpath::plan_job(&job, &contours).unwrap();
    let sim = simulate(
        &job,
        &plan.program,
        &plan.groups,
        Some(CELL),
        &Cancel::new(),
    )
    .unwrap();
    // Across the left side, halfway up, at cell centres.
    let near = |x: f64, want: f64| {
        let got = at(&sim, x, 80.05);
        assert!((got - want).abs() < 0.06, "at x {x}: {got}, not {want}");
    };
    near(39.95, -2.0);
    near(41.05, -0.95);
    near(42.15, 0.0);
    // The far corner is turned as a cone: 2 mm deep at the corner, nothing 2 mm in.
    let corner = at(&sim, 159.95, 119.95);
    assert!(corner < -1.9, "corner: {corner}");
    assert_eq!(at(&sim, 157.9, 117.9), 0.0);
}

/// A flute (docs/specs/fluting.md §10): the golden 6 mm ball nose flute along X = 40 from
/// Y 40 to 180, ramped 25 mm at both ends, 3 mm deep: nothing at its ends, half the depth
/// halfway along a ramp, the full depth in the middle, as wide as the ball there.
#[test]
fn a_flute_follows_its_profile_along_the_shape() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/jobs/v36/flute.chipload");
    let mut job = chipload_job::load_job(&path).unwrap();
    job.operations.retain(|op| op.name() == "Ramped both ends");
    let contours = chipload_pipeline::load_drawing(&job).unwrap().contours;
    let plan = chipload_toolpath::plan_job(&job, &contours).unwrap();
    let sim = simulate(
        &job,
        &plan.program,
        &plan.groups,
        Some(CELL),
        &Cancel::new(),
    )
    .unwrap();
    let near = |x: f64, y: f64, want: f64| {
        let got = at(&sim, x, y);
        assert!(
            (got - want).abs() < 0.06,
            "at ({x}, {y}): {got}, not {want}"
        );
    };
    near(40.05, 52.55, -1.5);
    near(40.05, 110.05, -3.0);
    near(40.05, 167.45, -1.5);
    // Beyond the ball's edge, 3 mm from the line: untouched.
    near(43.15, 110.05, 0.0);
    // The ends: a ball's tip at the surface marks nothing.
    assert!(at(&sim, 40.05, 39.95) > -0.06);
}

/// A fill pattern (docs/specs/fill-pattern.md §10): the golden rings, 3 mm apart in a circle
/// of radius 30 about (230, 160), 0.5 mm deep with a 90° V-bit with a 0.2 mm flat (grooves
/// 1.2 mm wide): cut on each ring, untouched between them and at the edge.
#[test]
fn pattern_rings_are_grooves_one_spacing_apart() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/jobs/v36/pattern.chipload");
    let mut job = chipload_job::load_job(&path).unwrap();
    job.operations.retain(|op| op.name() == "Rings");
    let contours = chipload_pipeline::load_drawing(&job).unwrap().contours;
    let plan = chipload_toolpath::plan_job(&job, &contours).unwrap();
    let sim = simulate(
        &job,
        &plan.program,
        &plan.groups,
        Some(CELL),
        &Cancel::new(),
    )
    .unwrap();
    let near = |x: f64, want: f64| {
        let got = at(&sim, x, 160.05);
        assert!((got - want).abs() < 0.06, "at x {x}: {got}, not {want}");
    };
    near(257.05, -0.5);
    near(254.05, -0.5);
    near(255.55, 0.0);
    near(259.95, 0.0);
}

/// A prism (docs/specs/prism.md §7): the golden 12 × 60 rectangle (X 34 … 46, Y 80 … 140)
/// with a pointed 90° V-bit: its ridge along X 40 at the surface, 3 mm down halfway to the
/// edge, 6 mm at the edge, and the trench outside rising back to the surface 6 mm out.
#[test]
fn a_prism_is_a_roof_with_its_ridge_on_the_centre_line() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/jobs/v36/prism.chipload");
    let mut job = chipload_job::load_job(&path).unwrap();
    job.operations.retain(|op| op.name() == "Ridges");
    if let chipload_job::Operation::Prism(p) = &mut job.operations[0] {
        p.select.shapes = Some(vec![1]);
    }
    let contours = chipload_pipeline::load_drawing(&job).unwrap().contours;
    let plan = chipload_toolpath::plan_job(&job, &contours).unwrap();
    let sim = simulate(
        &job,
        &plan.program,
        &plan.groups,
        Some(CELL),
        &Cancel::new(),
    )
    .unwrap();
    let near = |x: f64, want: f64| {
        let got = at(&sim, x, 110.05);
        assert!((got - want).abs() < 0.08, "at x {x}: {got}, not {want}");
    };
    near(40.05, 0.0);
    near(43.05, -3.0);
    near(37.05, -3.0);
    near(45.95, -6.0);
    near(49.05, -3.0);
    near(52.15, 0.0);
}

/// A moulding (docs/specs/moulding.md §11): the golden tapered cove (6 mm, left of the line
/// from (170, 30) to (280, 30)) with a 6 mm ball: across its middle the height map follows
/// the cove (centre on the path's top edge) within the ridges and what the ball can't reach.
#[test]
fn a_moulding_cuts_its_section_along_the_path() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/jobs/v36/moulding.chipload");
    let mut job = chipload_job::load_job(&path).unwrap();
    job.operations.retain(|op| op.name() == "Tapered cove");
    let contours = chipload_pipeline::load_drawing(&job).unwrap().contours;
    let plan = chipload_toolpath::plan_job(&job, &contours).unwrap();
    let sim = simulate(
        &job,
        &plan.program,
        &plan.groups,
        Some(CELL),
        &Cancel::new(),
    )
    .unwrap();
    // Across the middle (x 225): the cove's depth −√(36 − d²) at d mm from the path, the
    // ball reaching it to within its ridges where the cove isn't too steep for it.
    for d in [0.55, 1.55, 2.55, 3.55] {
        let want = -(36.0f64 - d * d).sqrt();
        let got = at(&sim, 225.05, 30.0 + d);
        assert!((got - want).abs() < 0.12, "at d {d}: {got}, not {want}");
    }
    // Beyond the profile: untouched; near the ends, shallower (the taper).
    assert!(at(&sim, 225.05, 37.05) > -0.05);
    assert!(at(&sim, 172.05, 30.55) > -3.0);
}

/// docs/specs/simulation-detail.md §5: a 1500 × 3000 mm board at Normal and at Fine, and
/// the 3D view's detail patch made from the Fine grid. Prints timings; run with
/// `cargo test --release -p chipload-pipeline --test simulate -- --ignored --nocapture`.
#[test]
#[ignore]
fn fine_detail_timing() {
    use chipload_job::library::SimDetail;
    use chipload_pipeline::simulate::{DISPLAY_CELLS, detail_cell};
    let mut job = job(endmill(6.0));
    job.stock_mut().x = 1500.0;
    job.stock_mut().y = 3000.0;
    // Rows of cuts over the whole board in three depth passes: about 15 000 moves.
    let mut moves = vec![Move::rapid_z(5.0), Move::rapid_xy((10.0, 10.0))];
    for pass in 1..=3 {
        moves.push(Move::feed_z(-2.0 * f64::from(pass), 300.0));
        for row in 0..100 {
            let y = 10.0 + f64::from(row) * 29.0;
            for step in 0..50 {
                let x = if row % 2 == 0 {
                    10.0 + f64::from(step) * 29.0
                } else {
                    1490.0 - f64::from(step) * 29.0
                };
                moves.push(Move::feed_xy((x, y), 2000.0));
            }
        }
    }
    let (program, groups) = program_of(&job, moves);
    for detail in [SimDetail::Normal, SimDetail::Fine] {
        let cell = detail_cell(&job, detail);
        let started = std::time::Instant::now();
        let (sim, _) =
            simulate_with_history(&job, &program, &groups, cell, &Cancel::new()).unwrap();
        println!(
            "{detail:?}: {} moves, cells {} ({} × {}): {:.0} ms",
            program.moves.len(),
            sim.cell,
            sim.columns,
            sim.rows,
            started.elapsed().as_secs_f64() * 1000.0
        );
        if detail == SimDetail::Fine {
            let started = std::time::Instant::now();
            let crop = sim.cropped((600.0, 1400.0), (900.0, 1600.0)).unwrap();
            let patch = crop.coarsened(crop.factor_for(DISPLAY_CELLS, usize::MAX));
            println!(
                "patch 300 × 200 mm: {} × {} cells of {} mm in {:.1} ms",
                patch.columns,
                patch.rows,
                patch.cell,
                started.elapsed().as_secs_f64() * 1000.0
            );
            let started = std::time::Instant::now();
            let turned = sim
                .cropped_turned(
                    (600.0, 1400.0),
                    (900.0, 1600.0),
                    chipload_job::Turn::LeftRight,
                )
                .unwrap();
            println!(
                "the same patch's cells on the board turned over: {:.1} ms",
                started.elapsed().as_secs_f64() * 1000.0
            );
            assert_eq!(turned.columns, crop.columns);
        }
    }
}
