// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// A sampled reference for [`lowest_over`].
fn sampled(p: (f64, f64), a: (f64, f64, f64), b: (f64, f64, f64), shape: Shape) -> Option<f64> {
    let n = 200_000;
    (0..=n)
        .filter_map(|k| {
            let t = k as f64 / n as f64;
            let c = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let d = math::hypot(c.0 - p.0, c.1 - p.1);
            let h = match shape {
                Shape::Flat { radius } => (d <= radius).then_some(0.0),
                Shape::Cone { radius, tip, slope } => {
                    (d <= radius).then(|| slope * (d - tip).max(0.0))
                }
                Shape::Round(cutter) => cutter.height_at(d),
            }?;
            Some(a.2 + (b.2 - a.2) * t + h)
        })
        .reduce(f64::min)
}

#[test]
fn the_exact_minimum_agrees_with_sampling() {
    let shapes = [
        Shape::Flat { radius: 3.0 },
        Shape::Cone {
            radius: 6.35,
            tip: 0.0,
            slope: 1.0 / math::tan(30.0f64.to_radians()),
        },
        Shape::Cone {
            radius: 6.35,
            tip: 0.5,
            slope: 1.0 / math::tan(45.0f64.to_radians()),
        },
        Shape::Cone {
            radius: 4.0,
            tip: 0.0,
            slope: 1.0 / math::tan(59.0f64.to_radians()),
        },
        Shape::Round(Cutter::Ball { radius: 3.0 }),
        Shape::Round(Cutter::TaperedBall {
            radius: 3.175,
            ball: 0.5,
            half_angle: 7.5f64.to_radians(),
        }),
        Shape::Round(Cutter::Bull {
            radius: 3.0,
            corner: 1.0,
        }),
    ];
    // A deterministic spread of moves and points.
    let mut seed = 12345u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 11) as f64) / ((1u64 << 53) as f64)
    };
    for shape in shapes {
        for _ in 0..300 {
            let a = (next() * 20.0, next() * 20.0, -next() * 5.0);
            let b = (next() * 20.0, next() * 20.0, -next() * 5.0);
            let p = (next() * 20.0, next() * 20.0);
            let exact = lowest_over(p, a, b, shape);
            let reference = sampled(p, a, b, shape);
            match (exact, reference) {
                (Some(e), Some(r)) => {
                    assert!(e <= r + 1e-9, "{shape:?} {a:?} {b:?} {p:?}: {e} > {r}");
                    assert!(r - e < 1e-3, "{shape:?} {a:?} {b:?} {p:?}: {e} vs {r}");
                }
                (None, None) => {}
                // Only at the very edge of reach, where sampling can miss it.
                (Some(_), None) => {}
                (None, Some(r)) => panic!("{shape:?} {a:?} {b:?} {p:?}: missed {r}"),
            }
        }
    }
}

#[test]
fn a_coarser_grid_keeps_the_lowest_cell() {
    let sim = Simulation {
        origin: (0.0, 0.0),
        cell: 1.0,
        columns: 3,
        rows: 2,
        heights: vec![0.0, -1.0, 0.0, 0.0, 0.0, -2.0],
        floors: vec![-10.0, -10.0, -9.0, -10.0, -10.0, -10.0],
        top: 0.0,
        bottom: -10.0,
        size: (3.0, 2.0),
        numbers: Numbers {
            removed_cm3: 0.0,
            deepest: Some(-2.0),
            below_bottom: None,
            drill_point_assumed: false,
            vbit_angle_assumed: false,
            through_cm2: None,
            meet_cm2: None,
        },
    };
    let coarse = sim.coarsened(2);
    assert_eq!((coarse.columns, coarse.rows, coarse.cell), (2, 1, 2.0));
    assert_eq!(coarse.heights, vec![-1.0, -2.0]);
    // And the highest floor, so a narrow cut from below stays visible.
    assert_eq!(coarse.floors, vec![-10.0, -9.0]);
    assert_eq!(sim.factor_for(2, 10), 2);
    assert_eq!(sim.factor_for(100, 2), 2);
    assert_eq!(sim.factor_for(100, 100), 1);
}

#[test]
fn the_automatic_cell_keeps_the_budget() {
    assert_eq!(auto_cell(200.0, 200.0), 0.1);
    assert_eq!(auto_cell(600.0, 400.0), 0.25);
    // 200 × 200 mm is exactly 4 million cells at 0.1 mm; a little more is over.
    assert_eq!(cells_for(200.0, 200.0, 0.1), 4_000_000);
    assert_eq!(auto_cell(200.1, 200.0), 0.2);
    assert_eq!(auto_cell(5000.0, 5000.0), 2.0);
}

#[test]
fn fine_cells_are_the_finest_hundredth_within_sixteen_million() {
    // The spec's boards (docs/specs/simulation-detail.md §2).
    assert_eq!(fine_cell(200.0, 200.0), 0.05);
    assert_eq!(fine_cell(600.0, 400.0), 0.13);
    assert_eq!(fine_cell(1220.0, 2440.0), 0.44);
    assert_eq!(fine_cell(1500.0, 3000.0), 0.54);
    // 200 × 200 mm is exactly 16 million cells at 0.05 mm; a little more takes 0.06 mm.
    assert_eq!(cells_for(200.0, 200.0, 0.05), MAX_CELLS);
    assert_eq!(fine_cell(200.1, 200.0), 0.06);
    // One hundredth finer than each answer is over the budget.
    for (x, y) in [
        (600.0, 400.0),
        (1220.0, 2440.0),
        (1500.0, 3000.0),
        (200.1, 200.0),
    ] {
        let fine = fine_cell(x, y);
        assert!(cells_for(x, y, fine) <= MAX_CELLS);
        assert!(cells_for(x, y, fine - 0.01) > MAX_CELLS, "{x} × {y}");
    }
    // Never under the least cell, never coarser than Normal.
    assert_eq!(fine_cell(10.0, 10.0), MIN_CELL_MM);
    assert_eq!(fine_cell(20_000.0, 20_000.0), auto_cell(20_000.0, 20_000.0));
}

#[test]
fn a_crop_takes_the_cells_under_a_rectangle() {
    // 4 × 3 cells of 1 mm from (10, 20); each height its index, negated.
    let sim = Simulation {
        origin: (10.0, 20.0),
        cell: 1.0,
        columns: 4,
        rows: 3,
        heights: (0..12).map(|k| -(k as f32)).collect(),
        floors: vec![-10.0; 12],
        top: 0.0,
        bottom: -10.0,
        size: (4.0, 3.0),
        numbers: Numbers {
            removed_cm3: 0.0,
            deepest: Some(-11.0),
            below_bottom: None,
            drill_point_assumed: false,
            vbit_angle_assumed: false,
            through_cm2: None,
            meet_cm2: None,
        },
    };
    // Partly covered cells count: x 11.5–12.2 is columns 1 and 2, y 20.5–21 is row 0.
    let crop = sim.cropped((11.5, 20.5), (12.2, 21.0)).unwrap();
    assert_eq!((crop.origin, crop.columns, crop.rows), ((11.0, 20.0), 2, 1));
    assert_eq!(crop.heights, vec![-1.0, -2.0]);
    // Clipped to the grid; the whole numbers (the colours' range) kept.
    let all = sim.cropped((0.0, 0.0), (100.0, 100.0)).unwrap();
    assert_eq!((all.origin, all.columns, all.rows), ((10.0, 20.0), 4, 3));
    assert_eq!(all.heights, sim.heights);
    assert_eq!(all.numbers, sim.numbers);
    // Beside the grid: nothing.
    assert!(sim.cropped((0.0, 0.0), (5.0, 5.0)).is_none());
}

#[test]
fn a_turned_crop_is_the_crop_of_the_turned_board() {
    // 5 × 4 cells of 2 mm from (10, 20), heights and floors all different.
    let sim = Simulation {
        origin: (10.0, 20.0),
        cell: 2.0,
        columns: 5,
        rows: 4,
        heights: (0..20).map(|k| -(k as f32) * 0.25).collect(),
        floors: (0..20).map(|k| -12.0 + (k % 7) as f32 * 0.5).collect(),
        top: 0.0,
        bottom: -12.0,
        size: (10.0, 8.0),
        numbers: Numbers {
            removed_cm3: 0.0,
            deepest: Some(-4.75),
            below_bottom: None,
            drill_point_assumed: false,
            vbit_angle_assumed: false,
            through_cm2: None,
            meet_cm2: None,
        },
    };
    for turn in [chipload_job::Turn::LeftRight, chipload_job::Turn::TopBottom] {
        let whole = sim.turned_over(turn);
        for (lo, hi) in [((13.0, 21.0), (17.5, 25.0)), ((0.0, 0.0), (99.0, 99.0))] {
            let crop = sim.cropped_turned(lo, hi, turn).unwrap();
            assert_eq!(crop, whole.cropped(lo, hi).unwrap(), "{turn:?} {lo:?}");
        }
    }
}
