// SPDX-License-Identifier: GPL-3.0-or-later
//! `chipload text …`: text written into shapes for V-carving, pocketing or profiling
//! (docs/specs/text.md §6).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chipload_job::{ArcSide, Job, TextAlign, TextAlong, TextAnchor, TextArc};
use chipload_pipeline::explode::{explode_text, which_text};
use chipload_pipeline::fonts::{ComputerFonts, available};
use chipload_pipeline::library::{fonts_path, settings_dir};
use chipload_pipeline::texts::{
    NewText, TextReport, add_text, font_names, remake, remove_text, text_label, text_size,
    with_anchor,
};
use clap::{Args, Subcommand, ValueEnum};
use serde_json::{Value, json};

use crate::out::Out;
use crate::{load, write_project};

/// The computer's fonts and the settings folder's `fonts` folder
/// (docs/specs/system-fonts.md §2).
pub fn computer_fonts() -> ComputerFonts {
    ComputerFonts::new(settings_dir().map(|dir| fonts_path(&dir)))
}

#[derive(Subcommand)]
pub enum TextAction {
    /// Write a text into shapes on its own layer; prints its id. "\n" in the text starts a
    /// new line.
    Add {
        /// The project (.chipload).
        project: PathBuf,
        /// What it says.
        text: String,
        /// The height of a capital letter, mm.
        #[arg(value_parser = crate::lengths::length, long)]
        height: f64,
        #[command(flatten)]
        settings: Settings,
        /// Where to write the result; default: the project itself.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Change a text (what it says, its font, size, place or turn) and write it again.
    Set {
        /// The project (.chipload).
        project: PathBuf,
        /// The text's id (as `text list` shows it).
        id: u64,
        /// What it says.
        #[arg(long)]
        text: Option<String>,
        /// The height of a capital letter, mm.
        #[arg(value_parser = crate::lengths::length, long)]
        height: Option<f64>,
        #[command(flatten)]
        settings: Settings,
        /// Where to write the result; default: the project itself.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// The project's texts: what they say, font, size, place and shapes.
    List {
        /// The project (.chipload).
        project: PathBuf,
    },
    /// Remove a text and its letters.
    Remove {
        /// The project (.chipload).
        project: PathBuf,
        /// The text's id.
        id: u64,
        /// Where to write the result; default: the project itself.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Turn a text's letters into drawn shapes you can edit; the text goes from the project
    /// (docs/specs/explode-pictures-and-texts.md). Operations keep cutting the same shapes.
    Explode {
        /// The project (.chipload).
        project: PathBuf,
        /// The text's id (as `text list` shows it); not needed when the project has one.
        id: Option<u64>,
        /// Where to write the result; default: the project itself.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// The built-in fonts, then the computer's (and those in the settings folder's `fonts`).
    Fonts,
}

/// How and where the text is written; unset: the default (add) or unchanged (set).
#[derive(Args)]
pub struct Settings {
    /// Where the text's anchor goes: X,Y in mm (default 0,0).
    #[arg(long, value_parser = parse_at, allow_hyphen_values = true)]
    at: Option<(f64, f64)>,
    /// What --at is: the lower-left corner of the text's box (default) or its centre. A
    /// centred text stays centred when it changes. Changed without --at, the text stays
    /// where it is.
    #[arg(long, value_enum)]
    anchor: Option<AnchorArg>,
    /// Turn it about its centre to this angle, degrees counter-clockwise (any angle).
    /// `--at` stays the corner before the turn.
    #[arg(long, allow_hyphen_values = true)]
    rotate: Option<f64>,
    /// A built-in font (`text fonts`; default FreeSans).
    #[arg(long)]
    font: Option<String>,
    /// How the lines line up (default left).
    #[arg(long, value_enum)]
    align: Option<AlignArg>,
    /// Extra space between letters, mm (default 0: the font's own).
    #[arg(value_parser = crate::lengths::length, long, allow_hyphen_values = true)]
    spacing: Option<f64>,
    /// From one line's base to the next, in capital heights (default 1.6).
    #[arg(long)]
    line_spacing: Option<f64>,
    /// The layer for its letters (default "text").
    #[arg(long)]
    layer: Option<String>,
    /// Write it along a circle round --at of this radius, through the letters' middles
    /// (docs/specs/text-on-arc.md); a new text on an arc is centred on its angle unless
    /// --align says otherwise.
    #[arg(value_parser = crate::lengths::length, long, conflicts_with = "straight")]
    arc: Option<f64>,
    /// On an arc: along the top (read clockwise, the default) or the bottom (upright, read
    /// counter-clockwise).
    #[arg(long, value_enum, conflicts_with = "straight")]
    side: Option<SideArg>,
    /// On an arc: where it sits, degrees counter-clockwise from +X (its middle, start or
    /// end as aligned; default 90 on the top, 270 on the bottom).
    #[arg(long, allow_hyphen_values = true, conflicts_with = "straight")]
    angle: Option<f64>,
    /// Write it along drawn shape ID (docs/specs/text-along-shape.md): --at is then the
    /// point it sits nearest to (default: halfway along); centred there unless --align
    /// says otherwise.
    #[arg(long, conflicts_with_all = ["straight", "arc", "side", "angle"])]
    along: Option<u64>,
    /// Along a shape: read against the shape's own direction (true or false).
    #[arg(long, conflicts_with = "straight")]
    reversed: Option<bool>,
    /// Along a shape: how far its line runs to the letters' left of the shape (negative:
    /// to their right).
    #[arg(value_parser = crate::lengths::length, long, allow_hyphen_values = true, conflicts_with = "straight")]
    offset: Option<f64>,
    /// Off the arc or the shape: on straight lines again.
    #[arg(long)]
    straight: bool,
}

/// The text's shape to follow after `settings`: off with --straight or a new arc; --along,
/// --reversed or --offset change it (a text not yet along a shape needs --along).
fn along_after(
    current: Option<TextAlong>,
    settings: &Settings,
) -> Result<Option<TextAlong>, String> {
    if settings.straight || settings.arc.is_some() {
        return Ok(None);
    }
    if settings.along.is_none() && settings.reversed.is_none() && settings.offset.is_none() {
        return Ok(current);
    }
    let shape = match (settings.along, current) {
        (Some(id), _) => id,
        (None, Some(a)) => a.shape,
        (None, None) => {
            return Err(
                "--reversed and --offset are for a text along a shape: give --along ID".into(),
            );
        }
    };
    Ok(Some(TextAlong {
        shape,
        reversed: settings
            .reversed
            .or(current.map(|a| a.reversed))
            .unwrap_or(false),
        offset: settings.offset.or(current.map(|a| a.offset)).unwrap_or(0.0),
    }))
}

#[derive(Clone, Copy, ValueEnum)]
pub enum SideArg {
    Top,
    Bottom,
}

impl From<SideArg> for ArcSide {
    fn from(s: SideArg) -> Self {
        match s {
            SideArg::Top => ArcSide::Top,
            SideArg::Bottom => ArcSide::Bottom,
        }
    }
}

/// The text's arc after `settings`: off with --straight; --arc, --side or --angle change
/// it (a text not yet on an arc needs --arc); else as it was.
fn arc_after(current: Option<TextArc>, settings: &Settings) -> Result<Option<TextArc>, String> {
    if settings.straight {
        return Ok(None);
    }
    if settings.arc.is_none() && settings.side.is_none() && settings.angle.is_none() {
        return Ok(current);
    }
    let radius = match (settings.arc, current) {
        (Some(r), _) => r,
        (None, Some(arc)) => arc.radius,
        (None, None) => {
            return Err("--side and --angle are for a text on an arc: give --arc RADIUS".into());
        }
    };
    let side = settings
        .side
        .map(ArcSide::from)
        .or(current.map(|a| a.side))
        .unwrap_or_default();
    // A new side without --angle sits where that side does.
    let angle = match (settings.angle, current) {
        (Some(a), _) => a,
        (None, Some(arc)) if arc.side == side => arc.angle,
        _ => side.default_angle(),
    };
    Ok(Some(TextArc {
        radius,
        side,
        angle,
    }))
}

#[derive(Clone, Copy, ValueEnum)]
pub enum AlignArg {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum AnchorArg {
    Corner,
    Center,
}

impl From<AnchorArg> for TextAnchor {
    fn from(a: AnchorArg) -> Self {
        match a {
            AnchorArg::Corner => TextAnchor::Corner,
            AnchorArg::Center => TextAnchor::Center,
        }
    }
}

impl From<AlignArg> for TextAlign {
    fn from(a: AlignArg) -> Self {
        match a {
            AlignArg::Left => TextAlign::Left,
            AlignArg::Center => TextAlign::Center,
            AlignArg::Right => TextAlign::Right,
        }
    }
}

fn parse_at(text: &str) -> Result<(f64, f64), String> {
    crate::lengths::point(text).map(|[x, y]| (x, y))
}

/// "\n" typed on the command line starts a new line.
pub(crate) fn lines(text: &str) -> String {
    text.replace("\\n", "\n")
}

/// Degrees in 0 to <360.
fn turned(degrees: f64) -> Result<f64, String> {
    if !degrees.is_finite() {
        return Err(format!("--rotate takes degrees, got {degrees}"));
    }
    let turned = degrees.rem_euclid(360.0);
    Ok(if turned >= 360.0 { 0.0 } else { turned })
}

pub fn text(out: &mut Out, action: TextAction) -> ExitCode {
    match action {
        TextAction::Add {
            project,
            text,
            height,
            settings,
            output,
        } => add(
            out,
            &project,
            &lines(&text),
            height,
            &settings,
            output.as_deref(),
        ),
        TextAction::Set {
            project,
            id,
            text,
            height,
            settings,
            output,
        } => {
            let fonts = computer_fonts();
            let change = |job: &mut Job| -> Result<(), String> {
                let before = job.clone();
                let t = job
                    .drawing
                    .texts
                    .iter_mut()
                    .find(|t| t.id == id)
                    .ok_or_else(|| format!("there is no text {id}"))?;
                if let Some(text) = &text {
                    t.text = lines(text);
                }
                if let Some(height) = height {
                    t.height = height;
                }
                // A new anchor keeps the text where it is, unless --at says where.
                if let Some(anchor) = settings.anchor {
                    let size = text_size(&before, t, &fonts).map_err(|e| e.to_string())?;
                    *t = with_anchor(t, anchor.into(), size);
                }
                if let Some((x, y)) = settings.at {
                    (t.x, t.y) = (x, y);
                }
                if let Some(degrees) = settings.rotate {
                    t.rotation = turned(degrees)?;
                }
                if let Some(font) = &settings.font {
                    t.font = font.clone();
                }
                if let Some(align) = settings.align {
                    t.align = align.into();
                }
                if let Some(spacing) = settings.spacing {
                    t.spacing = spacing;
                }
                if let Some(line_spacing) = settings.line_spacing {
                    t.line_spacing = line_spacing;
                }
                if let Some(layer) = &settings.layer {
                    t.layer = layer.clone();
                }
                t.arc = arc_after(t.arc, &settings)?;
                t.along = along_after(t.along, &settings)?;
                if t.along.is_some() {
                    t.arc = None;
                }
                Ok(())
            };
            set(out, &project, id, change, output.as_deref())
        }
        TextAction::List { project } => list(out, &project),
        TextAction::Explode {
            project,
            id,
            output,
        } => {
            let job = match load(out, &project) {
                Ok(job) => job,
                Err(code) => return code,
            };
            let done = which_text(&job, id).and_then(|id| explode_text(&job, id));
            let (job, report) = match done {
                Ok(done) => done,
                Err(err) => return out.fail(err),
            };
            for line in &report.lines {
                out.line(line.clone());
            }
            out.set("shapes", json!(report.shapes));
            out.set("removed", json!(report.removed));
            write_project(out, &job, output.as_deref().unwrap_or(&project))
        }
        TextAction::Remove {
            project,
            id,
            output,
        } => {
            let job = match load(out, &project) {
                Ok(job) => job,
                Err(code) => return code,
            };
            match remove_text(&job, id) {
                Ok(job) => {
                    out.line(format!("Removed text {id} and its letters."));
                    write_project(out, &job, output.as_deref().unwrap_or(&project))
                }
                Err(err) => out.fail(err),
            }
        }
        TextAction::Fonts => {
            // By style, as the app lists them (docs/specs/more-fonts.md §5), then the
            // computer's (system-fonts.md §7).
            let fonts: Vec<&str> = font_names().collect();
            out.line("Built in:");
            for font in chipload_text::FONTS {
                out.line(format!("  {} ({})", font.name, font.style.name()));
            }
            let computer = computer_fonts().names();
            out.line("On this computer:");
            if computer.is_empty() {
                out.line("  none found");
            }
            for name in &computer {
                out.line(format!("  {name}"));
            }
            out.set("fonts", json!(fonts));
            out.set("computer_fonts", json!(computer));
            out.set(
                "styles",
                json!(
                    chipload_text::FONTS
                        .iter()
                        .map(|f| f.style.name())
                        .collect::<Vec<_>>()
                ),
            );
            ExitCode::SUCCESS
        }
    }
}

fn add(
    out: &mut Out,
    project: &Path,
    text: &str,
    height: f64,
    settings: &Settings,
    output: Option<&Path>,
) -> ExitCode {
    let job = match load(out, project) {
        Ok(job) => job,
        Err(code) => return code,
    };
    let mut new = NewText::new(text, height);
    if let Some((x, y)) = settings.at {
        (new.x, new.y) = (x, y);
    }
    if let Some(anchor) = settings.anchor {
        new.anchor = anchor.into();
    }
    if let Some(degrees) = settings.rotate {
        match turned(degrees) {
            Ok(r) => new.rotation = r,
            Err(err) => return out.fail(err),
        }
    }
    if let Some(font) = &settings.font {
        new.font = font;
    }
    if let Some(align) = settings.align {
        new.align = align.into();
    }
    new.spacing = settings.spacing.unwrap_or(new.spacing);
    new.line_spacing = settings.line_spacing.unwrap_or(new.line_spacing);
    if let Some(layer) = &settings.layer {
        new.layer = layer;
    }
    match arc_after(None, settings) {
        Ok(arc) => new.arc = arc,
        Err(err) => return out.fail(err),
    }
    match along_after(None, settings) {
        Ok(along) => new.along = along,
        Err(err) => return out.fail(err),
    }
    // Along a shape without --at: halfway along it.
    if let Some(along) = new.along
        && settings.at.is_none()
        && let Some((x, y)) = chipload_pipeline::texts_along::halfway(&job, along.shape)
    {
        (new.x, new.y) = (x, y);
    }
    // On an arc the angle is the text's middle unless told otherwise; along a shape, the
    // point.
    if (new.arc.is_some() || new.along.is_some()) && settings.align.is_none() {
        new.align = TextAlign::Center;
    } else if settings.align.is_none() && chipload_text::starts_right_to_left(new.text) {
        // Right to left: its lines line up on the right (docs/specs/arabic-text.md §2).
        new.align = TextAlign::Right;
    }
    match add_text(&job, new, &computer_fonts()) {
        Ok((job, report)) => {
            reported(out, &report);
            write_project(out, &job, output.unwrap_or(project))
        }
        Err(err) => out.fail(err),
    }
}

/// `place --text`: the text's position (its anchor: corner or centre) and turn, and its
/// height; written again, as `text set` does.
pub fn place_text(
    out: &mut Out,
    project: &Path,
    id: u64,
    at: Option<(f64, f64)>,
    rotate: Option<f64>,
    height: Option<f64>,
    output: Option<&Path>,
) -> ExitCode {
    let change = |job: &mut Job| -> Result<(), String> {
        let t = job
            .drawing
            .texts
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| format!("there is no text {id}"))?;
        if let Some((x, y)) = at {
            (t.x, t.y) = (x, y);
        }
        if let Some(degrees) = rotate {
            t.rotation = turned(degrees)?;
        }
        if let Some(height) = height {
            t.height = height;
        }
        Ok(())
    };
    set(out, project, id, change, output)
}

fn set(
    out: &mut Out,
    project: &Path,
    id: u64,
    change: impl Fn(&mut Job) -> Result<(), String>,
    output: Option<&Path>,
) -> ExitCode {
    let mut job = match load(out, project) {
        Ok(job) => job,
        Err(code) => return code,
    };
    let before = job.clone();
    if let Err(err) = change(&mut job) {
        return out.fail(err);
    }
    match remake(&before, &job, id, &computer_fonts()) {
        Ok((job, report)) => {
            reported(out, &report);
            write_project(out, &job, output.unwrap_or(project))
        }
        Err(err) => out.fail(err),
    }
}

fn list(out: &mut Out, project: &Path) -> ExitCode {
    let job = match load(out, project) {
        Ok(job) => job,
        Err(code) => return code,
    };
    if job.drawing.texts.is_empty() {
        out.line("No texts.");
    }
    let fonts = computer_fonts();
    let mut rows = Vec::new();
    for text in &job.drawing.texts {
        let shapes = job
            .drawing
            .shapes
            .iter()
            .filter(|s| s.text() == Some(text.id))
            .count();
        let font_here = available(&text.font, &fonts);
        out.line(format!(
            "{}: {} in {}{}, {} mm high, on layer {}, {} at ({}, {}){}; {shapes} {}",
            text.id,
            text_label(text),
            text.font,
            if font_here {
                ""
            } else {
                " (not on this computer: its letters are kept)"
            },
            mm(text.height),
            text.layer,
            match text.anchor {
                TextAnchor::Corner => "corner",
                TextAnchor::Center => "centre",
            },
            mm(text.x),
            mm(text.y),
            if let Some(arc) = text.arc {
                format!(
                    ", on an arc of radius {} along the {} at {}°",
                    mm(arc.radius),
                    match arc.side {
                        ArcSide::Top => "top",
                        ArcSide::Bottom => "bottom",
                    },
                    chipload_pipeline::placement::degrees_text(arc.angle)
                )
            } else if let Some(along) = text.along {
                format!(
                    ", along shape S{}{}{}",
                    along.shape,
                    if along.reversed { ", reversed" } else { "" },
                    if along.offset == 0.0 {
                        String::new()
                    } else {
                        format!(", {} to its letters' left", mm(along.offset))
                    }
                )
            } else if text.rotation == 0.0 {
                String::new()
            } else {
                format!(
                    ", turned {}°",
                    chipload_pipeline::placement::degrees_text(text.rotation)
                )
            },
            if shapes == 1 { "shape" } else { "shapes" }
        ));
        rows.push(json!({
            "id": text.id,
            "text": text.text,
            "font": text.font,
            "height": text.height,
            "x": text.x,
            "y": text.y,
            "anchor": text.anchor,
            "rotation": text.rotation,
            "align": text.align,
            "spacing": text.spacing,
            "line_spacing": text.line_spacing,
            "layer": text.layer,
            "arc": text.arc,
            "along": text.along,
            "shapes": shapes,
            "font_available": font_here,
        }));
    }
    out.set("texts", Value::Array(rows));
    ExitCode::SUCCESS
}

/// The report: its lines, and as JSON under `text`.
pub fn reported(out: &mut Out, report: &TextReport) {
    for line in &report.lines {
        out.line(line.clone());
    }
    out.set(
        "text",
        json!({
            "id": report.id,
            "shapes": report.shapes,
            "width": report.width,
            "height": report.height,
            "missing": report.missing.iter().collect::<String>(),
        }),
    );
}

/// A length for the listing, mm to a thousandth, without trailing zeros; never "-0".
fn mm(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_string()
    } else {
        text.to_string()
    }
}
