// SPDX-License-Identifier: GPL-3.0-or-later
//! The machine's path blending (issue #17): LinuxCNC's G64 P, the post's value unless the
//! machine has its own, in the program's units; other posts write none.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use chipload_job::{Job, Units, load_job};
use chipload_pipeline::posts::post_path_blend;
use chipload_pipeline::run_job;

fn corpus(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus")
        .join(path)
}

fn linuxcnc() -> Job {
    load_job(&corpus("jobs/v15/linuxcnc_helix.chipload")).unwrap()
}

fn g64_lines(job: &Job) -> Vec<String> {
    let result = run_job(job).unwrap();
    result
        .files
        .iter()
        .flat_map(|f| f.gcode.lines())
        .filter(|l| l.starts_with("G64"))
        .map(str::to_string)
        .collect()
}

#[test]
fn linuxcnc_blends_by_the_posts_value_unless_the_machine_has_its_own() {
    let mut job = linuxcnc();
    assert_eq!(post_path_blend(&job.machine), Some(0.01));
    assert_eq!(g64_lines(&job), ["G64 P0.01"]);
    job.machine.path_blend = Some(0.05);
    assert_eq!(g64_lines(&job), ["G64 P0.05"]);
    // Exact stop at every corner is allowed.
    job.machine.path_blend = Some(0.0);
    assert_eq!(g64_lines(&job), ["G64 P0"]);
}

#[test]
fn the_blend_is_written_in_the_programs_units() {
    let mut job = linuxcnc();
    job.machine.gcode_units = Units::Inch;
    // Rounded down, never blending farther than asked: 0.01 mm is 0.00039 in.
    assert_eq!(g64_lines(&job), ["G64 P0.0003"]);
    job.machine.path_blend = Some(0.0254);
    assert_eq!(g64_lines(&job), ["G64 P0.001"]);
    // The most allowed passes the checker in inches too (0.0019 in, not 0.002).
    job.machine.path_blend = Some(chipload_job::MAX_PATH_BLEND_MM);
    assert_eq!(g64_lines(&job), ["G64 P0.0019"]);
}

#[test]
fn a_post_without_blending_ignores_the_machines_value() {
    let mut job = load_job(&corpus("jobs/v15/mach3_helix.chipload")).unwrap();
    assert_eq!(post_path_blend(&job.machine), None);
    job.machine.path_blend = Some(0.03);
    assert!(g64_lines(&job).is_empty());
}

#[test]
fn a_blend_past_the_checkers_limit_is_a_problem() {
    let mut job = linuxcnc();
    for bad in [-0.01, 0.06] {
        job.machine.path_blend = Some(bad);
        let problems = job.validate();
        assert!(
            problems.iter().any(|p| p.path == "machine.path_blend"),
            "{bad}: {problems:?}"
        );
        assert!(run_job(&job).is_err());
    }
    job.machine.path_blend = Some(chipload_job::MAX_PATH_BLEND_MM);
    assert!(job.validate().is_empty());
}
