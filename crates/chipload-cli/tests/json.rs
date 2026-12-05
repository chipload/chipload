// SPDX-License-Identifier: GPL-3.0-or-later
//! `--json` on every command, and `get`, `set`, `check-project`, `--set`
//! (docs/specs/scripting.md §3, §4).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

fn corpus(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus")
        .join(rel)
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// Runs in `dir`, with `dir/settings` as the settings folder.
fn chipload(dir: &Path, args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_chipload"))
        .env("CHIPLOAD_CONFIG_DIR", dir.join("settings"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    Run {
        code: out.status.code(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

/// The one JSON object a `--json` command prints, with the envelope checked.
fn json_of(run: &Run, args: &[&str]) -> Value {
    assert!(run.stderr.is_empty(), "{args:?}: stderr {}", run.stderr);
    assert_eq!(run.stdout.lines().count(), 1, "{args:?}: {}", run.stdout);
    let value: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(value["chipload_json"], json!(1), "{args:?}");
    let ok = value["ok"].as_bool().unwrap();
    assert_eq!(ok, run.code == Some(0), "{args:?}: {value}");
    assert!(
        value["notes"].is_array() && value["written"].is_array(),
        "{args:?}"
    );
    assert_eq!(value.get("error").is_some(), !ok, "{args:?}: {value}");
    value
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("chipload-json-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn every_command_prints_one_json_object() {
    let dir = temp_dir("all");
    std::fs::copy(corpus("jobs/v18/rest.chipload"), dir.join("rest.chipload")).unwrap();
    std::fs::copy(corpus("dxf/simple_part.dxf"), dir.join("part.dxf")).unwrap();
    std::fs::copy(corpus("images/logo.png"), dir.join("logo.png")).unwrap();
    let commands: &[&[&str]] = &[
        &["inspect", "part.dxf"],
        &["import", "part.dxf", "--units", "mm", "-o", "part.chipload"],
        &["update", "part.chipload", "--from", "part.dxf"],
        &["new", "-o", "empty.chipload"],
        &["plan", "rest.chipload"],
        &["run", "rest.chipload", "-o", "rest.nc"],
        &["sheet", "rest.chipload", "-o", "sheet.html"],
        &["simulate", "rest.chipload", "--no-image"],
        &["check", "rest.nc", "--job", "rest.chipload"],
        &["op", "tool", "rest.chipload", "--op", "2", "--tool", "2"],
        &[
            "op",
            "rest",
            "rest.chipload",
            "--op",
            "2",
            "--after-tool",
            "1",
        ],
        &[
            "shape",
            "add",
            "empty.chipload",
            "circle",
            "--center",
            "10,10",
            "--radius",
            "5",
        ],
        &[
            "shape",
            "copy",
            "empty.chipload",
            "1",
            "--dx",
            "20",
            "--dy",
            "0",
        ],
        &["new", "-o", "img.chipload"],
        &["image", "add", "img.chipload", "logo.png", "--width", "80"],
        &["image", "set", "img.chipload", "1", "--threshold", "100"],
        &["image", "list", "img.chipload"],
        &["image", "preview", "img.chipload", "1", "-o", "bw.png"],
        &["set", "img.chipload", "drawing.images.0.blur=2"],
        &["image", "remove", "img.chipload", "1"],
        &["copies", "rest.chipload", "--grid", "2x1", "--gap", "10"],
        &["place", "part.chipload"],
        &["get", "rest.chipload", "stock"],
        &["set", "rest.chipload", "operations.0.name=First"],
        &["check-project", "rest.chipload"],
        &["tool", "add", "6 mm", "--diameter", "6", "--rpm", "18000"],
        &["tool", "list"],
        &["tool", "use", "6 mm", "rest.chipload"],
        &["tool", "export", "tools.json"],
        &["tool", "import", "tools.json"],
        &["machine", "list"],
        &["post", "list"],
        &["licenses"],
    ];
    for args in commands {
        let mut all = args.to_vec();
        all.push("--json");
        let run = chipload(&dir, &all);
        let value = json_of(&run, &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
    }
    // Each command's own keys (a sample).
    let keys = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        json_of(&chipload(&dir, &all), &all)
    };
    let run = keys(&["run", "rest.chipload", "-o", "again.nc", "--no-sheet"]);
    assert_eq!(run["files"][0]["tool"], json!(1));
    assert!(run["estimate"]["total_s"].as_f64().unwrap() > 0.0);
    assert_eq!(run["sheet"], Value::Null);
    let written = run["written"][0].as_str().unwrap();
    assert!(Path::new(written).is_absolute() && written.ends_with("again.nc"));
    let plan = keys(&["plan", "rest.chipload"]);
    assert!(plan["program"]["moves"].is_array());
    assert!(
        plan["notes"].as_array().unwrap().is_empty() || plan["notes"][0].is_string(),
        "{}",
        plan["notes"]
    );
    let added = keys(&[
        "shape",
        "add",
        "empty.chipload",
        "circle",
        "--center",
        "50,10",
        "--radius",
        "5",
    ]);
    assert_eq!(added["ids"], json!([3]));
    // The two circles of radius 5 are alike; part.dxf's outline holds its other shapes
    // (docs/specs/fewer-clicks.md §3).
    let similar = keys(&["shape", "similar", "empty.chipload", "1"]);
    assert_eq!(similar["shapes"], json!([1, 2, 3]));
    let inside = keys(&["shape", "inside", "part.chipload", "1"]);
    assert_eq!(inside["shapes"], json!([2, 3, 4, 5, 6, 7]));
    let simulated = keys(&["simulate", "rest.chipload", "--no-image"]);
    assert!(simulated["numbers"]["removed_cm3"].as_f64().unwrap() > 1.0);
    assert_eq!(simulated["image"], Value::Null);
    let got = keys(&["get", "rest.chipload", "operations.0.name"]);
    assert_eq!(got["value"], json!("First"));
    let listed = keys(&["tool", "list"]);
    assert_eq!(listed["tools"][0]["name"], json!("6 mm"));
    let used = keys(&["tool", "use", "6 mm", "rest.chipload"]);
    assert_eq!(used["added"], json!(false));
    let updated = keys(&["update", "part.chipload", "--from", "part.dxf"]);
    assert!(!updated["unchanged"].as_array().unwrap().is_empty());
    // The flag before the command works too.
    let run = chipload(&dir, &["--json", "get", "rest.chipload", "stock.thickness"]);
    assert_eq!(json_of(&run, &[])["value"], json!(12.0));
    // `render` gives the G-code under `gcode`.
    let part = keys(&[
        "plan",
        "part.chipload",
        "--set",
        "operations.0={\"type\": \"profile\", \"part\": 1, \"select\": {\"layer\": null, \"shapes\": [1]}, \"side\": \"outside\", \"direction\": \"climb\", \"tool\": 1, \"start_depth\": 0, \"end_depth\": 2, \"clearance\": 0, \"step_down\": 2, \"feed\": 1000, \"plunge_feed\": 300, \"ramp_angle\": 0.0524}",
    ]);
    std::fs::write(dir.join("program.json"), part["program"].to_string()).unwrap();
    let rendered = keys(&["render", "program.json", "--post", "grbl"]);
    assert!(rendered["gcode"].as_str().unwrap().contains("G21"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn failures_give_the_error_and_the_problems_with_their_paths() {
    let dir = temp_dir("fail");
    std::fs::copy(corpus("jobs/v18/rest.chipload"), dir.join("rest.chipload")).unwrap();
    // A rest tool smaller than the pocket's: a problem at operations.0.rest.
    let set = chipload(
        &dir,
        &[
            "set",
            "rest.chipload",
            "operations.0.rest={\"after_tool\": 2}",
            "--json",
        ],
    );
    let value = json_of(&set, &[]);
    assert_eq!(value["problems"][0]["path"], json!("operations.0.rest"));
    for args in [
        &["plan", "rest.chipload", "--json"][..],
        &["run", "rest.chipload", "-o", "x.nc", "--json"],
        &["check-project", "rest.chipload", "--json"],
    ] {
        let run = chipload(&dir, args);
        assert_eq!(run.code, Some(1), "{args:?}");
        let value = json_of(&run, args);
        let error = &value["error"];
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("needs a tool larger"),
            "{args:?}: {error}"
        );
        assert_eq!(
            error["problems"][0]["path"],
            json!("operations.0.rest"),
            "{args:?}"
        );
    }
    assert!(!dir.join("x.nc").exists());
    // A file that doesn't load.
    let run = chipload(&dir, &["plan", "missing.chipload", "--json"]);
    let value = json_of(&run, &[]);
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap()
            .contains("missing.chipload")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn set_writes_only_a_project_that_loads() {
    let dir = temp_dir("set");
    let project = dir.join("rest.chipload");
    std::fs::copy(corpus("jobs/v18/rest.chipload"), &project).unwrap();
    let before = std::fs::read_to_string(&project).unwrap();
    for (values, message) in [
        (vec!["stock.thikness=3"], "unknown field `thikness`"),
        (
            vec!["operations.5.name=x"],
            "index 5 is past the end (there are 2)",
        ),
        (vec!["schema_version=17"], "schema_version can't be set"),
        (vec!["stock.thickness"], "is not path=value"),
        // The second fails, so the first isn't written either.
        (
            vec!["stock.thickness=20", "operations.0.direction=sideways"],
            "sideways",
        ),
    ] {
        let mut args = vec!["set", "rest.chipload"];
        args.extend(values.iter().copied());
        let run = chipload(&dir, &args);
        assert_eq!(run.code, Some(1), "{values:?}");
        assert!(run.stderr.contains(message), "{values:?}: {}", run.stderr);
        assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
    }
    // JSON values, text values, null, appending an operation.
    let run = chipload(
        &dir,
        &[
            "set",
            "rest.chipload",
            "stock.thickness=18",
            "operations.1.name=Corners",
            "operations.1.rest=null",
            "-o",
            "out.chipload",
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
    let get = |path: &str| {
        let run = chipload(&dir, &["get", "out.chipload", path, "--json"]);
        json_of(&run, &[])["value"].clone()
    };
    assert_eq!(get("stock.thickness"), json!(18.0));
    assert_eq!(get("operations.1.name"), json!("Corners"));
    assert_eq!(get("operations.1.rest"), Value::Null);
    let first = serde_json::to_string(&get("operations.0")).unwrap();
    let run = chipload(
        &dir,
        &["set", "out.chipload", &format!("operations.2={first}")],
    );
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(get("operations.2.name"), json!("Rough"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn set_for_one_run_leaves_the_project_alone() {
    let dir = temp_dir("set-run");
    let project = dir.join("rest.chipload");
    std::fs::copy(corpus("jobs/v18/rest.chipload"), &project).unwrap();
    let before = std::fs::read_to_string(&project).unwrap();
    let total = |extra: &[&str]| {
        let mut args = vec!["plan", "rest.chipload", "--json"];
        args.extend_from_slice(extra);
        let run = chipload(&dir, &args);
        json_of(&run, &args)["estimate"]["total_s"]
            .as_f64()
            .unwrap()
    };
    let normal = total(&[]);
    let faster = total(&[
        "--set",
        "operations.0.feed=3000",
        "--set",
        "operations.1.feed=3000",
    ]);
    assert!(faster < normal, "{faster} vs {normal}");
    let run = chipload(
        &dir,
        &[
            "run",
            "rest.chipload",
            "-o",
            "thick.nc",
            "--set",
            "stock.thickness=18",
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
    // A bad --set refuses the run.
    let run = chipload(
        &dir,
        &[
            "run",
            "rest.chipload",
            "-o",
            "x.nc",
            "--set",
            "stock.x=wide",
        ],
    );
    assert_eq!(run.code, Some(1));
    assert!(!dir.join("x.nc").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn text_output_is_unchanged_without_the_flag() {
    let dir = temp_dir("text");
    std::fs::copy(corpus("jobs/v18/rest.chipload"), dir.join("rest.chipload")).unwrap();
    let run = chipload(&dir, &["get", "rest.chipload", "operations.1.rest"]);
    assert_eq!(run.stdout, "{\n  \"after_tool\": 1\n}\n");
    let run = chipload(&dir, &["check-project", "rest.chipload"]);
    assert_eq!(run.stdout, "No problems.\n");
    let run = chipload(&dir, &["schema", "tools", "--json"]);
    let schema: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(schema["title"], json!("Chipload tool library"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_image_traces_again_when_set_changes_it() {
    // docs/specs/image-trace.md §5.
    let dir = temp_dir("image");
    std::fs::copy(corpus("images/logo.png"), dir.join("logo.png")).unwrap();
    let ok = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        let value = json_of(&chipload(&dir, &all), &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
        value
    };
    ok(&["new", "-o", "p.chipload"]);
    let added = ok(&["image", "add", "p.chipload", "logo.png", "--width", "80"]);
    assert_eq!(added["image"]["shapes"].as_array().unwrap().len(), 4);
    let set = ok(&["set", "p.chipload", "drawing.images.0.invert=true"]);
    assert_eq!(set["image"]["black_at_border"], json!(true), "{set}");
    let listed = ok(&["image", "list", "p.chipload"]);
    assert_eq!(listed["images"][0]["invert"], json!(true));
    assert_eq!(listed["images"][0]["shapes"], json!(5));
    // A threshold out of range is refused before anything is written.
    let run = chipload(
        &dir,
        &["image", "set", "p.chipload", "1", "--threshold", "255"],
    );
    assert_ne!(run.code, Some(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_image_traces_into_centre_lines_and_back() {
    // docs/specs/image-arcs-centrelines.md §6.
    let dir = temp_dir("centre");
    std::fs::copy(corpus("images/strokes.png"), dir.join("strokes.png")).unwrap();
    let ok = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        let value = json_of(&chipload(&dir, &all), &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
        value
    };
    ok(&["new", "-o", "p.chipload"]);
    let added = ok(&[
        "image",
        "add",
        "p.chipload",
        "strokes.png",
        "--width",
        "60",
        "--trace",
        "centre-line",
    ]);
    assert_eq!(added["image"]["centre_lines"], json!(true), "{added}");
    assert_eq!(added["image"]["dots"], json!(1));
    assert_eq!(added["image"]["stroke_widths"].as_array().unwrap().len(), 2);
    assert_eq!(added["image"]["shapes"].as_array().unwrap().len(), 4);
    let listed = ok(&["image", "list", "p.chipload"]);
    assert_eq!(listed["images"][0]["trace"], json!("centre_line"));
    assert_eq!(listed["images"][0]["arcs"], json!(true));
    let back = ok(&[
        "image",
        "set",
        "p.chipload",
        "1",
        "--trace",
        "outline",
        "--arcs",
        "false",
    ]);
    assert_eq!(back["image"]["centre_lines"], json!(false), "{back}");
    let run = chipload(
        &dir,
        &["image", "set", "p.chipload", "1", "--trace", "skeleton"],
    );
    assert_ne!(run.code, Some(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_background_picture_is_added_traced_and_untraced() {
    // docs/specs/background-pictures.md §5.
    let dir = temp_dir("background");
    std::fs::copy(corpus("images/logo.png"), dir.join("logo.png")).unwrap();
    let ok = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        let value = json_of(&chipload(&dir, &all), &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
        value
    };
    ok(&["new", "-o", "p.chipload"]);
    let added = ok(&[
        "image",
        "add",
        "p.chipload",
        "logo.png",
        "--width",
        "80",
        "--trace",
        "none",
    ]);
    assert_eq!(added["image"]["shapes"], json!([]), "{added}");
    let listed = ok(&["image", "list", "p.chipload"]);
    assert_eq!(listed["images"][0]["trace"], json!("none"));
    assert_eq!(listed["images"][0]["shapes"], json!(0));
    let traced = ok(&["image", "set", "p.chipload", "1", "--trace", "outline"]);
    assert_eq!(traced["image"]["shapes"].as_array().unwrap().len(), 4);
    let back = ok(&["image", "set", "p.chipload", "1", "--trace", "none"]);
    assert_eq!(back["image"]["shapes"], json!([]), "{back}");
    let shapes = ok(&["get", "p.chipload", "drawing.shapes"]);
    assert_eq!(shapes["value"], json!([]), "{shapes}");
    // Scaled by two points 80 mm apart along its bottom edge to 160 mm: twice the size,
    // the first point staying.
    let scaled = ok(&[
        "image",
        "set",
        "p.chipload",
        "1",
        "--reference",
        "0,0 80,0",
        "--length",
        "160",
    ]);
    assert_eq!(scaled["image"]["width"], json!(160.0), "{scaled}");
    let listed = ok(&["image", "list", "p.chipload"]);
    assert_eq!(listed["images"][0]["width"], json!(160.0), "{listed}");
    let same = chipload(
        &dir,
        &[
            "image",
            "set",
            "p.chipload",
            "1",
            "--reference",
            "5,5 5,5",
            "--length",
            "10",
        ],
    );
    assert_ne!(same.code, Some(0));
    assert!(
        same.stderr.contains("too close together"),
        "{}",
        same.stderr
    );
    let alone = chipload(
        &dir,
        &["image", "set", "p.chipload", "1", "--reference", "0,0 1,0"],
    );
    assert_ne!(alone.code, Some(0));
    // Without --json: the report says what it is.
    let plain = chipload(
        &dir,
        &[
            "image",
            "set",
            "p.chipload",
            "1",
            "--reference",
            "0,0 160,0",
            "--length",
            "90",
        ],
    );
    assert_eq!(plain.code, Some(0));
    assert!(
        plain.stdout.contains("background to draw over"),
        "{}",
        plain.stdout
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_text_follows_a_shape_from_the_command_line() {
    // docs/specs/text-along-shape.md §5.
    let dir = temp_dir("along");
    let ok = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        let value = json_of(&chipload(&dir, &all), &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
        value
    };
    ok(&["new", "-o", "p.chipload"]);
    let added = ok(&[
        "shape",
        "add",
        "p.chipload",
        "ellipse",
        "--center",
        "100,100",
        "--length",
        "160",
        "--width",
        "90",
    ]);
    let shape = added["ids"][0].as_u64().unwrap().to_string();
    ok(&[
        "text",
        "add",
        "p.chipload",
        "OAK",
        "--height",
        "10",
        "--along",
        &shape,
        "--reversed",
        "true",
        "--at",
        "100,200",
    ]);
    let listed = ok(&["text", "list", "p.chipload"]);
    let along = &listed["texts"][0]["along"];
    assert_eq!(along["reversed"], json!(true), "{listed}");
    assert_eq!(listed["texts"][0]["align"], json!("center"));
    ok(&["text", "set", "p.chipload", "1", "--offset", "3"]);
    let listed = ok(&["text", "list", "p.chipload"]);
    assert_eq!(listed["texts"][0]["along"]["offset"], json!(3.0));
    // Plain: the list says what it follows.
    let plain = chipload(&dir, &["text", "list", "p.chipload"]);
    assert!(
        plain
            .stdout
            .contains(&format!("along shape S{shape}, reversed")),
        "{}",
        plain.stdout
    );
    // Its shape moved: the letters follow when the project is saved.
    let before = ok(&["get", "p.chipload", "drawing.shapes"]);
    ok(&["shape", "set", "p.chipload", &shape, "--center", "130,100"]);
    let after = ok(&["get", "p.chipload", "drawing.shapes"]);
    assert_ne!(before["value"], after["value"]);
    // Removing the shape is refused while the text follows it...
    let refused = chipload(&dir, &["shape", "remove", "p.chipload", &shape]);
    assert_ne!(refused.code, Some(0));
    assert!(
        refused.stderr.contains("--straighten-texts"),
        "{}",
        refused.stderr
    );
    // ...and with --straighten-texts the text stays, straight.
    ok(&[
        "shape",
        "remove",
        "p.chipload",
        &shape,
        "--straighten-texts",
    ]);
    let listed = ok(&["text", "list", "p.chipload"]);
    assert!(listed["texts"][0]["along"].is_null(), "{listed}");
    // --reversed alone needs --along.
    let alone = chipload(
        &dir,
        &["text", "set", "p.chipload", "1", "--reversed", "true"],
    );
    assert_ne!(alone.code, Some(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn dxfs_are_added_listed_placed_updated_and_removed() {
    // docs/specs/drawing-sources.md §2.
    let dir = temp_dir("dxfs");
    std::fs::copy(corpus("dxf/simple_part.dxf"), dir.join("part.dxf")).unwrap();
    let ok = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        let value = json_of(&chipload(&dir, &all), &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
        value
    };
    ok(&["import", "part.dxf", "-o", "p.chipload"]);
    let added = ok(&["dxf", "add", "p.chipload", "part.dxf", "--name", "lid"]);
    assert_eq!(added["dxf"], json!(2));
    assert_eq!(added["added"].as_array().unwrap().len(), 7);
    let listed = ok(&["dxf", "list", "p.chipload"]);
    assert_eq!(listed["dxfs"][1]["name"], json!("lid"));
    assert_eq!(listed["dxfs"][1]["shapes"], json!(7));
    // With two DXFs, place and update need --dxf.
    let run = chipload(&dir, &["place", "p.chipload", "--by", "10,0"]);
    assert_ne!(run.code, Some(0));
    ok(&["place", "p.chipload", "--dxf", "2", "--by", "300,0"]);
    let listed = ok(&["dxf", "list", "p.chipload"]);
    assert_eq!(listed["dxfs"][1]["placement"]["dx"], json!(300.0));
    assert_eq!(listed["dxfs"][0]["placement"]["dx"], json!(0.0));
    let updated = ok(&["update", "p.chipload", "--from", "part.dxf", "--dxf", "2"]);
    assert_eq!(
        updated["unchanged"].as_array().unwrap().len(),
        7,
        "{updated}"
    );
    ok(&["dxf", "remove", "p.chipload", "1"]);
    let listed = ok(&["dxf", "list", "p.chipload"]);
    assert_eq!(listed["dxfs"].as_array().unwrap().len(), 1);
    assert_eq!(listed["dxfs"][0]["id"], json!(2));
    let run = chipload(&dir, &["dxf", "remove", "p.chipload", "1"]);
    assert_ne!(run.code, Some(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_back_side_is_added_listed_changed_and_unlinked() {
    // docs/specs/two-sided.md §9
    let dir = temp_dir("back-side");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v22/two_parts.chipload"), &project).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    let added = run(&[
        "setup",
        "add",
        p,
        "--back-of",
        "1",
        "--turn",
        "top-bottom",
        "--json",
    ]);
    assert_eq!(added["setup"], json!(2), "{added}");
    let listed = run(&["setup", "list", p, "--json"]);
    assert_eq!(
        listed["setups"][1]["back_of"],
        json!({"setup": 1, "turn": "top_bottom", "register": "pins"})
    );
    assert_eq!(listed["setups"][1]["name"], json!("Setup 1 back"));
    assert_eq!(listed["setups"][0]["back_of"], Value::Null);
    run(&["setup", "set", p, "2", "--register", "corner", "--json"]);
    let changed = run(&["get", p, "setups.1.back_of.register", "--json"]);
    assert_eq!(changed["value"], json!("corner"), "{changed}");
    // A second back of the same board is refused, with the field's path.
    let refused = chipload(&dir, &["setup", "add", p, "--back-of", "1", "--json"]);
    assert_eq!(refused.code, Some(1), "{}", refused.stdout);
    assert!(
        refused.stdout.contains("two back sides"),
        "{}",
        refused.stdout
    );
    run(&["setup", "set", p, "2", "--own-board", "--json"]);
    let own = run(&["get", p, "setups.1.back_of", "--json"]);
    assert_eq!(own["value"], Value::Null, "{own}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn set_refuses_a_back_sides_board_and_zero_and_names_the_fronts() {
    // docs/specs/two-sided.md §3: a back shares its front's board and work zero; a value
    // set on the back would be copied over on loading, so `set` refuses it.
    let dir = temp_dir("back-zero");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v22/two_parts.chipload"), &project).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    run(&["setup", "add", p, "--back-of", "1", "--json"]);
    let before = std::fs::read(&project).unwrap();
    for path in [
        r#"setups.1.work_zero={"at":"point","x":5,"y":5}"#,
        "setups.1.stock.thickness=30",
    ] {
        let refused = chipload(&dir, &["set", p, path, "--json"]);
        assert_eq!(refused.code, Some(1), "{}", refused.stdout);
        assert!(
            refused
                .stdout
                .contains("Setup 1 back is Setup 1 turned over"),
            "{}",
            refused.stdout
        );
        assert_eq!(std::fs::read(&project).unwrap(), before, "{path}");
    }
    let refused = chipload(&dir, &["set", p, "setups.1.stock.thickness=30"]);
    assert!(
        refused
            .stderr
            .contains("Set setups.0.stock.thickness instead"),
        "{}",
        refused.stderr
    );
    // The front's is set, and the back follows.
    run(&[
        "set",
        p,
        r#"setups.0.work_zero={"at":"point","x":5,"y":5}"#,
        "--json",
    ]);
    let back = run(&["get", p, "setups.1.work_zero", "--json"]);
    assert_eq!(back["value"]["at"], json!("point"), "{back}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn setup_list_says_when_dowel_holes_are_missing_and_dowels_remove() {
    // docs/specs/two-sided-wizard.md §3, §6
    let dir = temp_dir("dowels-remove");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v36/two_sided.chipload"), &project).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    let listed = run(&["setup", "list", p, "--json"]);
    assert_eq!(
        listed["setups"][1]["missing_dowels"],
        json!(false),
        "{listed}"
    );
    assert!(listed["setups"][1]["dowels"].is_u64(), "{listed}");
    run(&["setup", "dowels", p, "--setup", "2", "--remove", "--json"]);
    let listed = run(&["setup", "list", p, "--json"]);
    assert_eq!(
        listed["setups"][1]["missing_dowels"],
        json!(true),
        "{listed}"
    );
    assert_eq!(listed["setups"][1]["dowels"], Value::Null);
    let text = chipload(&dir, &["setup", "list", p]);
    assert!(
        text.stdout.contains("no dowel holes (warning)"),
        "{}",
        text.stdout
    );
    // And back again.
    run(&["setup", "dowels", p, "--setup", "2", "--json"]);
    let listed = run(&["setup", "list", p, "--json"]);
    assert_eq!(
        listed["setups"][1]["missing_dowels"],
        json!(false),
        "{listed}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn setup_add_with_pins_makes_the_back_and_its_dowel_holes() {
    // docs/specs/two-sided-wizard.md §6
    let dir = temp_dir("back-with-pins");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v36/two_sided.chipload"), &project).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    // Take the sample's back side away, then make it again with its pins.
    run(&["setup", "dowels", p, "--setup", "2", "--remove", "--json"]);
    run(&["setup", "remove", p, "2", "--with-parts", "--json"]);
    let added = run(&[
        "setup",
        "add",
        p,
        "--back-of",
        "1",
        "--pins",
        "6",
        "--zero",
        "--json",
    ]);
    let back = added["setup"].as_u64().unwrap();
    assert!(added["operation"].as_u64().unwrap() >= 1, "{added}");
    let listed = run(&["setup", "list", p, "--json"]);
    let row = listed["setups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == json!(back))
        .unwrap()
        .clone();
    assert_eq!(row["missing_dowels"], json!(false), "{row}");
    let zero = run(&["get", p, "setups.0.work_zero", "--json"]);
    // The front's zero is now the first pin's centre.
    assert_eq!(zero["value"]["at"], json!("point"), "{zero}");
    // --pins with --register corner makes no sense: refused.
    let both = chipload(
        &dir,
        &[
            "setup",
            "add",
            p,
            "--back-of",
            "1",
            "--pins",
            "--register",
            "corner",
        ],
    );
    assert_ne!(both.code, Some(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn setup_dowels_place_moves_them_where_they_go_now() {
    // docs/specs/two-sided-wizard.md §5, §6
    let dir = temp_dir("dowels-place");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v36/two_sided.chipload"), &project).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    // The outline cut on its line, not outside it: the cuts reach less far, so the pins
    // go nearer (on a fitted board they sit just beyond the cuts).
    run(&["set", p, "operations.5.side=on", "--json"]);
    let before = run(&["get", p, "setups.0.work_zero", "--json"]);
    run(&["setup", "dowels", p, "--setup", "2", "--place", "--json"]);
    let after = run(&["get", p, "setups.0.work_zero", "--json"]);
    assert_eq!(after["value"]["at"], json!("point"), "{after}");
    assert_ne!(
        before["value"]["y"], after["value"]["y"],
        "{before} {after}"
    );
    // --place with a size makes no sense: refused.
    let both = chipload(
        &dir,
        &[
            "setup",
            "dowels",
            p,
            "--setup",
            "2",
            "--place",
            "--diameter",
            "6",
        ],
    );
    assert_ne!(both.code, Some(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A binary STL of a box `x` × `y` × `z` with its corner at the origin.
fn box_stl(x: f32, y: f32, z: f32) -> Vec<u8> {
    let c = |i: usize| -> [f32; 3] {
        [
            if i & 1 == 1 { x } else { 0.0 },
            if i & 2 == 2 { y } else { 0.0 },
            if i & 4 == 4 { z } else { 0.0 },
        ]
    };
    let faces = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let mut out = vec![0u8; 80];
    out.extend(12u32.to_le_bytes());
    for f in faces {
        for t in [[f[0], f[1], f[2]], [f[0], f[2], f[3]]] {
            out.extend([0u8; 12]);
            for i in t {
                for v in c(i) {
                    out.extend(v.to_le_bytes());
                }
            }
            out.extend([0u8; 2]);
        }
    }
    out
}

#[test]
fn a_model_is_added_placed_changed_listed_and_removed() {
    // docs/specs/stl-relief.md §2, §3, §9
    let dir = temp_dir("models");
    let project = dir.join("p.chipload");
    std::fs::write(dir.join("box.stl"), box_stl(40.0, 20.0, 10.0)).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    run(&["new", "-o", p, "--json"]);
    let added = run(&[
        "model", "add", p, "box.stl", "--width", "80", "--depth", "4", "--at", "5,7", "--json",
    ]);
    assert_eq!(added["model"], json!(1), "{added}");
    assert_eq!(added["size"], json!([40.0, 20.0, 10.0]));
    assert_eq!(added["placed"], json!([80.0, 40.0, 4.0]));
    let set = run(&[
        "model",
        "set",
        p,
        "1",
        "--proportional",
        "--up",
        "-y",
        "--json",
    ]);
    assert_eq!(set["placed"][0], json!(80.0), "{set}");
    let listed = run(&["model", "list", p, "--json"]);
    assert_eq!(listed["models"][0]["up"], json!("-y"), "{listed}");
    assert_eq!(listed["models"][0]["proportional"], json!(true));
    assert_eq!(listed["models"][0]["shapes"].as_array().unwrap().len(), 1);
    // A relief of it, 4 mm deep, with a ball nose: made, planned and checked.
    run(&["model", "set", p, "1", "--depth", "4", "--json"]);
    run(&[
        "set",
        p,
        r#"tools.1={"id":2,"type":"ballnose","diameter":3,"rpm":18000}"#,
        "--json",
    ]);
    let relief = run(&["op", "add", p, "relief", "--model", "1", "--json"]);
    assert_eq!(relief["operations"], json!([0]), "{relief}");
    let got = run(&["get", p, "operations.0", "--json"]);
    assert_eq!(got["value"]["type"], json!("relief"), "{got}");
    assert_eq!(got["value"]["tool"], json!(2), "a ball nose by default");
    assert_eq!(got["value"]["select"]["model"], json!(1));
    let ran = run(&["run", p, "-o", "out.nc", "--json"]);
    assert_eq!(ran["ok"], json!(true), "{ran}");
    // Not an STL: refused, the project left alone.
    std::fs::write(dir.join("bad.stl"), b"not a model").unwrap();
    let bad = chipload(&dir, &["model", "add", p, "bad.stl", "--json"]);
    assert_eq!(bad.code, Some(1), "{}", bad.stdout);
    assert!(bad.stdout.contains("not an STL file"), "{}", bad.stdout);
    run(&["set", p, "operations=[]", "--json"]);
    run(&["model", "remove", p, "1", "--json"]);
    let listed = run(&["model", "list", p, "--json"]);
    assert_eq!(listed["models"], json!([]));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Layer rules (docs/specs/fewer-clicks.md §4): styles with a layer pattern add their
/// operations on import, or by `style apply`, the same either way; `--no-rules` skips them.
#[test]
fn layer_rules_apply_on_import_and_on_demand_alike() {
    let dir = temp_dir("rules");
    std::fs::copy(corpus("dxf/simple_part.dxf"), dir.join("part.dxf")).unwrap();
    let ok = |args: &[&str]| {
        let mut all = args.to_vec();
        all.push("--json");
        let value = json_of(&chipload(&dir, &all), &all);
        assert_eq!(value["ok"], json!(true), "{all:?}: {value}");
        value
    };
    ok(&["tool", "add", "6 mm", "--diameter", "6", "--rpm", "18000"]);
    let import = |out: &str, extra: &[&str]| {
        let mut args = vec!["import", "part.dxf", "-o", out, "--tools", "6 mm"];
        args.extend_from_slice(extra);
        ok(&args)
    };
    import("by-hand.chipload", &[]);
    ok(&[
        "op",
        "add",
        "by-hand.chipload",
        "profile",
        "--layer",
        "CUT_OUTSIDE",
        "--through",
    ]);
    ok(&[
        "op",
        "add",
        "by-hand.chipload",
        "pocket",
        "--layer",
        "HOLES",
    ]);
    ok(&[
        "style",
        "save",
        "by-hand.chipload",
        "--op",
        "1",
        "--name",
        "Cut out",
    ]);
    ok(&[
        "style",
        "save",
        "by-hand.chipload",
        "--op",
        "2",
        "--name",
        "Clear",
    ]);
    ok(&["style", "set", "Cut out", "--layer", "cut*"]);
    ok(&["style", "set", "Clear", "--layer", "HOLE?"]);
    let ruled = import("ruled.chipload", &[]);
    assert_eq!(ruled["rules"]["added"], json!(2), "{ruled}");
    let plain = import("plain.chipload", &["--no-rules"]);
    assert_eq!(plain.get("rules"), None);
    // A dry run writes nothing.
    let dry = ok(&["style", "apply", "plain.chipload", "--dry-run"]);
    assert_eq!(dry["rules"]["added"], json!(2));
    assert!(dry["written"].as_array().unwrap().is_empty());
    let applied = ok(&["style", "apply", "plain.chipload"]);
    assert_eq!(applied["rules"]["added"], json!(2));
    let gcode = |project: &str, out: &str| {
        ok(&["run", project, "-o", out, "--no-sheet"]);
        std::fs::read_to_string(dir.join(out)).unwrap()
    };
    assert_eq!(
        gcode("ruled.chipload", "ruled.nc"),
        gcode("plain.chipload", "plain.nc")
    );
    // Applied again: nothing more.
    let again = ok(&["style", "apply", "plain.chipload"]);
    assert_eq!(again["rules"]["added"], json!(0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_setup_is_cut_in_pieces_changed_and_made_one_board_again() {
    // docs/specs/pieces.md §10
    let dir = temp_dir("pieces");
    let project = dir.join("p.chipload");
    std::fs::copy(corpus("jobs/v22/two_parts.chipload"), &project).unwrap();
    let p = project.to_str().unwrap();
    let run = |args: &[&str]| json_of(&chipload(&dir, args), args);
    // Pieces don't take instances yet (§11).
    let refused = chipload(
        &dir,
        &["setup", "pieces", p, "--board", "600x400", "--json"],
    );
    assert_eq!(refused.code, Some(1), "{}", refused.stdout);
    assert!(refused.stdout.contains("instances"), "{}", refused.stdout);
    run(&["copies", p, "--part", "2", "--off", "--json"]);
    // Without a board size, the machine's travel.
    run(&["setup", "pieces", p, "--json"]);
    let board = run(&["get", p, "setups.0.pieces.board", "--json"]);
    assert_eq!(board["value"], json!({"x": 800.0, "y": 600.0}), "{board}");
    run(&["setup", "pieces", p, "--board", "600x400", "--json"]);
    let pieces = run(&["get", p, "setups.0.pieces", "--json"])["value"].clone();
    assert_eq!(
        pieces,
        json!({"board": {"x": 600.0, "y": 400.0}, "grid": null, "joint": "knobs",
               "size": 30.0, "spacing": 120.0, "clearance": 0.2,
               "shift_x": [], "shift_y": []})
    );
    // A new joint takes its own defaults; a seam shift fills the seams before it with 0.
    run(&[
        "setup",
        "pieces",
        p,
        "--joint",
        "fingers",
        "--grid",
        "3x2",
        "--shift-x",
        "2=15",
        "--json",
    ]);
    let listed = run(&["setup", "list", p, "--json"]);
    let pieces = &listed["setups"][0]["pieces"];
    assert_eq!(pieces["joint"], json!("fingers"));
    assert_eq!(pieces["size"], json!(15.0));
    assert_eq!(pieces["spacing"], json!(60.0));
    assert_eq!(pieces["grid"], json!({"columns": 3, "rows": 2}));
    assert_eq!(pieces["shift_x"], json!([0.0, 15.0]));
    // A third seam between three columns doesn't exist.
    let refused = chipload(&dir, &["setup", "pieces", p, "--shift-x", "3=1", "--json"]);
    assert_eq!(refused.code, Some(1), "{}", refused.stdout);
    assert!(
        refused.stdout.contains("setups.0.pieces.shift_x"),
        "{}",
        refused.stdout
    );
    // Joints closer than two sizes are refused.
    let refused = chipload(&dir, &["setup", "pieces", p, "--spacing", "20", "--json"]);
    assert_eq!(refused.code, Some(1), "{}", refused.stdout);
    run(&["setup", "pieces", p, "--off", "--json"]);
    let off = run(&["get", p, "setups.0.pieces", "--json"]);
    assert_eq!(off["value"], Value::Null, "{off}");
    std::fs::remove_dir_all(&dir).unwrap();
}
