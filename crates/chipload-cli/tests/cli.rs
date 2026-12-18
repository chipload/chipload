// SPDX-License-Identifier: GPL-3.0-or-later
//! The `chipload` command line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn corpus(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus")
        .join(rel)
}

/// Runs with an empty settings folder: tests never read the user's tool library.
fn chipload(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chipload"))
        .env("CHIPLOAD_CONFIG_DIR", temp_dir("no-settings"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn temp_dir(name: &str) -> PathBuf {
    // A fresh folder each run: process numbers repeat (a sandbox starts each run's from 1),
    // and a test must not find what an earlier run left, such as a library tool. Not
    // emptied and made again: on Windows a removed folder can linger a moment, and making
    // it again then fails.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("chipload-cli-{name}-{}-{now}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn path(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn inspect_simple_part() {
    let out = chipload(&["inspect", path(&corpus("dxf/simple_part.dxf"))]);
    assert!(out.status.success());
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Units: mm (from dxf)"));
    assert!(stdout.contains("Contours (4):"));
    assert!(stdout.contains("Issues: none"));
}

#[test]
fn inspect_unitless_file_needs_units() {
    let file = corpus("dxf/messy.dxf");
    let out = chipload(&["inspect", path(&file)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("no units"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&["inspect", path(&file), "--units", "mm"]);
    assert!(out.status.success());
}

#[test]
fn inspect_messy_file_reports_problems() {
    let out = chipload(&["inspect", path(&corpus("dxf/messy.dxf")), "--units", "mm"]);
    let stdout = text(&out.stdout);
    for expected in ["duplicate", "zero-length", "is open", "nonzero Z", "TEXT 1"] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in\n{stdout}"
        );
    }
}

/// An issue about a contour names it (docs/specs/dxf-shapes-in-browser.md §6): open ones
/// and the duplicate of a piece of one; a zero-length line has only its place.
#[test]
fn inspect_names_the_contour_an_issue_is_about() {
    let out = chipload(&[
        "inspect",
        path(&corpus("dxf/messy.dxf")),
        "--units",
        "mm",
        "--json",
    ]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let issues = json["issues"].as_array().unwrap();
    let contour_of = |code: &str| -> Vec<serde_json::Value> {
        issues
            .iter()
            .filter(|i| i["code"] == code)
            .map(|i| i["contour"].clone())
            .collect()
    };
    assert_eq!(contour_of("open_contour"), [2, 3, 4]);
    assert_eq!(contour_of("duplicate"), [1]);
    assert_eq!(contour_of("zero_length"), [serde_json::Value::Null]);
    let out = chipload(&["inspect", path(&corpus("dxf/messy.dxf")), "--units", "mm"]);
    assert!(text(&out.stdout).contains("duplicate LINE on layer CUT (30) (contour 1)"));
}

#[test]
fn inspect_missing_file() {
    let out = chipload(&["inspect", "/nonexistent/part.dxf", "--units", "mm"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).starts_with("error: Cannot read /nonexistent/part.dxf"));
}

#[test]
fn run_writes_checked_gcode() {
    let dir = temp_dir("run");
    let out_file = dir.join("out.nc");
    let out = chipload(&[
        "run",
        path(&corpus("jobs/v4/simple_part_full.chipload")),
        "-o",
        path(&out_file),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let gcode = std::fs::read_to_string(&out_file).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(gcode.starts_with("(Chipload - GRBL)\n") && gcode.ends_with("M30\n"));
    assert!(text(&out.stdout).contains("Wrote "));
}

#[test]
fn failed_run_writes_nothing_and_keeps_an_old_file() {
    let dir = temp_dir("fail");
    let job = dir.join("job.json");
    let mut data: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(corpus("jobs/v4/simple_part_full.chipload")).unwrap(),
    )
    .unwrap();
    // The part is 206 mm wide: the checker refuses the program.
    data["machine"]["travel"] = serde_json::json!({"x": 100, "y": 600, "z": 100});
    std::fs::write(&job, data.to_string()).unwrap();
    let out_file = dir.join("out.nc");
    std::fs::write(&out_file, "old program\n").unwrap();
    let out = chipload(&["run", path(&job), "-o", path(&out_file)]);
    let kept = std::fs::read_to_string(&out_file).unwrap();
    let leftovers = std::fs::read_dir(&dir).unwrap().count();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("exceeds machine travel") && stderr.contains("No output written."));
    assert_eq!(kept, "old program\n");
    assert_eq!(leftovers, 2, "no temporary file left behind");
}

#[test]
fn newer_job_version_is_refused() {
    let dir = temp_dir("newer");
    let job = dir.join("job.json");
    std::fs::write(&job, r#"{"schema_version": 99}"#).unwrap();
    let out_file = dir.join("out.nc");
    let out = chipload(&["run", path(&job), "-o", path(&out_file)]);
    let written = out_file.exists();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("schema_version 99 is not supported"));
    assert!(!written);
}

#[test]
fn licenses_prints_the_gpl_and_every_third_party_licence() {
    let out = chipload(&["licenses"]);
    assert!(out.status.success());
    let stdout = text(&out.stdout);
    assert!(stdout.contains("GNU GENERAL PUBLIC LICENSE"));
    assert!(stdout.contains("Third-party software in Chipload"));
    assert!(
        stdout.contains("cavalier_contours"),
        "dependencies are listed"
    );
}

#[test]
fn import_inspect_update_and_run_a_project() {
    let dir = temp_dir("project");
    let project = dir.join("part.chipload");
    let out = chipload(&[
        "import",
        path(&corpus("dxf/messy_2.dxf")),
        "-o",
        path(&project),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Imported messy_2.dxf (22 shapes)"));
    // inspect gives the same report for the project as for the DXF, then where its zero
    // is: a new project's is the stock's bottom-left corner
    // (docs/specs/work-zero-marker.md §7).
    let from_dxf = chipload(&["inspect", path(&corpus("dxf/messy_2.dxf"))]);
    let from_project = chipload(&["inspect", path(&project)]);
    assert_eq!(
        text(&from_project.stdout),
        format!(
            "{}Work zero: stock bottom left corner = drawing X-100.500 Y-60.000, \
             Z0 = stock top\n",
            text(&from_dxf.stdout)
        )
    );
    // A project without operations doesn't run.
    let x = dir.join("x.nc");
    assert_eq!(
        chipload(&["run", path(&project), "-o", path(&x)])
            .status
            .code(),
        Some(1)
    );
    // Updating with the same drawing changes nothing.
    let before = std::fs::read_to_string(&project).unwrap();
    let out = chipload(&[
        "update",
        path(&project),
        "--from",
        path(&corpus("dxf/messy_2.dxf")),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("22 unchanged, 0 changed, 0 added, 0 removed"));
    assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_job_from_before_projects_is_refused_with_advice() {
    let dir = temp_dir("old-job");
    let job = dir.join("old.json");
    std::fs::write(&job, r#"{"schema_version": 3}"#).unwrap();
    let out = chipload(&["run", path(&job), "-o", path(&dir.join("out.nc"))]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("Chipload 0.3.0"),
        "{}",
        text(&out.stderr)
    );
    assert!(!dir.join("out.nc").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn shapes_are_added_changed_and_deleted_from_the_command_line() {
    // docs/specs/drawing-tools.md §5
    let dir = temp_dir("shapes");
    let project = dir.join("drawn.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    let refused = |args: &[&str], why: &str| {
        let out = chipload(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(
            text(&out.stderr).contains(why),
            "{args:?}: {}",
            text(&out.stderr)
        );
    };

    // Ids continue after the last one (3), negative coordinates are fine.
    let added = ok(&[
        "shape", "add", p, "circle", "--center", "-5,-6.5", "--radius", "2",
    ]);
    assert!(added.contains("Added shape S4."), "{added}");
    ok(&[
        "shape",
        "add",
        p,
        "rectangle",
        "--center",
        "200,50",
        "--length",
        "30",
        "--width",
        "10",
        "--angle-deg",
        "45",
        "--layer",
        "extra",
    ]);
    ok(&[
        "shape",
        "add",
        p,
        "polyline",
        "--points",
        "0,0 10,0 10,5",
        "--open",
    ]);
    ok(&["shape", "set", p, "4", "--radius", "2.5"]);
    ok(&["shape", "set", p, "6", "--closed"]);
    // A corner radius (docs/specs/rectangle-corner-radius.md §4), at most half of 10.
    ok(&["shape", "set", p, "5", "--corner-radius", "4"]);
    let listed = ok(&["inspect", p]);
    for expected in [
        "Shapes: 6 drawn, 0 imported",
        "S4    circle    layer 0            centre (-5.000, -6.500) radius 2.500",
        "S5    rectangle layer extra        centre (200.000, 50.000) length 30.000 width 10.000 \
         angle 45.000° corner radius 4.000",
        "S6    polyline  layer 0            closed (0.000, 0.000) (10.000, 0.000) (10.000, 5.000)",
    ] {
        assert!(listed.contains(expected), "{expected}\n{listed}");
    }

    refused(
        &["shape", "add", p, "circle", "--center", "0,0"],
        "needs --radius",
    );
    refused(
        &[
            "shape", "add", p, "circle", "--center", "0,0", "--radius", "0",
        ],
        "(S7).radius",
    );
    refused(
        &["shape", "set", p, "4", "--length", "3"],
        "--length doesn't apply to a circle",
    );
    refused(
        &["shape", "set", p, "4", "--corner-radius", "1"],
        "--corner-radius doesn't apply to a circle",
    );
    refused(
        &["shape", "set", p, "5", "--corner-radius", "6"],
        "(S5).corner_radius: at most 5 mm, half the shorter side",
    );
    refused(
        &[
            "shape",
            "add",
            p,
            "circle",
            "--center",
            "0,0",
            "--radius",
            "1",
            "--corner-radius",
            "1",
        ],
        "--corner-radius is for a rectangle",
    );
    refused(
        &["shape", "set", p, "99", "--radius", "3"],
        "there is no shape 99",
    );
    refused(
        &["shape", "add", p, "polyline", "--points", "0,0 1"],
        "expected a point as X,Y",
    );

    // Bulges (docs/specs/drawing-follow-ups.md section 3): one per segment, |b| <= 1.
    let added = ok(&[
        "shape",
        "add",
        p,
        "polyline",
        "--points",
        "0,0 40,0 20,30",
        "--bulges",
        "0 0.4 -1",
    ]);
    assert!(added.contains("Added shape S7."), "{added}");
    let listed = ok(&["inspect", p]);
    assert!(
        listed.contains("(20.000, 30.000) bulges 0.000 0.400 -1.000"),
        "{listed}"
    );
    refused(
        &["shape", "set", p, "7", "--bulges", "0 1.5 0"],
        "bulges.1: must be between -1 and 1",
    );
    refused(
        &["shape", "set", p, "7", "--bulges", "0 0"],
        "bulges: one per segment, 3 for this polyline, got 2",
    );
    // Opening it drops a segment; which bends to keep is not guessed.
    refused(&["shape", "set", p, "7", "--open"], "give --bulges too");
    ok(&["shape", "set", p, "7", "--open", "--bulges", "0 0.4"]);
    // A straight polyline just follows its new points.
    ok(&["shape", "set", p, "6", "--points", "0,0 10,0 10,5 0,5"]);
    refused(
        &["shape", "set", p, "4", "--bulges", "0"],
        "--bulges doesn't apply to a circle",
    );
    ok(&["shape", "remove", p, "7"]);

    // Deleting a shape an operation uses: written, the operation is flagged, exit code 1.
    let out = chipload(&["shape", "delete", p, "2"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stdout).contains("Operation 1 (Holes): shape S2 no longer exists"));
    let listed = ok(&["inspect", p]);
    assert!(listed.contains("Shapes: 5 drawn"), "{listed}");
    let run = chipload(&["run", p, "-o", path(&dir.join("x.nc"))]);
    assert_eq!(run.status.code(), Some(1));
    // A deleted id is never handed out again.
    let added = ok(&[
        "shape", "add", p, "circle", "--center", "75,80", "--radius", "12",
    ]);
    assert!(added.contains("Added shape S8."), "{added}");
    // A rounded rectangle from the start.
    let added = ok(&[
        "shape",
        "add",
        p,
        "rectangle",
        "--center",
        "0,0",
        "--length",
        "20",
        "--width",
        "8",
        "--corner-radius",
        "4",
    ]);
    assert!(added.contains("Added shape S9."), "{added}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn imported_shapes_cannot_be_changed_from_the_command_line() {
    let dir = temp_dir("imported-shape");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v4/simple_part_full.chipload"), &project).unwrap();
    let out = chipload(&["shape", "set", path(&project), "1", "--radius", "3"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("was imported from the DXF"));
    let out = chipload(&["shape", "delete", path(&project), "1"]);
    assert_eq!(out.status.code(), Some(1));
    // Refused before writing: the project is unchanged.
    assert_eq!(
        std::fs::read_to_string(&project).unwrap(),
        std::fs::read_to_string(corpus("jobs/v4/simple_part_full.chipload")).unwrap()
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn plan_json_renders_with_arcs_through_the_post() {
    // docs/specs/arc-output.md section 6: `plan --json` carries the arc tags, `render` merges
    // them when the post writes arcs.
    let dir = temp_dir("plan-render");
    let out = chipload(&[
        "plan",
        path(&corpus("jobs/v5/drawn_part.chipload")),
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let program = dir.join("program.json");
    std::fs::write(&program, plan["program"].to_string()).unwrap();
    let out = chipload(&["render", path(&program)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let gcode = text(&out.stdout);
    // The circle's spiral comes out as helical arcs about its centre.
    assert!(
        gcode.contains("G3 X75.000 Y89.000 Z") && gcode.contains(" I0.000 J9.000"),
        "{gcode}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_project_started_empty_is_drawn_in_run_and_gets_its_dxf_later() {
    // docs/specs/new-project.md
    let dir = temp_dir("new-project");
    let project = dir.join("p.chipload");
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    let out = ok(&["new", "-o", p]);
    assert!(out.contains("New empty project."), "{out}");
    let job: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
    assert_eq!(job["drawing"]["shapes"].as_array().unwrap().len(), 0);
    assert_eq!(job["drawing"]["dxfs"], serde_json::json!([]));
    assert_eq!(job["setups"][0]["stock"]["x"], 300.0);
    assert_eq!(job["setups"][0]["stock"]["y"], 200.0);
    assert_eq!(job["setups"][0]["stock"]["origin"], "drawing");
    assert_eq!(job["setups"][0]["stock"]["fit"], 10.0);
    assert!(ok(&["inspect", p]).contains("Contours (0)"));

    // Draw, cut it out, run: the program passes the checker.
    let added = ok(&[
        "shape", "add", p, "circle", "--center", "20,20", "--radius", "10",
    ]);
    assert!(added.contains("Added shape S1."), "{added}");
    let mut job: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
    job["operations"] = serde_json::json!([{
        "type": "profile", "part": 1, "name": "Disc", "enabled": true,
        "select": {"layer": null, "shapes": [1]},
        "side": "outside", "direction": "climb", "tool": 1,
        "start_depth": 0.0, "end_depth": 10.0, "clearance": -0.3, "step_down": 3.0,
        "feed": 1500.0, "plunge_feed": 400.0, "tabs": null, "ramp_angle": 0.0524
    }]);
    std::fs::write(&project, serde_json::to_string_pretty(&job).unwrap()).unwrap();
    ok(&["run", p, "-o", path(&dir.join("disc.nc"))]);

    // The DXF comes later: its shapes are added, the drawn circle keeps its id.
    let dxf = corpus("dxf/simple_part.dxf");
    let out = ok(&["update", p, "--from", path(&dxf)]);
    assert!(out.contains("as DXF 1 \"simple_part\": 7 shapes"), "{out}");
    assert!(!out.contains("beyond the stock"), "{out}");
    let job: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
    let shapes = job["drawing"]["shapes"].as_array().unwrap();
    assert_eq!(shapes.len(), 8);
    assert!(shapes.iter().any(|s| s["id"] == 1 && s["kind"] == "circle"));
    assert_eq!(job["drawing"]["dxfs"][0]["file"], "simple_part.dxf");
    assert_eq!(
        job["setups"][0]["stock"]["x"], 300.0,
        "the stock is left as it is"
    );
    ok(&["run", p, "-o", path(&dir.join("disc2.nc"))]);

    // A drawing that doesn't fit a fixed stock is pointed out.
    let mut job = job;
    job["setups"][0]["stock"]["x"] = 100.0.into();
    job["setups"][0]["stock"]["origin"] = "bottom_left".into();
    job["setups"][0]["stock"]["fit"] = serde_json::Value::Null;
    std::fs::write(&project, serde_json::to_string_pretty(&job).unwrap()).unwrap();
    let out = ok(&["update", p, "--from", path(&dxf)]);
    assert!(
        out.contains("to 250.000 mm, Y")
            && out.contains("extends beyond the stock (100.000 × 200.000 mm)"),
        "{out}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn copies_are_set_from_the_command_line() {
    // docs/specs/copies-grid.md §5
    let dir = temp_dir("copies");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/ramp_entry.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let part = || {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        job["parts"][0].clone()
    };
    // The part's instances besides itself (number 1), in its setup
    // (docs/specs/parts-and-setups.md §5).
    let placed = |others: bool| {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        let list: Vec<serde_json::Value> = job["setups"][0]["instances"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| (i["id"] != 1) == others)
            .cloned()
            .collect();
        serde_json::Value::Array(list)
    };
    let others = || placed(true);
    let at = |k: usize| {
        let p = others();
        let at = &p[k]["at"];
        (at[0].as_f64().unwrap(), at[1].as_f64().unwrap())
    };

    let (code, _, err) = run(&["copies", p, "--pitch", "200,150"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("goes with its --grid"), "{err}");
    let (code, _, err) = run(&["copies", p, "--grid", "3x2"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("--pitch DX,DY or --gap"), "{err}");
    let (code, _, err) = run(&["copies", p, "--grid", "3by2", "--pitch", "1,1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("columns x rows like 3x2"), "{err}");
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
    assert_eq!(
        file["schema_version"], 7,
        "refused: nothing written, still the v7 file"
    );

    let (code, out, _) = run(&["copies", p, "--grid", "3x2", "--pitch", "200,-150"]);
    assert_eq!(code, Some(0));
    assert!(
        out.contains("Instances: 6 in all, operation by operation"),
        "{out}"
    );
    // Five instances in the order the grid is cut: 2, 3, then 6, 5, 4.
    let ids: Vec<u64> = others()
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, [2, 3, 6, 5, 4]);
    assert_eq!(at(2), (400.0, -150.0));
    assert_eq!(part()["order"], "by_operation");
    // Only what is given changes.
    run(&["copies", p, "--order", "by-copy"]);
    assert_eq!(part()["order"], "by_instance");
    // The old names still work on the command line.
    run(&["copies", p, "--order", "by-part"]);
    assert_eq!(part()["order"], "by_instance");
    assert_eq!(at(0), (200.0, 0.0));
    // A gap: the cut's size plus the gap.
    let (_, out, _) = run(&["copies", p, "--grid", "3x2", "--gap", "10"]);
    assert!(
        out.contains("Instances: 6 in all, instance by instance"),
        "{out}"
    );
    let (dx, _) = at(0);
    assert!((dx - 154.665).abs() < 1e-3, "{dx}");
    // Overlapping instances: running refuses them.
    run(&["copies", p, "--grid", "3x2", "--pitch", "100,150"]);
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc"))]);
    assert_eq!(code, Some(1));
    assert!(err.contains("cut into each other"), "{err}");
    let (_, out, _) = run(&["copies", p, "--off"]);
    assert!(out.contains("Instances: none (cut once)"), "{out}");
    assert_eq!(others(), serde_json::json!([]));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn instances_are_added_changed_and_removed_from_the_command_line() {
    // docs/specs/instances.md §5
    let dir = temp_dir("instances");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/ramp_entry.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let part = || {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        job["parts"][0].clone()
    };
    // The part's instances besides itself (number 1), in its setup
    // (docs/specs/parts-and-setups.md §5).
    let placed = |others: bool| {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        let list: Vec<serde_json::Value> = job["setups"][0]["instances"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| (i["id"] != 1) == others)
            .cloned()
            .collect();
        serde_json::Value::Array(list)
    };
    let others = || placed(true);

    let (code, out, _) = run(&["part", "instance", "list", p]);
    assert_eq!(code, Some(0));
    assert!(out.contains("no instances, cut once"), "{out}");
    // Beside the part by default: its cut is 154.665 mm wide with the tool, so 10 mm
    // past it, level with its bottom.
    let (code, out, _) = run(&["part", "instance", "add", p]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Added instance 2 at 154.665, 0.000 mm"),
        "{out}"
    );
    // Turned and mirrored, beside the instances too; the angle in degrees.
    let (code, out, _) = run(&[
        "part",
        "instance",
        "add",
        p,
        "--angle",
        "90",
        "--mirror",
        "left-right",
    ]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Added instance 3 at") && out.contains("turned 90°, mirrored left-right"),
        "{out}"
    );
    assert_eq!(others()[1]["mirror"], "left_right");
    let angle = others()[1]["angle"].as_f64().unwrap();
    assert!(
        (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
        "{angle}"
    );
    let (code, out, _) = run(&[
        "part", "instance", "add", p, "--at", "0,1in", "--angle", "-30",
    ]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Added instance 4 at 0.000, 25.400 mm, turned -30°"),
        "{out}"
    );
    // Like instance 3: turned and mirrored as it is, beside the others; --angle overrides.
    let (code, out, _) = run(&["part", "instance", "add", p, "--like", "3"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Added instance 5 at") && out.contains("turned 90°, mirrored left-right"),
        "{out}"
    );
    let (code, out, _) = run(&["part", "instance", "add", p, "--like", "3", "--angle", "0"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Added instance 6 at") && !out.contains("turned"),
        "{out}"
    );
    assert!(out.contains("mirrored left-right"), "{out}");
    let (code, _, err) = run(&["part", "instance", "add", p, "--like", "9"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("has no instance 9"), "{err}");
    // --reset: back where the part is drawn, not turned; the mirror stays.
    let (code, out, _) = run(&["part", "instance", "set", p, "5", "--reset"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Instance 5 at 0.000, 0.000 mm")
            && !out.contains("turned")
            && out.contains("mirrored left-right"),
        "{out}"
    );
    let (code, _, err) = run(&["part", "instance", "set", p, "5", "--reset", "--at", "1,1"]);
    assert_eq!(code, Some(2), "{err}");
    run(&["part", "instance", "remove", p, "5", "6"]);
    // Added where it overlaps the part: written, with a warning; running refuses it.
    let (code, _, err) = run(&["part", "instance", "set", p, "4", "--at", "1,1"]);
    assert_eq!(code, Some(0));
    assert!(
        err.contains("warning:") && err.contains("cut into each other"),
        "{err}"
    );
    let (code, _, err) = run(&["part", "instance", "set", p, "2", "3", "--at", "1,1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("--at moves one instance"), "{err}");
    let (code, _, err) = run(&["part", "instance", "remove", p, "9"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("has no instance 9"), "{err}");
    run(&["part", "instance", "remove", p, "4"]);
    // The others keep their numbers; one can be off and still kept.
    let (code, out, _) = run(&["part", "instance", "set", p, "3", "--off"]);
    assert_eq!(code, Some(0));
    assert!(out.contains(", off"), "{out}");
    let (_, out, _) = run(&["part", "instance", "list", p]);
    assert!(out.contains("2 in all, operation by operation"), "{out}");
    assert!(
        out.contains("  2 at 154.665") && out.contains("  3 at"),
        "{out}"
    );
    run(&["part", "instance", "set", p, "3", "--on"]);
    run(&["part", "set", p, "1", "--order", "by-instance"]);
    assert_eq!(part()["order"], "by_instance");
    // Placed beside each other, they run, checked.
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc")), "--no-sheet"]);
    assert_eq!(code, Some(0), "{err}");
    // A grid in place of them, as `copies` makes it.
    let (code, out, _) = run(&[
        "part", "instance", "array", p, "--grid", "2x1", "--gap", "5",
    ]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Instances: 2 in all, instance by instance"),
        "{out}"
    );
    let (code, out, _) = run(&["part", "instance", "remove", p, "--all"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("Removed instance 2"), "{out}");
    assert_eq!(others(), serde_json::json!([]));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn surfaces_face_the_board_or_a_parts_shapes_from_the_command_line() {
    // docs/specs/surface-levels.md §6
    let dir = temp_dir("surface-levels");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v29/surface.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let ops = || {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        job["operations"].as_array().unwrap().clone()
    };
    // A part surface of part B's outline (shape 8), its margin given.
    let (code, out, err) = run(&[
        "op", "add", p, "surface", "--shapes", "8", "--margin", "3", "--tool", "1",
    ]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("its shapes + 3 mm"), "{out}");
    let made = ops()
        .into_iter()
        .find(|o| o["name"] == "Surface 2")
        .unwrap();
    assert_eq!(made["select"]["shapes"], serde_json::json!([8]));
    assert_eq!(made["margin"], serde_json::json!(3.0));
    // Without shapes, no part surface: the board is `op add-surface`.
    let (code, _, err) = run(&["op", "add", p, "surface"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("say what to cut"), "{err}");
    for (args, why) in [
        (
            vec!["op", "add", p, "surface", "--shapes", "8", "--through"],
            "give --depth",
        ),
        (
            vec!["op", "add", p, "pocket", "--shapes", "8", "--margin", "2"],
            "--margin is for",
        ),
        (vec!["op", "add-surface", p, "--setup", "7"], "no setup 7"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(1), "{args:?}");
        assert!(err.contains(why), "{err}");
    }
    // A board surface: first in the setup, the whole board.
    let (code, out, err) = run(&["op", "add-surface", p, "--setup", "1"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("Added operation 1:"), "{out}");
    assert_eq!(ops()[0]["select"]["shapes"], serde_json::Value::Null);
    // Both run, checked.
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc")), "--no-sheet"]);
    assert_eq!(code, Some(0), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_part_itself_is_placed_from_the_command_line() {
    // docs/specs/part-placement.md §7
    let dir = temp_dir("part-place");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/ramp_entry.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    // The part itself, number 1, in its setup (docs/specs/parts-and-setups.md §5).
    let own = || {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        job["setups"][0]["instances"][0].clone()
    };
    let (code, _, err) = run(&["part", "place", p]);
    assert_eq!(code, Some(1));
    assert!(err.contains("give --at, --angle or --reset"), "{err}");
    let (code, out, err) = run(&["part", "place", p, "--at", "300,0", "--angle", "90"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains("placed at 300.000, 0.000 mm, turned 90°"),
        "{out}"
    );
    assert_eq!(own()["at"], serde_json::json!([300.0, 0.0]));
    // Listed as instance 1 once it has instances, and set like any other: mirrored and
    // back, off and on again (docs/specs/parts-and-setups.md §6).
    run(&["part", "instance", "add", p, "--at", "0,0"]);
    let (_, out, _) = run(&["part", "instance", "list", p]);
    assert!(
        out.contains("  1 at 300.000, 0.000 mm, turned 90°") && out.contains("2 in all, 1 turned"),
        "{out}"
    );
    let (code, _, err) = run(&["part", "instance", "set", p, "1", "--at", "350,0"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(own()["at"], serde_json::json!([350.0, 0.0]));
    for args in [
        vec!["part", "instance", "set", p, "1", "--mirror", "left-right"],
        vec!["part", "instance", "set", p, "1", "--mirror", "none"],
        vec!["part", "instance", "set", p, "1", "--off"],
        vec!["part", "instance", "set", p, "1", "--on"],
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(0), "{args:?}: {err}");
    }
    assert_eq!(own()["enabled"], true);
    // Placed, it runs, checked; the part as drawn and its instance at 0, 0 are apart.
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc")), "--no-sheet"]);
    assert_eq!(code, Some(0), "{err}");
    let (code, out, _) = run(&["get", p, "setups.0.instances.0.angle"]);
    assert_eq!(code, Some(0));
    assert!(out.starts_with("1.57"), "{out}");
    let (code, out, _) = run(&["part", "place", p, "--reset"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("cut where drawn"), "{out}");
    assert_eq!(own()["angle"], serde_json::json!(0.0));
    // Removed like any instance: number 2 is left.
    let (code, _, err) = run(&["part", "instance", "remove", p, "1"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(own()["id"], 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn parts_are_added_changed_and_removed_from_the_command_line() {
    // docs/specs/parts.md §7
    let dir = temp_dir("parts");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/ramp_entry.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let parts = || {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        job
    };
    let (code, out, _) = run(&["part", "list", p]);
    assert_eq!(code, Some(0));
    assert!(
        out.contains("1 Part 1 (active): one; operations 1, 2"),
        "{out}"
    );

    let (code, out, _) = run(&["part", "add", p, "--name", "lid"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("Added part 2, now the active part"), "{out}");
    assert_eq!(parts()["active_part"], 2);
    let (code, _, err) = run(&["part", "add", p, "--name", "LID"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("Another part is named \"LID\""), "{err}");

    // With two parts, copies need --part.
    let (code, _, err) = run(&["copies", p, "--grid", "2x1", "--pitch", "300,0"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("give --part ID"), "{err}");

    // Operation 1 into the lid: it goes after part 1's operations, so it becomes 2.
    let (code, out, _) = run(&["op", "part", p, "--op", "1", "--part", "2"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Operation 1 is now operation 2 in part 2."),
        "{out}"
    );
    assert_eq!(parts()["operations"][0]["part"], 1);
    assert_eq!(parts()["operations"][1]["part"], 2);
    let (code, _, err) = run(&["part", "remove", p, "2"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("Part lid has 1 operation"), "{err}");
    let (code, _, _) = run(&["part", "set", p, "2", "--off"]);
    assert_eq!(code, Some(0));
    assert_eq!(parts()["parts"][1]["enabled"], false);
    let (_, out, _) = run(&["part", "list", p]);
    assert!(
        out.contains("2 lid (active), off: one; operations 2"),
        "{out}"
    );
    run(&["part", "set", p, "2", "--on", "--name", "box"]);
    let (code, out, _) = run(&["part", "list", p]);
    assert_eq!(code, Some(0));
    assert!(out.contains("2 box (active): one; operations 2"), "{out}");
    // Mirrored, and back as drawn (docs/specs/mirror-part.md §6).
    let (code, _, _) = run(&["part", "set", p, "2", "--mirror", "top-bottom"]);
    assert_eq!(code, Some(0));
    assert_eq!(parts()["parts"][1]["mirror"], "top_bottom");
    let (_, out, _) = run(&["part", "list", p]);
    assert!(
        out.contains("2 box (active), mirrored top-bottom: one; operations 2"),
        "{out}"
    );
    let (code, _, err) = run(&["part", "set", p, "2", "--mirror", "sideways"]);
    assert_eq!(code, Some(2), "{err}");
    run(&["part", "set", p, "2", "--mirror", "none"]);
    assert!(parts()["parts"][1].get("mirror").is_none());
    run(&["part", "activate", p, "1"]);
    assert_eq!(parts()["active_part"], 1);
    let (code, _, _) = run(&["part", "remove", p, "2", "--with-operations"]);
    assert_eq!(code, Some(0));
    assert_eq!(parts()["operations"].as_array().unwrap().len(), 1);
    let (code, _, err) = run(&["part", "remove", p, "1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("at least one part"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_inlay_is_made_from_the_command_line() {
    // docs/specs/vcarve-inlay.md §4
    let dir = temp_dir("inlay");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v27/text.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let job = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap()
    };
    // Tool 1 is an end mill: refused.
    let (code, _, err) = run(&["op", "add-inlay", p, "--text", "2", "--tool", "1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("must be a V-bit"), "{err}");
    let (code, out, err) = run(&[
        "op",
        "add-inlay",
        p,
        "--text",
        "2",
        "--tool",
        "2",
        "--floor-tool",
        "1",
        "--gap",
        "1",
        "--plug-thickness",
        "12",
    ]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains("Added operation 3: the inlay's pocket, 5 mm deep."),
        "{out}"
    );
    assert!(
        out.contains("with part 2 mirrored left to right and operation 4: the plug"),
        "{out}"
    );
    let job = job();
    let pocket = &job["operations"][2];
    let plug = &job["operations"][3];
    assert_eq!(pocket["select"]["text"], 2);
    assert_eq!(pocket["end_depth"], 5.0);
    assert_eq!(pocket["floor"]["tool"], 1);
    assert_eq!(plug["plug"]["start_depth"], 3.0);
    assert_eq!(plug["end_depth"], 4.0);
    assert_eq!(plug["floor"]["tool"], 1);
    assert_eq!(plug["part"], 2);
    assert_eq!(job["parts"][1]["mirror"], "left_right");
    assert_eq!(job["setups"][1]["instances"][0]["part"], 2);
    assert_eq!(job["setups"][1]["stock"]["thickness"], 12.0);
    assert_eq!(job["setups"][1]["stock"]["fit"], 10.0);
    // Both programs pass the checker; the plug's check finds its pocket.
    let out_file = dir.join("inlay.nc");
    let (code, out, err) = run(&["run", p, "-o", path(&out_file)]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(!out.contains("no pocket for it"), "{out}");
    assert!(out.contains("Setup 2 (Inlay plug board)"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

fn ok_inspect(project: &str) -> String {
    let out = chipload(&["inspect", project]);
    assert!(out.status.success());
    text(&out.stdout)
}

#[test]
fn start_points_are_shown_by_plan_and_pass_the_checker() {
    // docs/specs/helix-and-leads.md part A
    let dir = temp_dir("starts");
    let project = dir.join("p.chipload");
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    ok(&["new", "-o", p]);
    ok(&[
        "shape", "add", p, "circle", "--center", "50,50", "--radius", "20",
    ]);
    ok(&[
        "shape",
        "add",
        p,
        "rectangle",
        "--center",
        "150,50",
        "--length",
        "60",
        "--width",
        "40",
    ]);
    let mut job: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
    job["operations"] = serde_json::json!([
        {"type": "pocket", "part": 1, "select": {"shapes": [2]}, "tool": 1, "start_depth": 0.0,
         "end_depth": 4.0, "clearance": 0.0, "step_down": 2.0, "stepover": 0.4,
         "direction": "climb", "feed": 1500.0, "plunge_feed": 400.0,
         "starts": [[150.0, 75.0]]},
        {"type": "profile", "part": 1, "select": {"shapes": [1]}, "side": "outside",
         "direction": "climb", "tool": 1, "start_depth": 0.0, "end_depth": 10.0,
         "clearance": 0.0, "step_down": 5.0, "feed": 1500.0, "plunge_feed": 400.0,
         "ramp_angle": 0.0524,
         "tabs": {"count": 3, "width": 6.0, "height": 2.0, "flank_angle": std::f64::consts::FRAC_PI_2}, "starts": [[90.0, 90.0]]}
    ]);
    std::fs::write(&project, serde_json::to_string_pretty(&job).unwrap()).unwrap();
    let out = ok(&["plan", p]);
    // The pocket's wall ring runs 3 mm inside the 60 x 40 rectangle: its top is y = 67.
    assert!(
        out.contains("Operation 1: a ring starts at (150.000, 67.000) (start point 1)"),
        "{out}"
    );
    // On the circle 3 mm outside the disc, towards (90, 90): 50 + 23 / √2.
    assert!(
        out.contains("Operation 2: a ring starts at (66.263, 66.263) (start point 1)"),
        "{out}"
    );
    // Arcs split at the start still pass the independent checker.
    let nc = dir.join("p.nc");
    ok(&["run", p, "-o", path(&nc)]);
    let gcode = std::fs::read_to_string(&nc).unwrap();
    assert!(gcode.contains("G2") || gcode.contains("G3"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_imported_drawing_is_placed_from_the_command_line() {
    // docs/specs/drawing-placement.md §4
    let dir = temp_dir("place");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/simple_part_full.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let placement = || {
        let job: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap();
        job["drawing"]["dxfs"][0]["placement"].clone()
    };
    let extents = || {
        ok_inspect(p)
            .lines()
            .find(|l| l.starts_with("Extents"))
            .unwrap()
            .to_string()
    };

    let (code, out, _) = run(&["place", p]);
    assert_eq!(code, Some(0));
    assert!(out.contains("Drawing: as in the DXF"), "{out}");
    assert!(!ok_inspect(p).contains("Drawing:"), "only shown when moved");

    let (code, _, err) = run(&["place", p, "--margin", "5"]);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("--margin goes with --align bottom-left"),
        "{err}"
    );
    let (code, _, err) = run(&["place", p, "--align", "center", "--margin", "5"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("--margin"), "{err}");
    let (code, _, err) = run(&["place", p, "--by", "1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("--by: expected a point"), "{err}");

    let (code, out, _) = run(&["place", p, "--by", "-20,30"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Moved the imported drawing by X-20.000 Y30.000"),
        "{out}"
    );
    assert_eq!(
        placement(),
        serde_json::json!({"scale": 1.0, "rotation": 0.0, "dx": -20.0, "dy": 30.0})
    );
    assert!(extents().contains("X 30.000 .. 230.000, Y 80.000 .. 200.000"));
    assert!(ok_inspect(p).contains("Drawing: moved X-20.000 Y30.000 from the DXF"));

    // Stock 300 × 220, drawing 200 × 120.
    run(&["place", p, "--align", "bottom-left", "--margin", "10"]);
    assert!(extents().contains("X 10.000 .. 210.000, Y 10.000 .. 130.000"));
    run(&["place", p, "--align", "center"]);
    assert!(extents().contains("X 50.000 .. 250.000, Y 50.000 .. 170.000"));
    assert_eq!(
        placement(),
        serde_json::json!({"scale": 1.0, "rotation": 0.0, "dx": 0.0, "dy": 0.0})
    );
    run(&["place", p, "--to", "5,-5"]);
    assert_eq!(
        placement(),
        serde_json::json!({"scale": 1.0, "rotation": 0.0, "dx": 5.0, "dy": -5.0})
    );

    // An update keeps it where it was put.
    let (code, out, _) = run(&["update", p, "--from", path(&corpus("dxf/simple_part.dxf"))]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("7 unchanged"), "{out}");
    assert!(out.contains("Placed as before"), "{out}");
    assert!(extents().contains("X 55.000 .. 255.000, Y 45.000 .. 165.000"));

    // And it still runs through the checker.
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc"))]);
    assert_eq!(code, Some(0), "{err}");

    // Nothing imported, nothing to move.
    let empty = dir.join("empty.chipload");
    run(&["new", "-o", path(&empty)]);
    let (code, _, err) = run(&["place", path(&empty), "--by", "1,1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("no imported drawing"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_imported_drawing_is_turned_from_the_command_line() {
    // docs/specs/drawing-rotation.md §4
    let dir = temp_dir("rotate");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/simple_part_full.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let extents = || {
        ok_inspect(p)
            .lines()
            .find(|l| l.starts_with("Extents"))
            .unwrap()
            .to_string()
    };

    // A usage error (clap): the offset would be unclear after a turn.
    let (code, _, err) = run(&["place", p, "--rotate", "90", "--by", "1,1"]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("cannot be used with"), "{err}");

    // 200 × 120 centred on (150, 110): turned in place it is 120 × 200.
    let (code, out, _) = run(&["place", p, "--rotate", "90"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Turned the imported drawing 90° counter-clockwise"),
        "{out}"
    );
    assert!(extents().contains("X 90.000 .. 210.000, Y 10.000 .. 210.000"));
    let (_, out, _) = run(&["place", p]);
    assert!(
        out.contains("Drawing: turned 90°, moved X260.000 Y-40.000 from the DXF"),
        "{out}"
    );
    // Stock 300 × 220: turned and put in the corner, it fits.
    let (code, out, _) = run(&[
        "place",
        p,
        "--rotate",
        "-90",
        "--align",
        "bottom-left",
        "--margin",
        "10",
    ]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("90° clockwise"), "{out}");
    assert!(extents().contains("X 10.000 .. 210.000, Y 10.000 .. 130.000"));
    let (code, out, _) = run(&["place", p, "--rotate", "270"]);
    assert_eq!(code, Some(0), "{out}");
    let (code, out, _) = run(&["place", p, "--align", "bottom-left", "--margin", "10"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(extents().contains("X 10.000 .. 130.000, Y 10.000 .. 210.000"));
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc"))]);
    assert_eq!(code, Some(0), "{err}");
    let (code, out, _) = run(&["place", p, "--reset"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(extents().contains("X 50.000 .. 250.000, Y 50.000 .. 170.000"));
    let (_, out, _) = run(&["place", p]);
    assert!(out.contains("Drawing: as in the DXF"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// docs/specs/direct-placement.md §4: any angle, and the box's corner at a point.
#[test]
fn the_imported_drawing_turns_by_any_angle_and_goes_to_a_corner() {
    let dir = temp_dir("rotate-any");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/simple_part_full.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let extents = || {
        ok_inspect(p)
            .lines()
            .find(|l| l.starts_with("Extents"))
            .unwrap()
            .to_string()
    };
    let (code, out, err) = run(&["place", p, "--rotate", "30"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains("Turned the imported drawing 30° counter-clockwise"),
        "{out}"
    );
    let (_, out, _) = run(&["place", p]);
    assert!(out.contains("turned 30°"), "{out}");
    let (code, _, err) = run(&["place", p, "--at", "10,20"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(extents().contains("X 10.000 .."), "{}", extents());
    assert!(extents().contains("Y 20.000 .."), "{}", extents());
    // Back by -30: 0° again, and the job still runs.
    let (code, _, err) = run(&["place", p, "--rotate", "-30"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, out, _) = run(&["place", p]);
    assert!(!out.contains("turned"), "{out}");
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc"))]);
    assert_eq!(code, Some(0), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_imported_drawing_is_scaled_from_the_command_line() {
    // docs/specs/drawing-scale.md §4
    let dir = temp_dir("scale");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/simple_part_full.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let extents = || {
        ok_inspect(p)
            .lines()
            .find(|l| l.starts_with("Extents"))
            .unwrap()
            .to_string()
    };

    for bad in ["0", "-1"] {
        let (code, _, err) = run(&["place", p, "--scale", bad]);
        assert_eq!(code, Some(1), "{bad}: {err}");
        assert!(err.contains("greater than 0"), "{err}");
    }
    let (code, _, err) = run(&["place", p, "--scale", "5000"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("between ×0.001 and ×1000"), "{err}");
    // Usage errors (clap): one size at a time, and no offsets with it.
    for args in [
        ["--scale", "2", "--width", "100"],
        ["--width", "100", "--height", "50"],
        ["--scale", "2", "--by", "1,1"],
    ] {
        let mut all = vec!["place", p];
        all.extend(args);
        let (code, _, err) = run(&all);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(err.contains("cannot be used with"), "{err}");
    }

    // 200 × 120 centred on (150, 110).
    let (code, out, _) = run(&["place", p, "--scale", "0.5"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("Scaled the imported drawing ×0.5 (now 100.000 × 60.000 mm)"),
        "{out}"
    );
    assert!(extents().contains("X 100.000 .. 200.000, Y 80.000 .. 140.000"));
    let (_, out, _) = run(&["place", p]);
    assert!(
        out.contains("Drawing: scaled ×0.5, moved X75.000 Y55.000 from the DXF"),
        "{out}"
    );
    assert!(out.contains("Size: 100.000 × 60.000 mm"), "{out}");
    assert!(ok_inspect(p).contains("Drawing: scaled ×0.5,"));
    // Turn, then scale to a width, then align: 60 wide, 100 high, in the corner.
    let (code, out, _) = run(&[
        "place",
        p,
        "--rotate",
        "90",
        "--width",
        "60",
        "--align",
        "bottom-left",
        "--margin",
        "10",
    ]);
    assert_eq!(code, Some(0), "{out}");
    assert!(extents().contains("X 10.000 .. 70.000, Y 10.000 .. 110.000"));
    let (code, out, _) = run(&["place", p, "--height", "150"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("(now 90.000 × 150.000 mm)"), "{out}");
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc"))]);
    assert_eq!(code, Some(0), "{err}");
    let (code, out, _) = run(&["place", p, "--reset"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(extents().contains("X 50.000 .. 250.000, Y 50.000 .. 170.000"));
    let (_, out, _) = run(&["place", p]);
    assert!(out.contains("Drawing: as in the DXF"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_project_with_two_tools_writes_one_checked_file_per_tool() {
    // docs/specs/tool-per-operation.md §3.1, §6, §7.
    let dir = temp_dir("two-tools");
    let project = dir.join("two.chipload");
    std::fs::copy(corpus("jobs/v11/two_tools.chipload"), &project).unwrap();
    let out_path = dir.join("part.nc");
    let out = chipload(&["run", path(&project), "-o", path(&out_path)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    let (first, second) = (dir.join("part-1-T2.nc"), dir.join("part-2-T1.nc"));
    for (file, tool, ops) in [(&first, 2, "1"), (&second, 1, "2")] {
        assert!(
            stdout.contains(&format!("Wrote {} (", file.display()))
                && stdout.contains(&format!("lines, tool {tool}, operations {ops})")),
            "{stdout}"
        );
        // Each file passes the checker with its own tool, and with the largest.
        let tool = tool.to_string();
        for extra in [&["--tool", tool.as_str()][..], &[][..]] {
            let mut args = vec!["check", path(file), "--job", path(&project)];
            args.extend_from_slice(extra);
            let out = chipload(&args);
            assert!(out.status.success(), "{}", text(&out.stdout));
        }
    }
    assert!(stdout.contains("2 files, post GRBL: change the tool and set Z zero"));
    assert!(
        !out_path.exists(),
        "no single file for a project with two tools"
    );
    let out = chipload(&[
        "check",
        path(&first),
        "--job",
        path(&project),
        "--tool",
        "9",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("the project has no tool 9"));

    // plan: the groups, and render refuses a plan with tool changes.
    let out = chipload(&["plan", path(&project), "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(plan["groups"][0]["tool"], 2);
    assert_eq!(plan["groups"][0]["operations"], serde_json::json!([0]));
    assert_eq!(plan["groups"][1]["tool"], 1);
    assert_eq!(plan["program"]["tool_groups"], 2);
    let program = dir.join("program.json");
    std::fs::write(&program, plan["program"].to_string()).unwrap();
    let out = chipload(&["render", path(&program)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("this plan uses 2 tool groups; use run"));
    let out = chipload(&["plan", path(&project)]);
    assert!(text(&out.stdout).contains("Tool group 1: tool 2, operations 1"));

    // op tool: both operations with tool 1 give one file again.
    let out = chipload(&["op", "tool", path(&project), "--op", "1", "--tool", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Operation 1 now cuts with tool 1."));
    let out = chipload(&["run", path(&project), "-o", path(&out_path)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(out_path.exists());
    for (args, message) in [
        (
            ["--op", "1", "--tool", "7"],
            "the project has no tool 7; copy one in",
        ),
        (
            ["--op", "3", "--tool", "2"],
            "there is no operation 3; the project has 2",
        ),
        (["--op", "0", "--tool", "2"], "there is no operation 0"),
    ] {
        let mut all = vec!["op", "tool", path(&project)];
        all.extend_from_slice(&args);
        let out = chipload(&all);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(text(&out.stderr).contains(message), "{}", text(&out.stderr));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn tool_changes_in_one_file_from_the_machine_or_for_one_run() {
    // docs/specs/tool-per-operation.md §3.2, §3.3.
    let dir = temp_dir("tool-change");
    let out_path = dir.join("part.nc");
    // The v12 sample's machine says "program": one file.
    let project = corpus("jobs/v12/two_tools_program.chipload");
    let out = chipload(&["run", path(&project), "-o", path(&out_path)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let gcode = std::fs::read_to_string(&out_path).unwrap();
    assert!(gcode.contains("\nT2 M6\n") && gcode.contains("\nT1 M6\n"));
    let out = chipload(&["check", path(&out_path), "--job", path(&project)]);
    assert!(out.status.success(), "{}", text(&out.stdout));
    std::fs::remove_file(&out_path).unwrap();
    // The same for one run of the v11 sample, whose machine says "files".
    let project = corpus("jobs/v11/two_tools.chipload");
    let out = chipload(&[
        "run",
        path(&project),
        "-o",
        path(&out_path),
        "--tool-change",
        "program",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(std::fs::read_to_string(&out_path).unwrap(), gcode);
    assert!(!dir.join("part-1-T2.nc").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn plan_and_run_say_how_long_the_job_takes() {
    // docs/specs/cycle-time.md §4
    let project = corpus("jobs/v11/two_tools.chipload");
    let out = chipload(&["plan", path(&project), "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let estimate = &plan["estimate"];
    assert!(estimate["total_s"].as_f64().unwrap() > estimate["cutting_s"].as_f64().unwrap());
    assert_eq!(estimate["tool_changes"], 1);
    assert_eq!(estimate["operations"].as_array().unwrap().len(), 2);
    assert_eq!(estimate["groups_s"].as_array().unwrap().len(), 2);
    assert_eq!(estimate["rapid_assumed"], false);
    let out = chipload(&["plan", path(&project)]);
    let said = text(&out.stdout);
    assert!(said.contains("Estimated time: "), "{said}");
    assert!(said.contains("plus 1 tool change"), "{said}");
    assert!(said.contains("  File 2: "), "{said}");
}

#[test]
fn plan_gives_each_operations_lengths_and_lifts() {
    // docs/specs/operation-statistics.md §3.3
    let project = corpus("jobs/v11/two_tools.chipload");
    let out = chipload(&["plan", path(&project), "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let estimate = &plan["estimate"];
    let number = |v: &serde_json::Value, key: &str| v[key].as_f64().unwrap();
    let mut cutting = 0.0;
    for op in estimate["operations"].as_array().unwrap() {
        assert!(number(op, "cutting_mm") > 0.0, "{op}");
        assert!(op["lifts"].as_u64().unwrap() > 0, "{op}");
        let seconds = number(op, "cutting_s") + number(op, "rapid_s");
        assert!((seconds - number(op, "seconds")).abs() < 1e-9, "{op}");
        cutting += number(op, "cutting_mm");
    }
    // The job's own count holds the moves between operations too.
    assert!(
        number(estimate, "cutting_mm") >= cutting - 1e-9,
        "{estimate}"
    );
    for key in ["plunge_mm", "rapid_mm"] {
        assert!(number(estimate, key) > 0.0, "{key}");
    }
    let said = text(&chipload(&["plan", path(&project)]).stdout);
    assert_eq!(said.matches("; cutting ").count(), 2, "{said}");
    assert!(said.contains("  In all: cutting "), "{said}");
}

#[test]
fn run_writes_a_setup_sheet_next_to_the_gcode() {
    // docs/specs/setup-sheet.md §4
    let dir = temp_dir("sheet");
    let project = corpus("jobs/v11/two_tools.chipload");
    let out = chipload(&["run", path(&project), "-o", path(&dir.join("part.nc"))]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    // Beside each program, named as it is (issue #17: LinuxCNC's Setup tab finds it).
    assert!(text(&out.stdout).contains("part-1-T2.html (setup sheet)"));
    assert!(text(&out.stdout).contains("part-2-T1.html (setup sheet)"));
    let sheet = std::fs::read_to_string(dir.join("part-1-T2.html")).unwrap();
    assert_eq!(
        sheet,
        std::fs::read_to_string(dir.join("part-2-T1.html")).unwrap()
    );
    assert!(sheet.contains("1. part-1-T2.nc") && sheet.contains("2. part-2-T1.nc"));
    assert!(sheet.contains("Setup sheet: two_tools.chipload"));
    assert!(sheet.contains(concat!("written by chipload ", env!("CARGO_PKG_VERSION"))));

    // --no-sheet: only the G-code.
    let other = temp_dir("no-sheet");
    let out = chipload(&[
        "run",
        path(&project),
        "-o",
        path(&other.join("part.nc")),
        "--no-sheet",
    ]);
    assert!(out.status.success());
    let mut names: Vec<String> = std::fs::read_dir(&other)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["part-1-T2.nc", "part-2-T1.nc"]);

    // `sheet`: only the sheet, named for the G-code `run` would write.
    let alone = temp_dir("sheet-alone");
    let out = chipload(&[
        "sheet",
        path(&project),
        "-o",
        path(&alone.join("setup.html")),
        "--tool-change",
        "program",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let names: Vec<_> = std::fs::read_dir(&alone).unwrap().collect();
    let sheet = std::fs::read_to_string(alone.join("setup.html")).unwrap();
    for d in [dir, other, alone] {
        std::fs::remove_dir_all(d).unwrap();
    }
    assert_eq!(names.len(), 1);
    assert!(sheet.contains("1. two_tools.nc"), "one file with M6");
    assert!(sheet.contains("Tool change (M6) to T1"));
}

#[test]
fn a_refused_job_gets_no_sheet() {
    let dir = temp_dir("sheet-refused");
    let job = dir.join("job.chipload");
    let mut data: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(corpus("jobs/v4/simple_part_full.chipload")).unwrap(),
    )
    .unwrap();
    // The part is 206 mm wide: the checker refuses the program.
    data["machine"]["travel"] = serde_json::json!({"x": 100, "y": 600, "z": 100});
    std::fs::write(&job, data.to_string()).unwrap();
    let out = chipload(&["sheet", path(&job), "-o", path(&dir.join("s.html"))]);
    let run = chipload(&["run", path(&job), "-o", path(&dir.join("out.nc"))]);
    let count = std::fs::read_dir(&dir).unwrap().count();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(run.status.code(), Some(1));
    assert_eq!(count, 1, "only the project");
}

#[test]
fn shapes_are_copied_and_mirrored_from_the_command_line() {
    // docs/specs/small-items.md §4
    let dir = temp_dir("shape-copy");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&["shape", "copy", p, "2", "3", "--dx", "-20", "--dy", "5"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Added shapes S4, S5."));
    let out = chipload(&["shape", "mirror", p, "1", "4", "--axis", "y"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Mirrored shapes S1, S4."));
    let job = chipload_job::load_job(&project).unwrap();
    assert_eq!(job.drawing.shapes.len(), 5);
    // The project still runs: the operations follow their shapes.
    let run = chipload(&["run", p, "-o", path(&dir.join("x.nc")), "--no-sheet"]);
    let refused = chipload(&["shape", "copy", p, "9", "--dx", "1", "--dy", "1"]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("there is no shape 9"));
}

#[test]
fn plan_shows_the_chip_load() {
    // docs/specs/small-items.md §5: two_tools has 2-flute tools at 20000 and 18000 rpm.
    let project = corpus("jobs/v11/two_tools.chipload");
    let said = text(&chipload(&["plan", path(&project)]).stdout);
    assert!(said.contains("Chip load (at the cutting feed):"), "{said}");
    assert!(
        said.contains("  Operation 1 (Holes): 0.030 mm/tooth"),
        "{said}"
    );
    assert!(
        said.contains("  Operation 2 (Outline): 0.050 mm/tooth"),
        "{said}"
    );
    let out = chipload(&["plan", path(&project), "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(plan["chip_load"][1]["operation"], 1);
    let mm = plan["chip_load"][1]["chip_load_mm"].as_f64().unwrap();
    assert!((mm - 0.05).abs() < 1e-12, "{mm}");
}

#[test]
fn projects_with_a_removed_strategy_plan_as_rings_pockets() {
    // Trochoidal and adaptive were removed (docs/decisions/0017-scope.md); since schema 26
    // such a project is a rings pocket (docs/specs/pocket.md as built 2026-10-15).
    for job in ["jobs/v12/adaptive.chipload", "jobs/v7/trochoidal.chipload"] {
        let out = chipload(&["plan", path(&corpus(job))]);
        assert!(out.status.success(), "{job}: {}", text(&out.stderr));
    }
}

#[test]
fn op_rest_sets_and_removes_rest_machining() {
    // docs/specs/rest-machining.md §6.
    let dir = temp_dir("op-rest");
    let project = dir.join("rest.chipload");
    std::fs::copy(corpus("jobs/v18/rest.chipload"), &project).unwrap();
    let out_path = dir.join("rest.nc");
    let plan = |project: &Path| text(&chipload(&["plan", path(project)]).stdout);
    let rested = plan(&project);
    assert!(rested.contains("Operation 2 (Rest): 31 s"), "{rested}");

    let out = chipload(&["op", "rest", path(&project), "--op", "2", "--none"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Operation 2 now clears the whole pocket."));
    let whole = plan(&project);
    assert!(!whole.contains("Operation 2 (Rest): 31 s"), "{whole}");

    let out = chipload(&[
        "op",
        "rest",
        path(&project),
        "--op",
        "2",
        "--after-tool",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Operation 2 now rest machines after tool 1."));
    assert_eq!(plan(&project), rested);
    let out = chipload(&["run", path(&project), "-o", path(&out_path)]);
    assert!(out.status.success(), "{}", text(&out.stderr));

    // The larger tool is checked with the job's rules.
    let out = chipload(&[
        "op",
        "rest",
        path(&project),
        "--op",
        "1",
        "--after-tool",
        "2",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["plan", path(&project)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains(
            "rest after tool 2 (4 mm) needs a tool larger than this \
             pocket's (12 mm)"
        ),
        "{}",
        text(&out.stderr)
    );
    for (args, message) in [
        (
            vec!["--op", "2", "--after-tool", "7"],
            "the project has no tool 7",
        ),
        (
            vec!["--op", "3", "--after-tool", "1"],
            "there is no operation 3; the project has 2",
        ),
    ] {
        let mut all = vec!["op", "rest", path(&project)];
        all.extend_from_slice(&args);
        let out = chipload(&all);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(text(&out.stderr).contains(message), "{}", text(&out.stderr));
    }
    // One of --after-tool and --none.
    let out = chipload(&["op", "rest", path(&project), "--op", "2"]);
    assert_eq!(out.status.code(), Some(2));

    // op add-rest: a rest pass of pocket 1 with tool 2 (docs/specs/rest-passes.md §6).
    let fresh = dir.join("fresh.chipload");
    let out = chipload(&[
        "set",
        path(&project),
        "operations.0.rest=null",
        "-o",
        path(&fresh),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["op", "add-rest", path(&fresh), "--op", "1", "--tool", "2"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("Added rest pass 1.1 to operation 1, tool 2"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", path(&fresh), "operations.0.rest_passes.0.tool"]);
    assert_eq!(text(&out.stdout), "2\n");
    // Not with the same tool again: it isn't smaller than the 4 mm before it.
    let out = chipload(&["op", "add-rest", path(&fresh), "--op", "1", "--tool", "2"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("is not smaller than tool 2"),
        "{}",
        text(&out.stderr)
    );
    // op rest-pass: list, change, turn off, remove.
    let out = chipload(&["op", "rest-pass", path(&fresh), "--op", "1"]);
    assert!(
        text(&out.stdout).contains("1.1: tool 2"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&[
        "op",
        "rest-pass",
        path(&fresh),
        "--op",
        "1",
        "--pass",
        "1",
        "--feed",
        "700",
        "--enabled",
        "false",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["get", path(&fresh), "operations.0.rest_passes.0.enabled"]);
    assert_eq!(text(&out.stdout), "false\n");
    // A larger tool for the pass is refused, with its field.
    let out = chipload(&[
        "op",
        "rest-pass",
        path(&fresh),
        "--op",
        "1",
        "--pass",
        "1",
        "--tool",
        "1",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("Operation 1.1 (Rough, rest): tool 1 (12 mm) must be smaller"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&[
        "op",
        "rest-pass",
        path(&fresh),
        "--op",
        "1",
        "--pass",
        "1",
        "--remove",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["get", path(&fresh), "operations.0"]);
    assert!(!text(&out.stdout).contains("rest_passes"));
    // op make-rest-pass: the sample's rest pocket (operation 2) copies pocket 1.
    let made = dir.join("made.chipload");
    let sample = corpus("jobs/v18/rest.chipload");
    let out = chipload(&[
        "op",
        "make-rest-pass",
        path(&sample),
        "--op",
        "2",
        "-o",
        path(&made),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("is now rest pass 1.1 of operation 1"));
    let out = chipload(&["get", path(&made), "operations.0.rest_passes.0.tool"]);
    assert_eq!(text(&out.stdout), "2\n");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_tool_named_outside_ascii_is_written_in_ascii() {
    // A V-bit named "60° V-bit" in a program split per tool: its header comment says
    // "60deg V-bit", and the files are written (G-code is ASCII).
    let dir = temp_dir("ascii");
    let project = corpus("jobs/v21/two_dxfs.chipload");
    let nc = dir.join("two.nc");
    let out = chipload(&["run", path(&project), "-o", path(&nc)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let second = std::fs::read_to_string(dir.join("two-2-T2.nc")).unwrap();
    assert!(second.is_ascii());
    assert!(second.contains("\"60deg V-bit\""), "{second}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `dxf explode` and `shape join` (docs/specs/explode-and-join.md §4).
#[test]
fn explode_a_dxf_and_join_its_lines() {
    let dir = temp_dir("explode");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v11/two_tools.chipload"), &project).unwrap();
    let p = path(&project);
    let before = chipload(&["run", p, "-o", path(&dir.join("before.nc")), "--no-sheet"]);
    assert!(before.status.success());

    let out = chipload(&["dxf", "explode", p, "--json"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["shapes"].as_array().unwrap().len(), 7, "{json}");
    let listed = text(&chipload(&["dxf", "list", p]).stdout);
    assert!(listed.contains("No DXFs."), "{listed}");
    let again = chipload(&["dxf", "explode", p]);
    assert_eq!(again.status.code(), Some(1));
    assert!(text(&again.stderr).contains("no DXF to explode"));

    // The outline was drawn as four lines: they join into one closed polyline.
    let out = chipload(&["shape", "join", p, "--gap", "0.05mm"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("Joined 4 shapes into 1, 1 of them closed; their ends met."),
        "{}",
        text(&out.stdout)
    );
    let refused = chipload(&["shape", "join", p, "--gap", "2"]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(text(&refused.stderr).contains("The gap must be 0.001 mm to 1 mm, got 2 mm."));
    let after = chipload(&["run", p, "-o", path(&dir.join("after.nc")), "--no-sheet"]);
    assert!(after.status.success(), "{}", text(&after.stderr));
}

/// `image explode` and `text explode` (docs/specs/explode-pictures-and-texts.md §5).
#[test]
fn explode_a_picture_and_a_text() {
    let dir = temp_dir("explode-sources");
    let pictured = dir.join("logo.chipload");
    std::fs::copy(corpus("jobs/v21/two_dxfs.chipload"), &pictured).unwrap();
    let p = path(&pictured);
    let out = chipload(&["image", "explode", p, "--json"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["shapes"].as_array().unwrap().len(), 4, "{json}");
    let again = chipload(&["image", "explode", p]);
    assert_eq!(again.status.code(), Some(1));
    assert!(text(&again.stderr).contains("no picture to explode"));

    let lettered = dir.join("text.chipload");
    std::fs::copy(corpus("jobs/v27/text.chipload"), &lettered).unwrap();
    let t = path(&lettered);
    let which = chipload(&["text", "explode", t]);
    assert_eq!(which.status.code(), Some(1));
    assert!(
        text(&which.stderr).contains("2 texts"),
        "{}",
        text(&which.stderr)
    );
    let out = chipload(&["text", "explode", t, "2"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("Exploded text 2 \"A\" into 2 drawn shapes."),
        "{}",
        text(&out.stdout)
    );
    let left = text(&chipload(&["text", "list", t]).stdout);
    assert!(!left.contains("\"A\""), "{left}");
    let run = chipload(&["run", t, "-o", path(&dir.join("text.nc")), "--no-sheet"]);
    assert!(run.status.success(), "{}", text(&run.stderr));
}

/// Corner choices (docs/specs/dogbone-per-corner.md): `op corners` lists them, `op corner`
/// sets them, and they and the start points move with the drawn shape they are on.
#[test]
fn corner_choices_and_start_points_follow_a_moved_shape() {
    let dir = temp_dir("corner-choices");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    // Operation 1 cuts S2 (the circle) and S3 (the triangle (110, 65) (140, 65) (125, 95))
    // inside, with round corners.
    let listed = ok(&["op", "corners", p, "--op", "1"]);
    assert!(listed.contains("(125, 95)  53.1°  round"), "{listed}");
    ok(&[
        "op", "corner", p, "--op", "1", "--at", "125,95", "--bone", "dogbone",
    ]);
    ok(&["set", p, "operations.0.starts=[[125, 66]]"]);
    let listed = ok(&["op", "corners", p, "--op", "1"]);
    assert!(
        listed.contains("(125, 95)  53.1°  dogbone (its own choice)"),
        "{listed}"
    );
    let refused = chipload(&[
        "op", "corner", p, "--op", "1", "--at", "1,1", "--bone", "none",
    ]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        text(&refused.stderr).contains("operation 1 has no corner at (1.000, 1.000) mm"),
        "{}",
        text(&refused.stderr)
    );

    // The triangle moves: its corner choice and its start point go with it; the circle's
    // operation keeps the rest.
    ok(&["shape", "move", p, "3", "--dx", "10", "--dy", "-5"]);
    let got = |path_: &str| {
        ok(&["get", p, path_])
            .split_whitespace()
            .collect::<String>()
    };
    assert_eq!(got("operations.0.corner_choices.0.at"), "[135.0,90.0]");
    assert_eq!(got("operations.0.starts"), "[[135.0,61.0]]");
    let listed = ok(&["op", "corners", p, "--op", "1"]);
    assert!(
        listed.contains("(135, 90)  53.1°  dogbone (its own choice)"),
        "{listed}"
    );
    let run = chipload(&["run", p, "-o", path(&dir.join("moved.nc")), "--no-sheet"]);
    assert!(run.status.success(), "{}", text(&run.stderr));

    ok(&["op", "corner", p, "--op", "1", "--reset"]);
    let listed = ok(&["op", "corners", p, "--op", "1"]);
    assert!(!listed.contains("its own choice"), "{listed}");
}

/// `shape move --to --anchor` and `shape layer` (docs/specs/editing-shortcuts.md §2, §4).
#[test]
fn shapes_move_by_an_anchor_and_change_layer() {
    let dir = temp_dir("anchor");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    // S3 is the triangle (110, 65) (140, 65) (125, 95): its top middle goes to (0, 0).
    ok(&["shape", "move", p, "3", "--to", "0,0", "--anchor", "top"]);
    let listed = ok(&["inspect", p]);
    assert!(
        listed.contains("(-15.000, -30.000) (15.000, -30.000) (0.000, 0.000)"),
        "{listed}"
    );
    // The default anchor is the lower left.
    ok(&["shape", "move", p, "3", "--to", "10,10"]);
    let listed = ok(&["inspect", p]);
    assert!(
        listed.contains("(10.000, 10.000) (40.000, 10.000) (25.000, 40.000)"),
        "{listed}"
    );
    let bad = chipload(&["shape", "move", p, "3", "--to", "0,0", "--anchor", "middle"]);
    assert_eq!(bad.status.code(), Some(2));
    ok(&["shape", "layer", p, "2", "3", "--to", "Engrave"]);
    assert!(ok(&["get", p, "drawing.shapes"]).matches("Engrave").count() >= 2);
    let empty = chipload(&["shape", "layer", p, "3", "--to", " "]);
    assert_eq!(empty.status.code(), Some(1));
}

/// `shape points`: a circle and a rectangle become polylines, keeping their ids
/// (docs/specs/points-and-board-corner.md §1).
#[test]
fn shapes_become_polylines_with_editable_points() {
    let dir = temp_dir("points");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&["shape", "points", p, "1", "2"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("S1, S2"),
        "{}",
        text(&out.stdout)
    );
    for k in [0, 1] {
        let kind = chipload(&["get", p, &format!("drawing.shapes.{k}.kind")]);
        assert!(
            text(&kind.stdout).contains("polyline"),
            "{}",
            text(&kind.stdout)
        );
    }
    // S3 is a polyline already: refused, nothing written.
    let again = chipload(&["shape", "points", p, "3"]);
    assert_eq!(again.status.code(), Some(1));
    assert!(text(&again.stderr).contains("already has points"));
}

/// `--start-direction` and `--end-direction`: degrees, `along`, `auto`; refused with why
/// (docs/specs/spline-polyline-join-tangents.md §4).
#[test]
fn a_splines_end_directions_from_the_command_line() {
    let dir = temp_dir("spline-directions");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v45/spline_along.chipload"), &project).unwrap();
    let p = path(&project);
    let get =
        |field: &str| text(&chipload(&["get", p, &format!("drawing.shapes.1.{field}")]).stdout);
    let out = chipload(&[
        "shape",
        "set",
        p,
        "2",
        "--start-direction",
        "90",
        "--end-direction",
        "auto",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(get("start_direction").contains("1.5707963267948966"));
    let out = chipload(&["shape", "set", p, "2", "--start-direction", "along"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(get("start_direction").contains("0.6435011087932844"));
    // Nothing meets a line's end: refused, and only a spline takes them.
    let out = chipload(&["shape", "set", p, "1", "--start-direction", "along"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("isn't an open spline"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&["shape", "set", p, "2", "--end-direction", "sideways"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("degrees, auto or along"));
    // Closed, it has no ends: the directions go.
    let out = chipload(&["shape", "set", p, "2", "--closed"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(!text(&chipload(&["get", p, "drawing.shapes.1"]).stdout).contains("direction"));
}

/// `shape polyline` (another name for `shape points`) converts a spline into the lines and
/// arcs it is cut with (docs/specs/spline-polyline-join-tangents.md §2).
#[test]
fn a_spline_converts_to_a_polyline() {
    let dir = temp_dir("spline-polyline");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v42/spline.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&["shape", "polyline", p, "2"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("S2, a spline, is the"),
        "{}",
        text(&out.stdout)
    );
    let kind = chipload(&["get", p, "drawing.shapes.1.kind"]);
    assert!(text(&kind.stdout).contains("polyline"));
}

/// A profile of a text with holes is one profile that follows the text, and a command
/// never writes a project that wouldn't load (docs/specs/texts-with-shapes.md §2, §3).
#[test]
fn a_texts_profiles_follow_it_and_a_bad_project_is_never_written() {
    let dir = temp_dir("text-profiles");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    ok(&["new", "-o", p]);
    ok(&["text", "add", p, "A", "--height", "20"]);
    // An "A" has a hole: its letters can't be named, so one profile, its side to choose.
    let added = ok(&["op", "add", p, "profile", "--text", "1"]);
    assert!(added.contains("Added operation 1"), "{added}");
    assert!(!added.contains("Added operation 2"), "{added}");
    let ops = ok(&["get", p, "operations"]);
    assert_eq!(ops.matches("\"text\": 1").count(), 1, "{ops}");
    let before = std::fs::read(&project).unwrap();
    // No group 7: refused, the file as it was.
    let bad = chipload(&["op", "add", p, "profile", "--group", "7"]);
    assert_eq!(bad.status.code(), Some(1));
    assert_eq!(std::fs::read(&project).unwrap(), before);
}

/// `shape move`, `shape turn` and `shape scale` (docs/specs/drawn-shapes-box.md §2).
#[test]
fn move_turn_and_scale_drawn_shapes() {
    let dir = temp_dir("transform");
    let project = dir.join("part.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let ok = |args: &[&str]| {
        let out = chipload(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    // S3 is the triangle (110, 65) (140, 65) (125, 95); S2 the circle at (75, 80), r 12.
    ok(&["shape", "move", p, "2", "3", "--dx", "1in", "--dy", "-5"]);
    let listed = ok(&["inspect", p]);
    assert!(
        listed.contains("(135.400, 60.000) (165.400, 60.000) (150.400, 90.000)"),
        "{listed}"
    );
    assert!(
        listed.contains("centre (100.400, 75.000) radius 12.000"),
        "{listed}"
    );
    ok(&[
        "shape",
        "turn",
        p,
        "3",
        "--angle-deg",
        "90",
        "--about",
        "135.4,60",
    ]);
    let listed = ok(&["inspect", p]);
    assert!(
        listed.contains("(135.400, 60.000) (135.400, 90.000) (105.400, 75.000)"),
        "{listed}"
    );
    ok(&["shape", "scale", p, "2", "--factor", "2"]);
    let listed = ok(&["inspect", p]);
    assert!(
        listed.contains("centre (100.400, 75.000) radius 24.000"),
        "{listed}"
    );
    let refused = chipload(&["shape", "scale", p, "2", "--factor", "0"]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        text(&refused.stderr).contains("greater than 0"),
        "{}",
        text(&refused.stderr)
    );
    // The operations still run on the moved shapes.
    let run = chipload(&["run", p, "-o", path(&dir.join("moved.nc")), "--no-sheet"]);
    assert!(run.status.success(), "{}", text(&run.stderr));

    // Imported shapes are refused.
    let imported = dir.join("imported.chipload");
    std::fs::copy(corpus("jobs/v11/two_tools.chipload"), &imported).unwrap();
    let refused = chipload(&[
        "shape",
        "move",
        path(&imported),
        "1",
        "--dx",
        "1",
        "--dy",
        "0",
    ]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        text(&refused.stderr).contains("explode its DXF first"),
        "{}",
        text(&refused.stderr)
    );
}

#[test]
fn drawn_shapes_are_united_subtracted_and_intersected_from_the_command_line() {
    // docs/specs/drawing-editing.md §5. S1 a rectangle with S2 (circle) and S3 (triangle)
    // inside; operation 1 profiles S2 and S3, operation 2 S1.
    let dir = temp_dir("combine");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };

    // A circle overlapping S2: united, S4 takes the result and S2 goes, so operation 1 is
    // flagged (written, exit code 1).
    let (code, ..) = run(&[
        "shape", "add", p, "circle", "--center", "87,80", "--radius", "5",
    ]);
    assert_eq!(code, Some(0));
    let (code, out, _) = run(&["shape", "union", p, "4", "2"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("Removed shapes S2."), "{out}");
    assert!(out.contains("S2 is gone: operation 1 used it"), "{out}");
    let (_, listed, _) = run(&["inspect", p]);
    assert!(listed.contains("Shapes: 3 drawn"), "{listed}");

    // A notch out of S1 by a circle on its edge: S1 keeps its id, the cutter goes.
    run(&[
        "shape", "add", p, "circle", "--center", "160,80", "--radius", "10",
    ]);
    let (code, out, err) = run(&["shape", "subtract", p, "1", "5", "--json"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("\"ids\":[]"), "{out}");

    // Refusals: one shape, an open one, nothing in common, nothing left.
    let (code, ..) = run(&["shape", "intersect", p, "1"]);
    assert_eq!(code, Some(2));
    run(&[
        "shape", "add", p, "polyline", "--points", "0,0 10,0", "--open",
    ]);
    let (code, _, err) = run(&["shape", "union", p, "1", "6"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("S6 is open"), "{err}");
    let (code, _, err) = run(&["shape", "intersect", p, "3", "4"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("no part in common"), "{err}");
    let (code, _, err) = run(&["shape", "subtract", p, "3", "1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("nothing of S3 is left"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn drawn_shapes_are_arrayed_from_the_command_line() {
    // docs/specs/drawing-editing.md §6: S2 a circle at 75,80.
    let dir = temp_dir("array");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "shape",
        "array",
        p,
        "2",
        "--columns",
        "3",
        "--rows",
        "2",
        "--dx",
        "20",
        "--dy",
        "-1in",
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("\"ids\":[4,5,6,7,8]"));
    let out = chipload(&[
        "shape",
        "array-polar",
        p,
        "2",
        "--count",
        "6",
        "--center",
        "100,80",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Added shapes S9, S10, S11, S12, S13."));
    // Copies on top of each other, and a polar array of one, are refused.
    let out = chipload(&["shape", "array", p, "2", "--columns", "3"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("would lie on each other"));
    let out = chipload(&[
        "shape",
        "array-polar",
        p,
        "2",
        "--count",
        "1",
        "--center",
        "0,0",
    ]);
    assert_eq!(out.status.code(), Some(1));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn drawn_shapes_are_aligned_and_distributed_from_the_command_line() {
    // docs/specs/drawing-editing.md §7: S2 a circle at 75,80 r 12, S3 a triangle from
    // 110,65 to 140,95.
    let dir = temp_dir("align");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v5/drawn_part.chipload"), &project).unwrap();
    let p = path(&project);
    // The first named stays put (docs/specs/align-first.md): S3 first, the circle moves
    // down to the triangle's bottom.
    let out = chipload(&["shape", "align", p, "3", "2", "--to", "bottom"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let center = |p: &str| text(&chipload(&["get", p, "drawing.shapes.1.center"]).stdout);
    assert!(center(p).contains("77"), "{}", center(p));
    // S2 first: the circle stays, the triangle moves.
    let out = chipload(&["shape", "align", p, "2", "3", "--to", "top"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(center(p).contains("77"), "{}", center(p));
    let points = text(&chipload(&["get", p, "drawing.shapes.2.points"]).stdout);
    assert!(points.contains("89"), "the triangle's top to 89: {points}");
    // One shape aligns only to the stock; distributing needs three.
    let out = chipload(&["shape", "align", p, "2", "--to", "left"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("two shapes or more"));
    let out = chipload(&["shape", "align", p, "2", "--to", "left", "--stock"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["shape", "distribute", p, "1", "2", "3", "--horizontal"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Within this, two saved numbers count as the same: the last bits of the maths differ
/// between platforms (macOS and Windows in the release build of 2026-10-29).
const SAME_NUMBER: f64 = 1e-6;

/// `a` and `b` alike, numbers within `SAME_NUMBER`; panics naming the first difference.
fn assert_near(a: &serde_json::Value, b: &serde_json::Value, at: &str) {
    use serde_json::Value;
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() <= SAME_NUMBER, "{at}: {x} != {y}");
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{at}: lengths");
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                assert_near(x, y, &format!("{at}.{i}"));
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            assert_eq!(
                x.keys().collect::<Vec<_>>(),
                y.keys().collect::<Vec<_>>(),
                "{at}: keys"
            );
            for (k, x) in x {
                assert_near(x, &y[k], &format!("{at}.{k}"));
            }
        }
        _ => assert_eq!(a, b, "{at}"),
    }
}

#[test]
fn the_golden_edited_part_is_drawn_with_the_editing_commands_alone() {
    // docs/specs/drawing-editing.md §9: tests/corpus/jobs/v30/drawn_edited.chipload (golden
    // v30_drawn_edited) drawn again from v30/polygon.chipload with these commands; the
    // drawing must come out the same.
    let dir = temp_dir("drawn-edited");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let steps: [&[&str]; 9] = [
        &["shape", "delete", p, "1"],
        &["shape", "delete", p, "2"],
        &["shape", "delete", p, "3"],
        &[
            "shape",
            "add",
            p,
            "polygon",
            "--center",
            "150,110",
            "--radius",
            "50",
            "--sides",
            "5",
            "--angle-deg",
            "90",
        ],
        &[
            "shape",
            "offset",
            p,
            "4",
            "--distance",
            "8",
            "--corners",
            "sharp",
        ],
        &["shape", "fillet", p, "5", "--radius", "6"],
        &[
            "shape",
            "add",
            p,
            "circle",
            "--center",
            "121.52,149.2",
            "--radius",
            "7",
        ],
        &[
            "shape",
            "array-polar",
            p,
            "6",
            "--count",
            "5",
            "--center",
            "150,110",
        ],
        &["shape", "subtract", p, "5", "6", "7", "8", "9", "10"],
    ];
    for (i, step) in steps.iter().enumerate() {
        let out = chipload(step);
        // Deleting the shapes the operations use flags them (exit code 1).
        let expected = if i < 3 { Some(1) } else { Some(0) };
        assert_eq!(
            out.status.code(),
            expected,
            "{step:?}: {}",
            text(&out.stderr)
        );
    }
    let drawing = |path: &Path| {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["drawing"].clone()
    };
    assert_near(
        &drawing(&project),
        &drawing(&corpus("jobs/v30/drawn_edited.chipload")),
        "drawing",
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn op_add_makes_the_golden_project_and_says_what_it_added() {
    // docs/specs/styles.md §2: tests/corpus/jobs/v35/op_add.chipload (golden v35_op_add)
    // made again with these commands; the operations must come out the same.
    let dir = temp_dir("op-add");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let dxf = corpus("dxf/simple_part.dxf");
    let out = chipload(&["import", path(&dxf), "-o", p]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["op", "add", p, "pocket", "--shapes", "2", "--depth", "3"]);
    assert!(
        text(&out.stdout).contains("Added operation 1: \"Pocket 1\", 3 mm deep, tool 1."),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["op", "add", p, "profile", "--dxf", "1", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["operations"], serde_json::json!([1, 2]), "{json}");
    let notes = json["notes"].to_string();
    assert!(
        notes.contains("\\\"Profile 1 (holes)\\\", inside, through"),
        "{notes}"
    );
    assert!(notes.contains("4 tabs per contour"), "{notes}");
    assert!(notes.contains("added to the drawing later"), "{notes}");
    let operations = |path: &Path| {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["operations"].clone()
    };
    assert_eq!(
        operations(&project),
        operations(&corpus("jobs/v35/op_add.chipload"))
    );
    // Nothing to cut, an unknown tool, --depth with --through: refused.
    for args in [
        &["op", "add", p, "pocket"][..],
        &["op", "add", p, "pocket", "--layer", "HOLES", "--tool", "9"],
        &[
            "op",
            "add",
            p,
            "pocket",
            "--layer",
            "HOLES",
            "--depth",
            "2",
            "--through",
        ],
    ] {
        let out = chipload(args);
        assert!(!out.status.success(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn styles_are_saved_used_and_make_the_golden_project() {
    // docs/specs/styles.md §3: tests/corpus/jobs/v35/style_use.chipload (golden
    // v35_style_use) and the styles of tests/corpus/styles/v1, made again with commands.
    let dir = temp_dir("styles");
    let settings = dir.join("settings");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_chipload"))
            .env("CHIPLOAD_CONFIG_DIR", &settings)
            .args(args)
            .output()
            .unwrap()
    };
    let ok = |args: &[&str]| {
        let out = run(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    let dxf = corpus("dxf/simple_part.dxf");
    let (a, b) = (dir.join("a.chipload"), dir.join("b.chipload"));
    let (a, b) = (path(&a), path(&b));
    ok(&[
        "tool",
        "add",
        "6 mm 2F",
        "--type",
        "endmill",
        "--diameter",
        "6",
        "--flutes",
        "2",
        "--rpm",
        "18000",
        "--center-cutting",
        "yes",
    ]);
    ok(&["import", path(&dxf), "-o", a]);
    ok(&["tool", "use", "6 mm 2F", a]);
    ok(&[
        "op", "add", a, "pocket", "--shapes", "2", "--depth", "3", "--tool", "2",
    ]);
    ok(&[
        "op",
        "add",
        a,
        "profile",
        "--layer",
        "CUT_OUTSIDE",
        "--tool",
        "2",
    ]);
    let saved = ok(&["style", "save", a, "--op", "1", "--name", "Pocket 3 mm"]);
    assert!(
        saved.contains("pocket, 3 mm deep, tool \"6 mm 2F\""),
        "{saved}"
    );
    ok(&["style", "save", a, "--op", "2", "--name", "Cut out"]);
    // A name in use: refused unless replaced.
    assert!(
        !run(&["style", "save", a, "--op", "2", "--name", "cut OUT"])
            .status
            .success()
    );
    ok(&["import", path(&dxf), "-o", b]);
    let used = ok(&["style", "use", b, "Pocket 3 mm", "--shapes", "2"]);
    assert!(
        used.contains("Copied tool 2 in from your library."),
        "{used}"
    );
    let used = ok(&["style", "use", b, "Cut out", "--dxf", "1"]);
    assert!(used.contains("\"Cut out (holes)\", inside"), "{used}");
    let json = |file: &Path| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    };
    let mut golden = json(&corpus("jobs/v35/style_use.chipload"));
    let made = json(Path::new(b));
    // Since 2026-11-20 a new pocket helixes whatever the tool (docs/specs/styles.md §2.4):
    // the frozen project, made before, plunges with its centre-cutting tool. The rest is
    // the same.
    assert_eq!(made["operations"][0]["entry"]["type"], "helix");
    golden["operations"][0]["entry"] = made["operations"][0]["entry"].clone();
    assert_eq!(made["operations"], golden["operations"]);
    // And a new project's own tool is marked centre-cutting since then.
    assert_eq!(made["tools"][0]["center_cutting"], true);
    golden["tools"][0]["center_cutting"] = serde_json::json!(true);
    assert_eq!(made["tools"], golden["tools"]);
    let styles = json(&settings.join("styles.json"));
    // The frozen styles were saved from a pocket that plunged (before 2026-11-20).
    let mut frozen = json(&corpus("styles/v1/styles.json"));
    for (k, style) in styles["styles"].as_array().unwrap().iter().enumerate() {
        if style["name"] == "Pocket 3 mm" {
            assert_eq!(style["operation"]["entry"]["type"], "helix");
            frozen["styles"][k]["operation"]["entry"] = style["operation"]["entry"].clone();
        }
    }
    assert_eq!(styles["styles"], frozen["styles"]);
    // List, rename, export, remove, import back.
    assert!(ok(&["style", "list"]).contains("Cut out: profile, side by the selection"));
    ok(&["style", "rename", "Cut out", "Through"]);
    let export = dir.join("styles-export.json");
    ok(&["style", "export", path(&export), "--name", "Through"]);
    ok(&["style", "remove", "through"]);
    assert!(ok(&["style", "import", path(&export)]).contains("Added: Through"));
    // Its tool gone from the library: a new project can't use it until another is chosen.
    ok(&["tool", "remove", "6 mm 2F"]);
    let c = dir.join("c.chipload");
    ok(&["import", path(&dxf), "-o", path(&c)]);
    let out = run(&["style", "use", path(&c), "Through", "--dxf", "1"]);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("isn't in your library"),
        "{}",
        text(&out.stderr)
    );
    ok(&[
        "tool",
        "add",
        "6 mm 3F",
        "--type",
        "endmill",
        "--diameter",
        "6",
        "--flutes",
        "3",
        "--rpm",
        "18000",
    ]);
    ok(&["style", "set", "Through", "--tool", "6 mm 3F"]);
    ok(&["style", "use", path(&c), "Through", "--dxf", "1"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_style_shows_its_values_and_sets_them_by_path() {
    // docs/specs/styles.md §9, step 3b: `style show` lists the paths `style set` takes.
    let dir = temp_dir("style-set");
    let settings = dir.join("settings");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_chipload"))
            .env("CHIPLOAD_CONFIG_DIR", &settings)
            .args(args)
            .output()
            .unwrap()
    };
    let ok = |args: &[&str]| {
        let out = run(args);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        text(&out.stdout)
    };
    let dxf = corpus("dxf/simple_part.dxf");
    let a = dir.join("a.chipload");
    let a = path(&a);
    ok(&[
        "tool",
        "add",
        "6 mm 2F",
        "--type",
        "endmill",
        "--diameter",
        "6",
        "--rpm",
        "18000",
    ]);
    ok(&["import", path(&dxf), "-o", a]);
    ok(&["tool", "use", "6 mm 2F", a]);
    ok(&[
        "op",
        "add",
        a,
        "profile",
        "--layer",
        "CUT_OUTSIDE",
        "--tool",
        "2",
    ]);
    ok(&["style", "save", a, "--op", "1", "--name", "Cut out"]);
    let shown = ok(&["style", "show", "Cut out"]);
    assert!(shown.contains("  tabs.count = 4"), "{shown}");
    assert!(shown.contains("  step_down = "), "{shown}");
    assert!(
        !shown.contains("  select"),
        "the shapes aren't the style's: {shown}"
    );
    // Values by path; a profile put on the line keeps it.
    let set = ok(&["style", "set", "Cut out", "tabs.count=6", "side=on"]);
    assert!(set.contains("Set tabs.count = 6"), "{set}");
    let shown = ok(&["style", "show", "Cut out"]);
    assert!(shown.contains("on the line"), "{shown}");
    assert!(shown.contains("  tabs.count = 6"), "{shown}");
    // A value that breaks a rule is written and named, as `chipload set` does.
    let set = ok(&["style", "set", "Cut out", "step_down=0"]);
    assert!(set.contains("problem: step_down:"), "{set}");
    // What comes from where it is used, a wrong path or value: refused, nothing written.
    for args in [
        &["style", "set", "Cut out", "select.layers=[]"][..],
        &["style", "set", "Cut out", "tool=1"],
        &["style", "set", "Cut out", "nothing.here=1"],
        &["style", "set", "Cut out", "side=sideways"],
        &["style", "set", "Cut out"],
    ] {
        assert!(!run(args).status.success(), "{args:?}");
    }
    assert!(ok(&["style", "show", "Cut out"]).contains("  tabs.count = 6"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn tabs_along_an_axis_cut_as_the_same_tabs_placed_by_hand() {
    // docs/specs/tabs-along-grain.md §5: the golden v35_tabs_along made again, and its
    // tabs placed by hand at the points it chose give the same G-code.
    let dir = temp_dir("tabs-along");
    let a = dir.join("a.chipload");
    let p = path(&a);
    let dxf = corpus("dxf/simple_part.dxf");
    assert!(chipload(&["import", path(&dxf), "-o", p]).status.success());
    assert!(
        chipload(&["op", "add", p, "profile", "--layer", "CUT_OUTSIDE"])
            .status
            .success()
    );
    let out = chipload(&["op", "tabs", p, "--op", "1", "--along", "x", "--json"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let read = |file: &Path| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    };
    assert_eq!(
        read(&a)["operations"],
        read(&corpus("jobs/v35/tabs_along.chipload"))["operations"]
    );
    // The same points by hand, without --along.
    let points: Vec<serde_json::Value> = json["tabs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["at"].clone())
        .collect();
    assert_eq!(points.len(), 4);
    let mut by_hand = read(&a);
    let tabs = &mut by_hand["operations"][0]["tabs"];
    tabs.as_object_mut().unwrap().remove("along");
    tabs["at"] = serde_json::Value::Array(points);
    let b = dir.join("b.chipload");
    std::fs::write(&b, by_hand.to_string()).unwrap();
    let gcode = |project: &Path, name: &str| {
        let nc = dir.join(name);
        let out = chipload(&["run", path(project), "-o", path(&nc), "--no-sheet"]);
        assert!(out.status.success(), "{}", text(&out.stderr));
        std::fs::read_to_string(&nc).unwrap()
    };
    assert_eq!(gcode(&a, "a.nc"), gcode(&b, "b.nc"));
    // --around takes it out again; a pocket has no tabs.
    assert!(
        chipload(&["op", "tabs", p, "--op", "1", "--around"])
            .status
            .success()
    );
    assert!(read(&a)["operations"][0]["tabs"].get("along").is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_golden_sign_is_framed_with_frame_add() {
    // docs/specs/shape-library.md §9: tests/corpus/jobs/v35/sign_frame.chipload (golden
    // v35_sign_frame) drawn again with these commands; the drawing must come out the same.
    let dir = temp_dir("sign-frame");
    let project = dir.join("sign.chipload");
    let p = path(&project);
    let stock = r#"setups.0.stock={"fit":10.0,"material":null,"max_overcut":0.5,"origin":"drawing","thickness":12.0,"x":300.0,"y":160.0,"z_zero":"top"}"#;
    let steps: [&[&str]; 4] = [
        &["new", "-o", p],
        &["set", p, stock],
        &[
            "text", "add", p, "SIGN", "--height", "30", "--at", "150,80", "--anchor", "center",
        ],
        &[
            "frame",
            "add",
            p,
            "--kind",
            "rounded",
            "--around-text",
            "1",
            "--borders",
            "1",
            "--corner",
            "8",
            "--margin",
            "12",
            "--gap",
            "6",
        ],
    ];
    for step in steps {
        let out = chipload(step);
        // An empty project has problems (no operations): written all the same.
        assert!(project.exists(), "{step:?}: {}", text(&out.stderr));
        assert!(
            !text(&out.stderr).contains("error"),
            "{step:?}: {}",
            text(&out.stderr)
        );
    }
    let drawing = |path: &Path| {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut drawing = json["drawing"].clone();
        // The frame follows its text now (docs/specs/sign-maker.md §4): its record is the
        // only difference.
        drawing.as_object_mut().unwrap().remove("frames");
        drawing
    };
    assert_near(
        &drawing(&project),
        &drawing(&corpus("jobs/v35/sign_frame.chipload")),
        "drawing",
    );

    // To a size, centred where asked, with its numbers in --json.
    let out = chipload(&[
        "frame",
        "add",
        p,
        "--kind",
        "oval",
        "--width",
        "200",
        "--height",
        "100",
        "--at",
        "150,80",
        "--borders",
        "2",
        "--json",
    ]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["ids"], serde_json::json!([7, 8, 9]), "{json}");
    assert_eq!(json["borders"], serde_json::json!([8, 9]));
    assert_eq!(json["width"], 200.0);
    // Both round shapes and a size: refused; a corner too large: refused with the largest.
    let out = chipload(&[
        "frame", "add", p, "--kind", "rounded", "--around", "1", "--width", "100",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("give either --around"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&[
        "frame", "add", p, "--kind", "notched", "--width", "100", "--height", "60", "--corner",
        "40",
    ]);
    assert!(
        text(&out.stderr).contains("at most 30 mm"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&["frame", "kinds", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["kinds"].as_array().unwrap().len(), 13);
    assert_eq!(json["corners"].as_array().unwrap().len(), 5);
    // docs/specs/sign-maker.md §5: corners, double borders with a groove width, borders
    // with corners of their own.
    let out = chipload(&[
        "frame",
        "add",
        p,
        "--corners",
        "step",
        "--width",
        "240",
        "--height",
        "120",
        "--corner",
        "12",
        "--borders",
        "1",
        "--double",
        "--border-width",
        "2",
        "--border-corners",
        "round",
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["borders"].as_array().unwrap().len(), 2, "{json}");
    let outline = json["outline"].as_u64().unwrap().to_string();
    let out = chipload(&["frame", "list", p, "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let frame = json["frames"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["outline"].as_u64().unwrap().to_string() == outline)
        .unwrap()
        .clone();
    assert_eq!(frame["kind"], "stepped");
    assert_eq!(frame["border_corners"], "round");
    assert_eq!(frame["double"], true);
    let out = chipload(&["frame", "set", p, &outline, "--kind", "banner"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["frame", "set", p, &outline, "--corners", "round"]);
    assert!(
        text(&out.stderr).contains("--corners is for the rectangular frames"),
        "{}",
        text(&out.stderr)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_frame_follows_its_text_and_is_set_and_let_go_of_from_the_command_line() {
    // docs/specs/sign-maker.md §4, §7.
    let dir = temp_dir("live-frame");
    let project = dir.join("sign.chipload");
    let p = path(&project);
    for step in [
        &["new", "-o", p][..],
        &[
            "text", "add", p, "OPEN", "--height", "30", "--at", "150,80", "--anchor", "center",
        ],
        &[
            "frame",
            "add",
            p,
            "--kind",
            "rounded",
            "--around-text",
            "1",
            "--borders",
            "1",
        ],
    ] {
        let out = chipload(step);
        assert!(out.status.success(), "{step:?}: {}", text(&out.stderr));
    }
    let frames = |p: &str| {
        let out = chipload(&["frame", "list", p, "--json"]);
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        json["frames"].clone()
    };
    let width = frames(p)[0]["width"].as_f64().unwrap();
    assert_eq!(frames(p)[0]["around"]["texts"], serde_json::json!([1]));
    let out = chipload(&["text", "set", p, "1", "--text", "OPEN ALL DAY"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let wider = frames(p)[0]["width"].as_f64().unwrap();
    assert!(wider > width + 50.0, "{width} → {wider}");
    // Set: two borders, another kind; the new border's id in --json.
    let outline = frames(p)[0]["outline"].as_u64().unwrap().to_string();
    let out = chipload(&[
        "frame",
        "set",
        p,
        &outline,
        "--borders",
        "2",
        "--kind",
        "chamfered",
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["ids"].as_array().unwrap().len(), 1, "{json}");
    assert_eq!(frames(p)[0]["kind"], "chamfered");
    assert_eq!(frames(p)[0]["borders"].as_array().unwrap().len(), 2);
    // Moved alone: let go of, with a note.
    let out = chipload(&["shape", "move", p, &outline, "--dx", "5", "--dy", "0"]);
    assert!(
        text(&out.stdout).contains("changed by hand"),
        "{}",
        text(&out.stdout)
    );
    assert_eq!(frames(p), serde_json::json!([]));
    let out = chipload(&["frame", "detach", p, &outline]);
    assert_eq!(out.status.code(), Some(1));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_sign_is_made_in_one_step_from_the_command_line() {
    // docs/specs/sign-maker.md §3, §7.
    let dir = temp_dir("sign-add");
    let project = dir.join("sign.chipload");
    let p = path(&project);
    let tools = r#"tools=[{"id":1,"type":"endmill","diameter":6.0,"rpm":18000.0},{"id":2,"type":"vbit","diameter":12.7,"angle":1.0471975511965976,"tip_diameter":0.2,"rpm":18000.0}]"#;
    for step in [&["new", "-o", p][..], &["set", p, tools]] {
        let out = chipload(step);
        assert!(out.status.success(), "{step:?}: {}", text(&out.stderr));
    }
    let out = chipload(&[
        "sign",
        "add",
        p,
        "WELCOME",
        "--frame",
        "rectangle",
        "--corners",
        "notch",
        "--double",
        "--edge",
        "chamfer:3",
        "--vbit",
        "2",
        "--end-mill",
        "1",
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        json["operations"],
        serde_json::json!([1, 2, 3, 4]),
        "{json}"
    );
    assert_eq!(json["borders"].as_array().unwrap().len(), 2);
    let out = chipload(&["run", p, "-o", path(&dir.join("out.nc")), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    // A raised sign without a border, and an edge that isn't a chamfer: refused.
    let out = chipload(&[
        "sign",
        "add",
        p,
        "NO",
        "--style",
        "raised",
        "--borders",
        "0",
        "--vbit",
        "2",
        "--end-mill",
        "1",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("needs a border"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&[
        "sign",
        "add",
        p,
        "NO",
        "--edge",
        "round:3",
        "--vbit",
        "2",
        "--end-mill",
        "1",
    ]);
    assert!(
        text(&out.stderr).contains("round-over bit"),
        "{}",
        text(&out.stderr)
    );
    // Round a traced picture: a frame with --around-image, and a sign round it (no words).
    let traced = dir.join("traced.chipload");
    std::fs::copy(corpus("jobs/v19/image_vcarve.chipload"), &traced).unwrap();
    let t = path(&traced);
    let out = chipload(&["set", t, "operations=[]", tools]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["frame", "add", t, "--kind", "oval", "--around-image", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let out = chipload(&["frame", "list", t, "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        json["frames"][0]["around"]["images"],
        serde_json::json!([1])
    );
    let out = chipload(&["frame", "add", t, "--kind", "oval", "--around-image", "9"]);
    assert!(
        text(&out.stderr).contains("no picture 9"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&[
        "sign",
        "add",
        t,
        "--around-image",
        "1",
        "--frame",
        "shield",
        "--vbit",
        "2",
        "--end-mill",
        "1",
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["text"], serde_json::Value::Null);
    let out = chipload(&[
        "sign",
        "add",
        t,
        "WORDS",
        "--around-image",
        "1",
        "--vbit",
        "2",
        "--end-mill",
        "1",
    ]);
    assert!(
        text(&out.stderr).contains("not both"),
        "{}",
        text(&out.stderr)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn svgs_are_imported_inspected_and_added_from_the_command_line() {
    // docs/specs/svg-import.md §10.
    let dir = temp_dir("svg");
    let svg = corpus("svg/badge_layers.svg");
    let out = chipload(&["inspect", path(&svg)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let shown = text(&out.stdout);
    assert!(shown.contains("Units: mm (from svg)"), "{shown}");
    assert!(shown.contains("1 text left out"), "{shown}");
    let project = dir.join("badge.chipload");
    let p = path(&project);
    let out = chipload(&["import", path(&svg), "-o", p]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    // A file in plain pixels: refused until its pixels per inch are given.
    let pixels = dir.join("pixels.svg");
    std::fs::write(
        &pixels,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
             <rect x="10" y="10" width="96" height="48"/></svg>"#,
    )
    .unwrap();
    let out = chipload(&["dxf", "add", p, path(&pixels)]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("pixels per inch"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&["dxf", "add", p, path(&pixels), "--px-per-inch", "96"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("as SVG 2 \"pixels\""),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["dxf", "list", p, "--json"]);
    assert!(text(&out.stdout).contains("\"format\":\"svg\""));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_drawing_is_exported_as_a_dxf_the_same_everywhere() {
    // docs/specs/dxf-export.md §A4, §A6.
    let dir = temp_dir("export");
    let project = corpus("jobs/v31/svg_badge.chipload");
    let p = path(&project);
    let a = dir.join("a.dxf");
    let out = chipload(&["dxf", "export", p, "-o", path(&a)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("3 entities on 2 layers, in mm."));
    // Another time zone, the same bytes.
    let b = dir.join("b.dxf");
    let bin = env!("CARGO_BIN_EXE_chipload");
    let other = std::process::Command::new(bin)
        .args(["dxf", "export", p, "-o", path(&b)])
        .env("TZ", "Pacific/Chatham")
        .output()
        .unwrap();
    assert!(other.status.success());
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    // It imports as it was drawn, units and all.
    let shown = text(&chipload(&["inspect", path(&a)]).stdout);
    assert!(shown.contains("Units: mm (from dxf)"), "{shown}");
    assert!(shown.contains("layer Pocket"), "{shown}");
    let out = chipload(&["dxf", "export", p, "-o", path(&a), "--layer", "Nope"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("has no layer Nope"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn zero_sets_and_prints_the_work_zero() {
    // docs/specs/work-zero-marker.md §5.
    let dir = temp_dir("zero");
    let project = dir.join("badge.chipload");
    std::fs::copy(corpus("jobs/v31/svg_badge.chipload"), &project).unwrap();
    let p = path(&project);
    let printed = chipload(&["zero", p]);
    assert_eq!(
        text(&printed.stdout),
        "Work zero: drawing origin = drawing X0.000 Y0.000, Z0 = stock top\n"
    );
    let set = chipload(&["zero", p, "--stock", "centre", "--z", "bottom"]);
    assert!(set.status.success(), "{}", text(&set.stderr));
    let job = chipload_job::load_job(&project).unwrap();
    assert_eq!(
        job.work_zero(),
        chipload_job::WorkZero::Stock {
            corner: chipload_job::StockCorner::Center
        }
    );
    assert_eq!(job.stock().z_zero, chipload_job::ZZero::Bottom);
    let json = chipload(&["--json", "zero", p, "--at", "1in,-10"]);
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(
        value["work_zero"],
        serde_json::json!({"at": "point", "x": 25.4, "y": -10.0})
    );
    assert_eq!(value["z_zero"], "bottom");
    let refused = chipload(&["zero", p, "--drawing-origin", "--at", "1,2"]);
    assert!(!refused.status.success());
}

/// `--part`: the program of that part alone is the project's with every other part
/// switched off (docs/specs/part-export.md §2, §5).
#[test]
fn run_part_writes_that_part_as_if_the_others_were_off() {
    let dir = temp_dir("run-part");
    let project = corpus("jobs/v22/two_parts.chipload");
    let only = dir.join("only.nc");
    let out = chipload(&["run", path(&project), "-o", path(&only), "--part", "2"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Only: part B"));
    let off = dir.join("off.nc");
    let out = chipload(&[
        "run",
        path(&project),
        "-o",
        path(&off),
        "--set",
        "parts.0.enabled=false",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(
        std::fs::read_to_string(&only).unwrap(),
        std::fs::read_to_string(&off).unwrap()
    );
    // The sheet names the part.
    let sheet = std::fs::read_to_string(dir.join("only.html")).unwrap();
    assert!(sheet.contains("two_parts.chipload, part part B"), "{sheet}");
    // Both parts: the whole project.
    let (both, whole) = (dir.join("both.nc"), dir.join("whole.nc"));
    for (file, extra) in [
        (&both, vec!["--part", "1", "--part", "2"]),
        (&whole, vec![]),
    ] {
        let mut args = vec!["run", path(&project), "-o", path(file)];
        args.extend(extra);
        assert!(chipload(&args).status.success());
    }
    // One file per tool: three here.
    for suffix in ["-1-T1.nc", "-2-T2.nc", "-3-T1.nc"] {
        let read = |stem: &str| std::fs::read_to_string(dir.join(format!("{stem}{suffix}")));
        assert_eq!(read("both").unwrap(), read("whole").unwrap(), "{suffix}");
    }
    // An unknown part is refused, and nothing is written.
    let out = chipload(&["plan", path(&project), "--part", "7"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains('7'), "{}", text(&out.stderr));
}

#[test]
fn plan_lists_only_the_setup_it_planned() {
    // docs/specs/setups.md §8: another setup's parts and chip loads aren't this program's.
    let project = corpus("jobs/v34/two_setups.chipload");
    let out = chipload(&["plan", path(&project)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Setup 1 (12 mm sides) of 2"), "{stdout}");
    assert!(stdout.contains("Part 1 simple part"), "{stdout}");
    assert!(!stdout.contains("part B"), "{stdout}");
    assert!(!stdout.contains("Operation 4"), "{stdout}");
    let out = chipload(&["plan", path(&project), "--setup", "2"]);
    let stdout = text(&out.stdout);
    assert!(
        stdout.contains("Part 2 part B"),
        "numbered as in the project: {stdout}"
    );
    assert!(
        stdout.contains("Operation 4 (Outline B): 0.050"),
        "{stdout}"
    );
    assert!(!stdout.contains("Operation 1"), "{stdout}");
    let out = chipload(&["plan", path(&project), "--json"]);
    let plan: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let ops: Vec<u64> = plan["chip_load"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["operation"].as_u64().unwrap())
        .collect();
    assert_eq!(ops, [0, 1, 2]);
}

#[test]
fn op_add_chamfer_takes_a_width_and_a_side_and_finds_the_v_bit() {
    // docs/specs/chamfer.md §6: the golden chamfer project's drawing and tools, its
    // operations removed.
    let dir = temp_dir("op-add-chamfer");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let mut json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(corpus("jobs/v36/chamfer.chipload")).unwrap(),
    )
    .unwrap();
    json["operations"] = serde_json::json!([]);
    std::fs::write(&project, json.to_string()).unwrap();
    // The whole drawing: the holes inside, the outline outside, with the V-bit (tool 2).
    let out = chipload(&[
        "op", "add", p, "chamfer", "--shapes", "1,2,3", "--width", "1.5",
    ]);
    let said = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        said.contains("1.5 mm wide, inside, 1.5 mm deep, tool 2"),
        "{said}"
    );
    assert!(
        said.contains("1.5 mm wide, outside, 1.5 mm deep, tool 2"),
        "{said}"
    );
    let out = chipload(&[
        "op", "add", p, "chamfer", "--shapes", "2", "--side", "outside",
    ]);
    assert!(
        text(&out.stdout).contains("1 mm wide, outside, 1 mm deep"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", p, "operations.2.width"]);
    assert_eq!(text(&out.stdout).trim(), "1.0");
    // A depth, --through, or a width on another kind: refused.
    for args in [
        &["op", "add", p, "chamfer", "--shapes", "1", "--depth", "2"][..],
        &["op", "add", p, "chamfer", "--shapes", "1", "--through"],
        &["op", "add", p, "pocket", "--shapes", "2", "--width", "2"],
    ] {
        let out = chipload(args);
        assert!(!out.status.success(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn op_add_flute_takes_ramps_and_finds_the_ball_nose() {
    // docs/specs/fluting.md §8: the golden flute project's drawing and tools, its
    // operations removed.
    let dir = temp_dir("op-add-flute");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(corpus("jobs/v36/flute.chipload")).unwrap())
            .unwrap();
    json["operations"] = serde_json::json!([]);
    std::fs::write(&project, json.to_string()).unwrap();
    // The 6 mm ball nose (tool 1), as deep as its radius, 20 mm straight ramps.
    let out = chipload(&["op", "add", p, "flute", "--shapes", "1,2"]);
    let said = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        said.contains("ramps 20 / 20 mm, straight, 3 mm deep, tool 1"),
        "{said}"
    );
    let out = chipload(&[
        "op",
        "add",
        p,
        "flute",
        "--shapes",
        "3",
        "--tool",
        "2",
        "--depth",
        "2",
        "--ramp-start",
        "0",
        "--ramp-end",
        "30",
        "--ramp-shape",
        "curved",
    ]);
    assert!(
        text(&out.stdout).contains("ramps 0 / 30 mm, curved, 2 mm deep, tool 2"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", p, "operations.1.ramp_end"]);
    assert_eq!(text(&out.stdout).trim(), "30.0");
    let out = chipload(&["run", p, "-o", path(&dir.join("out.nc")), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    // --through, or a ramp on another kind: refused.
    for args in [
        &["op", "add", p, "flute", "--shapes", "1", "--through"][..],
        &["op", "add", p, "pocket", "--shapes", "1", "--ramp", "2"],
    ] {
        let out = chipload(args);
        assert!(!out.status.success(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn op_add_pattern_takes_its_settings_and_finds_the_v_bit() {
    // docs/specs/fill-pattern.md §8: the golden pattern project's drawing and tools, its
    // operations removed.
    let dir = temp_dir("op-add-pattern");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let mut json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(corpus("jobs/v36/pattern.chipload")).unwrap(),
    )
    .unwrap();
    json["operations"] = serde_json::json!([]);
    std::fs::write(&project, json.to_string()).unwrap();
    // The V-bit (tool 2, a 0.2 mm flat), 0.5 mm deep: a groove 1.2 mm wide, so 2.4 mm
    // apart, lines at 45°.
    let out = chipload(&["op", "add", p, "pattern", "--shapes", "1,2,3"]);
    let said = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        said.contains("lines 2.4 mm apart at 45°, inside, 0.5 mm deep, tool 2"),
        "{said}"
    );
    let out = chipload(&[
        "op",
        "add",
        p,
        "pattern",
        "--shapes",
        "4",
        "--pattern",
        "cross",
        "--spacing",
        "3",
        "--angle",
        "-30",
        "--between",
        "60",
        "--on-line",
        "--ramp",
        "1",
    ]);
    assert!(
        text(&out.stdout).contains("cross-hatch 3 mm apart at -30°, 60° between, on the line"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", p, "operations.1.ramp"]);
    assert_eq!(text(&out.stdout).trim(), "1.0");
    let out = chipload(&["run", p, "-o", path(&dir.join("out.nc")), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    for args in [
        &["op", "add", p, "pattern", "--shapes", "1", "--through"][..],
        &["op", "add", p, "pocket", "--shapes", "1", "--spacing", "2"],
        &[
            "op",
            "add",
            p,
            "pattern",
            "--shapes",
            "1",
            "--ramp-start",
            "2",
        ],
    ] {
        let out = chipload(args);
        assert!(!out.status.success(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn op_add_prism_finds_the_v_bit_and_takes_a_max_depth() {
    // docs/specs/prism.md §5: the golden prism project's drawing and tools, its operations
    // removed.
    let dir = temp_dir("op-add-prism");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(corpus("jobs/v36/prism.chipload")).unwrap())
            .unwrap();
    json["operations"] = serde_json::json!([]);
    std::fs::write(&project, json.to_string()).unwrap();
    let out = chipload(&["op", "add", p, "prism", "--shapes", "1"]);
    let said = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(said.contains("as deep as the shapes need"), "{said}");
    assert!(said.contains("tool 2"), "{said}");
    let out = chipload(&[
        "op",
        "add",
        p,
        "prism",
        "--shapes",
        "5",
        "--tool",
        "3",
        "--max-depth",
        "3",
    ]);
    assert!(
        text(&out.stdout).contains("edges at most 3 mm deep"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", p, "operations.1.max_depth"]);
    assert_eq!(text(&out.stdout).trim(), "3.0");
    let out = chipload(&["run", p, "-o", path(&dir.join("out.nc")), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    for args in [
        &["op", "add", p, "prism", "--shapes", "1", "--depth", "2"][..],
        &["op", "add", p, "prism", "--shapes", "1", "--through"],
        &[
            "op",
            "add",
            p,
            "pocket",
            "--shapes",
            "1",
            "--max-depth",
            "2",
        ],
    ] {
        let out = chipload(args);
        assert!(!out.status.success(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn op_add_pattern_takes_stroke_patterns_fluted() {
    // docs/specs/fill-pattern.md §14: a stroke pattern gets ramps of a third of a stroke
    // unless --ramp says otherwise.
    let dir = temp_dir("op-add-strokes");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let mut json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(corpus("jobs/v36/pattern.chipload")).unwrap(),
    )
    .unwrap();
    json["operations"] = serde_json::json!([]);
    std::fs::write(&project, json.to_string()).unwrap();
    let out = chipload(&[
        "op",
        "add",
        p,
        "pattern",
        "--shapes",
        "5",
        "--pattern",
        "dashes",
        "--length",
        "6",
        "--gap",
        "3",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("dashes 6 mm long, 3 mm gaps"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", p, "operations.0.ramp"]);
    let ramp: f64 = text(&out.stdout).trim().parse().unwrap();
    assert!(ramp > 0.0, "fluted by default: {ramp}");
    let out = chipload(&[
        "op",
        "add",
        p,
        "pattern",
        "--shapes",
        "4",
        "--pattern",
        "sunburst",
        "--clip",
        "--ramp",
        "0",
    ]);
    let said = text(&out.stdout);
    assert!(
        said.contains("sunburst") && said.contains("clipped"),
        "{said}"
    );
    let out = chipload(&["get", p, "operations.1.ramp"]);
    assert_eq!(text(&out.stdout).trim(), "0.0");
    for kind in ["herringbone", "scales"] {
        let out = chipload(&[
            "op",
            "add",
            p,
            "pattern",
            "--shapes",
            "5",
            "--pattern",
            kind,
        ]);
        assert!(out.status.success(), "{kind}: {}", text(&out.stderr));
    }
    let out = chipload(&["run", p, "-o", path(&dir.join("out.nc")), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn op_add_moulding_takes_a_profile_side_and_ends() {
    // docs/specs/moulding.md §9: the golden moulding project's drawing and tools.
    let dir = temp_dir("op-add-moulding");
    let project = dir.join("part.chipload");
    let p = path(&project);
    let mut json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(corpus("jobs/v36/moulding.chipload")).unwrap(),
    )
    .unwrap();
    json["operations"] = serde_json::json!([]);
    std::fs::write(&project, json.to_string()).unwrap();
    // The rectangle: outside, a 6 mm cove by default, the ball nose (tool 1).
    let out = chipload(&["op", "add", p, "moulding", "--shapes", "1"]);
    let said = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        said.contains("cove R 6, outside") && said.contains("tool 1"),
        "{said}"
    );
    let out = chipload(&[
        "op",
        "add",
        p,
        "moulding",
        "--shapes",
        "2",
        "--profile",
        "ogee",
        "--width",
        "10",
        "--depth",
        "5",
        "--side",
        "right",
        "--ends",
        "taper",
        "--taper",
        "20",
        "--ramp-shape",
        "curved",
    ]);
    let said = text(&out.stdout);
    assert!(
        said.contains("ogee 10 × 5 mm, right, ends tapered over 20 mm"),
        "{said}"
    );
    let out = chipload(&[
        "op",
        "add",
        p,
        "moulding",
        "--shapes",
        "4",
        "--profile-shape",
        "5",
        "--ends",
        "round",
    ]);
    assert!(
        text(&out.stdout).contains("drawn profile S5") && text(&out.stdout).contains("round ends"),
        "{}",
        text(&out.stdout)
    );
    let out = chipload(&["get", p, "operations.1.ends.length"]);
    assert_eq!(text(&out.stdout).trim(), "20.0");
    let out = chipload(&["run", p, "-o", path(&dir.join("out.nc")), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    for args in [
        &["op", "add", p, "moulding", "--shapes", "1", "--through"][..],
        &["op", "add", p, "moulding", "--shapes", "1", "--width", "3"],
        &[
            "op",
            "add",
            p,
            "moulding",
            "--shapes",
            "1",
            "--profile",
            "shape",
        ],
        &[
            "op",
            "add",
            p,
            "pocket",
            "--shapes",
            "1",
            "--profile",
            "cove",
        ],
        &["op", "add", p, "chamfer", "--shapes", "1", "--side", "left"],
    ] {
        let out = chipload(args);
        assert!(!out.status.success(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_instance_moves_to_another_board_and_old_paths_are_refused() {
    // docs/specs/parts-and-setups.md §5, §10, decision 7
    let dir = temp_dir("instance-move");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v7/ramp_entry.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let job = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap()
    };
    let (code, _, err) = run(&["setup", "add", p, "--name", "Second"]);
    assert_eq!(code, Some(0), "{err}");
    // The new setup is empty: no part is made for it.
    assert_eq!(job()["parts"].as_array().unwrap().len(), 1);
    assert_eq!(job()["setups"][1]["instances"], serde_json::json!([]));
    // Part 1, instance 1 onto setup 2: kept as number 1.
    let (code, out, err) = run(&[
        "part", "instance", "move", p, "--part", "1", "1", "--setup", "2",
    ]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains("Instance 1 is cut on setup 2 \"Second\""),
        "{out}"
    );
    assert_eq!(job()["setups"][0]["instances"], serde_json::json!([]));
    assert_eq!(job()["setups"][1]["instances"][0]["part"], 1);
    assert_eq!(job()["setups"][1]["instances"][0]["id"], 1);
    // A new instance goes on the part's board, or on the one named.
    let (code, _, err) = run(&[
        "part", "instance", "add", p, "--part", "1", "--setup", "1", "--at", "300,0",
    ]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(job()["setups"][0]["instances"][0]["id"], 2);
    let (_, out, _) = run(&["part", "instance", "list", p, "--part", "1"]);
    assert!(
        out.contains("2 in all") && out.contains("  1 at 0.000, 0.000 mm, setup 2"),
        "{out}"
    );
    assert!(out.contains("  2 at 300.000, 0.000 mm, setup 1"), "{out}");
    let (code, _, err) = run(&[
        "part", "instance", "move", p, "--part", "1", "1", "--setup", "9",
    ]);
    assert_eq!(code, Some(1));
    assert!(err.contains("no setup 9"), "{err}");
    // The old paths name the new ones.
    let (code, _, err) = run(&["get", p, "parts.0.at"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("Use setups.1.instances.0.at"), "{err}");
    let (code, _, err) = run(&["set", p, "parts.0.instances.0.angle=1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("Use setups.0.instances.0.angle"), "{err}");
    let (code, out, err) = run(&["get", p, "setups.0.instances.0.at"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("300"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_parts_stock_is_recorded_and_moved_when_asked_from_the_command_line() {
    // docs/specs/parts-and-setups.md §4, §10
    let dir = temp_dir("part-stock");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v22/two_parts.chipload"), &project).unwrap();
    let p = path(&project);
    let run = |args: &[&str]| {
        let out = chipload(args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let job = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&project).unwrap()).unwrap()
    };
    // Part B's outline cut through the board, whatever its thickness.
    let (code, _, err) = run(&["set", p, "operations.3.through=0"]);
    assert_eq!(code, Some(0), "{err}");
    // Recorded: nothing moves; a note says the board differs.
    let (code, out, err) = run(&["part", "set", p, "2", "--thickness", "6mm"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains("note: part 2 is on a board of another stock"),
        "{out}"
    );
    assert_eq!(job()["setups"].as_array().unwrap().len(), 1);
    assert_eq!(job()["parts"][1]["stock"]["thickness"], 6.0);
    // --move: a board made for it.
    let (code, out, err) = run(&["part", "set", p, "2", "--move"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("Made Setup 2 (6 mm) for part B"), "{out}");
    assert_eq!(job()["operations"][3]["end_depth"], 6.0);
    assert_eq!(job()["setups"][1]["stock"]["thickness"], 6.0);
    let (_, out, _) = run(&["part", "list", p]);
    assert!(out.contains("part B (active), from 6 mm"), "{out}");
    // Two programs.
    let (code, _, err) = run(&["run", p, "-o", path(&dir.join("x.nc")), "--no-sheet"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(dir.join("x-S2.nc").exists());
    // Any board again: nothing moves, nothing is removed; --move has nowhere to go.
    let (code, _, err) = run(&["part", "set", p, "2", "--stock", "none"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(job()["setups"].as_array().unwrap().len(), 2);
    assert!(job()["parts"][1].get("stock").is_none());
    let (code, _, err) = run(&["part", "set", p, "2", "--move"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("no setup of its stock"), "{err}");
    // A material the library hasn't is refused.
    let (code, _, err) = run(&["part", "set", p, "2", "--material", "Unobtainium"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("no material \"Unobtainium\""), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_spline_is_added_and_changed_from_the_command_line() {
    // docs/specs/splines.md §6.
    let dir = temp_dir("spline");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&["shape", "add", p, "spline", "--points", "0,0 20,15 45,5"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let id = text(&out.stdout)
        .split_whitespace()
        .find_map(|w| {
            w.trim_end_matches('.')
                .strip_prefix('S')?
                .parse::<u64>()
                .ok()
        })
        .unwrap();
    let shape = |key: &str| {
        let out = chipload(&["get", p, &format!("drawing.shapes.{}.{key}", id - 1)]);
        text(&out.stdout).split_whitespace().collect::<String>()
    };
    assert_eq!(shape("kind"), "\"spline\"");
    assert_eq!(shape("closed"), "false");
    let id = id.to_string();
    let out = chipload(&[
        "shape",
        "set",
        p,
        &id,
        "--points",
        "0,0 20,15 45,5 60,0",
        "--closed",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(shape("closed"), "true");
    assert!(
        shape("points").starts_with("[[0.0,0.0],[20.0,15.0]"),
        "{}",
        shape("points")
    );
    // A spline has no bulges or radius; two points can't close it.
    for bad in [
        &["shape", "set", p, &id, "--bulges", "0 0 0 0"][..],
        &["shape", "set", p, &id, "--radius", "3"],
        &["shape", "set", p, &id, "--points", "0,0 5,5"],
        &[
            "shape", "add", p, "spline", "--points", "0,0 5,5", "--bulges", "0",
        ],
    ] {
        let out = chipload(bad);
        assert!(!out.status.success(), "{bad:?}");
    }
}

#[test]
fn an_ellipse_is_added_and_changed_from_the_command_line() {
    // docs/specs/ellipse.md §6.
    let dir = temp_dir("ellipse");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "ellipse",
        "--center",
        "80,40",
        "--length",
        "120",
        "--width",
        "60",
        "--angle-deg",
        "90",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let id = json["ids"][0].as_u64().unwrap();
    let shape = |key: &str| {
        let out = chipload(&["get", p, &format!("drawing.shapes.{}.{key}", id - 1)]);
        text(&out.stdout).split_whitespace().collect::<String>()
    };
    assert_eq!(shape("kind"), "\"ellipse\"");
    assert_eq!(shape("length"), "120.0");
    let id = id.to_string();
    let out = chipload(&["shape", "set", p, &id, "--width", "1in", "--angle-deg", "0"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(shape("width"), "25.4");
    assert_eq!(shape("angle"), "0.0");
    // An ellipse has no radius, points or corners; a zero axis is refused with its path.
    for bad in [
        &["shape", "set", p, &id, "--radius", "3"][..],
        &["shape", "set", p, &id, "--points", "0,0 5,5"],
        &["shape", "set", p, &id, "--corner-radius", "2"],
        &[
            "shape", "add", p, "ellipse", "--center", "0,0", "--length", "10",
        ],
    ] {
        let out = chipload(bad);
        assert!(!out.status.success(), "{bad:?}");
    }
    let out = chipload(&["shape", "set", p, &id, "--length", "0"]);
    assert!(!out.status.success());
    let err = text(&out.stderr);
    assert!(err.contains("length"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn length_options_take_arithmetic() {
    // docs/specs/drawing-improvements.md §2.
    let dir = temp_dir("arithmetic");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "rectangle",
        "--center",
        "100/2,(3+1)*5",
        "--length",
        "600/4",
        "--width",
        "18+0.2",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let id = value["ids"][0].as_u64().unwrap();
    let get = |key: &str| {
        let out = chipload(&["get", p, &format!("drawing.shapes.{}.{key}", id - 1)]);
        text(&out.stdout).split_whitespace().collect::<String>()
    };
    assert_eq!(get("center"), "[50.0,20.0]");
    assert_eq!(get("length"), "150.0");
    assert_eq!(get("width"), "18.2");
    let out = chipload(&[
        "shape", "add", p, "circle", "--center", "0,0", "--radius", "1in*1in",
    ]);
    assert!(!out.status.success());
}

#[test]
fn shapes_mirror_about_a_line_from_the_command_line() {
    // docs/specs/drawing-improvements.md §1.
    let dir = temp_dir("mirror-line");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let add = |args: &[&str]| {
        let out = chipload(&[&["--json", "shape", "add", p][..], args].concat());
        assert!(out.status.success(), "{}", text(&out.stderr));
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        value["ids"][0].as_u64().unwrap().to_string()
    };
    let half = add(&[
        "polyline",
        "--open",
        "--points",
        "300,0 320,0 320,40 300,60",
    ]);
    let axis = add(&[
        "polyline",
        "--open",
        "--points",
        "300,-10 300,100",
        "--construction",
    ]);
    let hole = add(&["circle", "--center", "310,20", "--radius", "3"]);
    let out = chipload(&[
        "shape",
        "mirror",
        p,
        &half,
        &hole,
        "--about-shape",
        &axis,
        "--copy",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let said = text(&out.stdout);
    assert!(said.contains(&format!("Joined S{half}")), "{said}");
    assert!(said.contains("Added shapes"), "{said}");
    let shapes = chipload(&["--json", "inspect", p]);
    let inspect = text(&shapes.stdout);
    assert!(
        inspect.contains("290"),
        "the hole's copy at x 290: {inspect}"
    );
    // In place about a line given by two points.
    let out = chipload(&["shape", "mirror", p, &hole, "--line", "0,0 0,10"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    // --axis with --copy, a curved shape as the line, a line of one point: refused.
    for bad in [
        &["shape", "mirror", p, &hole, "--axis", "x", "--copy"][..],
        &["shape", "mirror", p, &hole, "--about-shape", &half],
        &["shape", "mirror", p, &hole, "--line", "5,5 5,5"],
    ] {
        assert!(!chipload(bad).status.success(), "{bad:?}");
    }
}

#[test]
fn an_arc_slot_is_added_from_the_command_line_and_cuts() {
    // docs/specs/drawing-improvements.md §3.
    let dir = temp_dir("arc-slot");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "arc-slot",
        "--center",
        "150,110",
        "--radius",
        "40",
        "--start-deg",
        "30",
        "--end-deg",
        "150",
        "--width",
        "8",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let id = value["ids"][0].as_u64().unwrap().to_string();
    let kind = chipload(&[
        "get",
        p,
        &format!(
            "drawing.shapes.{}.kind",
            value["ids"][0].as_u64().unwrap() - 1
        ),
    ]);
    assert!(text(&kind.stdout).contains("polyline"));
    // A pocket of it is planned and passes the checker.
    let out = chipload(&["op", "add", p, "pocket", "--shapes", &id, "--depth", "2"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let nc = dir.join("p.nc");
    let out = chipload(&["run", p, "-o", path(&nc), "--no-sheet"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    // Too wide, nothing swept, or the angles on another kind: refused.
    for bad in [
        &[
            "shape",
            "add",
            p,
            "arc-slot",
            "--center",
            "0,0",
            "--radius",
            "4",
            "--start-deg",
            "0",
            "--end-deg",
            "90",
            "--width",
            "8",
        ][..],
        &[
            "shape",
            "add",
            p,
            "arc-slot",
            "--center",
            "0,0",
            "--radius",
            "40",
            "--start-deg",
            "10",
            "--end-deg",
            "10",
            "--width",
            "8",
        ],
        &[
            "shape",
            "add",
            p,
            "circle",
            "--center",
            "0,0",
            "--radius",
            "4",
            "--start-deg",
            "0",
        ],
    ] {
        assert!(!chipload(bad).status.success(), "{bad:?}");
    }
}

#[test]
fn a_polylines_corner_radii_from_the_command_line() {
    // docs/specs/polyline-radii.md §6.
    let dir = temp_dir("radii");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "polyline",
        "--points",
        "0,0 100,0 100,60 0,60",
        "--radii",
        "0 5 2*2.5 0",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let index = value["ids"][0].as_u64().unwrap() - 1;
    let id = value["ids"][0].as_u64().unwrap().to_string();
    let get = || {
        let out = chipload(&["get", p, &format!("drawing.shapes.{index}.radii")]);
        text(&out.stdout).split_whitespace().collect::<String>()
    };
    assert_eq!(get(), "[0.0,5.0,5.0,0.0]");
    let out = chipload(&["shape", "set", p, &id, "--radii", "8 8 8 8"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(get(), "[8.0,8.0,8.0,8.0]");
    // Fillet sets a corner's radius.
    let out = chipload(&["shape", "fillet", p, &id, "--radius", "3", "--corner", "0"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(get(), "[3.0,8.0,8.0,8.0]");
    // Too large, or --radii on a circle: refused.
    assert!(
        !chipload(&["shape", "set", p, &id, "--radii", "0 90 0 0"])
            .status
            .success()
    );
    assert!(
        !chipload(&[
            "shape", "add", p, "circle", "--center", "0,0", "--radius", "3", "--radii", "1"
        ])
        .status
        .success()
    );
}

#[test]
fn rectangles_and_polygons_take_corner_radii_from_the_command_line() {
    // docs/specs/polyline-radii.md §4a.
    let dir = temp_dir("rect-radii");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let add = |args: &[&str]| {
        let out = chipload(&[&["--json", "shape", "add", p][..], args].concat());
        assert!(out.status.success(), "{}", text(&out.stderr));
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        value["ids"][0].as_u64().unwrap()
    };
    let get = |id: u64, key: &str| {
        let out = chipload(&["get", p, &format!("drawing.shapes.{}.{key}", id - 1)]);
        text(&out.stdout).split_whitespace().collect::<String>()
    };
    let rect = add(&[
        "rectangle",
        "--center",
        "200,200",
        "--length",
        "100",
        "--width",
        "60",
        "--radii",
        "0 10 10 0",
    ]);
    assert_eq!(get(rect, "radii"), "[0.0,10.0,10.0,0.0]");
    let id = rect.to_string();
    // --corner-radius sets every corner alike again.
    assert!(
        chipload(&["shape", "set", p, &id, "--corner-radius", "5"])
            .status
            .success()
    );
    assert_eq!(get(rect, "corner_radius"), "5.0");
    assert!(get(rect, "radii").contains("null") || get(rect, "radii").is_empty());
    let hex = add(&[
        "polygon",
        "--center",
        "300,200",
        "--radius",
        "20",
        "--sides",
        "6",
        "--radii",
        "2 2 2 0 0 0",
    ]);
    assert_eq!(get(hex, "radii"), "[2.0,2.0,2.0,0.0,0.0,0.0]");
    // Both at once, or the wrong count: refused.
    assert!(
        !chipload(&[
            "shape",
            "set",
            p,
            &id,
            "--corner-radius",
            "5",
            "--radii",
            "1 1 1 1"
        ])
        .status
        .success()
    );
    assert!(
        !chipload(&["shape", "set", p, &id, "--radii", "1 1"])
            .status
            .success()
    );
}

#[test]
fn two_lines_are_joined_by_a_fillet_or_chamfer_from_the_command_line() {
    // docs/specs/fillet-between-shapes.md §6.
    let dir = temp_dir("fillet-between");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let add = |points: &str| {
        let out = chipload(&[
            "--json", "shape", "add", p, "polyline", "--open", "--points", points,
        ]);
        assert!(out.status.success(), "{}", text(&out.stderr));
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        value["ids"][0].as_u64().unwrap().to_string()
    };
    let (a, b) = (add("-10,0 10,0"), add("0,-10 0,10"));
    // --keep must come twice, and --corner doesn't go with --with.
    let once = chipload(&[
        "shape", "fillet", p, &a, "--radius", "2", "--with", &b, "--keep", "8,0",
    ]);
    assert!(!once.status.success());
    assert!(
        text(&once.stderr).contains("--keep twice"),
        "{}",
        text(&once.stderr)
    );
    let both = chipload(&[
        "shape", "fillet", p, &a, "--radius", "2", "--with", &b, "--keep", "8,0", "--keep", "0,8",
        "--corner", "1",
    ]);
    assert!(!both.status.success());
    let out = chipload(&[
        "--json", "shape", "fillet", p, &a, "--radius", "2", "--with", &b, "--keep", "8,0",
        "--keep", "0,8",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["shapes"][0].as_u64().unwrap().to_string(), a);
    assert_eq!(value["removed"][0].as_u64().unwrap().to_string(), b);
    // The corner kept with its radius.
    let index = a.parse::<usize>().unwrap() - 1;
    let radii = chipload(&["get", p, &format!("drawing.shapes.{index}.radii")]);
    assert_eq!(
        text(&radii.stdout).split_whitespace().collect::<String>(),
        "[0.0,2.0,0.0]"
    );
    // A chamfer between two more lines; parallel ones refused with the reason.
    let (c, d) = (add("-10,30 10,30"), add("0,20 0,40"));
    let cut = chipload(&[
        "shape",
        "chamfer",
        p,
        &c,
        "--distance",
        "1",
        "--with",
        &d,
        "--keep",
        "8,30",
        "--keep",
        "0,38",
    ]);
    assert!(cut.status.success(), "{}", text(&cut.stderr));
    let e = add("-10,50 10,50");
    let parallel = chipload(&[
        "shape", "fillet", p, &c, "--radius", "1", "--with", &e, "--keep", "8,30", "--keep", "8,50",
    ]);
    assert!(!parallel.status.success());
    assert!(
        text(&parallel.stderr).contains("parallel"),
        "{}",
        text(&parallel.stderr)
    );
}

#[test]
fn a_bulge_t_is_a_tangent_arc_from_the_side_before() {
    // docs/specs/polyline-tangent-arcs.md §4.
    let dir = temp_dir("tangent-bulges");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "polyline",
        "--open",
        "--points",
        "0,0 40,0 60,20 60,40",
        "--bulges",
        "0 t t",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let index = value["ids"][0].as_u64().unwrap() - 1;
    let got = chipload(&[
        "--json",
        "get",
        p,
        &format!("drawing.shapes.{index}.bulges"),
    ]);
    let value: serde_json::Value = serde_json::from_slice(&got.stdout).unwrap();
    let bulges: Vec<f64> = value["value"]
        .as_array()
        .unwrap_or_else(|| panic!("{value}"))
        .iter()
        .map(|b| b.as_f64().unwrap())
        .collect();
    // A quarter circle, then a line straight on from its end: bulge 0.
    assert!((bulges[1] - (2f64.sqrt() - 1.0)).abs() < 1e-9, "{bulges:?}");
    assert!(bulges[2].abs() < 1e-9, "{bulges:?}");
    // The first side of an open polyline can't be one.
    let first = chipload(&[
        "shape", "add", p, "polyline", "--open", "--points", "0,0 40,0", "--bulges", "t",
    ]);
    assert!(!first.status.success());
    assert!(
        text(&first.stderr).contains("first side"),
        "{}",
        text(&first.stderr)
    );
}

#[test]
fn a_text_goes_on_an_arc_and_off_again_from_the_command_line() {
    // docs/specs/text-on-arc.md §5.
    let dir = temp_dir("text-arc");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "text", "add", p, "MAKER", "--height", "10", "--at", "0,0", "--arc", "50",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let list = |p: &str| {
        let out = chipload(&["--json", "text", "list", p]);
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        value["texts"][0].clone()
    };
    let t = list(p);
    assert_eq!(
        t["arc"],
        serde_json::json!({"radius": 50.0, "side": "top", "angle": 90.0})
    );
    assert_eq!(t["align"], "center");
    // The bottom: its own angle unless told otherwise; --angle turns it.
    let out = chipload(&["text", "set", p, "1", "--side", "bottom"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(list(p)["arc"]["angle"], 270.0);
    let out = chipload(&["text", "set", p, "1", "--angle", "250"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(list(p)["arc"]["angle"], 250.0);
    let out = chipload(&["text", "set", p, "1", "--straight"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(list(p)["arc"].is_null());
    // --side alone on a straight text asks for --arc.
    let out = chipload(&["text", "set", p, "1", "--side", "top"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("--arc"), "{}", text(&out.stderr));
}

#[test]
fn a_star_is_added_changed_and_made_a_polygon_again() {
    // docs/specs/star.md §5: tests/corpus/jobs/v44/star.chipload (golden v44_star) made
    // again with these commands; then --ratio, --inner and --no-star.
    let dir = temp_dir("star");
    let project = dir.join("p.chipload");
    let p = path(&project);
    for step in [
        &["new", "-o", p][..],
        &[
            "shape",
            "add",
            p,
            "star",
            "--center",
            "100,100",
            "--radius",
            "60",
            "--sides",
            "5",
            "--radii",
            "0 4 0 4 0 4 0 4 0 4",
        ],
        &["op", "add", p, "profile", "--shapes", "1", "--depth", "6"],
    ] {
        let out = chipload(step);
        assert!(out.status.success(), "{step:?}: {}", text(&out.stderr));
    }
    let drawing = |path: &Path| {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["drawing"]["shapes"].clone()
    };
    assert_near(
        &drawing(&project),
        &drawing(&corpus("jobs/v44/star.chipload")),
        "shapes",
    );
    let star = |project: &Path| drawing(project)[0].clone();
    assert_eq!(
        star(&project)["angle"],
        serde_json::json!(std::f64::consts::FRAC_PI_2)
    );
    let inner = star(&project)["inner"].as_f64().unwrap();
    assert!((inner - 60.0 * 0.381_966).abs() < 1e-4, "{inner}");
    // A ratio; resized, it keeps its shape.
    let out = chipload(&["shape", "set", p, "1", "--ratio", "0.5"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(star(&project)["inner"], serde_json::json!(30.0));
    let out = chipload(&["shape", "set", p, "1", "--radius", "30"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(star(&project)["inner"], serde_json::json!(15.0));
    // Out of range: refused.
    let out = chipload(&["shape", "set", p, "1", "--inner", "40"]);
    assert!(!out.status.success());
    // A polygon again: its rounded corners must be given anew.
    let out = chipload(&["shape", "set", p, "1", "--no-star"]);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("give --radii"),
        "{}",
        text(&out.stderr)
    );
    let out = chipload(&["shape", "set", p, "1", "--no-star", "--radii", "0 0 0 0 0"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(star(&project).get("inner").is_none());
    // A circle takes no --inner.
    let out = chipload(&[
        "shape", "add", p, "circle", "--center", "0,0", "--radius", "5", "--inner", "2",
    ]);
    assert!(!out.status.success());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_arabic_sign_is_written_right_to_left_and_aligned_right() {
    // docs/specs/arabic-text.md §2, §7: tests/corpus/jobs/v44/arabic_sign.chipload (golden
    // v44_arabic_sign) made again with these commands.
    let dir = temp_dir("arabic-sign");
    let project = dir.join("p.chipload");
    let p = path(&project);
    let tools = r#"tools=[{"angle":null,"center_cutting":true,"diameter":6.0,"flutes":null,"id":1,"library_uid":null,"name":null,"rpm":18000.0,"tip_diameter":null,"type":"endmill"},{"angle":1.0471975511965976,"center_cutting":true,"diameter":12.7,"flutes":2,"id":2,"library_uid":null,"name":"V 60","rpm":18000.0,"tip_diameter":0.2,"type":"vbit"}]"#;
    for step in [
        &["new", "-o", p][..],
        &["set", p, tools],
        &[
            "text",
            "add",
            p,
            "مرحبا بكم",
            "--height",
            "25",
            "--font",
            "Noto Kufi Arabic",
            "--at",
            "20,40",
        ],
        &["op", "add", p, "vcarve", "--text", "1", "--tool", "2"],
    ] {
        let out = chipload(step);
        assert!(out.status.success(), "{step:?}: {}", text(&out.stderr));
    }
    let drawing = |path: &Path| {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["drawing"].clone()
    };
    assert_near(
        &drawing(&project),
        &drawing(&corpus("jobs/v44/arabic_sign.chipload")),
        "drawing",
    );
    assert_eq!(
        drawing(&project)["texts"][0]["align"],
        serde_json::json!("right")
    );
    // In a font without Arabic letters: refused, naming the Arabic fonts.
    let out = chipload(&["text", "add", p, "مرحبا", "--height", "10"]);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("Noto Naskh Arabic"),
        "{}",
        text(&out.stderr)
    );
    // On an arc: written, centred on the top.
    let out = chipload(&[
        "text",
        "add",
        p,
        "مرحبا",
        "--height",
        "10",
        "--font",
        "Noto Naskh Arabic",
        "--arc",
        "40",
        "--at",
        "100,100",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_segment_of_a_polyline_is_deleted_from_the_command_line() {
    // docs/specs/coves-segments-anchors.md §2.
    let dir = temp_dir("delete-segment");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "polyline",
        "--points",
        "0,0 10,0 10,10 20,10",
        "--open",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let id = value["ids"][0].as_u64().unwrap().to_string();
    // The middle segment: two pieces, the second new.
    let out = chipload(&[
        "--json",
        "shape",
        "delete-segment",
        p,
        &id,
        "--segment",
        "2",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["ids"].as_array().unwrap().len(), 1);
    // Each piece has one segment left: refused, and segment 0 doesn't exist.
    let out = chipload(&["shape", "delete-segment", p, &id, "--segment", "1"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("only one segment"));
    assert!(
        !chipload(&["shape", "delete-segment", p, &id, "--segment", "0"])
            .status
            .success()
    );
}

#[test]
fn coves_are_negative_radii_on_the_command_line() {
    // docs/specs/coves-segments-anchors.md §1.3.
    let dir = temp_dir("coves");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v30/polygon.chipload"), &project).unwrap();
    let p = path(&project);
    let out = chipload(&[
        "--json",
        "shape",
        "add",
        p,
        "polyline",
        "--points",
        "0,0 50,0 50,30 0,30",
        "--radii",
        "0 -4 6 0",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let index = value["ids"][0].as_u64().unwrap() - 1;
    let id = value["ids"][0].as_u64().unwrap().to_string();
    let get = || {
        let out = chipload(&["get", p, &format!("drawing.shapes.{index}.radii")]);
        text(&out.stdout).split_whitespace().collect::<String>()
    };
    assert_eq!(get(), "[0.0,-4.0,6.0,0.0]");
    let out = chipload(&["shape", "fillet", p, &id, "--radius", "-3", "--corner", "0"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(get(), "[-3.0,-4.0,6.0,0.0]");
    // Too deep for its corner's sides: the most that corner can take.
    let out = chipload(&[
        "shape", "fillet", p, &id, "--radius", "-50", "--corner", "3",
    ]);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("at most 27"),
        "{}",
        text(&out.stderr)
    );
    // A rectangle's corner radius, negative.
    let out = chipload(&[
        "shape",
        "add",
        p,
        "rectangle",
        "--center",
        "0,0",
        "--length",
        "60",
        "--width",
        "40",
        "--corner-radius",
        "-5",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
}
