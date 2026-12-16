// SPDX-License-Identifier: GPL-3.0-or-later
//! Schema migrations. Each step upgrades version N to N+1 and is a pure function (no I/O,
//! no clock). Their effect must never change: frozen samples in tests/corpus/jobs depend on it.
//! Versions before projects (1-3) were never released and are refused (decision 2026-10-10).

use serde_json::{Map, Value};

use crate::JobError;
use chipload_core::tolerances::DEPTH_TOL_MM;

use crate::models::{CURRENT_VERSION, MAX_VCARVE_PASSES, OLDEST_VERSION};

type Migration = fn(Value) -> Result<Value, String>;

/// `MIGRATIONS[n - OLDEST_VERSION]` upgrades version n to n + 1.
const MIGRATIONS: [Migration; 41] = [
    v4_to_v5, v5_to_v6, v6_to_v7, v7_to_v8, v8_to_v9, v9_to_v10, v10_to_v11, v11_to_v12,
    v12_to_v13, v13_to_v14, v14_to_v15, v15_to_v16, v16_to_v17, v17_to_v18, v18_to_v19, v19_to_v20,
    v20_to_v21, v21_to_v22, v22_to_v23, v23_to_v24, v24_to_v25, v25_to_v26, v26_to_v27, v27_to_v28,
    v28_to_v29, v29_to_v30, v30_to_v31, v31_to_v32, v32_to_v33, v33_to_v34, v34_to_v35, v35_to_v36,
    v36_to_v37, v37_to_v38, v38_to_v39, v39_to_v40, v40_to_v41, v41_to_v42, v42_to_v43, v43_to_v44,
    v44_to_v45,
];

/// Apply migrations step by step. Missing, non-integer (including `true`) and newer versions
/// are refused, as are versions older than [`OLDEST_VERSION`] and files a migration can't
/// carry forward without changing what they mean.
pub fn migrate(mut data: Value) -> Result<Value, JobError> {
    let raw = data.get("schema_version").cloned();
    let version = match raw.as_ref().and_then(Value::as_i64) {
        // as_i64 is None for floats, bools and strings.
        Some(v) if (OLDEST_VERSION..=CURRENT_VERSION).contains(&v) => v,
        Some(v) if (1..OLDEST_VERSION).contains(&v) => {
            return Err(JobError::TooOld { found: v });
        }
        _ => {
            return Err(JobError::UnsupportedVersion {
                found: describe(raw.as_ref()),
                current: CURRENT_VERSION,
            });
        }
    };
    for step in version..CURRENT_VERSION {
        let index = usize::try_from(step - OLDEST_VERSION).unwrap_or(usize::MAX);
        let Some(migration) = MIGRATIONS.get(index) else {
            return Err(JobError::UnsupportedVersion {
                found: step.to_string(),
                current: CURRENT_VERSION,
            });
        };
        data = migration(data).map_err(|reason| JobError::CannotMigrate { from: step, reason })?;
    }
    Ok(data)
}

/// The version as found in the file, for the error message.
fn describe(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "missing".into(),
        Some(other) => other.to_string(),
    }
}

fn operations_mut(data: &mut Value) -> Vec<&mut Map<String, Value>> {
    match data.get_mut("operations") {
        Some(Value::Array(ops)) => ops.iter_mut().filter_map(Value::as_object_mut).collect(),
        _ => Vec::new(),
    }
}

/// v5 adds drawn shapes (circle, rectangle, polyline; docs/specs/drawing-tools.md). A v4
/// file only holds imported `path` shapes, which v5 reads unchanged: nothing to convert.
/// The bump exists so an older Chipload refuses v5 files as "newer" instead of tripping
/// over an unknown shape kind.
fn v4_to_v5(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 5))
}

/// v6 removes what only jobs from before projects used, and the drill operation, which was
/// never implemented (decision 2026-10-10). v5 files write `drawing.external` and
/// `select.handles` as null; those keys are dropped. A file that really uses them, or has a
/// drill operation, is refused: dropping them would change what it means.
fn v5_to_v6(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Object(drawing)) = data.get_mut("drawing") {
        match drawing.remove("external") {
            None | Some(Value::Null) => {}
            Some(_) => {
                return Err(
                    "its drawing is not embedded (a job from before projects); open \
                            it with Chipload 0.3.0, embed the drawing and save it"
                        .into(),
                );
            }
        }
    }
    for (i, op) in operations_mut(&mut data).into_iter().enumerate() {
        if op.get("type").and_then(Value::as_str) == Some("drill") {
            return Err(format!(
                "operation {} is a drill operation, which this version doesn't have",
                i + 1
            ));
        }
        if let Some(Value::Object(select)) = op.get_mut("select") {
            match select.remove("handles") {
                None | Some(Value::Null) => {}
                Some(Value::Array(list)) if list.is_empty() => {}
                Some(_) => {
                    return Err(format!(
                        "operation {} selects DXF handles, which only jobs from before \
                         projects used; open it with Chipload 0.3.0 and save it",
                        i + 1
                    ));
                }
            }
        }
    }
    Ok(set_version(data, 6))
}

/// v7 gives operations a start depth and a clearance and the stock an overcut allowance
/// (docs/specs/depths-and-clearance.md). `depth` becomes `end_depth`; the new values are 0,
/// which is exactly what v6 did: cut from the stock top, on the drawn line plus the tool
/// radius, never below the stock.
fn v6_to_v7(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Object(stock)) = data.get_mut("stock") {
        stock.insert("max_overcut".into(), Value::from(0.0));
    }
    for op in operations_mut(&mut data) {
        if let Some(depth) = op.remove("depth") {
            op.insert("end_depth".into(), depth);
        }
        op.insert("start_depth".into(), Value::from(0.0));
        op.insert("clearance".into(), Value::from(0.0));
    }
    Ok(set_version(data, 7))
}

/// v8 records where the imported drawing is placed (docs/specs/drawing-placement.md). A v7
/// drawing is where its DXF has it: placement (0, 0). Nothing moves.
fn v7_to_v8(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Object(drawing)) = data.get_mut("drawing")
        && let Some(Value::Object(source)) = drawing.get_mut("source")
    {
        let mut placement = Map::new();
        placement.insert("dx".into(), Value::from(0.0));
        placement.insert("dy".into(), Value::from(0.0));
        source.insert("placement".into(), Value::Object(placement));
    }
    Ok(set_version(data, 8))
}

/// v9 lets the imported drawing be turned in 90° steps (docs/specs/drawing-rotation.md). A
/// v8 placement is a move only: 0 turns. Nothing moves.
fn v8_to_v9(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Object(drawing)) = data.get_mut("drawing")
        && let Some(Value::Object(source)) = drawing.get_mut("source")
        && let Some(Value::Object(placement)) = source.get_mut("placement")
    {
        placement.insert("quarter_turns".into(), Value::from(0));
    }
    Ok(set_version(data, 9))
}

/// v10 adds the V-carve operation and a V-bit's `angle` and `tip_diameter`
/// (docs/specs/v-carve.md §9), all optional: a v9 file reads unchanged, and its V-bits get no
/// angle (unknown, never guessed). The bump makes an older Chipload refuse v10 files as
/// "newer" instead of as "unknown field".
fn v9_to_v10(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 10))
}

/// v11 lets the imported drawing be scaled (docs/specs/drawing-scale.md). A v10 placement
/// has no scale: 1. Nothing moves or changes size.
fn v10_to_v11(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Object(drawing)) = data.get_mut("drawing")
        && let Some(Value::Object(source)) = drawing.get_mut("source")
        && let Some(Value::Object(placement)) = source.get_mut("placement")
    {
        placement.insert("scale".into(), Value::from(1.0));
    }
    Ok(set_version(data, 11))
}

/// 11 -> 12: the machine's tool change setting (docs/specs/tool-per-operation.md §3.3).
/// Older files wrote one file per tool group, or refused several tools: "files" keeps that.
fn v11_to_v12(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Object(machine)) = data.get_mut("machine") {
        machine.insert("tool_change".into(), Value::from("files"));
    }
    Ok(set_version(data, 12))
}

/// v13: adaptive pockets cut the pocket's `stepover` wide, and the strategy's own `load` goes
/// (docs/specs/adaptive-fronts.md §5). The stepover becomes the load, so the cut stays as
/// wide as it was: the old stepover was unused by adaptive.
fn v12_to_v13(mut data: Value) -> Result<Value, String> {
    for (i, op) in operations_mut(&mut data).into_iter().enumerate() {
        let Some(Value::Object(strategy)) = op.get_mut("strategy") else {
            continue;
        };
        if strategy.get("type").and_then(Value::as_str) != Some("adaptive") {
            continue;
        }
        let Some(load) = strategy.remove("load").as_ref().and_then(Value::as_f64) else {
            return Err(format!(
                "operations.{i}.strategy: adaptive without a numeric load"
            ));
        };
        op.insert("stepover".into(), Value::from(load));
    }
    Ok(set_version(data, 13))
}

/// v14: rings pockets may round the corners of their inner rings
/// (docs/specs/pocket-round-corners.md). Every older pocket had sharp corners: false, so
/// nothing changes.
fn v13_to_v14(mut data: Value) -> Result<Value, String> {
    for op in operations_mut(&mut data) {
        if op.get("type").and_then(Value::as_str) == Some("pocket") {
            op.insert("round_corners".into(), Value::Bool(false));
        }
    }
    Ok(set_version(data, 14))
}

/// 14 -> 15: a machine may carry a copy of a user post-processor (docs/specs/user-posts.md
/// §3). Every older project uses a built-in post by name: null, the same post, the same
/// G-code.
fn v14_to_v15(mut data: Value) -> Result<Value, String> {
    if let Some(machine) = data.get_mut("machine").and_then(Value::as_object_mut) {
        machine.insert("custom_post".into(), Value::Null);
    }
    Ok(set_version(data, 15))
}

/// 15 -> 16: tabs get a flank angle (docs/specs/profile-spiral.md §7). Tabs of a profile
/// that plunges stay straight (90°): the same G-code. A ramped profile can't keep its old
/// toolpath (the back-and-forth ramps after each tab are gone), so its tabs get the
/// default a new one would: 30°, or the ramp angle when the operation's tool is marked not
/// centre-cutting.
fn v15_to_v16(mut data: Value) -> Result<Value, String> {
    let not_centre_cutting: Vec<i64> = match data.get("tools") {
        Some(Value::Array(tools)) => tools
            .iter()
            .filter(|tool| tool.get("center_cutting") == Some(&Value::Bool(false)))
            .filter_map(|tool| tool.get("id").and_then(Value::as_i64))
            .collect(),
        _ => Vec::new(),
    };
    for (i, op) in operations_mut(&mut data).into_iter().enumerate() {
        if op.get("type").and_then(Value::as_str) != Some("profile") {
            continue;
        }
        let entry = op.get("entry");
        let ramp_angle = match entry.and_then(|e| e.get("type")).and_then(Value::as_str) {
            None | Some("plunge") => None,
            Some("ramp") => match entry
                .and_then(|e| e.get("ramp_angle"))
                .and_then(Value::as_f64)
            {
                Some(angle) => Some(angle),
                None => return Err(format!("operations.{i}.entry: a ramp without an angle")),
            },
            Some(other) => {
                return Err(format!(
                    "operations.{i}.entry: a profile can't have a {other} entry"
                ));
            }
        };
        let tool = op.get("tool").and_then(Value::as_i64);
        let Some(Value::Object(tabs)) = op.get_mut("tabs") else {
            continue;
        };
        let flank = match ramp_angle {
            None => std::f64::consts::FRAC_PI_2,
            Some(angle) if tool.is_some_and(|id| not_centre_cutting.contains(&id)) => angle,
            Some(_) => std::f64::consts::PI / 6.0,
        };
        tabs.insert("flank_angle".into(), Value::from(flank));
    }
    Ok(set_version(data, 16))
}

/// 16 -> 17: the follow-path operation (docs/specs/follow-path.md §2). A v16 file has none;
/// the bump makes an older Chipload refuse v17 files as "newer" instead of tripping over an
/// unknown operation type. Nothing changes.
fn v16_to_v17(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 17))
}

/// 17 -> 18: the Holes operation (docs/specs/holes.md §2). A v17 file has none; the bump
/// makes an older Chipload refuse v18 files as "newer" instead of tripping over an unknown
/// operation type. Nothing changes.
fn v17_to_v18(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 18))
}

/// 18 -> 19: pictures traced into shapes (docs/specs/image-trace.md §4). A v18 file has no
/// images: the drawing gets an empty list. The bump makes Chipload 0.14 refuse v19 files as
/// "newer" instead of dropping their images when it saves. Nothing else changes.
fn v18_to_v19(mut data: Value) -> Result<Value, String> {
    let drawing = data
        .get_mut("drawing")
        .and_then(Value::as_object_mut)
        .ok_or("the project has no drawing")?;
    drawing.insert("images".into(), Value::Array(Vec::new()));
    Ok(set_version(data, 19))
}

/// Images are traced as outlines with lines only, as before (docs/specs/image-arcs-centrelines.md
/// §4); their stored shapes don't change.
fn v19_to_v20(mut data: Value) -> Result<Value, String> {
    if let Some(images) = data
        .get_mut("drawing")
        .and_then(|d| d.get_mut("images"))
        .and_then(Value::as_array_mut)
    {
        for image in images.iter_mut().filter_map(Value::as_object_mut) {
            image.insert("trace".into(), Value::from("outline"));
            image.insert("arcs".into(), Value::from(false));
        }
    }
    Ok(set_version(data, 20))
}

/// The project's DXF, if any, becomes DXF 1 of a list, named after its file, and its shapes
/// name it; nothing is hidden (docs/specs/drawing-sources.md §2). Nothing moves.
fn v20_to_v21(mut data: Value) -> Result<Value, String> {
    let drawing = data
        .get_mut("drawing")
        .and_then(Value::as_object_mut)
        .ok_or("the project has no drawing")?;
    let source = drawing.remove("source").unwrap_or(Value::Null);
    let mut dxfs = Vec::new();
    if let Value::Object(mut source) = source {
        let file = source
            .get("file")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        source.insert("id".into(), Value::from(1));
        source.insert("name".into(), Value::from(dxf_name(&file)));
        dxfs.push(Value::Object(source));
        if let Some(shapes) = drawing.get_mut("shapes").and_then(Value::as_array_mut) {
            for shape in shapes.iter_mut().filter_map(Value::as_object_mut) {
                let is_path = shape.get("kind").and_then(Value::as_str) == Some("path");
                let traced = shape.get("image").is_some_and(|i| !i.is_null());
                if is_path && !traced {
                    shape.insert("dxf".into(), Value::from(1));
                }
            }
        }
    }
    drawing.insert("dxfs".into(), Value::Array(dxfs));
    drawing.insert("hidden".into(), Value::Array(Vec::new()));
    Ok(set_version(data, 21))
}

/// v21 -> v22: parts (docs/specs/parts.md §4). One part, "Part 1", holds every operation
/// and takes the job's copies; the copies' `by_part` order is renamed `by_copy`. With one
/// part the cut order is exactly the old one.
fn v21_to_v22(mut data: Value) -> Result<Value, String> {
    let map = data.as_object_mut().ok_or("the project is not an object")?;
    let mut copies = map.remove("copies").unwrap_or(Value::Null);
    if let Some(order) = copies.get_mut("order")
        && order.as_str() == Some("by_part")
    {
        *order = Value::from("by_copy");
    }
    if let Some(operations) = map.get_mut("operations").and_then(Value::as_array_mut) {
        for op in operations.iter_mut().filter_map(Value::as_object_mut) {
            op.insert("part".into(), Value::from(1));
        }
    }
    map.insert(
        "parts".into(),
        serde_json::json!([{"id": 1, "name": "Part 1", "enabled": true, "copies": copies}]),
    );
    map.insert("active_part".into(), Value::Null);
    Ok(set_version(data, 22))
}

/// v23 links project tools and the machine to library entries by uid
/// (docs/specs/library-in-browser.md §2). A named tool or machine gets the uid of its name,
/// the same uid its library entry gets when the library is upgraded, so the link stays.
/// Nothing that cuts reads it.
fn v22_to_v23(mut data: Value) -> Result<Value, String> {
    let map = data.as_object_mut().ok_or("the project is not an object")?;
    let link = |entry: &mut Map<String, Value>| {
        let uid = entry
            .get("name")
            .and_then(Value::as_str)
            .map(crate::library::uid_for_name);
        entry.insert("library_uid".into(), uid.map_or(Value::Null, Value::from));
    };
    if let Some(tools) = map.get_mut("tools").and_then(Value::as_array_mut) {
        for tool in tools.iter_mut().filter_map(Value::as_object_mut) {
            link(tool);
        }
    }
    if let Some(machine) = map.get_mut("machine").and_then(Value::as_object_mut) {
        link(machine);
    }
    Ok(set_version(data, 23))
}

/// v24 turns by any angle (docs/specs/direct-placement.md §3): a DXF's `quarter_turns`
/// becomes `rotation` in degrees (90 each), exact for these multiples of 90, so the
/// drawing stays where it was; each image gets `rotation` 0.
fn v23_to_v24(mut data: Value) -> Result<Value, String> {
    let map = data.as_object_mut().ok_or("the project is not an object")?;
    if let Some(drawing) = map.get_mut("drawing").and_then(Value::as_object_mut) {
        if let Some(dxfs) = drawing.get_mut("dxfs").and_then(Value::as_array_mut) {
            for dxf in dxfs.iter_mut().filter_map(Value::as_object_mut) {
                let Some(placement) = dxf.get_mut("placement").and_then(Value::as_object_mut)
                else {
                    continue;
                };
                let turns = match placement.remove("quarter_turns") {
                    None => 0,
                    Some(turns) => turns
                        .as_u64()
                        .filter(|t| *t <= 3)
                        .ok_or_else(|| format!("quarter_turns must be 0 to 3, got {turns}"))?,
                };
                // 0, 90, 180 or 270: exact as a float.
                placement.insert("rotation".into(), Value::from(90.0 * turns as f64));
            }
        }
        if let Some(images) = drawing.get_mut("images").and_then(Value::as_array_mut) {
            for image in images.iter_mut().filter_map(Value::as_object_mut) {
                image.insert("rotation".into(), Value::from(0.0));
            }
        }
    }
    Ok(set_version(data, 24))
}

/// v25 rounds rectangle corners (docs/specs/rectangle-corner-radius.md §3): every drawn
/// rectangle gets `corner_radius` 0, sharp as it was.
fn v24_to_v25(mut data: Value) -> Result<Value, String> {
    let map = data.as_object_mut().ok_or("the project is not an object")?;
    if let Some(shapes) = map
        .get_mut("drawing")
        .and_then(|d| d.get_mut("shapes"))
        .and_then(Value::as_array_mut)
    {
        for shape in shapes.iter_mut().filter_map(Value::as_object_mut) {
            if shape.get("kind").and_then(Value::as_str) == Some("rectangle") {
                shape.insert("corner_radius".into(), Value::from(0.0));
            }
        }
    }
    Ok(set_version(data, 25))
}

/// v26 takes the clearing settings off pockets (decision 2026-10-15, docs/specs/pocket.md
/// as built): `keep_tool_down` (the tool now always stays down where the verified link is
/// safe), `round_corners` (inner rings are always rounded) and `strategy` (rings is the
/// one way; a pocket still marked trochoidal or adaptive, which couldn't generate since
/// 0.14, becomes a rings pocket). This changes what a project with those settings off
/// cuts: the same rings, with links and rounded corners.
fn v25_to_v26(mut data: Value) -> Result<Value, String> {
    for op in operations_mut(&mut data) {
        if op.get("type").and_then(Value::as_str) == Some("pocket") {
            op.remove("keep_tool_down");
            op.remove("round_corners");
            op.remove("strategy");
        }
    }
    Ok(set_version(data, 26))
}

/// 26 -> 27: a profile always spirals down (docs/specs/profile-always-spiral.md §2). Its
/// `entry` becomes `ramp_angle`: a ramp keeps its angle, a plunge (or no entry) gets the
/// default 3°, as does a helix, which a profile could never cut. Its `lead` is dropped: with
/// a spiral it was one lead-in at the start depth. Pockets and follow paths keep theirs.
fn v26_to_v27(mut data: Value) -> Result<Value, String> {
    for (i, op) in operations_mut(&mut data).into_iter().enumerate() {
        if op.get("type").and_then(Value::as_str) != Some("profile") {
            continue;
        }
        let entry = op.remove("entry");
        let ramp_angle = match entry
            .as_ref()
            .and_then(|e| e.get("type"))
            .and_then(Value::as_str)
        {
            None | Some("plunge") => crate::models::DEFAULT_RAMP_ANGLE_RAD,
            Some("ramp" | "helix") => entry
                .as_ref()
                .and_then(|e| e.get("ramp_angle"))
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("operations.{i}.entry: a ramp without an angle"))?,
            Some(other) => {
                return Err(format!(
                    "operations.{i}.entry: a profile can't have a {other} entry"
                ));
            }
        };
        op.insert("ramp_angle".into(), Value::from(ramp_angle));
        op.remove("lead");
    }
    Ok(set_version(data, 27))
}

/// 27 -> 28: the machine says which units its G-code is in (docs/specs/inch-units.md §4.1).
/// Every older program was written in mm (G21), so that is what it says.
fn v27_to_v28(mut data: Value) -> Result<Value, String> {
    let Some(Value::Object(machine)) = data.get_mut("machine") else {
        return Err("machine: missing".into());
    };
    machine.insert("gcode_units".into(), Value::from("mm"));
    Ok(set_version(data, 28))
}

/// 28 -> 29: a new operation, `surface` (docs/specs/surfacing.md). No older file has one,
/// so only the version changes.
fn v28_to_v29(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 29))
}

/// 29 -> 30: a new drawn shape, `polygon` (docs/specs/drawing-input.md §5). No older file
/// has one, so only the version changes.
fn v29_to_v30(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 30))
}

/// v30 -> v31: drawing files have a format (docs/specs/svg-import.md §2). Every drawing file
/// so far is a DXF.
fn v30_to_v31(mut data: Value) -> Result<Value, String> {
    if let Some(dxfs) = data
        .get_mut("drawing")
        .and_then(|d| d.get_mut("dxfs"))
        .and_then(Value::as_array_mut)
    {
        for dxf in dxfs.iter_mut().filter_map(Value::as_object_mut) {
            dxf.insert("format".into(), Value::from("dxf"));
        }
    }
    Ok(set_version(data, 31))
}

/// v31 -> v32: drawn shapes can be construction geometry (docs/specs/dxf-export.md §B4). No
/// older file has any, so only the version changes; the bump makes an older Chipload refuse
/// a project with guides rather than cut them.
fn v31_to_v32(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 32))
}

/// v32 -> v33: the stock can be centred on the drawing (`origin: "drawing"`,
/// docs/specs/stock-around-drawing.md). Older projects keep their placement, so only the
/// version changes; the bump makes an older Chipload say the file is newer instead of
/// failing on the new value.
fn v32_to_v33(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 33))
}

/// v34 moves the stock and the machine's work zero into setups (docs/specs/setups.md §6):
/// one setup, id 1, "Setup 1", with the old stock and zero, and every part cut in it. A
/// missing work zero was the drawing origin. The program is the same.
fn v33_to_v34(mut data: Value) -> Result<Value, String> {
    let map = data.as_object_mut().ok_or("the project is not an object")?;
    let stock = map.remove("stock").ok_or("the project has no stock")?;
    let zero = map
        .get_mut("machine")
        .and_then(Value::as_object_mut)
        .and_then(|machine| machine.remove("work_zero"))
        .unwrap_or_else(|| serde_json::json!({"at": "drawing_origin"}));
    map.insert(
        "setups".into(),
        serde_json::json!([{
            "id": 1, "name": "Setup 1", "enabled": true, "stock": stock, "work_zero": zero,
        }]),
    );
    map.insert("active_setup".into(), Value::Null);
    if let Some(parts) = map.get_mut("parts").and_then(Value::as_array_mut) {
        for part in parts.iter_mut().filter_map(Value::as_object_mut) {
            part.insert("setup".into(), Value::from(1));
        }
    }
    Ok(set_version(data, 34))
}

/// v35 gives a V-carve a number of depth passes in place of its step down
/// (docs/specs/v-carve.md decision 12): as many passes as the step down cut to the end
/// depth, ⌈(end − start) ÷ step down⌉ (at most 100), one without a step down; none for a
/// step down that was refused (0 or less), so the project is still refused. The passes
/// now each remove the same cross-section instead of going equally deep, so the depths
/// change: with as many passes, none is heavier than the old last one was.
fn v34_to_v35(mut data: Value) -> Result<Value, String> {
    for op in operations_mut(&mut data) {
        if op.get("type").and_then(Value::as_str) != Some("vcarve") {
            continue;
        }
        let number = |key: &str| op.get(key).and_then(Value::as_f64);
        let range = number("end_depth").unwrap_or(0.0) - number("start_depth").unwrap_or(0.0);
        let passes = match op.remove("step_down") {
            None | Some(Value::Null) => 1.0,
            Some(step) => match step.as_f64() {
                Some(step) if step > 0.0 && range > DEPTH_TOL_MM => ((range - DEPTH_TOL_MM) / step)
                    .ceil()
                    .clamp(1.0, f64::from(MAX_VCARVE_PASSES)),
                Some(step) if step > 0.0 => 1.0,
                // A step down that was refused stays refused, as no passes: never a guess.
                _ => 0.0,
            },
        };
        // A whole number from 0 to MAX_VCARVE_PASSES.
        op.insert("passes".into(), Value::from(passes as u32));
    }
    Ok(set_version(data, 35))
}

/// v36: a setup can be the back of another, the same board turned over (`back_of`,
/// docs/specs/two-sided.md §9). No older project has one, so only the version changes; the
/// bump makes an older Chipload refuse a back setup instead of cutting it unmirrored.
fn v35_to_v36(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 36))
}

/// v37: a setup can be cut in pieces, a puzzle of boards joined at seams (`pieces`,
/// docs/specs/pieces.md §10). No older project has one, so only the version changes; the
/// bump makes an older Chipload refuse a project in pieces instead of cutting it as one
/// board, larger than the boards it is meant for.
fn v36_to_v37(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 37))
}

/// v38: a part's grid of copies becomes its instances (docs/specs/instances.md §6): one
/// per copy but the first, in the grid's cut order (row by row from the bottom left,
/// alternating direction), each numbered as its copy was and moved by its copy's shift,
/// not turned, not mirrored. The copies' order moves into the part: `by_copy` becomes
/// `by_instance`. Cut in the same order at the same places, the G-code is unchanged.
fn v37_to_v38(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Array(parts)) = data.get_mut("parts") {
        for part in parts.iter_mut().filter_map(Value::as_object_mut) {
            let copies = part.remove("copies").unwrap_or(Value::Null);
            let (instances, order) = match copies {
                Value::Null => (Vec::new(), "by_operation"),
                Value::Object(grid) => {
                    let count = |key: &str| -> Result<u32, String> {
                        grid.get(key)
                            .and_then(Value::as_u64)
                            .and_then(|n| u32::try_from(n).ok())
                            .ok_or_else(|| format!("copies.{key} is not a whole number"))
                    };
                    let pitch = |key: &str| -> Result<f64, String> {
                        grid.get(key)
                            .and_then(Value::as_f64)
                            .ok_or_else(|| format!("copies.{key} is not a number"))
                    };
                    let (columns, rows) = (count("columns")?, count("rows")?);
                    if u64::from(columns) * u64::from(rows) > u64::from(crate::models::MAX_COPIES) {
                        return Err(format!("{columns} × {rows} copies are more than allowed"));
                    }
                    let (dx, dy) = (pitch("dx")?, pitch("dy")?);
                    let order = match grid.get("order").and_then(Value::as_str) {
                        None | Some("by_operation") => "by_operation",
                        Some("by_copy") => "by_instance",
                        Some(other) => return Err(format!("copies.order {other:?} is unknown")),
                    };
                    let mut list = Vec::new();
                    for row in 0..rows {
                        let mut cols: Vec<u32> = (0..columns).collect();
                        if row % 2 == 1 {
                            cols.reverse();
                        }
                        for column in cols {
                            let number = row * columns + column + 1;
                            if number == 1 {
                                continue;
                            }
                            list.push(serde_json::json!({
                                "id": number,
                                "enabled": true,
                                "mirror": null,
                                "angle": 0.0,
                                "at": [f64::from(column) * dx, f64::from(row) * dy],
                            }));
                        }
                    }
                    (list, order)
                }
                _ => return Err("copies is neither a grid nor null".into()),
            };
            part.insert("instances".into(), Value::Array(instances));
            part.insert("order".into(), Value::from(order));
        }
    }
    Ok(set_version(data, 38))
}

/// v39: a part itself is placed as its instances are, turned and moved (`angle`, `at`,
/// docs/specs/part-placement.md §8). Every part is given angle 0 and at (0, 0): cut where
/// drawn, as before. The bump makes an older Chipload refuse a placed part instead of
/// cutting it where it is drawn.
fn v38_to_v39(mut data: Value) -> Result<Value, String> {
    if let Some(Value::Array(parts)) = data.get_mut("parts") {
        for part in parts.iter_mut().filter_map(Value::as_object_mut) {
            part.insert("angle".into(), Value::from(0.0));
            part.insert("at".into(), serde_json::json!([0.0, 0.0]));
        }
    }
    Ok(set_version(data, 39))
}

/// v40: a surface faces the whole board (no shapes) or a part's selected shapes grown by a
/// margin (`select`, `margin`, docs/specs/surface-levels.md §4). Every older surface faced
/// the whole board: it gets no shapes, so it stays a board surface, cut as before, and a
/// margin of its tool's radius (the default, used only once shapes are chosen). The bump
/// makes an older Chipload refuse a part surface instead of facing the whole board.
fn v39_to_v40(mut data: Value) -> Result<Value, String> {
    let radii: Vec<(i64, f64)> = data
        .get("tools")
        .and_then(Value::as_array)
        .map(|tools| {
            tools
                .iter()
                .filter_map(|t| Some((t.get("id")?.as_i64()?, t.get("diameter")?.as_f64()? / 2.0)))
                .collect()
        })
        .unwrap_or_default();
    if let Some(Value::Array(ops)) = data.get_mut("operations") {
        for op in ops.iter_mut().filter_map(Value::as_object_mut) {
            if op.get("type").and_then(Value::as_str) != Some("surface") {
                continue;
            }
            let tool = op.get("tool").and_then(Value::as_i64);
            let radius = radii
                .iter()
                .find(|(id, _)| Some(*id) == tool)
                .map(|(_, r)| *r)
                .ok_or("a surface's tool is not in the project")?;
            op.insert(
                "select".into(),
                serde_json::json!({"layer": null, "shapes": null}),
            );
            op.insert("margin".into(), Value::from(radius));
        }
    }
    Ok(set_version(data, 40))
}

/// v45: a negative corner radius is a cove, the corner cut away by an arc centred on it
/// (docs/specs/coves-segments-anchors.md §1.2). Schema 44 refused negative radii, so no
/// older file has one: nothing changes in the data. The bump makes an older Chipload say
/// the file is from a newer version, rather than refuse the radius as below 0.
fn v44_to_v45(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 45))
}

/// v44: drawn ellipses, a new shape kind (docs/specs/ellipse.md §3), and a picture that
/// isn't traced, `trace: none` (docs/specs/background-pictures.md §3). No older file has
/// either: the bump makes an older Chipload say the file is from a newer version, rather
/// than refuse an unknown kind or value.
fn v43_to_v44(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 44))
}

/// v43: a polyline's corner beside an arc may have a radius
/// (docs/specs/fillet-between-shapes.md §4). No older file has one, since schema 42 refused
/// it: nothing changes in the data. The bump makes an older Chipload say the file is from
/// a newer version, rather than refuse the radius with a complaint about straight sides.
fn v42_to_v43(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 43))
}

/// v42: drawn splines, a new shape kind (docs/specs/splines.md §3). No older file has one:
/// the bump makes an older Chipload say the file is from a newer version, rather than
/// refuse an unknown kind.
fn v41_to_v42(data: Value) -> Result<Value, String> {
    Ok(set_version(data, 42))
}

/// v41: a part is a definition and the setups hold its instances
/// (docs/specs/parts-and-setups.md §5). For each part in the project's order, its setup is
/// given instance 1 from the part's own placement (on, not mirrored: the part's `mirror`
/// stays on the part), then the part's listed instances in their order, each naming the
/// part. `setup`, `angle`, `at` and `instances` leave the part. Every setup is cut as
/// before: its parts in the project's order, each part's instances in the same order.
fn v40_to_v41(mut data: Value) -> Result<Value, String> {
    // A style's operation is migrated alone, in a project without parts or setups.
    let Some(Value::Array(parts)) = data.get_mut("parts") else {
        return Ok(set_version(data, 41));
    };
    let mut placed: Vec<(u64, Value)> = Vec::new();
    for part in parts.iter_mut() {
        let part = part.as_object_mut().ok_or("a part is not an object")?;
        let id = part
            .get("id")
            .and_then(Value::as_u64)
            .ok_or("a part's id is not a whole number")?;
        let setup = part
            .remove("setup")
            .and_then(|s| s.as_u64())
            .ok_or("a part's setup is not a whole number")?;
        let angle = part.remove("angle").unwrap_or(Value::from(0.0));
        let at = part
            .remove("at")
            .unwrap_or_else(|| serde_json::json!([0.0, 0.0]));
        placed.push((
            setup,
            serde_json::json!({
                "part": id, "id": 1, "enabled": true, "mirror": null, "angle": angle, "at": at,
            }),
        ));
        let listed = match part.remove("instances") {
            Some(Value::Array(list)) => list,
            None | Some(Value::Null) => Vec::new(),
            Some(_) => return Err("a part's instances are not a list".into()),
        };
        for instance in listed {
            let Value::Object(mut instance) = instance else {
                return Err("an instance is not an object".into());
            };
            let mut entry = Map::new();
            entry.insert("part".into(), Value::from(id));
            entry.append(&mut instance);
            placed.push((setup, Value::Object(entry)));
        }
    }
    let Some(Value::Array(setups)) = data.get_mut("setups") else {
        return Err("setups is not a list".into());
    };
    for setup in setups.iter_mut() {
        let setup = setup.as_object_mut().ok_or("a setup is not an object")?;
        setup.insert("instances".into(), Value::Array(Vec::new()));
    }
    for (setup, instance) in placed {
        let target = setups
            .iter_mut()
            .filter_map(Value::as_object_mut)
            .find(|s| s.get("id").and_then(Value::as_u64) == Some(setup))
            .ok_or_else(|| format!("a part is in setup {setup}, which is not in setups"))?;
        if let Some(Value::Array(list)) = target.get_mut("instances") {
            list.push(instance);
        }
    }
    Ok(set_version(data, 41))
}

/// A DXF's name from its file: the file's name without its extension.
pub fn dxf_name(file: &str) -> String {
    let stem = std::path::Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim();
    if stem.is_empty() {
        "drawing".into()
    } else {
        stem.to_string()
    }
}

fn set_version(mut data: Value, version: i64) -> Value {
    if let Value::Object(map) = &mut data {
        map.insert("schema_version".into(), Value::from(version));
    }
    data
}
