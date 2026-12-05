// SPDX-License-Identifier: GPL-3.0-or-later
//! A sign in one step (docs/specs/sign-maker.md §3, §6): what *New sign…* makes, that it
//! cuts, and that it keeps cutting when the words change.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use chipload_i18n::Language;
use chipload_job::{Job, Operation, Side, Source};
use chipload_pipeline::fonts::BuiltinOnly;
use chipload_pipeline::frames::follow_frames;
use chipload_pipeline::sign::{SignRequest, SignStyle, add_sign};
use chipload_pipeline::{empty_project, run_setups};
use common::corpus_value;

/// An empty project with the corpus's tools: 1 a 6 mm end mill, 2 a 60° V-bit.
fn project() -> Job {
    let tools = chipload_job::parse_job(corpus_value("jobs/v27/text.chipload"), "test")
        .unwrap()
        .tools;
    let mut job = empty_project();
    job.tools = tools;
    job
}

fn made(request: &SignRequest) -> (Job, chipload_pipeline::sign::SignMade) {
    add_sign(&project(), request, &BuiltinOnly, None, Language::En).unwrap()
}

fn names(job: &Job, ops: &[usize]) -> Vec<String> {
    ops.iter()
        .map(|&i| job.operations[i].name().to_string())
        .collect()
}

#[test]
fn an_engraved_sign_is_letters_borders_edge_and_cut_out_in_that_order() {
    let mut request = SignRequest::new("THE NÄSLUNDS", 2, 1);
    request.edge = Some(2.0);
    let (job, sign) = made(&request);
    assert_eq!(
        names(&job, &sign.operations),
        ["Letters", "Borders", "Edge chamfer", "Cut out"]
    );
    // In order, in the sign's own part, which is active.
    assert!(sign.operations.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(job.active_part, Some(sign.part));
    assert_eq!(job.part(sign.part).unwrap().name, "THE NÄSLUNDS");
    // A new project's empty part became the sign's.
    assert_eq!(job.parts.len(), 1);
    let ops: Vec<&Operation> = sign
        .operations
        .iter()
        .map(|&i| &job.operations[i])
        .collect();
    assert!(ops.iter().all(|op| op.part() == sign.part));
    let Operation::Vcarve(letters) = ops[0] else {
        panic!("{:?}", ops[0]);
    };
    assert_eq!(
        letters.select.source,
        Some(Source::Text(sign.text.unwrap()))
    );
    let vbit = job.tool(2).unwrap().clone();
    let Operation::Path(borders) = ops[1] else {
        panic!();
    };
    assert_eq!(borders.select.shapes, Some(sign.borders.clone()));
    // A groove 2 mm wide: its depth from the V-bit.
    assert!((vbit.vbit_width_at(borders.end_depth).unwrap() - 2.0).abs() < 1e-9);
    let Operation::Chamfer(edge) = ops[2] else {
        panic!("{:?}", ops[2]);
    };
    assert_eq!(edge.select.shapes, Some(vec![sign.outline]));
    // A 2 mm chamfer outside the outline (docs/specs/chamfer.md §6).
    assert_eq!(
        (edge.width, edge.side),
        (2.0, chipload_job::EdgeSide::Outside)
    );
    assert_eq!(edge.tool, 2);
    let Operation::Profile(cut) = ops[3] else {
        panic!();
    };
    assert_eq!(cut.side, Side::Outside);
    assert!(cut.through.is_some() && cut.tabs.is_some());
    assert_eq!(cut.tool, 1);
    // The board fitted round it; the sign grouped; the frame follows the words.
    let stock = job.stock();
    assert_eq!(stock.fit, Some(15.0));
    assert_eq!(stock.thickness, 18.0);
    let group = &job.drawing.groups[0];
    assert_eq!(group.texts, vec![sign.text.unwrap()]);
    assert!(group.shapes.contains(&sign.outline));
    assert_eq!(job.drawing.frames[0].outline, sign.outline);
    // It cuts: every program passes the checker.
    let runs = run_setups(&job, None).unwrap();
    assert_eq!(runs.len(), 1);
}

#[test]
fn new_words_keep_every_operation_cutting_the_sign() {
    let (job, sign) = made(&SignRequest::new("OPEN", 2, 1));
    let mut changed = job.clone();
    changed.drawing.texts[0].text = "OPEN ALL DAY".into();
    let (changed, _) =
        chipload_pipeline::texts::remake(&job, &changed, sign.text.unwrap(), &BuiltinOnly).unwrap();
    let (changed, notes) = follow_frames(changed);
    assert!(notes.is_empty(), "{notes:?}");
    assert!(changed.drawing.frames[0].width > job.drawing.frames[0].width + 50.0);
    assert_eq!(changed.drawing.frames[0].borders, sign.borders);
    run_setups(&changed, None).unwrap();
}

#[test]
fn a_raised_sign_clears_inside_its_border_round_the_letters() {
    let mut request = SignRequest::new("CAFE", 2, 1);
    request.style = SignStyle::Raised;
    request.borders = 2;
    let (job, sign) = made(&request);
    assert_eq!(
        names(&job, &sign.operations),
        ["Background", "Borders", "Cut out"]
    );
    let Operation::Pocket(pocket) = &job.operations[sign.operations[0]] else {
        panic!();
    };
    assert_eq!(pocket.select.source, Some(Source::Group(sign.group)));
    // The group without the outline and the outer border: the innermost line and the
    // letters.
    assert_eq!(pocket.select.exclude, vec![sign.outline, sign.borders[0]]);
    assert_eq!(pocket.end_depth, 3.0);
    assert_eq!(pocket.tool, 1);
    run_setups(&job, None).unwrap();

    // Simulated: a letter's middle stands at the top; between it and the border is 3 mm
    // down.
    let mut one = request.clone();
    one.words = "I".into();
    one.borders = 1;
    let (job, sign) = made(&one);
    let result = chipload_pipeline::run_job(&job).unwrap();
    let sim = chipload_pipeline::simulate::simulate(
        &job,
        &result.program,
        &result.groups,
        Some(0.25),
        &chipload_pipeline::Cancel::new(),
    )
    .unwrap();
    let text = &job.drawing.texts[0];
    let at = |x: f64, y: f64| {
        let i = ((x - sim.origin.0) / sim.cell) as usize;
        let j = ((y - sim.origin.1) / sim.cell) as usize;
        sim.top - sim.height(i, j)
    };
    assert!(at(text.x, text.y).abs() < 1e-6, "{}", at(text.x, text.y));
    let frame = job
        .drawing
        .frames
        .iter()
        .find(|f| f.outline == sign.outline)
        .unwrap();
    // Halfway between the letter's box (the margin is 10 mm) and the border's groove.
    let letters: Vec<u64> = job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.text() == Some(text.id))
        .map(|s| s.id)
        .collect();
    let ((_, _), (x1, _)) = chipload_pipeline::shapes::shapes_bounds(&job, &letters).unwrap();
    assert!(
        (at(x1 + 5.0, text.y) - 3.0).abs() < 1e-6,
        "{}",
        at(x1 + 5.0, text.y)
    );
    assert!(frame.width > 0.0);

    request.borders = 0;
    let err = add_sign(&project(), &request, &BuiltinOnly, None, Language::En).unwrap_err();
    assert!(err.to_string().contains("needs a border"), "{err}");
}

#[test]
fn an_inlay_sign_makes_the_pocket_here_and_the_plug_in_its_own_board() {
    let mut request = SignRequest::new("JO", 2, 1);
    request.style = SignStyle::Inlay;
    request.height = 50.0;
    let (job, sign) = made(&request);
    assert_eq!(
        names(&job, &sign.operations),
        ["Inlay pocket", "Borders", "Cut out"]
    );
    let setup = sign.plug_setup.unwrap();
    assert_eq!(job.setups.len(), 2);
    let plug = job
        .operations
        .iter()
        .find_map(|op| match op {
            Operation::Vcarve(v) if v.plug.is_some() => Some(v),
            _ => None,
        })
        .unwrap();
    assert_eq!(job.setups_of_part(plug.part), [setup]);
    assert_eq!(job.active_part, Some(sign.part));
    assert_eq!(run_setups(&job, None).unwrap().len(), 2);
}

#[test]
fn a_sign_refuses_the_wrong_tools_and_what_the_bit_cant_cut() {
    let request = SignRequest::new("NO", 1, 1);
    let err = add_sign(&project(), &request, &BuiltinOnly, None, Language::En).unwrap_err();
    assert!(err.to_string().contains("isn't a V-bit"), "{err}");
    let request = SignRequest::new("NO", 2, 2);
    let err = add_sign(&project(), &request, &BuiltinOnly, None, Language::En).unwrap_err();
    assert!(err.to_string().contains("isn't an end mill"), "{err}");
    let mut request = SignRequest::new("NO", 2, 1);
    request.edge = Some(8.0);
    let err = add_sign(&project(), &request, &BuiltinOnly, None, Language::En).unwrap_err();
    assert!(err.to_string().contains("chamfer 8 mm wide"), "{err}");
    let request = SignRequest::new("  \n ", 2, 1);
    assert!(add_sign(&project(), &request, &BuiltinOnly, None, Language::En).is_err());
}

#[test]
fn a_sign_in_a_project_with_a_drawing_can_leave_the_board_as_it_is() {
    let mut request = SignRequest::new("A", 2, 1);
    request.board = None;
    let before = project();
    let (job, first) = add_sign(&before, &request, &BuiltinOnly, None, Language::En).unwrap();
    assert_eq!(job.stock(), before.stock());
    // A second sign (on the first until moved): a part of its own, named after it.
    request.words = "B".into();
    let (job, second) = add_sign(&job, &request, &BuiltinOnly, None, Language::En).unwrap();
    assert_ne!(first.part, second.part);
    assert_eq!(job.parts.len(), 2);
    assert_eq!(job.drawing.frames.len(), 2);
}

/// The corpus's traced logo (picture 1, shapes 1-4) with the sign tools.
fn traced() -> Job {
    let mut job =
        chipload_job::parse_job(corpus_value("jobs/v19/image_vcarve.chipload"), "test").unwrap();
    job.operations.clear();
    job.tools = project().tools;
    job
}

#[test]
fn a_sign_round_a_traced_picture_follows_it_and_carves_it_as_the_picture() {
    let job = traced();
    let mut request = SignRequest::new("", 2, 1);
    request.around = vec![1, 2, 3, 4];
    request.edge = Some(1.5);
    let (made_job, sign) = add_sign(&job, &request, &BuiltinOnly, None, Language::En).unwrap();
    assert_eq!(sign.text, None);
    assert!(
        made_job.drawing.texts.len() == job.drawing.texts.len(),
        "no words added"
    );
    assert_eq!(
        names(&made_job, &sign.operations),
        ["Carving", "Borders", "Edge chamfer", "Cut out"]
    );
    let Operation::Vcarve(carve) = &made_job.operations[sign.operations[0]] else {
        panic!();
    };
    // Cut as the picture, so it still is when traced again.
    assert_eq!(carve.select.source, Some(Source::Image(1)));
    assert_eq!(made_job.part(sign.part).unwrap().name, "logo");
    let frame = &made_job.drawing.frames[0];
    assert_eq!(frame.around.as_ref().unwrap().images, vec![1]);
    // The group holds the frame only: a picture's shapes can't be grouped.
    let group = &made_job.drawing.groups[0];
    assert!(group.texts.is_empty() && group.shapes.contains(&sign.outline));
    run_setups(&made_job, None).unwrap();

    // Raised round a picture: refused, with why.
    request.style = SignStyle::Raised;
    let err = add_sign(&job, &request, &BuiltinOnly, None, Language::En).unwrap_err();
    assert!(err.to_string().contains("picture"), "{err}");
}

#[test]
fn a_sign_round_some_of_a_pictures_shapes_leaves_the_others_out_and_a_missing_shape_is_refused() {
    let job = traced();
    let mut request = SignRequest::new("", 2, 1);
    request.around = vec![1, 2];
    let (made_job, sign) = add_sign(&job, &request, &BuiltinOnly, None, Language::En).unwrap();
    let Operation::Vcarve(carve) = &made_job.operations[sign.operations[0]] else {
        panic!();
    };
    assert_eq!(carve.select.source, Some(Source::Image(1)));
    assert_eq!(carve.select.exclude, vec![3, 4]);
    request.around = vec![99];
    assert!(add_sign(&job, &request, &BuiltinOnly, None, Language::En).is_err());
}

#[test]
fn a_raised_sign_round_drawn_shapes_groups_them() {
    let job = project();
    let geometry = chipload_job::Geometry::Circle {
        center: [100.0, 100.0],
        radius: 20.0,
    };
    let (job, circle) = chipload_pipeline::shapes::add_shape(&job, "art", geometry).unwrap();
    let mut request = SignRequest::new("", 2, 1);
    request.around = vec![circle];
    request.style = SignStyle::Raised;
    let (made_job, sign) = add_sign(&job, &request, &BuiltinOnly, None, Language::En).unwrap();
    assert!(made_job.drawing.groups[0].shapes.contains(&circle));
    assert_eq!(made_job.part(sign.part).unwrap().name, "Sign");
    run_setups(&made_job, None).unwrap();
}

/// docs/specs/text-on-arc.md §6: round words with the round frame.
#[test]
fn a_round_sign_puts_its_words_round_the_ring_and_its_frame_round_them() {
    let mut request = SignRequest::new("MAKER SPACE\nEST. 2026\nHELLO", 2, 1);
    request.kind = chipload_pipeline::frames::FrameKind::Oval;
    request.round = true;
    request.height = 12.0;
    let (job, sign) = made(&request);
    let texts = &job.drawing.texts;
    assert_eq!(texts.len(), 3);
    let (top, bottom) = (texts[0].arc.unwrap(), texts[1].arc.unwrap());
    assert_eq!(top.side, chipload_job::ArcSide::Top);
    assert_eq!(bottom.side, chipload_job::ArcSide::Bottom);
    assert_eq!(top.radius, bottom.radius);
    assert!(
        texts[2].arc.is_none(),
        "the third line straight in the middle"
    );
    // The frame is a circle round the ring: its radius the ring's outside and the margin.
    let outline = job
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == sign.outline)
        .unwrap();
    let chipload_job::Geometry::Circle { radius, center } = outline.geometry else {
        panic!("a circle: {:?}", outline.geometry);
    };
    assert!(radius > top.radius + 12.0 / 2.0 + request.margin);
    assert!(
        radius < top.radius + 12.0 + request.margin + 10.0,
        "{radius}"
    );
    assert!((center[0] - texts[0].x).abs() < 1e-6 && (center[1] - texts[0].y).abs() < 1e-6);
    // The letters' operation cuts every text: the group without the frame's lines.
    let Operation::Vcarve(letters) = &job.operations[sign.operations[0]] else {
        panic!("a V-carve first");
    };
    assert!(matches!(letters.select.source, Some(Source::Group(_))));
    run_setups(&job, None).unwrap();
    // A larger radius: the frame follows the ring.
    let mut changed = job.clone();
    if let Some(arc) = changed.drawing.texts[0].arc.as_mut() {
        arc.radius += 10.0;
    }
    let (changed, _) = chipload_pipeline::texts::remake(&job, &changed, 1, &BuiltinOnly).unwrap();
    let (changed, _) = follow_frames(changed);
    let chipload_job::Geometry::Circle { radius: grown, .. } = changed
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == sign.outline)
        .unwrap()
        .geometry
    else {
        panic!("still a circle");
    };
    assert!(grown > radius + 5.0, "{grown} after {radius}");
    // Round words need the round frame.
    let mut square = request.clone();
    square.kind = chipload_pipeline::frames::FrameKind::Rounded;
    let err = add_sign(&project(), &square, &BuiltinOnly, None, Language::En).unwrap_err();
    assert!(err.message().english().contains("oval"));
}

fn outline_size(job: &Job, id: u64) -> (f64, f64) {
    let ((x0, y0), (x1, y1)) = chipload_pipeline::shapes::drawn_box(job, &[id]).unwrap();
    (x1 - x0, y1 - y0)
}

/// docs/specs/sign-size-and-start.md §1: a sign of a fixed size, its letters as high as fit.
#[test]
fn a_fixed_size_sign_has_that_frame_and_the_largest_letters_that_fit() {
    let mut request = SignRequest::new("SMITH", 2, 1);
    request.size = Some((300.0, 100.0));
    let (job, sign) = made(&request);
    let (w, h) = outline_size(&job, sign.outline);
    assert!(
        (w - 300.0).abs() < 1e-6 && (h - 100.0).abs() < 1e-6,
        "{w} × {h}"
    );
    let height = sign.fitted.unwrap();
    assert_eq!(job.drawing.texts[0].height, height);
    assert_eq!(
        (height * 10.0).round() / 10.0,
        height,
        "to 0.1 mm: {height}"
    );
    // At that height the words' box, with the margin, the gap and half the groove round it,
    // fits inside the frame; 0.1 mm higher it reaches past the frame's corner arcs.
    let reach = request.margin + request.gap + request.border_width / 2.0;
    let boxed = |letters: f64| {
        let mut free = SignRequest::new("SMITH", 2, 1);
        free.height = letters;
        let (job, _) = made(&free);
        let ids: Vec<u64> = job
            .drawing
            .shapes
            .iter()
            .filter(|s| s.text().is_some())
            .map(|s| s.id)
            .collect();
        let ((x0, y0), (x1, y1)) = chipload_pipeline::shapes::drawn_box(&job, &ids).unwrap();
        (x1 - x0 + 2.0 * reach, y1 - y0 + 2.0 * reach)
    };
    let (fw, fh) = boxed(height);
    assert!(fw <= 300.0 + 1e-3 && fh <= 100.0 + 1e-3, "{fw} × {fh}");
    // Two lines in the same size: smaller letters.
    let mut two = request.clone();
    two.words = "SMITH\n12".into();
    let (_, sign_two) = made(&two);
    assert!(sign_two.fitted.unwrap() < height);
    run_setups(&job, None).unwrap();
}

/// A wide oval of a fixed size fits the words in itself, not in an oval of the words'
/// own proportions (the user, 2026-12-05: a 100 × 50 oval gave 4.9 mm letters).
#[test]
fn an_oval_of_a_fixed_size_uses_its_width() {
    let mut request = SignRequest::new("Toalett", 2, 1);
    request.kind = chipload_pipeline::frames::FrameKind::Oval;
    request.size = Some((100.0, 50.0));
    let (job, sign) = made(&request);
    let height = sign.fitted.unwrap();
    // An oval drawn round the words and compared with the size allowed 5.9 mm.
    assert!(height > 8.0, "{height}");
    // The words' box, the margin and half the groove round it, inside the innermost border.
    let letters: Vec<u64> = job
        .drawing
        .shapes
        .iter()
        .filter(|s| s.text().is_some())
        .map(|s| s.id)
        .collect();
    let ((x0, y0), (x1, y1)) = chipload_pipeline::shapes::drawn_box(&job, &letters).unwrap();
    let border = *sign.borders.last().unwrap();
    let ((bx0, by0), (bx1, by1)) = chipload_pipeline::shapes::drawn_box(&job, &[border]).unwrap();
    let (a, b) = ((bx1 - bx0) / 2.0, (by1 - by0) / 2.0);
    let (cx, cy) = ((bx0 + bx1) / 2.0, (by0 + by1) / 2.0);
    let reach = request.margin + request.border_width / 2.0;
    let (dx, dy) = ((x1 - x0) / 2.0 + reach, (y1 - y0) / 2.0 + reach);
    // The border is cut as arcs fitted within 0.01 mm.
    let fit = 0.01;
    assert!(((x0 + x1) / 2.0 - cx).abs() < fit && ((y0 + y1) / 2.0 - cy).abs() < fit);
    let (a, b) = (a + fit, b + fit);
    assert!(
        (dx / a).powi(2) + (dy / b).powi(2) <= 1.0,
        "{dx} {dy} in {a} {b}"
    );
    run_setups(&job, None).unwrap();
}

#[test]
fn a_fixed_size_frame_keeps_its_size_when_the_words_change() {
    let mut request = SignRequest::new("OAK", 2, 1);
    request.size = Some((200.0, 80.0));
    let (job, sign) = made(&request);
    let mut changed = job.clone();
    changed.drawing.texts[0].text = "OAK AND ASH".into();
    let (changed, _) = chipload_pipeline::texts::remake(&job, &changed, 1, &BuiltinOnly).unwrap();
    let (changed, _) = follow_frames(changed);
    let (w, h) = outline_size(&changed, sign.outline);
    assert!(
        (w - 200.0).abs() < 1e-6 && (h - 80.0).abs() < 1e-6,
        "{w} × {h}"
    );
}

#[test]
fn a_round_sign_of_a_fixed_size_is_that_circle() {
    let mut request = SignRequest::new("MAKER SPACE\nEST. 2026", 2, 1);
    request.kind = chipload_pipeline::frames::FrameKind::Oval;
    request.round = true;
    request.size = Some((200.0, 200.0));
    let (job, sign) = made(&request);
    let outline = job
        .drawing
        .shapes
        .iter()
        .find(|s| s.id == sign.outline)
        .unwrap();
    let chipload_job::Geometry::Circle { radius, .. } = outline.geometry else {
        panic!("a circle: {:?}", outline.geometry);
    };
    assert!((radius - 100.0).abs() < 1e-6, "{radius}");
    assert!(sign.fitted.unwrap() > 5.0);
    assert!(job.drawing.texts[0].arc.is_some());
}

#[test]
fn a_fixed_size_is_refused_when_nothing_fits_or_it_isnt_round_for_round_words() {
    let refused = |request: &SignRequest| {
        add_sign(&project(), request, &BuiltinOnly, None, Language::En)
            .unwrap_err()
            .message()
            .english()
    };
    let mut request = SignRequest::new("SMITH", 2, 1);
    request.size = Some((0.0, 100.0));
    assert!(refused(&request).contains("greater than 0"));
    request.size = Some((40.0, 30.0));
    request.words = "A VERY LONG NAME FOR SO SMALL A SIGN".into();
    assert!(
        refused(&request).contains("don't fit"),
        "{}",
        refused(&request)
    );
    let mut round = SignRequest::new("TOP\nBOTTOM", 2, 1);
    round.kind = chipload_pipeline::frames::FrameKind::Oval;
    round.round = true;
    round.size = Some((200.0, 150.0));
    assert!(refused(&round).contains("same width and height"));
}

/// docs/specs/single-line-text.md §2: a sign in a single-line font is engraved along its
/// strokes; raised and inlaid ones need outlines.
#[test]
fn a_single_line_sign_engraves_its_words_with_a_follow_path() {
    let mut request = SignRequest::new("WORKSHOP", 2, 1);
    request.font = "Relief SingleLine".into();
    request.height = 12.0;
    request.engrave_depth = 0.8;
    let (job, sign) = made(&request);
    let Operation::Path(letters) = &job.operations[sign.operations[0]] else {
        panic!(
            "a follow path first: {:?}",
            job.operations[sign.operations[0]].name()
        );
    };
    assert_eq!(letters.tool, 2);
    assert_eq!(letters.end_depth, 0.8);
    assert_eq!(letters.name, "Letters");
    run_setups(&job, None).unwrap();
    for style in [SignStyle::Raised, SignStyle::Inlay] {
        let mut other = request.clone();
        other.style = style;
        let err = add_sign(&project(), &other, &BuiltinOnly, None, Language::En).unwrap_err();
        assert!(err.message().english().contains("single-line"), "{style:?}");
    }
    let mut flat = request.clone();
    flat.engrave_depth = 0.0;
    assert!(add_sign(&project(), &flat, &BuiltinOnly, None, Language::En).is_err());
}

/// sign-size-and-start.md §8: a fixed size with the letters' height given, the fit found
/// beside it; taller than fits is allowed.
#[test]
fn a_fixed_size_sign_can_keep_the_height_given() {
    let mut request = SignRequest::new("SMITH", 2, 1);
    request.size = Some((300.0, 100.0));
    let (_, fitted) = made(&request);
    let fits = fitted.fitted.unwrap();
    for height in [fits / 2.0, fits + 10.0] {
        let mut given = request.clone();
        given.height = height;
        given.keep_height = true;
        let (job, sign) = made(&given);
        assert_eq!(job.drawing.texts[0].height, height);
        assert_eq!(sign.fitted, Some(fits));
        let (w, h) = outline_size(&job, sign.outline);
        assert!((w - 300.0).abs() < 1e-6 && (h - 100.0).abs() < 1e-6);
    }
    // Words that fit at no height: still made, at the height given.
    let mut long = request.clone();
    long.words = "A VERY LONG NAME INDEED FOR THIS LITTLE SIGN".into();
    long.size = Some((60.0, 40.0));
    assert!(add_sign(&project(), &long, &BuiltinOnly, None, Language::En).is_err());
    long.keep_height = true;
    long.height = 5.0;
    let (job, sign) = made(&long);
    assert_eq!(sign.fitted, None);
    assert_eq!(job.drawing.texts[0].height, 5.0);
}
