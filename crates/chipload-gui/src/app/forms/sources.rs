// SPDX-License-Identifier: GPL-3.0-or-later
//! The drawing sources' forms: a DXF's placement, a picture's, a text's.

use super::*;

/// A picture's size, place and layer, as edited in its properties.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::app) struct ImagePlace {
    pub width: f64,
    /// The picture's lower-left corner before it is turned (the file's `x`, `y`).
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    pub layer: String,
}

/// An imported DXF's properties (docs/specs/properties-for-tools-and-dxfs.md §3): what it
/// is, its placement, and buttons to update or remove it.
pub(in crate::app) fn dxf_form(ui: &mut egui::Ui, edit: &EditJob, id: u64) -> Option<JobRequest> {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    let drawing = &edit.job.drawing;
    let source = drawing.dxfs.iter().find(|d| d.id == id)?;
    let bbox = chipload_pipeline::placement::dxf_box(&drawing.shapes, id);
    let size = bbox.map(|((x0, y0), (x1, y1))| (x1 - x0, y1 - y0));
    let shapes = drawing
        .shapes
        .iter()
        .filter(|s| s.dxf() == Some(id))
        .count();
    let mut request = None;
    super::browser_row::title_line(ui, crate::icons::Icon::Dxf, None, &source.name);
    crate::app::forms::card(ui, |ui| {
        Grid::new(("dxf-facts", id))
            .num_columns(2)
            .min_col_width(label_width(ui) + ui.spacing().indent)
            .show(ui, |ui| {
                ui.label(t!(ui, "forms-file"));
                ui.label(&source.file);
                ui.end_row();
                ui.label(t!(ui, "forms-units"));
                ui.label(match source.units {
                    Units::Mm => "mm".to_string(),
                    Units::Inch => t!(ui, "forms-dxf-inch"),
                });
                ui.end_row();
                ui.label(t!(ui, "forms-shapes"));
                ui.label(shapes.to_string());
                ui.end_row();
            })
    });
    let summary = size.map_or(String::new(), |(w, h)| {
        format!("{} × {} {len_unit}", len_in(units, w), len_in(units, h))
    });
    let title = t!(ui, "forms-section-placement");
    section(ui, "dxf-place", &title, &summary, |ui| {
        placement_rows(ui, id, source.placement, bbox, &mut request);
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .button(t!(ui, "forms-update-dxf"))
            .on_hover_text(t!(ui, "forms-update-dxf-hover"))
            .clicked()
        {
            request = Some(JobRequest::UpdateDxf(id));
        }
        if ui
            .button(t!(ui, "forms-explode-dxf"))
            .on_hover_text(t!(ui, "forms-explode-dxf-hover"))
            .clicked()
        {
            request = Some(JobRequest::ExplodeDxf(id));
        }
        if ui
            .button(t!(ui, "forms-remove"))
            .on_hover_text(t!(ui, "forms-remove-dxf-hover"))
            .clicked()
        {
            request = Some(JobRequest::RemoveDxf(id));
        }
    });
    request
}

/// A picture's properties (§3b): what it is, then its width, corner and layer. Each change
/// applies when the edit is finished, as one undo step, and traces the picture again.
pub(in crate::app) fn image_form(ui: &mut egui::Ui, edit: &EditJob, id: u64) -> Option<JobRequest> {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    let image = edit.job.drawing.images.iter().find(|i| i.id == id)?;
    let mut request = None;
    super::browser_row::title_line(ui, crate::icons::Icon::Image, None, &image.file);
    // The fields edit a copy kept between frames; it is sent once the edit is finished.
    let key = egui::Id::new(("image-place", id));
    let stored = ImagePlace {
        width: image.width,
        x: image.x,
        y: image.y,
        rotation: image.rotation,
        layer: image.layer.clone(),
    };
    let mut draft: ImagePlace = ui
        .data(|d| d.get_temp::<(ImagePlace, ImagePlace)>(key))
        .filter(|(from, _)| *from == stored)
        .map_or_else(|| stored.clone(), |(_, draft)| draft);
    // The picture's size in pixels, decoded once per picture (not every frame).
    let size_key = egui::Id::new(("image-pixels", id, image.sha256.clone()));
    let pixels: Option<(u32, u32)> = match ui.data(|d| d.get_temp::<Option<(u32, u32)>>(size_key)) {
        Some(known) => known,
        None => {
            let decoded = chipload_pipeline::images::picture_bytes(image)
                .ok()
                .and_then(|bytes| chipload_pipeline::images::decode_picture(&bytes).ok())
                .map(|p| (p.width, p.height));
            ui.data_mut(|d| d.insert_temp(size_key, decoded));
            decoded
        }
    };
    let mut finished = false;
    crate::app::forms::card(ui, |ui| {
        Grid::new(("image-form", id))
            .num_columns(2)
            .min_col_width(label_width(ui) + ui.spacing().indent)
            .show(ui, |ui| {
                if let Some((w, h)) = pixels {
                    ui.label(t!(ui, "forms-picture"));
                    ui.label(t!(ui, "forms-picture-pixels", width = w, height = h));
                    ui.end_row();
                }
                ui.label(t!(ui, "forms-traced-as"));
                ui.label(match image.trace {
                    ImageTrace::Outline => t!(ui, "forms-traced-outlines"),
                    ImageTrace::CentreLine => t!(ui, "forms-traced-centre-lines"),
                    ImageTrace::Untraced => t!(ui, "forms-traced-none"),
                });
                ui.end_row();
                // The picture's height follows from its width; its box is turned with it
                // (docs/specs/direct-placement.md §2).
                let aspect = pixels
                    .filter(|(w, _)| *w > 0)
                    .map_or(1.0, |(w, h)| f64::from(h) / f64::from(w));
                let turned = |d: &ImagePlace| {
                    chipload_pipeline::images::turned_box(
                        d.x,
                        d.y,
                        d.width,
                        d.width * aspect,
                        d.rotation,
                    )
                };
                let ((x0, y0), _) = turned(&draft);
                ui.label(t!(ui, "forms-position")).on_hover_text(t!(
                    ui,
                    "units-text-picture-position-hover",
                    unit = crate::units::unit(ui.ctx())
                ));
                // Moving the box's corner moves the picture's own corner as much.
                let hover = t!(ui, "forms-picture-reset-position");
                finished |= position_cells(ui, (x0, y0), (&mut draft.x, &mut draft.y), &hover);
                ui.end_row();
                ui.label(t!(ui, "forms-rotation"))
                    .on_hover_text(t!(ui, "forms-picture-rotation-hover"));
                // Turning keeps the picture's centre where it is: x, y stay.
                let hover = t!(ui, "forms-picture-reset-rotation");
                finished |= rotation_cells(ui, &mut draft.rotation, &hover);
                ui.end_row();
                ui.label(t!(ui, "forms-width"))
                    .on_hover_text(t!(ui, "forms-picture-width-hover"));
                ui.horizontal(|ui| {
                    let response = ui.add(
                        crate::units::length(&mut draft.width)
                            .range(0.1..=10_000.0)
                            .speed(0.5),
                    );
                    finished |= response.drag_stopped() || response.lost_focus();
                    if pixels.is_some() {
                        let height = format!("{} {len_unit}", len_in(units, draft.width * aspect));
                        ui.weak(t!(ui, "forms-picture-height", height = height));
                    }
                });
                ui.end_row();
                ui.label(t!(ui, "forms-layer"))
                    .on_hover_text(t!(ui, "forms-picture-layer-hover"));
                let response = ui.add(
                    TextEdit::singleline(&mut draft.layer).desired_width(field_width(ui, 160.0)),
                );
                finished |= response.lost_focus();
                ui.end_row();
            })
    });
    if finished && draft != stored {
        request = Some(JobRequest::ImagePlace(id, draft.clone()));
    }
    ui.data_mut(|d| d.insert_temp(key, (stored, draft)));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .button(t!(ui, "forms-trace-settings"))
            .on_hover_text(t!(ui, "forms-trace-settings-hover"))
            .clicked()
        {
            request = Some(JobRequest::TraceSettings(id));
        }
        if ui
            .button(t!(ui, "forms-remove"))
            .on_hover_text(t!(ui, "forms-remove-picture-hover"))
            .clicked()
        {
            request = Some(JobRequest::RemoveImage(id));
        }
    });
    request
}

/// A text's properties (docs/specs/text.md §5): what it says, its font and size, its place
/// and turn, how its lines line up, its layer. Each change applies when the edit is
/// finished, as one undo step, and writes the letters again. `grab`: the text field takes
/// the keyboard (a text just placed).
pub(in crate::app) fn text_form(
    ui: &mut egui::Ui,
    edit: &EditJob,
    id: u64,
    grab: bool,
    fonts: &super::text_fonts::TextFonts,
) -> Option<JobRequest> {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    use chipload_job::{ArcSide, Text, TextAlign, TextAnchor};
    let text = edit.job.drawing.texts.iter().find(|t| t.id == id)?;
    let mut request = None;
    super::browser_row::title_line(
        ui,
        crate::icons::Icon::Text,
        None,
        &chipload_pipeline::texts::text_label(text),
    );
    // The fields edit a copy kept between frames; it is sent once the edit is finished.
    let key = egui::Id::new(("text-draft", id));
    let stored = text.clone();
    let mut draft: Text = ui
        .data(|d| d.get_temp::<(Text, Text)>(key))
        .filter(|(from, _)| *from == stored)
        .map_or_else(|| stored.clone(), |(_, draft)| draft);
    // The box's size before its turn, worked out once per version of the text.
    let size_key = egui::Id::new(("text-size", id));
    let size = match ui
        .data(|d| d.get_temp::<(Text, Option<(f64, f64)>)>(size_key))
        .filter(|(t, _)| *t == stored)
    {
        Some((_, size)) => size,
        // Not worked out while the computer's fonts are still looked for.
        None if fonts.has(&stored.font).is_none() => None,
        None => {
            let size = chipload_pipeline::texts::text_size(&edit.job, &stored, &*fonts.finder).ok();
            ui.data_mut(|d| d.insert_temp(size_key, (stored.clone(), size)));
            size
        }
    };
    // Without its font, only what moves the stored letters can change
    // (docs/specs/system-fonts.md §5).
    let here = fonts.has(&stored.font);
    let letters_editable = here == Some(true);
    match here {
        Some(true) => {}
        Some(false) => {
            let note = t!(ui, "forms-text-font-missing", font = stored.font.as_str());
            ui.add(egui::Label::new(RichText::new(note).color(ui.visuals().warn_fg_color)).wrap());
        }
        None => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak(t!(ui, "forms-fonts-looking"));
            });
        }
    }
    if here == Some(true) && chipload_text::builtin(&stored.font).is_none() {
        super::text_fonts::load_sample(ui.ctx(), &fonts.finder, &stored.font);
    }
    let mut finished = false;
    crate::app::forms::card(ui, |ui| {
        Grid::new(("text-form", id))
            .num_columns(2)
            .min_col_width(label_width(ui) + ui.spacing().indent)
            .show(ui, |ui| {
                ui.label(t!(ui, "forms-text"))
                    .on_hover_text(t!(ui, "forms-text-hover"));
                let response = ui.add_enabled(
                    letters_editable,
                    TextEdit::multiline(&mut draft.text)
                        .desired_rows(2)
                        .desired_width(field_width(ui, 220.0)),
                );
                if grab {
                    response.request_focus();
                }
                finished |= response.lost_focus();
                // Words that now read right to left line up on the right, unless the
                // alignment was chosen (docs/specs/arabic-text.md §2).
                if response.lost_focus()
                    && draft.align == TextAlign::Left
                    && chipload_text::starts_right_to_left(&draft.text)
                    && !chipload_text::starts_right_to_left(&stored.text)
                {
                    draft.align = TextAlign::Right;
                }
                ui.end_row();
                ui.label(t!(ui, "forms-font"))
                    .on_hover_text(t!(ui, "forms-font-hover"));
                let before = draft.font.clone();
                let mut shown = RichText::new(draft.font.as_str());
                let family = super::text_fonts::sample_family(&draft.font);
                if ui.ctx().fonts(|f| f.families()).contains(&family) {
                    shown = shown.family(family);
                }
                egui::ComboBox::from_id_salt(("text-font", id))
                    .selected_text(shown)
                    .height(480.0)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .show_ui(ui, |ui| font_list(ui, &mut draft.font, fonts));
                finished |= draft.font != before;
                ui.end_row();
                ui.label(t!(ui, "forms-height"))
                    .on_hover_text(t!(ui, "forms-text-height-hover"));
                let response = ui.add_enabled(
                    letters_editable,
                    crate::units::length(&mut draft.height)
                        .range(0.1..=chipload_job::TEXT_MAX_HEIGHT_MM)
                        .speed(0.1),
                );
                finished |= response.drag_stopped() || response.lost_focus();
                ui.end_row();
                let (w, h) = size.unwrap_or((0.0, 0.0));
                // Its line: straight, on an arc (docs/specs/text-on-arc.md §5) or along a
                // drawn shape (text-along-shape.md §5). A change goes through straight.
                #[derive(Clone, Copy, PartialEq)]
                enum Line {
                    Straight,
                    Arc,
                    Along,
                }
                let line = if draft.along.is_some() {
                    Line::Along
                } else if draft.arc.is_some() {
                    Line::Arc
                } else {
                    Line::Straight
                };
                let line_name = |ui: &egui::Ui, line: Line| match line {
                    Line::Straight => t!(ui, "forms-text-straight"),
                    Line::Arc => t!(ui, "forms-text-arc"),
                    Line::Along => t!(ui, "forms-text-along"),
                };
                let can_follow = edit.job.drawing.shapes.iter().any(|s| s.is_drawn());
                let mut chosen = line;
                ui.label(t!(ui, "forms-text-line"))
                    .on_hover_text(t!(ui, "forms-text-line-hover"));
                ui.add_enabled_ui(letters_editable, |ui| {
                    egui::ComboBox::from_id_salt(("text-line", id))
                        .selected_text(line_name(ui, line))
                        .show_ui(ui, |ui| {
                            let name = line_name(ui, Line::Straight);
                            ui.selectable_value(&mut chosen, Line::Straight, name);
                            let name = line_name(ui, Line::Arc);
                            ui.selectable_value(&mut chosen, Line::Arc, name)
                                .on_hover_text(t!(ui, "forms-text-arc-hover"));
                            let name = line_name(ui, Line::Along);
                            let hover = if can_follow {
                                t!(ui, "forms-text-along-hover")
                            } else {
                                t!(ui, "forms-text-along-none")
                            };
                            ui.add_enabled_ui(can_follow, |ui| {
                                ui.selectable_value(&mut chosen, Line::Along, name)
                                    .on_hover_text(&hover)
                                    .on_disabled_hover_text(&hover);
                            });
                        });
                });
                if chosen != line {
                    let straight = match line {
                        Line::Straight => draft.clone(),
                        Line::Arc => off_arc(&draft),
                        Line::Along => {
                            chipload_pipeline::texts::straight_where_it_is(&edit.job, &draft, id)
                        }
                    };
                    draft = match chosen {
                        Line::Straight => straight,
                        Line::Arc => onto_arc(&straight, (w, h)),
                        Line::Along => onto_along(&edit.job, &straight, (w, h)),
                    };
                    finished = true;
                }
                ui.end_row();
                if let Some(mut arc) = draft.arc {
                    ui.label(t!(ui, "forms-text-arc-radius"))
                        .on_hover_text(t!(ui, "forms-text-arc-radius-hover"));
                    let response = ui.add_enabled(
                        letters_editable,
                        crate::units::length(&mut arc.radius)
                            .range(0.1..=f64::MAX)
                            .speed(0.1),
                    );
                    finished |= response.drag_stopped() || response.lost_focus();
                    ui.end_row();
                    ui.label(t!(ui, "forms-text-arc-side"))
                        .on_hover_text(t!(ui, "forms-text-arc-side-hover"));
                    let before = arc.side;
                    ui.add_enabled_ui(letters_editable, |ui| {
                        ui.horizontal(|ui| {
                            let top = t!(ui, "forms-text-arc-top");
                            ui.selectable_value(&mut arc.side, ArcSide::Top, top);
                            let bottom = t!(ui, "forms-text-arc-bottom");
                            ui.selectable_value(&mut arc.side, ArcSide::Bottom, bottom);
                        });
                    });
                    if arc.side != before {
                        // The other side sits where that side does.
                        arc.angle = arc.side.default_angle();
                        finished = true;
                    }
                    ui.end_row();
                    ui.label(t!(ui, "forms-text-arc-angle"))
                        .on_hover_text(t!(ui, "forms-text-arc-angle-hover"));
                    let hover = t!(ui, "forms-text-arc-angle-reset");
                    let mut turn = arc.angle - arc.side.default_angle();
                    finished |= rotation_cells(ui, &mut turn, &hover);
                    arc.angle = (arc.side.default_angle() + turn).rem_euclid(360.0);
                    ui.end_row();
                    draft.arc = Some(arc);
                    ui.label(t!(ui, "forms-position")).on_hover_text(t!(
                        ui,
                        "forms-text-arc-centre-hover",
                        unit = crate::units::unit(ui.ctx())
                    ));
                    let hover = t!(ui, "forms-text-reset-position");
                    let shown = (draft.x, draft.y);
                    finished |= position_cells(ui, shown, (&mut draft.x, &mut draft.y), &hover);
                    ui.end_row();
                } else if let Some(mut along) = draft.along {
                    // Along a shape: which, which way, how far to the letters' left; the
                    // position is the point it sits nearest to.
                    ui.label(t!(ui, "forms-text-along-shape"))
                        .on_hover_text(t!(ui, "forms-text-along-shape-hover"));
                    let lang = crate::i18n::Lang::lang(&*ui);
                    let label = |shape: &chipload_job::Shape| {
                        let kind = super::super::drawing::kind_text(&lang, Some(&shape.geometry));
                        match &shape.name {
                            Some(name) => format!("{name} (S{}, {kind})", shape.id),
                            None => format!("S{} ({kind})", shape.id),
                        }
                    };
                    let shown = edit
                        .job
                        .drawing
                        .shapes
                        .iter()
                        .find(|s| s.id == along.shape)
                        .map_or_else(|| format!("S{}", along.shape), label);
                    let before = along.shape;
                    ui.add_enabled_ui(letters_editable, |ui| {
                        egui::ComboBox::from_id_salt(("text-along-shape", id))
                            .selected_text(shown)
                            .show_ui(ui, |ui| {
                                for shape in edit.job.drawing.shapes.iter().filter(|s| s.is_drawn())
                                {
                                    ui.selectable_value(&mut along.shape, shape.id, label(shape));
                                }
                            });
                    });
                    if along.shape != before {
                        // Read left to right where it lands on the new shape.
                        if let Some(suggested) = chipload_pipeline::texts_along::suggested(
                            &edit.job,
                            along.shape,
                            (draft.x, draft.y),
                        ) {
                            along.reversed = suggested.reversed;
                        }
                        finished = true;
                    }
                    ui.end_row();
                    ui.label(t!(ui, "forms-text-along-reversed"))
                        .on_hover_text(t!(ui, "forms-text-along-reversed-hover"));
                    finished |= ui
                        .add_enabled(
                            letters_editable,
                            egui::Checkbox::without_text(&mut along.reversed),
                        )
                        .changed();
                    ui.end_row();
                    ui.label(t!(ui, "forms-text-along-offset"))
                        .on_hover_text(t!(ui, "forms-text-along-offset-hover"));
                    let response = ui.add_enabled(
                        letters_editable,
                        crate::units::length(&mut along.offset)
                            .range(-1000.0..=1000.0)
                            .speed(0.1),
                    );
                    finished |= response.drag_stopped() || response.lost_focus();
                    ui.end_row();
                    draft.along = Some(along);
                    ui.label(t!(ui, "forms-position")).on_hover_text(t!(
                        ui,
                        "forms-text-along-position-hover",
                        unit = crate::units::unit(ui.ctx())
                    ));
                    let hover = t!(ui, "forms-text-reset-position");
                    let shown = (draft.x, draft.y);
                    finished |= position_cells(ui, shown, (&mut draft.x, &mut draft.y), &hover);
                    ui.end_row();
                } else {
                    let (w, h) = size.unwrap_or((0.0, 0.0));
                    ui.label(t!(ui, "forms-anchor"))
                        .on_hover_text(t!(ui, "forms-anchor-hover"));
                    let before = draft.anchor;
                    let mut anchor = draft.anchor;
                    egui::ComboBox::from_id_salt(("text-anchor", id))
                        .selected_text(match anchor {
                            TextAnchor::Corner => t!(ui, "forms-anchor-corner"),
                            TextAnchor::Center => t!(ui, "forms-anchor-centre"),
                        })
                        .show_ui(ui, |ui| {
                            let corner = t!(ui, "forms-anchor-corner");
                            ui.selectable_value(&mut anchor, TextAnchor::Corner, corner);
                            let centre = t!(ui, "forms-anchor-centre");
                            ui.selectable_value(&mut anchor, TextAnchor::Center, centre);
                        });
                    if anchor != before {
                        // The text stays where it is: only what Position means changes.
                        draft = chipload_pipeline::texts::with_anchor(&draft, anchor, (w, h));
                        finished = true;
                    }
                    ui.end_row();
                    // Shown as the box's lower-left corner on the stock (after the turn), or its
                    // centre, which the turn keeps in place.
                    let shown = |d: &Text| match d.anchor {
                        TextAnchor::Center => (d.x, d.y),
                        TextAnchor::Corner => {
                            chipload_pipeline::images::turned_box(d.x, d.y, w, h, d.rotation).0
                        }
                    };
                    let (x0, y0) = shown(&draft);
                    ui.label(t!(ui, "forms-position"))
                        .on_hover_text(match draft.anchor {
                            TextAnchor::Corner => t!(
                                ui,
                                "units-text-text-position-corner-hover",
                                unit = crate::units::unit(ui.ctx())
                            ),
                            TextAnchor::Center => t!(
                                ui,
                                "units-text-text-position-centre-hover",
                                unit = crate::units::unit(ui.ctx())
                            ),
                        });
                    // Moving what is shown moves the text's own position as much.
                    let hover = t!(ui, "forms-text-reset-position");
                    finished |= position_cells(ui, (x0, y0), (&mut draft.x, &mut draft.y), &hover);
                    ui.end_row();
                    ui.label(t!(ui, "forms-rotation"))
                        .on_hover_text(t!(ui, "forms-text-rotation-hover"));
                    let hover = t!(ui, "forms-text-reset-rotation");
                    finished |= rotation_cells(ui, &mut draft.rotation, &hover);
                    ui.end_row();
                }
                ui.label(t!(ui, "forms-align"))
                    .on_hover_text(t!(ui, "forms-align-hover"));
                let before = draft.align;
                let align_name = |ui: &egui::Ui, align: TextAlign| match align {
                    TextAlign::Left => t!(ui, "forms-align-left"),
                    TextAlign::Center => t!(ui, "forms-align-centre"),
                    TextAlign::Right => t!(ui, "forms-align-right"),
                };
                ui.add_enabled_ui(letters_editable, |ui| {
                    egui::ComboBox::from_id_salt(("text-align", id))
                        .selected_text(align_name(ui, draft.align))
                        .show_ui(ui, |ui| {
                            for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
                                ui.selectable_value(&mut draft.align, align, align_name(ui, align));
                            }
                        });
                });
                finished |= draft.align != before;
                ui.end_row();
                ui.label(t!(ui, "forms-letter-spacing"))
                    .on_hover_text(t!(ui, "forms-letter-spacing-hover"));
                let most = chipload_job::TEXT_MAX_SPACING_HEIGHTS * draft.height;
                let response = ui.add_enabled(
                    letters_editable,
                    crate::units::length(&mut draft.spacing)
                        .range(-most..=most)
                        .speed(0.05),
                );
                finished |= response.drag_stopped() || response.lost_focus();
                ui.end_row();
                ui.label(t!(ui, "forms-line-spacing"))
                    .on_hover_text(t!(ui, "forms-line-spacing-hover"));
                let response = ui.add_enabled(
                    letters_editable,
                    crate::units::number(ui, &mut draft.line_spacing)
                        .range(0.1..=chipload_job::TEXT_MAX_LINE_SPACING)
                        .speed(0.01)
                        .suffix(format!(" {}", t!(ui, "forms-line-spacing-suffix"))),
                );
                finished |= response.drag_stopped() || response.lost_focus();
                ui.end_row();
                ui.label(t!(ui, "forms-layer"))
                    .on_hover_text(t!(ui, "forms-text-layer-hover"));
                let response = ui.add(
                    TextEdit::singleline(&mut draft.layer).desired_width(field_width(ui, 160.0)),
                );
                finished |= response.lost_focus();
                ui.end_row();
                if let Some((w, h)) = size {
                    ui.label(t!(ui, "forms-size"));
                    ui.weak(format!(
                        "{} × {} {len_unit}",
                        len_in(units, w),
                        len_in(units, h)
                    ));
                    ui.end_row();
                }
            })
    });
    if finished && draft != stored {
        request = Some(JobRequest::TextChange(id, Box::new(draft.clone())));
    }
    ui.data_mut(|d| d.insert_temp(key, (stored, draft)));
    ui.add_space(4.0);
    if ui
        .button(t!(ui, "forms-remove"))
        .on_hover_text(t!(ui, "forms-remove-text-hover"))
        .clicked()
    {
        request = Some(JobRequest::RemoveText(id));
    }
    request
}

/// Margin the *Bottom left* button leaves, mm.
pub(super) const PLACE_MARGIN: f64 = 10.0;

/// A DXF's position, rotation and scale (docs/specs/direct-placement.md §2). Position is
/// the lower-left corner of its shapes' box; rotation and scale are from the DXF as drawn
/// and change about the box's centre. Each change is one undo step.
pub(in crate::app) fn placement_rows(
    ui: &mut egui::Ui,
    dxf: u64,
    placement: Placement,
    bbox: Option<((f64, f64), (f64, f64))>,
    request: &mut Option<JobRequest>,
) {
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    let mut place = |how: PlaceMove| *request = Some(JobRequest::Place(dxf, how));
    let salt = |what: &str| egui::Id::new(("dxf-place", dxf, what.to_string()));
    if let Some(((x0, y0), _)) = bbox {
        ui.label(t!(ui, "forms-position")).on_hover_text(t!(
            ui,
            "units-text-dxf-position-hover",
            unit = crate::units::unit(ui.ctx())
        ));
        ui.horizontal(|ui| {
            share_row(ui, 2, 30.0);
            if let Some(x) =
                finished_number(ui, salt("x"), x0, |ui, v| ui.add(mm_field(v).prefix("X ")))
            {
                place(PlaceMove::Corner(x, y0));
            }
            if let Some(y) =
                finished_number(ui, salt("y"), y0, |ui, v| ui.add(mm_field(v).prefix("Y ")))
            {
                place(PlaceMove::Corner(x0, y));
            }
            let moved = (placement.dx, placement.dy) != (0.0, 0.0);
            let hover = t!(ui, "forms-dxf-reset-position");
            if reset_button(ui, moved, &hover) {
                place(PlaceMove::To(0.0, 0.0));
            }
        });
        ui.end_row();
        ui.label("");
        ui.horizontal(|ui| {
            if ui
                .small_button(t!(ui, "forms-bottom-left"))
                .on_hover_text(t!(
                    ui,
                    "forms-bottom-left-hover",
                    margin = format!("{PLACE_MARGIN} mm")
                ))
                .clicked()
            {
                place(PlaceMove::BottomLeft {
                    margin: PLACE_MARGIN,
                });
            }
            if ui
                .small_button(t!(ui, "forms-centre"))
                .on_hover_text(t!(ui, "forms-centre-hover"))
                .clicked()
            {
                place(PlaceMove::Center);
            }
        });
        ui.end_row();
    }
    ui.label(t!(ui, "forms-rotation"))
        .on_hover_text(t!(ui, "forms-dxf-rotation-hover"));
    ui.horizontal(|ui| {
        share_row(ui, 1, 100.0);
        let current = placement.rotation;
        if let Some(degrees) = finished_number(ui, salt("rotation"), current, |ui, v| {
            ui.add(
                crate::units::number(ui, v)
                    .speed(1.0)
                    .suffix("°")
                    .max_decimals(3),
            )
        }) {
            place(PlaceMove::Rotate(degrees - current));
        }
        if let Some(by) = quarter_turn_buttons(ui) {
            place(PlaceMove::Rotate(by));
        }
        let hover = t!(ui, "forms-dxf-reset-rotation");
        if reset_button(ui, current != 0.0, &hover) {
            place(PlaceMove::Rotate(-current));
        }
    });
    ui.end_row();
    ui.label(t!(ui, "forms-scale"))
        .on_hover_text(t!(ui, "forms-scale-hover"));
    ui.horizontal(|ui| {
        let current = placement.scale;
        if let Some(scale) = finished_number(ui, salt("scale"), current, |ui, v| {
            ui.add(
                crate::units::number(ui, v)
                    .speed(0.01)
                    .range(Placement::MIN_SCALE..=Placement::MAX_SCALE)
                    .max_decimals(6)
                    .prefix("× "),
            )
        }) {
            place(PlaceMove::Scale(scale / current));
        }
        let hover = t!(ui, "forms-dxf-reset-scale");
        if reset_button(ui, current != 1.0, &hover) {
            place(PlaceMove::Scale(1.0 / current));
        }
    });
    ui.end_row();
    if let Some(((x0, y0), (x1, y1))) = bbox {
        ui.label(t!(ui, "forms-size"));
        ui.label(format!(
            "{} × {} {len_unit}",
            len_in(units, x1 - x0),
            len_in(units, y1 - y0)
        ));
        ui.end_row();
    }
}

/// The font list (docs/specs/font-list.md, system-fonts.md §6): a search field at the top,
/// the recently used fonts, the built-in fonts by style, each in its own face, then the
/// computer's by name; the computer font under the mouse shows a sample. It stays open
/// while the search is typed and closes when a font is picked.
pub(in crate::app) fn font_list(
    ui: &mut egui::Ui,
    chosen: &mut String,
    fonts: &super::text_fonts::TextFonts,
) {
    use chipload_text::{FONTS, Style};
    let loaded = ui.ctx().fonts(|f| f.families());
    ui.data_mut(|d| d.insert_temp(egui::Id::new(super::text_fonts::FONTS_WANTED), true));
    let search_id = egui::Id::new("font-search");
    let mut search: String = ui.data(|d| d.get_temp(search_id)).unwrap_or_default();
    let field = ui.add(
        TextEdit::singleline(&mut search)
            .id(search_id.with("field"))
            .hint_text(t!(ui, "forms-font-search"))
            .desired_width(200.0),
    );
    // Just opened (not shown last pass): the search takes the keys at once.
    let shown_id = egui::Id::new("font-list-shown");
    let pass = ui.ctx().cumulative_pass_nr();
    let last: Option<u64> = ui.data(|d| d.get_temp(shown_id));
    if last.is_none_or(|last| last + 1 < pass) {
        field.request_focus();
    }
    ui.data_mut(|d| d.insert_temp(shown_id, pass));
    let wanted = search.trim().to_lowercase();
    let matches = |name: &str| wanted.is_empty() || name.to_lowercase().contains(&wanted);
    let mut picked = false;
    let recent: Vec<&String> = fonts
        .recent
        .iter()
        .filter(|f| fonts.has(f) != Some(false) && matches(f))
        .collect();
    if !recent.is_empty() {
        ui.label(crate::style::bold(ui, t!(ui, "forms-font-recent")));
        for name in recent {
            let mut text = RichText::new(name.as_str()).size(18.0);
            let family = if chipload_text::builtin(name).is_some() {
                crate::fonts::text_font_family(name)
            } else {
                super::text_fonts::load_sample(ui.ctx(), &fonts.finder, name);
                super::text_fonts::sample_family(name)
            };
            if loaded.contains(&family) {
                text = text.family(family);
            }
            picked |= ui.selectable_value(chosen, name.clone(), text).clicked();
        }
        ui.separator();
    }
    ui.label(crate::style::bold(ui, t!(ui, "forms-font-builtin")));
    for (style, heading) in [
        (Style::Plain, t!(ui, "forms-font-plain")),
        (Style::Script, t!(ui, "forms-font-script")),
        (Style::Display, t!(ui, "forms-font-display")),
        (Style::SingleLine, t!(ui, "forms-font-single-line")),
        (Style::Arabic, t!(ui, "forms-font-arabic")),
    ] {
        let mut builtin = FONTS
            .iter()
            .filter(|f| f.style == style && matches(f.name))
            .peekable();
        if builtin.peek().is_none() {
            continue;
        }
        ui.label(RichText::new(heading).small().weak());
        for font in builtin {
            let family = crate::fonts::text_font_family(font.name);
            let mut text = RichText::new(font.name).size(18.0);
            if loaded.contains(&family) {
                text = text.family(family);
            }
            picked |= ui
                .selectable_value(chosen, font.name.to_string(), text)
                .clicked();
        }
    }
    ui.separator();
    ui.label(crate::style::bold(ui, t!(ui, "forms-font-computer")));
    match &fonts.names {
        None => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak(t!(ui, "forms-fonts-looking"));
            });
        }
        Some(names) if names.is_empty() => {
            ui.weak(t!(ui, "forms-font-computer-none"));
        }
        Some(names) => {
            for name in names.iter().filter(|n| matches(n)) {
                let response = ui.selectable_value(chosen, name.clone(), name.as_str());
                picked |= response.clicked();
                if response.hovered() {
                    super::text_fonts::load_sample(ui.ctx(), &fonts.finder, name);
                    let family = super::text_fonts::sample_family(name);
                    if loaded.contains(&family) {
                        response.on_hover_ui(|ui| {
                            ui.label(RichText::new("AaBbCc 123").family(family).size(28.0));
                        });
                    }
                }
            }
        }
    }
    if picked {
        search.clear();
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(super::text_fonts::FONT_PICKED),
                chosen.clone(),
            );
            d.remove_temp::<u64>(shown_id);
        });
        ui.close();
    }
    ui.data_mut(|d| d.insert_temp(search_id, search));
}

/// A 3D model's properties (docs/specs/stl-relief.md §3, §9): its size on the board, its
/// place, turn, width and depth, which way is up, its layer. Each change applies when the
/// edit is finished, as one undo step, and draws its outline again.
pub(in crate::app) fn model_form(ui: &mut egui::Ui, edit: &EditJob, id: u64) -> Option<JobRequest> {
    use chipload_job::{Model, ModelUp};
    let units = crate::units::display(ui.ctx());
    let len_unit = chipload_pipeline::units::length_unit(units);
    let model = edit.job.drawing.models.iter().find(|m| m.id == id)?;
    let mut request = None;
    super::browser_row::title_line(ui, crate::icons::Icon::Model, None, &model.name);
    // The fields edit a copy kept between frames; it is sent once the edit is finished.
    let key = egui::Id::new(("model-draft", id));
    let stored = model.clone();
    let mut draft: Model = ui
        .data(|d| d.get_temp::<(Model, Model)>(key))
        .filter(|(from, _)| *from == stored)
        .map_or_else(|| stored.clone(), |(_, draft)| draft);
    // Its size on the board, worked out once per version of the model.
    let size_key = egui::Id::new(("model-size", id));
    let size = match ui
        .data(|d| d.get_temp::<(Model, Option<[f64; 3]>)>(size_key))
        .filter(|(m, _)| *m == stored)
    {
        Some((_, size)) => size,
        None => {
            let size = chipload_pipeline::models::placed_mesh(&edit.job, id)
                .ok()
                .and_then(|mesh| mesh.bounds())
                .map(|(lo, hi)| [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]);
            ui.data_mut(|d| d.insert_temp(size_key, (stored.clone(), size)));
            size
        }
    };
    let mut finished = false;
    crate::app::forms::card(ui, |ui| {
        Grid::new(("model-form", id))
            .num_columns(2)
            .min_col_width(label_width(ui) + ui.spacing().indent)
            .show(ui, |ui| {
                ui.label(t!(ui, "forms-model-file"));
                ui.label(&model.file);
                ui.end_row();
                if let Some([w, h, d]) = size {
                    ui.label(t!(ui, "forms-model-size"))
                        .on_hover_text(t!(ui, "forms-model-size-hover"));
                    ui.label(format!(
                        "{} × {} × {} {len_unit}",
                        len_in(units, w),
                        len_in(units, h),
                        len_in(units, d)
                    ));
                    ui.end_row();
                }
                ui.label(t!(ui, "forms-position"))
                    .on_hover_text(t!(ui, "forms-model-position-hover"));
                let hover = t!(ui, "forms-model-reset-position");
                let shown = (draft.x, draft.y);
                finished |= position_cells(ui, shown, (&mut draft.x, &mut draft.y), &hover);
                ui.end_row();
                ui.label(t!(ui, "forms-rotation"))
                    .on_hover_text(t!(ui, "forms-model-rotation-hover"));
                let hover = t!(ui, "forms-model-reset-rotation");
                finished |= rotation_cells(ui, &mut draft.rotation, &hover);
                ui.end_row();
                ui.label(t!(ui, "forms-width"))
                    .on_hover_text(t!(ui, "forms-model-width-hover"));
                let response = ui.add(
                    crate::units::length(&mut draft.width)
                        .range(0.1..=10_000.0)
                        .speed(0.5),
                );
                finished |= response.drag_stopped() || response.lost_focus();
                ui.end_row();
                ui.label(t!(ui, "forms-model-depth"))
                    .on_hover_text(t!(ui, "forms-model-depth-hover"));
                ui.horizontal(|ui| {
                    let response = ui.add_enabled(
                        !draft.proportional,
                        crate::units::length(&mut draft.depth)
                            .range(0.01..=1_000.0)
                            .speed(0.1),
                    );
                    finished |= response.drag_stopped() || response.lost_focus();
                    if draft.picture.is_none() {
                        finished |= ui
                            .checkbox(&mut draft.proportional, t!(ui, "forms-model-proportional"))
                            .on_hover_text(t!(ui, "forms-model-proportional-hover"))
                            .changed();
                    }
                });
                ui.end_row();
                // A picture is a depth map seen from above (docs/specs/picture-relief.md
                // §5): its settings in place of the up axis.
                if let Some(picture) = draft.picture.as_mut() {
                    finished |= crate::app::turn_cut::picture_fields(ui, picture);
                }
                if draft.picture.is_none() {
                    ui.label(t!(ui, "forms-model-up"))
                        .on_hover_text(t!(ui, "forms-model-up-hover"));
                    let before = draft.up;
                    egui::ComboBox::from_id_salt(("model-up", id))
                        .selected_text(draft.up.name().to_uppercase())
                        .show_ui(ui, |ui| {
                            for up in [
                                ModelUp::Z,
                                ModelUp::Y,
                                ModelUp::X,
                                ModelUp::MinusZ,
                                ModelUp::MinusY,
                                ModelUp::MinusX,
                            ] {
                                ui.selectable_value(&mut draft.up, up, up.name().to_uppercase());
                            }
                        });
                    finished |= draft.up != before;
                    ui.end_row();
                }
                // The share kept from the top, as a percentage (docs/specs/relief-wizard.md
                // §5); the rest, the model's back, is cut away.
                ui.label(t!(ui, "forms-model-keep"))
                    .on_hover_text(t!(ui, "forms-model-keep-hover"));
                let mut percent = draft.keep * 100.0;
                let response = ui.add(
                    crate::units::number(ui, &mut percent)
                        .range(1.0..=100.0)
                        .speed(0.5)
                        .max_decimals(1)
                        .suffix(" %"),
                );
                if response.changed() {
                    draft.keep = (percent / 100.0).clamp(0.01, 1.0);
                }
                finished |= response.drag_stopped() || response.lost_focus();
                ui.end_row();
                ui.label(t!(ui, "forms-layer"))
                    .on_hover_text(t!(ui, "forms-model-layer-hover"));
                let response = ui.add(
                    TextEdit::singleline(&mut draft.layer).desired_width(field_width(ui, 160.0)),
                );
                finished |= response.lost_focus();
                ui.end_row();
            })
    });
    if finished && draft != stored {
        request = Some(JobRequest::ModelChange(id, Box::new(draft.clone())));
    }
    ui.data_mut(|d| d.insert_temp(key, (stored, draft)));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .button(t!(ui, "forms-model-turn-cut"))
            .on_hover_text(t!(ui, "forms-model-turn-cut-hover"))
            .clicked()
        {
            request = Some(JobRequest::TurnCut(id));
        }
        if ui
            .button(t!(ui, "forms-model-new-relief"))
            .on_hover_text(t!(ui, "forms-model-new-relief-hover"))
            .clicked()
        {
            request = Some(JobRequest::NewRelief(id));
        }
        if ui
            .button(t!(ui, "forms-remove"))
            .on_hover_text(t!(ui, "forms-remove-model-hover"))
            .clicked()
        {
            request = Some(JobRequest::RemoveModel(id));
        }
    });
    request
}

/// `text` put on an arc where it is (docs/specs/text-on-arc.md §5): along the top of a
/// circle whose radius makes its line about a third of the way round, the circle's centre
/// below the box's middle, centred on its angle. `size`: its straight box.
fn onto_arc(text: &chipload_job::Text, size: (f64, f64)) -> chipload_job::Text {
    let (w, h) = size;
    let (x0, y0) = chipload_pipeline::texts::box_corner(text, size);
    let middle = (x0 + w / 2.0, y0 + h / 2.0);
    let radius = (w * 3.0 / std::f64::consts::TAU).max(text.height).max(1.0);
    chipload_job::Text {
        x: middle.0,
        y: middle.1 - radius,
        align: chipload_job::TextAlign::Center,
        arc: Some(chipload_job::TextArc {
            radius,
            side: chipload_job::ArcSide::Top,
            angle: chipload_job::ArcSide::Top.default_angle(),
        }),
        ..text.clone()
    }
}

/// `text` (straight, its box `size`) put along the drawn shape nearest its middle,
/// centred at the point of it nearest that middle and reading left to right there
/// (docs/specs/text-along-shape.md §5). Unchanged without a drawn shape.
fn onto_along(
    job: &chipload_job::Job,
    text: &chipload_job::Text,
    size: (f64, f64),
) -> chipload_job::Text {
    let (x0, y0) = chipload_pipeline::texts::box_corner(text, size);
    let middle = (x0 + size.0 / 2.0, y0 + size.1 / 2.0);
    let along = chipload_pipeline::texts_along::nearest_shape(job, middle)
        .and_then(|shape| chipload_pipeline::texts_along::suggested(job, shape, middle));
    let Some(along) = along else {
        return text.clone();
    };
    chipload_job::Text {
        x: middle.0,
        y: middle.1,
        anchor: chipload_job::TextAnchor::Center,
        rotation: 0.0,
        align: chipload_job::TextAlign::Center,
        arc: None,
        along: Some(along),
        ..text.clone()
    }
}

/// `text` off its arc: straight, centred where the arc's angle points, not turned.
fn off_arc(text: &chipload_job::Text) -> chipload_job::Text {
    let Some(arc) = text.arc else {
        return text.clone();
    };
    let (sin, cos) = chipload_core::math::sin_cos(arc.angle.to_radians());
    chipload_job::Text {
        x: text.x + arc.radius * cos,
        y: text.y + arc.radius * sin,
        anchor: chipload_job::TextAnchor::Center,
        rotation: 0.0,
        arc: None,
        ..text.clone()
    }
}

#[cfg(test)]
mod arc_tests {
    use super::{off_arc, onto_arc};
    use chipload_job::{ArcSide, Text, TextAlign, TextAnchor};

    #[test]
    fn a_text_goes_onto_an_arc_where_it_is_and_back() {
        // docs/specs/text-on-arc.md §5.
        let text = Text {
            along: None,
            id: 1,
            text: "ROUND".into(),
            font: "FreeSans".into(),
            height: 10.0,
            x: 0.0,
            y: 0.0,
            anchor: TextAnchor::Corner,
            rotation: 0.0,
            align: TextAlign::Left,
            spacing: 0.0,
            line_spacing: 1.6,
            layer: "text".into(),
            arc: None,
        };
        let on = onto_arc(&text, (60.0, 10.0));
        let arc = on.arc.unwrap();
        assert_eq!(
            (arc.side, arc.angle, on.align),
            (ArcSide::Top, 90.0, TextAlign::Center)
        );
        // The top of its circle is the box's middle.
        assert!((on.x - 30.0).abs() < 1e-9 && (on.y + arc.radius - 5.0).abs() < 1e-9);
        let off = off_arc(&on);
        assert!(off.arc.is_none() && off.anchor == TextAnchor::Center);
        assert!((off.x - 30.0).abs() < 1e-9 && (off.y - 5.0).abs() < 1e-9);
    }
}
