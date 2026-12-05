// SPDX-License-Identifier: GPL-3.0-or-later
//! Slivers (issue #17): an oval frame's border, an offset of arcs that meet at a slight
//! angle, had segments of a few thousandths between its arcs; written out, each was a G1 of
//! 0.002 mm, and LinuxCNC slowed down at every one. Offsets and followed loops merge them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

/// Shorter than this, a segment is a sliver: `chipload_core::tolerances::SLIVER_MM`.
const SLIVER_MM: f64 = 0.02;

fn temp_dir(name: &str) -> PathBuf {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "chipload-slivers-{name}-{}-{now}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chipload"))
        .env("CHIPLOAD_CONFIG_DIR", dir.join("settings"))
        .current_dir(dir)
        .arg("--json")
        .args(args)
        .output()
        .unwrap()
}

fn ok(dir: &Path, args: &[&str]) -> Value {
    let out = run(dir, args);
    let value: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", String::from_utf8_lossy(&out.stderr)));
    assert_eq!(value["ok"], Value::Bool(true), "{args:?}: {value}");
    value
}

/// Each segment's chord of a drawn polyline, by shape id.
fn chords(dir: &Path, id: u64) -> Vec<f64> {
    let shapes = ok(dir, &["get", "p.chipload", "drawing.shapes"]);
    let shape = shapes["value"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"].as_u64() == Some(id))
        .unwrap()
        .clone();
    let points: Vec<(f64, f64)> = shape["points"]
        .as_array()
        .unwrap_or_else(|| panic!("not a polyline: {shape}"))
        .iter()
        .map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap()))
        .collect();
    (0..points.len())
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            chipload_core::math::hypot(b.0 - a.0, b.1 - a.1)
        })
        .collect()
}

/// The G1 moves in X and Y alone shorter than a sliver, by line.
fn short_moves(program: &str) -> Vec<String> {
    let mut at = (f64::NAN, f64::NAN);
    let mut short = Vec::new();
    for line in program.lines() {
        let word = |c: char| {
            line.split_whitespace()
                .find_map(|w| w.strip_prefix(c).and_then(|v| v.parse::<f64>().ok()))
        };
        let next = (word('X').unwrap_or(at.0), word('Y').unwrap_or(at.1));
        let flat = word('Z').is_none() && (word('X').is_some() || word('Y').is_some());
        if line.starts_with("G1 ")
            && flat
            && chipload_core::math::hypot(next.0 - at.0, next.1 - at.1) < SLIVER_MM
        {
            short.push(line.to_string());
        }
        at = next;
    }
    short
}

#[test]
fn an_oval_frames_border_has_no_slivers() {
    let dir = temp_dir("oval");
    ok(&dir, &["new", "-o", "p.chipload"]);
    let made = ok(
        &dir,
        &[
            "frame",
            "add",
            "p.chipload",
            "--kind",
            "oval",
            "--width",
            "401.47",
            "--height",
            "132.8",
            "--borders",
            "1",
        ],
    );
    let border = made["borders"][0].as_u64().unwrap();
    let short: Vec<f64> = chords(&dir, border)
        .into_iter()
        .filter(|&c| c < SLIVER_MM)
        .collect();
    assert!(short.is_empty(), "segments of {short:?} mm");
}

#[test]
fn a_loop_with_slivers_is_followed_and_cut_round_without_them() {
    let dir = temp_dir("follow");
    ok(&dir, &["new", "-o", "p.chipload"]);
    // A loop of arcs with a step of 0.004 mm between two of them, as the border of an
    // oval frame drawn by 0.40 had.
    ok(
        &dir,
        &[
            "shape",
            "add",
            "p.chipload",
            "polyline",
            "--points",
            "20,20 120,20 120.003,20.003 120,120 20,120",
            "--bulges",
            "0.05 0 0.05 0.05 0.05",
            "--closed",
        ],
    );
    ok(&dir, &["op", "add", "p.chipload", "path", "--shapes", "1"]);
    ok(
        &dir,
        &["op", "add", "p.chipload", "profile", "--shapes", "1"],
    );
    ok(
        &dir,
        &[
            "run",
            "p.chipload",
            "-o",
            "out.ngc",
            "--no-sheet",
            "--tool-change",
            "program",
        ],
    );
    let program = std::fs::read_to_string(dir.join("out.ngc")).unwrap();
    let short = short_moves(&program);
    assert!(short.is_empty(), "{short:#?}");
}
