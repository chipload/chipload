// SPDX-License-Identifier: GPL-3.0-or-later
//! The built-in fonts and merged letter outlines (docs/specs/more-fonts.md §6).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use chipload_job::{Job, Operation, PocketOp, Selector, Tool, ToolType, VcarveOp};
use chipload_pipeline::fonts::BuiltinOnly;
use chipload_pipeline::texts::{NewText, add_text, lettering};
use chipload_pipeline::{empty_project, run_job};
use chipload_text::{FONTS, Layout, letters};

fn tool(id: i64, kind: ToolType, diameter: f64) -> Tool {
    Tool {
        id,
        name: None,
        library_uid: None,
        kind,
        diameter,
        flutes: Some(2),
        center_cutting: Some(true),
        rpm: Some(18000.0),
        angle: (kind == ToolType::Vbit).then(|| 60.0_f64.to_radians()),
        tip_diameter: (kind == ToolType::Vbit).then_some(0.2),
        corner_radius: None,
    }
}

/// A project with one text in `font` and the two tools: a V-bit (2) and a 0.6 mm endmill (3).
fn written(text: &str, font: &str, line_spacing: f64) -> Job {
    let mut new = NewText::new(text, 15.0);
    new.font = font;
    new.x = 10.0;
    new.y = 10.0;
    new.line_spacing = line_spacing;
    let (mut job, _) =
        add_text(&empty_project(), new, &BuiltinOnly).unwrap_or_else(|e| panic!("{font}: {e}"));
    job.tools.push(tool(2, ToolType::Vbit, 12.7));
    job.tools.push(tool(3, ToolType::Endmill, 0.6));
    job
}

/// The built-in fonts whose letters are closed outlines.
fn outline_fonts() -> impl Iterator<Item = &'static chipload_text::BuiltinFont> {
    FONTS.iter().filter(|f| !f.single_line())
}

fn text_select() -> Selector {
    Selector::of(chipload_job::Source::Text(1))
}

fn vcarve() -> Operation {
    Operation::Vcarve(VcarveOp {
        material: None,
        name: "Carve".into(),
        enabled: true,
        part: 1,
        select: text_select(),
        tool: 2,
        start_depth: 0.0,
        end_depth: 2.0,
        passes: 1,
        step_down: None,
        ignore_kinks_deg: 0.0,
        plug: None,
        feed: 1200.0,
        plunge_feed: 400.0,
        floor: None,
    })
}

#[test]
fn every_font_v_carves_a_sentence_also_on_lines_that_overlap() {
    // The outline fonts (a single-line font's open strokes are cut with a follow path).
    assert_eq!(outline_fonts().count(), 21);
    // Also on lines 0.7 capital heights apart, where letters of different lines overlap and
    // are merged, and strokes narrow fast beside wide ones (docs/specs/more-fonts.md §6).
    let mut failed = Vec::new();
    for spacing in [1.4, 0.7] {
        for font in outline_fonts() {
            // The Arabic fonts write Arabic (docs/specs/arabic-text.md §8).
            let sentence = if font.style == chipload_text::Style::Arabic {
                "مرحبا بكم\nهاتف 0123 456"
            } else {
                "Maker Space Oak\nIron & Ash 1926"
            };
            let mut job = written(sentence, font.name, spacing);
            job.operations.push(vcarve());
            if let Err(e) = run_job(&job) {
                failed.push(format!("{} at {spacing}: {e}", font.name));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn every_font_pockets_a_sentence_on_lines_that_overlap() {
    // Lines 0.7 capital heights apart: descenders reach into the line below, so letters of
    // different lines overlap too, and are merged. A pocket refuses outlines that cross.
    let mut failed = Vec::new();
    for font in outline_fonts() {
        let mut job = written("Maker Space Oak\nIron & Ash 1926", font.name, 0.7);
        job.operations.push(pocket());
        if let Err(e) = run_job(&job) {
            failed.push(format!("{}: {e}", font.name));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

fn pocket() -> Operation {
    Operation::Pocket(PocketOp {
        material: None,
        name: "Letters".into(),
        enabled: true,
        part: 1,
        select: text_select(),
        tool: 3,
        start_depth: 0.0,
        end_depth: 1.0,
        through: None,
        clearance: 0.0,
        step_down: 1.0,
        stepover: 0.4,
        slot_feed: None,
        slot_step_down: None,
        direction: chipload_job::Direction::Climb,
        feed: 600.0,
        plunge_feed: 200.0,
        entry: chipload_job::Entry::Plunge {},
        starts: Vec::new(),
        lead: None,
        corners: None,
        corner_choices: Vec::new(),
        rest: None,
        rest_passes: Vec::new(),
        finish: None,
    })
}

#[test]
fn a_script_word_is_pocketed_as_one_shape() {
    let mut job = written("Oak", "Satisfy", 1.4);
    // The letters of "Oak" are joined: one outline round the word, with the holes of O and a.
    let outlines = job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.text() == Some(1))
        .count();
    assert!(outlines <= 4, "{outlines} shapes");
    job.operations.push(pocket());
    run_job(&job).unwrap();
}

#[test]
fn letters_that_overlap_nothing_are_kept_exactly() {
    // FreeSans "HELLO": no letter overlaps another, so the outlines are the font's own.
    let job = written("HELLO", "FreeSans", 1.4);
    let text = &job.drawing.texts[0].clone();
    let merged = lettering(&job, text, &BuiltinOnly).unwrap();
    let raw = letters(&Layout {
        text: "HELLO",
        font: "FreeSans",
        height: 15.0,
        spacing: 0.0,
        line_spacing: 1.4,
        align: chipload_text::Align::Left,
    })
    .unwrap();
    assert_eq!(merged.outlines, raw.outlines);
    assert_eq!(merged.letter, raw.letter);
}

#[test]
fn smokum_pockets_with_a_small_tool() {
    // Smokum's "n" has a sharp notch where its shoulder meets the stem, an arc running into
    // a line: the offset library returned nothing when shrinking it by 0.05 to 0.3 mm and
    // lost parts at other distances, so the pocket said "tool does not fit" or "offsets are
    // not nested" (docs/specs/offset-retry.md §8).
    for diameter in [0.3, 0.6, 1.0, 2.0] {
        let mut job = written("n", "Smokum", 1.4);
        job.tools[2].diameter = diameter;
        job.operations.push(pocket());
        run_job(&job).unwrap_or_else(|e| panic!("{diameter} mm: {e}"));
    }
}
