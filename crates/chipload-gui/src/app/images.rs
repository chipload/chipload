// SPDX-License-Identifier: GPL-3.0-or-later
//! File > Import image… and changing an image (docs/specs/image-trace.md §6): a window with
//! the picture as black and white (its centre lines over it), and the settings. The
//! preview is traced in the background as the settings change; *Import* (or *Apply*) puts
//! the shapes into the project through the pipeline.

use std::sync::Arc;

use chipload_job::{Image, ImageThreshold, ImageTrace};
use chipload_pipeline::images::{
    Decoded, NewImage, Preview, add_image, decode_picture, decode_picture_colours, new_layer,
    picture_bytes, picture_colours, preview, retrace,
};
use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Stroke, TextureOptions, Vec2};

use super::{ChiploadApp, STATUS_SECONDS};
use crate::app::report::{Report, Tone};
use crate::i18n::{Lang, t};

/// What a picture's texture was made from: the image's id, picture, place and width.
type PictureKey = (u64, String, f64, f64, f64, f64, ImageTrace);

/// The textures of the project's pictures, kept until its images change.
#[derive(Default)]
pub struct PictureTextures {
    keys: Vec<PictureKey>,
    layers: Vec<(crate::view::PictureLayer, egui::TextureHandle)>,
}

/// The longest side of the preview's texture, px: larger pictures are shown scaled down.
const MAX_TEXTURE_PX: usize = 2048;
/// The same, for the pictures on the canvas.
const CANVAS_TEXTURE_PX: u32 = 2048;
/// The preview's largest zoom: a picture pixel then spans many screen pixels.
const MAX_ZOOM: f32 = 32.0;
/// The settings column's width.
const SETTINGS_WIDTH: f32 = 330.0;
/// The preview's largest size on screen.
const PREVIEW_SIZE: Vec2 = Vec2::new(520.0, 380.0);

/// The picture an open image window is about.
#[derive(Clone)]
pub enum ImageTarget {
    /// A picture being imported: its file name and bytes.
    New { file: String, bytes: Arc<Vec<u8>> },
    /// An image already in the project.
    Existing(u64),
}

pub struct ImageDialog {
    pub target: ImageTarget,
    /// The settings as being edited (`data` is unused here).
    pub draft: Image,
    picture: Arc<Decoded>,
    /// The last preview, for the settings in `shown`.
    pub preview: Option<Result<Preview, String>>,
    shown: Option<Image>,
    texture: Option<egui::TextureHandle>,
    /// The preview being traced, for the settings in `asked`.
    pending: Option<super::worker::Worker<Result<Preview, String>>>,
    asked: Option<Image>,
    zoom: PreviewZoom,
    /// The picture in its colours, shown while it is to stay untraced, a background
    /// (docs/specs/background-pictures.md §2); None if it couldn't be read so.
    pub(super) colours: Option<ColorImage>,
    colour_texture: Option<egui::TextureHandle>,
    /// The traced lines drawn over the picture (unticked: the picture alone, to judge the
    /// threshold by its detail).
    show_lines: bool,
}

/// What part of the picture the preview shows: `zoom` 1 is all of it, centred on `centre`
/// in texture coordinates (0..1, y down).
#[derive(Clone, Copy, Debug, PartialEq)]
struct PreviewZoom {
    zoom: f32,
    centre: Pos2,
}

impl Default for PreviewZoom {
    fn default() -> Self {
        PreviewZoom {
            zoom: 1.0,
            centre: Pos2::new(0.5, 0.5),
        }
    }
}

impl PreviewZoom {
    /// The part of the texture shown, inside 0..1.
    fn uv(&self) -> Rect {
        let half = 0.5 / self.zoom;
        Rect::from_center_size(self.centre, Vec2::splat(2.0 * half))
    }

    /// Zoom by `factor` keeping the texture point `at` where it is on screen.
    fn zoom_at(&mut self, at: Pos2, factor: f32) {
        let zoom = (self.zoom * factor).clamp(1.0, MAX_ZOOM);
        let kept = zoom / self.zoom;
        self.zoom = zoom;
        self.centre = at + (self.centre - at) / kept;
        self.keep_inside();
    }

    /// Move the view by `delta` in texture coordinates.
    fn pan(&mut self, delta: Vec2) {
        self.centre -= delta;
        self.keep_inside();
    }

    /// The shown part stays on the picture.
    fn keep_inside(&mut self) {
        let half = 0.5 / self.zoom;
        self.centre.x = self.centre.x.clamp(half, 1.0 - half);
        self.centre.y = self.centre.y.clamp(half, 1.0 - half);
    }
}

impl ImageDialog {
    fn new(
        target: ImageTarget,
        draft: Image,
        picture: Decoded,
        colours: Option<chipload_pipeline::images::Colours>,
    ) -> Self {
        let colours = colours.map(|c| {
            ColorImage::from_rgba_unmultiplied([c.width as usize, c.height as usize], &c.rgba)
        });
        ImageDialog {
            target,
            draft,
            colours,
            colour_texture: None,
            picture: Arc::new(picture),
            preview: None,
            shown: None,
            texture: None,
            pending: None,
            asked: None,
            zoom: PreviewZoom::default(),
            show_lines: true,
        }
    }

    /// Start tracing the draft if it changed and nothing is being traced; take a finished
    /// preview. True while one is being traced.
    fn step(&mut self, ctx: &egui::Context) -> bool {
        if let Some(worker) = &self.pending {
            let Some(outcome) = worker.poll() else {
                return true;
            };
            // A panic while tracing, or a lost thread: the tracing failed.
            let result = outcome.unwrap_or_else(|_| Err(t!(ctx, "images-tracing-failed")));
            self.texture = result
                .as_ref()
                .ok()
                .map(|p| ctx.load_texture("image-preview", texture_of(p), nearest()));
            self.preview = Some(result);
            self.shown = self.asked.take();
            self.pending = None;
        }
        if self.shown.as_ref() != Some(&self.draft) {
            let (picture, draft) = (Arc::clone(&self.picture), self.draft.clone());
            // Why it fails is said in the app's language and display units.
            let (lang, units) = (ctx.lang(), crate::units::display(ctx).into());
            let spawned = super::worker::Worker::start("trace picture", move |_| {
                preview(&picture, &draft).map_err(|e| e.message().render(lang, units))
            });
            self.asked = Some(self.draft.clone());
            match spawned {
                Ok(worker) => self.pending = Some(worker),
                Err(err) => {
                    self.preview = Some(Err(err.to_string()));
                    self.shown = self.asked.take();
                    return false;
                }
            }
            return true;
        }
        false
    }

    /// The preview is for the settings as they are now, and traced without an error.
    fn ready(&self) -> bool {
        self.pending.is_none()
            && self.shown.as_ref() == Some(&self.draft)
            && matches!(self.preview, Some(Ok(_)))
    }
}

/// The picture as it will be carved in wood (the user, 2026-11-01): the surface light
/// oak, the black parts, which are carved, dark brown.
const WOOD: [u8; 3] = [226, 200, 158];
const CARVED: [u8; 3] = [92, 58, 32];
/// The traced lines over it: a blue that stands out from both browns, thin, so it doesn't
/// hide the detail the threshold is set by.
const TRACED: Color32 = Color32::from_rgb(30, 130, 255);

/// The black-and-white picture as a texture in wood colours, scaled down to
/// `MAX_TEXTURE_PX`.
fn texture_of(p: &Preview) -> ColorImage {
    let bw = &p.black_white;
    let (w, h) = (bw.width as usize, bw.height as usize);
    let step = w.max(h).div_ceil(MAX_TEXTURE_PX).max(1);
    let (tw, th) = (w.div_ceil(step), h.div_ceil(step));
    let mut rgb = Vec::with_capacity(tw * th * 3);
    for row in 0..th {
        for column in 0..tw {
            let black = bw.black[(row * step).min(h - 1) * w + (column * step).min(w - 1)];
            rgb.extend_from_slice(if black { &CARVED } else { &WOOD });
        }
    }
    ColorImage::from_rgb([tw, th], &rgb)
}

fn nearest() -> TextureOptions {
    TextureOptions::NEAREST
}

impl ChiploadApp {
    /// File > Import image…: pick a picture and open the image window for it.
    pub(super) fn import_image_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                t!(self, "images-pictures-filter"),
                crate::app::PICTURE_FILES,
            )
            .pick_file()
        {
            self.import_image(&path);
        }
    }

    /// Open the image window for the picture at `path`, to import it into the project
    /// (a new one if none is open).
    pub fn import_image(&mut self, path: &std::path::Path) -> bool {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(err) => {
                self.error(vec![t!(
                    self,
                    "images-cannot-read",
                    path = path.display().to_string(),
                    error = err.to_string()
                )]);
                return false;
            }
        };
        let picture = match decode_picture(&bytes) {
            Ok(picture) => picture,
            Err(err) => {
                self.error_report(Report::failed(
                    t!(
                        self,
                        "images-cannot-import",
                        path = path.display().to_string()
                    ),
                    err.message(),
                ));
                return false;
            }
        };
        if self.edit.is_none() {
            self.new_project();
        }
        let Some(edit) = self.edit.as_ref() else {
            return false;
        };
        let file = path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        // Half the stock's width to start with, shown and editable: never a guess from the
        // picture's DPI (spec §3.5).
        let width = (edit.job.stock_size().0 / 2.0).round().max(1.0);
        let defaults = NewImage::new(&file, &bytes, width);
        let draft = Image {
            id: 0,
            file: file.clone(),
            sha256: String::new(),
            data: String::new(),
            layer: new_layer(&edit.job, &file),
            x: 0.0,
            y: 0.0,
            width,
            rotation: 0.0,
            threshold: defaults.threshold,
            invert: defaults.invert,
            blur: defaults.blur,
            min_area: defaults.min_area,
            smoothing: defaults.smoothing,
            trace: defaults.trace,
            arcs: defaults.arcs,
        };
        let colours = decode_picture_colours(&bytes, CANVAS_TEXTURE_PX).ok();
        let target = ImageTarget::New {
            file,
            bytes: Arc::new(bytes),
        };
        self.image_dialog = Some(ImageDialog::new(target, draft, picture, colours));
        true
    }

    /// Open the image window for image `id` of the project.
    pub fn edit_image(&mut self, id: u64) -> bool {
        let Some(image) = self
            .edit
            .as_ref()
            .and_then(|e| e.job.drawing.images.iter().find(|i| i.id == id))
            .cloned()
        else {
            return false;
        };
        let picture = match picture_bytes(&image).and_then(|b| decode_picture(&b)) {
            Ok(picture) => picture,
            Err(err) => {
                self.error_report(Report::of_error(err.message()));
                return false;
            }
        };
        let colours = picture_colours(&image, CANVAS_TEXTURE_PX).ok();
        self.image_dialog = Some(ImageDialog::new(
            ImageTarget::Existing(id),
            image,
            picture,
            colours,
        ));
        true
    }

    /// Put the window's image into the project: import it, or trace it again with its new
    /// settings. One undo step; its layer is selected, ready for + V-carve.
    pub fn apply_image(&mut self) -> bool {
        let Some(dialog) = self.image_dialog.as_ref() else {
            return false;
        };
        let Some(edit) = self.edit.as_ref() else {
            return false;
        };
        let draft = dialog.draft.clone();
        // A new background picture is scaled next (background-pictures.md §2, decision 4).
        let new_background =
            matches!(dialog.target, ImageTarget::New { .. }) && draft.trace == ImageTrace::Untraced;
        let result = match &dialog.target {
            ImageTarget::New { file, bytes } => {
                let mut new = NewImage::new(file, bytes, draft.width);
                new.layer = Some(draft.layer.clone());
                (new.x, new.y) = (draft.x, draft.y);
                new.threshold = draft.threshold;
                new.invert = draft.invert;
                new.blur = draft.blur;
                new.min_area = draft.min_area;
                new.smoothing = draft.smoothing;
                new.trace = draft.trace;
                new.arcs = draft.arcs;
                add_image(&edit.job, new)
            }
            ImageTarget::Existing(id) => {
                let mut job = edit.job.clone();
                // The window changes the conversion settings only: the size, place and
                // layer are the project's, set in the picture's properties
                // (docs/specs/properties-for-tools-and-dxfs.md §3b).
                if let Some(image) = job.drawing.images.iter_mut().find(|i| i.id == *id) {
                    *image = Image {
                        data: image.data.clone(),
                        sha256: image.sha256.clone(),
                        layer: image.layer.clone(),
                        x: image.x,
                        y: image.y,
                        width: image.width,
                        rotation: image.rotation,
                        ..draft.clone()
                    };
                }
                retrace(&job, *id)
            }
        };
        match result {
            Ok((job, report)) => {
                if let Some(edit) = self.edit.as_mut() {
                    edit.job = job;
                }
                self.image_dialog = None;
                self.drawing_changed(&[]);
                self.selection =
                    super::CanvasSelection::whole(chipload_job::Source::Image(report.id));
                // Its size and place are in its properties, right after importing.
                self.focus = super::Focus::Image(report.id);
                self.commit();
                let mut lines = Report::of_messages(report.messages.clone());
                if new_background {
                    lines.push(Tone::Info, t!(self, "images-background-next"));
                    self.set_report(lines);
                    self.start_modify(super::modify::ModifyTool::Scale);
                    return true;
                }
                lines.push(Tone::Info, t!(self, "images-traced-next"));
                self.set_report(lines);
                self.set_status(
                    t!(self, "images-traced", file = draft.file.as_str()),
                    STATUS_SECONDS,
                );
                true
            }
            Err(err) => {
                let why = self.say(&err.message());
                if let Some(dialog) = self.image_dialog.as_mut() {
                    dialog.preview = Some(Err(why));
                }
                false
            }
        }
    }

    /// A picture's new size, place and layer from its properties, traced again, as one
    /// undo step (docs/specs/properties-for-tools-and-dxfs.md §3b).
    pub(super) fn set_image_place(&mut self, id: u64, place: &super::forms::ImagePlace) -> bool {
        let Some(edit) = self.edit.as_ref() else {
            return false;
        };
        let mut job = edit.job.clone();
        let Some(image) = job.drawing.images.iter_mut().find(|i| i.id == id) else {
            return false;
        };
        image.width = place.width;
        (image.x, image.y) = (place.x, place.y);
        image.rotation = place.rotation;
        image.layer.clone_from(&place.layer);
        match retrace(&job, id) {
            Ok((job, report)) => {
                if let Some(edit) = self.edit.as_mut() {
                    edit.job = job;
                }
                self.drawing_changed(&[]);
                self.selection =
                    super::CanvasSelection::whole(chipload_job::Source::Image(report.id));
                self.commit();
                self.set_report(Report::of_messages(report.messages));
                true
            }
            Err(err) => {
                self.error_report(Report::failed(
                    t!(self, "images-trace-at-size-failed"),
                    err.message(),
                ));
                false
            }
        }
    }

    /// Wait until the image window's preview is traced (screenshots and tests).
    #[cfg(test)]
    pub fn wait_for_image_preview(&mut self, ctx: &egui::Context) {
        while let Some(dialog) = self.image_dialog.as_mut() {
            if !dialog.step(ctx) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Remove image `id` and its shapes, as one undo step.
    pub fn remove_image(&mut self, id: u64) -> bool {
        let Some(edit) = self.edit.as_mut() else {
            return false;
        };
        match chipload_pipeline::images::remove_image(&edit.job, id) {
            Ok(job) => {
                edit.job = job;
                self.drawing_changed(&[]);
                self.selection = super::CanvasSelection::Nothing;
                self.commit();
                self.set_status(t!(self, "images-removed", id = id), STATUS_SECONDS);
                true
            }
            Err(err) => {
                self.error_report(Report::of_error(err.message()));
                false
            }
        }
    }

    /// A selection of shapes all traced from one image, as that image minus the contours
    /// not selected: an operation selects the image, never its shapes, whose ids change each
    /// time it is traced again (docs/specs/image-trace.md §4, leave-out-shapes.md §5).
    pub(super) fn traced_selection(&self) -> Option<super::CanvasSelection> {
        let edit = self.edit.as_ref()?;
        let super::CanvasSelection::Shapes(ids) = &self.selection else {
            return None;
        };
        // Every shape from one picture, or every shape from one text.
        let mut sources = std::collections::BTreeSet::new();
        for id in ids {
            let shape = edit.job.drawing.shapes.iter().find(|s| s.id == *id)?;
            let source = match (shape.image(), shape.text()) {
                (Some(image), _) => chipload_core::chain::ShapeFrom::Image(image),
                (None, Some(text)) => chipload_core::chain::ShapeFrom::Text(text),
                (None, None) => return None,
            };
            sources.insert(source);
        }
        let from = match sources.len() {
            1 => sources.into_iter().next()?,
            _ => return None,
        };
        let selected = self.selected_ids();
        let left_out: std::collections::BTreeSet<u64> = self
            .contours
            .iter()
            .filter(|c| c.parts.iter().all(|p| p.segment.from == Some(from)))
            .filter(|c| !selected.contains(&c.id))
            .flat_map(super::shapes_of)
            .collect();
        Some(super::CanvasSelection::Whole {
            of: from.into(),
            left_out,
        })
    }

    /// The background picture whose edge is at a screen point, within the pick tolerance:
    /// how one is selected on the canvas, its inside staying free for drawing
    /// (docs/specs/background-pictures.md §2, decision 5).
    pub(super) fn background_edge_at(&self, pos: egui::Pos2) -> Option<u64> {
        if !self.view.is_top() {
            return None;
        }
        self.scene
            .pictures
            .iter()
            .filter(|p| p.background)
            .map(|p| (p.edge_distance(&self.view, pos), p.image))
            .filter(|&(d, _)| d <= crate::view::PICK_TOLERANCE_PX)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, id)| id)
    }

    /// Keep the canvas's pictures in step with the project's images (View > Show images).
    pub(super) fn sync_pictures(&mut self, ctx: &egui::Context) {
        let images: Vec<Image> = self
            .edit
            .as_ref()
            .map(|e| e.job.drawing.images.clone())
            .unwrap_or_default();
        let keys: Vec<PictureKey> = images
            .iter()
            .map(|i| {
                (
                    i.id,
                    i.sha256.clone(),
                    i.x,
                    i.y,
                    i.width,
                    i.rotation,
                    i.trace,
                )
            })
            .collect();
        if keys != self.picture_textures.keys {
            let mut layers = Vec::new();
            for image in &images {
                // In its colours, traced or not (docs/specs/background-pictures.md §4).
                let Ok(colours) = picture_colours(image, CANVAS_TEXTURE_PX) else {
                    continue;
                };
                let height = image.width * f64::from(colours.picture_height)
                    / f64::from(colours.picture_width.max(1));
                let size = [colours.width as usize, colours.height as usize];
                let texture = ctx.load_texture(
                    format!("picture-{}", image.id),
                    ColorImage::from_rgba_unmultiplied(size, &colours.rgba),
                    TextureOptions::LINEAR,
                );
                // Turned about its centre, as its traced shapes are.
                let (cx, cy) = (image.x + image.width / 2.0, image.y + height / 2.0);
                let (hw, hh) = (image.width / 2.0, height / 2.0);
                let corners = [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]].map(|p| {
                    let q = chipload_job::rotated(p, image.rotation);
                    (cx + q[0], cy + q[1])
                });
                let layer = crate::view::PictureLayer {
                    texture: texture.id(),
                    image: image.id,
                    background: image.trace == ImageTrace::Untraced,
                    corners,
                };
                layers.push((layer, texture));
            }
            self.picture_textures = PictureTextures { keys, layers };
        }
        self.scene.pictures = if self.display.images {
            self.picture_textures
                .layers
                .iter()
                .map(|(layer, _)| layer.clone())
                .collect()
        } else {
            Vec::new()
        };
    }

    /// The image window, when open.
    pub(super) fn image_window(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.image_dialog.as_mut() else {
            return;
        };
        if dialog.step(ctx) {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
        let title = match &dialog.target {
            ImageTarget::New { file, .. } => t!(ctx, "images-import-title", file = file.as_str()),
            ImageTarget::Existing(_) => {
                t!(ctx, "images-trace-title", file = dialog.draft.file.as_str())
            }
        };
        let mut open = true;
        let mut apply = false;
        egui::Window::new(title)
            .id(egui::Id::new("image-window"))
            .open(&mut open)
            .resizable(false)
            .fade_in(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.content_rect().center())
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    picture_view(ui, dialog);
                    ui.vertical(|ui| {
                        ui.set_min_width(SETTINGS_WIDTH);
                        let picked = match &dialog.preview {
                            Some(Ok(p)) => Some(p.trace.threshold),
                            _ => None,
                        };
                        settings_form(ui, &mut dialog.draft, picked);
                        ui.separator();
                        summary(ui, dialog);
                        ui.add_space(6.0);
                        let label = match dialog.target {
                            ImageTarget::New { .. } => t!(ui, "images-import"),
                            ImageTarget::Existing(_) => t!(ui, "common-apply"),
                        };
                        apply = ui
                            .add_enabled(dialog.ready(), egui::Button::new(label))
                            .clicked();
                    });
                });
            });
        if apply {
            self.apply_image();
        } else if !open {
            self.image_dialog = None;
        }
    }
}

/// The picture's size in pixels.
fn picture_size(dialog: &ImageDialog) -> (u32, u32) {
    (dialog.picture.width, dialog.picture.height)
}

/// The picture as it will be carved, with the traced lines over it, outlines or centre
/// lines: thin, and hidden with the checkbox under it to judge the detail alone (the user,
/// 2026-11-01, after they were left out on 2026-10-14 for hiding it). Scrolling zooms at
/// the pointer, dragging pans, a double click shows all of it.
fn picture_view(ui: &mut egui::Ui, dialog: &mut ImageDialog) {
    let (w, h) = picture_size(dialog);
    let aspect = f64::from(h) / f64::from(w);
    let scale = (PREVIEW_SIZE.x / w as f32).min(PREVIEW_SIZE.y / h as f32);
    let size = Vec2::new(w as f32 * scale, h as f32 * scale);
    ui.vertical(|ui| {
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        zoom_input(ui, &response, rect, &mut dialog.zoom);
        let uv = dialog.zoom.uv();
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::from_gray(128));
        let background = dialog.draft.trace == ImageTrace::Untraced;
        if background {
            // Untraced: the picture as it is, in its colours.
            if dialog.colour_texture.is_none()
                && let Some(colours) = dialog.colours.clone()
            {
                dialog.colour_texture = Some(ui.ctx().load_texture(
                    "image-colours",
                    colours,
                    TextureOptions::LINEAR,
                ));
            }
            if let Some(texture) = &dialog.colour_texture {
                painter.image(texture.id(), rect, uv, Color32::WHITE);
            }
        } else if let Some(texture) = &dialog.texture {
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        }
        if let Some(Ok(preview)) = &dialog.preview
            && dialog.show_lines
            && !background
        {
            // Lines are in mm from the picture's lower-left corner.
            let width = preview.trace.width;
            let height = width * aspect;
            let to_screen = |(x, y): (f64, f64)| {
                let u = (x / width) as f32;
                let v = 1.0 - (y / height) as f32;
                Pos2::new(
                    rect.left() + (u - uv.left()) / uv.width() * rect.width(),
                    rect.top() + (v - uv.top()) / uv.height() * rect.height(),
                )
            };
            let stroke = Stroke::new(1.0, TRACED);
            for path in &preview.trace.paths {
                let mut points: Vec<Pos2> = path.points.iter().map(|&p| to_screen(p)).collect();
                if path.closed
                    && let Some(&first) = points.first()
                {
                    points.push(first);
                }
                painter.add(egui::Shape::line(points, stroke));
            }
        }
        if !background {
            ui.checkbox(&mut dialog.show_lines, t!(ui, "images-show-lines"))
                .on_hover_text(t!(ui, "images-show-lines-hover"));
        }
        let note = if dialog.zoom.zoom > 1.0 {
            let zoom = format!("{:.0}%", dialog.zoom.zoom * 100.0);
            t!(ui, "images-zoom-note", zoom = zoom)
        } else {
            t!(ui, "images-scroll-to-zoom")
        };
        ui.weak(note);
    });
}

/// Scroll (or pinch) zooms at the pointer, a drag pans, a double click fits.
fn zoom_input(ui: &egui::Ui, response: &egui::Response, rect: Rect, zoom: &mut PreviewZoom) {
    let to_uv = |pos: Pos2, zoom: &PreviewZoom| {
        let uv = zoom.uv();
        Pos2::new(
            uv.left() + (pos.x - rect.left()) / rect.width() * uv.width(),
            uv.top() + (pos.y - rect.top()) / rect.height() * uv.height(),
        )
    };
    if response.double_clicked() {
        *zoom = PreviewZoom::default();
        return;
    }
    if response.dragged() {
        let uv = zoom.uv();
        let delta = response.drag_delta();
        zoom.pan(Vec2::new(
            delta.x / rect.width() * uv.width(),
            delta.y / rect.height() * uv.height(),
        ));
    }
    if let Some(pos) = response.hover_pos() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        let factor = pinch * (scroll * 0.0015).exp();
        if factor != 1.0 {
            let at = to_uv(pos, zoom);
            zoom.zoom_at(at, factor);
        }
    }
}

/// The settings of spec §2, the size and the place. `picked`: the threshold the last
/// preview used, which the slider shows (and starts from) while *auto* is on.
fn settings_form(ui: &mut egui::Ui, draft: &mut Image, picked: Option<u8>) {
    egui::Grid::new("image-settings")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label(t!(ui, "images-trace"))
                .on_hover_text(t!(ui, "images-trace-hover"));
            egui::ComboBox::from_id_salt("image-trace")
                .selected_text(trace_name(ui, draft.trace))
                .show_ui(ui, |ui| {
                    for trace in [
                        ImageTrace::Outline,
                        ImageTrace::CentreLine,
                        ImageTrace::Untraced,
                    ] {
                        let name = trace_name(ui, trace);
                        ui.selectable_value(&mut draft.trace, trace, name);
                    }
                });
            ui.end_row();
            // A background is not traced: nothing to set (background-pictures.md §2).
            if draft.trace == ImageTrace::Untraced {
                return;
            }
            ui.label(t!(ui, "images-threshold"))
                .on_hover_text(t!(ui, "images-threshold-hover"));
            ui.horizontal(|ui| {
                let mut auto = matches!(draft.threshold, ImageThreshold::Auto(_));
                let mut level = match draft.threshold {
                    ImageThreshold::Level(t) => t,
                    ImageThreshold::Auto(_) => picked.unwrap_or(128),
                };
                ui.checkbox(&mut auto, t!(ui, "images-threshold-auto"));
                ui.add_enabled(!auto, egui::Slider::new(&mut level, 1..=254));
                draft.threshold = if auto {
                    ImageThreshold::AUTO
                } else {
                    ImageThreshold::Level(level)
                };
            });
            ui.end_row();
            ui.label(t!(ui, "images-invert"));
            ui.checkbox(&mut draft.invert, t!(ui, "images-invert-check"));
            ui.end_row();
            ui.label(t!(ui, "images-blur"))
                .on_hover_text(t!(ui, "images-blur-hover"));
            ui.add(egui::Slider::new(&mut draft.blur, 0.0..=10.0).suffix(" px"));
            ui.end_row();
            ui.label(t!(ui, "images-smallest-piece"))
                .on_hover_text(t!(ui, "images-smallest-piece-hover"));
            ui.add(
                crate::units::area(&mut draft.min_area)
                    .range(0.0..=100.0)
                    .speed(0.05),
            );
            ui.end_row();
            ui.label(t!(ui, "images-smoothing"))
                .on_hover_text(t!(ui, "images-smoothing-hover"));
            ui.add(
                crate::units::length(&mut draft.smoothing)
                    .range(0.01..=1.0)
                    .speed(0.005),
            );
            ui.end_row();
            ui.label(t!(ui, "images-arcs"))
                .on_hover_text(t!(ui, "images-arcs-hover"));
            ui.checkbox(&mut draft.arcs, t!(ui, "images-arcs-check"));
            ui.end_row();
        });
}

fn trace_name(ui: &egui::Ui, trace: ImageTrace) -> String {
    match trace {
        ImageTrace::Outline => t!(ui, "images-trace-outlines"),
        ImageTrace::CentreLine => t!(ui, "images-trace-centre-lines"),
        ImageTrace::Untraced => t!(ui, "images-trace-none"),
    }
}

/// What the preview traced, or why it couldn't.
fn summary(ui: &mut egui::Ui, dialog: &ImageDialog) {
    match &dialog.preview {
        None => {
            ui.label(t!(ui, "images-tracing"));
        }
        Some(Err(err)) => {
            ui.colored_label(ui.visuals().error_fg_color, err);
        }
        Some(Ok(_)) if dialog.draft.trace == ImageTrace::Untraced => {
            ui.label(t!(ui, "images-background-summary"));
        }
        Some(Ok(p)) => {
            let t = &p.trace;
            let count = t.paths.len();
            let threshold = u32::from(t.threshold);
            let auto = matches!(dialog.draft.threshold, ImageThreshold::Auto(_));
            let found = match (t.centre_lines, auto) {
                (false, false) => t!(ui, "images-found-shapes", count = count),
                (false, true) => t!(
                    ui,
                    "images-found-shapes-auto",
                    count = count,
                    threshold = threshold
                ),
                (true, false) => t!(ui, "images-found-centre-lines", count = count),
                (true, true) => t!(
                    ui,
                    "images-found-centre-lines-auto",
                    count = count,
                    threshold = threshold
                ),
            };
            ui.label(found);
            if let Some((narrow, wide)) = t.widths {
                // Two decimals in mm, four in inches.
                let units = crate::units::display(ui.ctx());
                let width = |mm: f64| match units {
                    chipload_job::Units::Mm => format!("{mm:.2}"),
                    chipload_job::Units::Inch => crate::draw::fixed(mm, units),
                };
                let unit = chipload_pipeline::units::length_unit(units);
                let (narrow, wide) = (width(narrow), format!("{} {unit}", width(wide)));
                ui.label(t!(ui, "images-stroke-widths", narrow = narrow, wide = wide));
            }
            if t.dots > 0 {
                ui.label(t!(ui, "images-dots-left-out", count = t.dots));
            }
            if t.without_arcs > 0 {
                ui.label(t!(ui, "images-kept-as-lines", count = t.without_arcs));
            }
            if t.dropped > 0 {
                ui.label(t!(ui, "images-specks-dropped", count = t.dropped));
            }
            if t.black_at_border {
                ui.label(t!(ui, "images-black-at-border"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_the_point_under_the_pointer() {
        let mut zoom = PreviewZoom::default();
        let at = Pos2::new(0.25, 0.75);
        // Where `at` is within the shown part, before and after.
        let place = |z: &PreviewZoom| {
            let uv = z.uv();
            (
                (at.x - uv.left()) / uv.width(),
                (at.y - uv.top()) / uv.height(),
            )
        };
        let before = place(&zoom);
        zoom.zoom_at(at, 4.0);
        let after = place(&zoom);
        assert_eq!(zoom.zoom, 4.0);
        assert!((before.0 - after.0).abs() < 1e-5 && (before.1 - after.1).abs() < 1e-5);
    }

    #[test]
    fn the_view_stays_on_the_picture() {
        let mut zoom = PreviewZoom::default();
        zoom.zoom_at(Pos2::new(0.0, 0.0), 2.0);
        zoom.pan(Vec2::new(5.0, 5.0));
        let uv = zoom.uv();
        assert!(uv.left() >= 0.0 && uv.top() >= 0.0 && uv.right() <= 1.0 && uv.bottom() <= 1.0);
        zoom.zoom_at(Pos2::new(0.5, 0.5), 1000.0);
        assert_eq!(zoom.zoom, MAX_ZOOM);
        zoom.zoom_at(Pos2::new(0.5, 0.5), 0.0001);
        assert_eq!(
            zoom.uv(),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
        );
    }
}
