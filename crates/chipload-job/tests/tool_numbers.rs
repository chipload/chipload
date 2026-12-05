// SPDX-License-Identifier: GPL-3.0-or-later
//! A project tool's number changed, its operations following (issue #17).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use chipload_job::{Job, Operation, RenumberError, load_job};

fn corpus(rel: &str) -> Job {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/jobs")
        .join(rel);
    load_job(&path).unwrap()
}

fn tool_ids(job: &Job) -> Vec<Vec<i64>> {
    job.operations.iter().map(Operation::tool_ids).collect()
}

#[test]
fn a_rest_pockets_larger_tool_follows() {
    let mut job = corpus("v18/rest.chipload");
    assert_eq!(tool_ids(&job), [vec![1], vec![2, 1]]);
    assert_eq!(job.renumber_tool(1, 7), Ok(2));
    assert_eq!(tool_ids(&job), [vec![7], vec![2, 7]]);
    assert_eq!(job.tools.iter().map(|t| t.id).collect::<Vec<_>>(), [7, 2]);
    assert!(job.validate().is_empty());
}

#[test]
fn rest_passes_and_floor_passes_follow() {
    let mut job = corpus("v28/rest_passes.chipload");
    assert_eq!(job.renumber_tool(2, 12), Ok(2));
    assert_eq!(tool_ids(&job), [vec![1, 12], vec![1, 12], vec![1]]);
    let mut job = corpus("v33/vcarve_floor.chipload");
    assert_eq!(job.renumber_tool(2, 3), Ok(1));
    assert_eq!(tool_ids(&job), [vec![1, 3]]);
}

#[test]
fn a_taken_or_impossible_number_changes_nothing() {
    let job = corpus("v18/rest.chipload");
    for (from, to, err) in [
        (1, 2, RenumberError::Taken(2)),
        (1, 0, RenumberError::OutOfRange(0)),
        (1, 10_000, RenumberError::OutOfRange(10_000)),
        (5, 6, RenumberError::NoTool(5)),
    ] {
        let mut changed = job.clone();
        assert_eq!(changed.renumber_tool(from, to), Err(err));
        assert_eq!(changed, job);
    }
    let mut same = job.clone();
    assert_eq!(same.renumber_tool(2, 2), Ok(0));
    assert_eq!(same, job);
}
