// SPDX-License-Identifier: GPL-3.0-or-later
//! A drawing file's contours in the Browser, a row each under their layer, and the import's
//! issues that lead to them (docs/specs/dxf-shapes-in-browser.md).

use std::collections::BTreeMap;

use chipload_core::Point;
use chipload_core::chain::{Contour, ShapeFrom};
use chipload_core::tolerances::CHAIN_TOL_MM;
use chipload_dxf::{Issue, Severity};
use chipload_i18n::Message;

use super::browser_row::{ROW_HEIGHT, Row};
use super::*;
use crate::icons::Icon;
use crate::view::Kind;

/// A contour's row: what it is, its size and the worst issue about it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ContourRow {
    pub id: usize,
    pub kind: Kind,
    /// Width and height of its box, mm.
    pub size: (f64, f64),
    /// The worst import issue about it, if any: an error before a warning.
    pub issue: Option<(Severity, Message)>,
}

/// A drawing file's contours by layer: (DXF id, layer) -> rows in contour order.
pub(super) type ContourRows = BTreeMap<(u64, String), Vec<ContourRow>>;

/// The rows of every DXF's and SVG's contours, with the issues about them (§2). Computed
/// once when the drawing changes, not every frame (§4).
pub(super) fn contour_rows(contours: &[Contour], issues: &[Issue]) -> ContourRows {
    let mut rows = ContourRows::new();
    for contour in contours {
        let Some(ShapeFrom::Dxf(dxf)) = source_of(contour) else {
            continue;
        };
        let layer = contour.layers().first().cloned().unwrap_or_default();
        let issue = issues
            .iter()
            .filter(|i| i.contour == Some(contour.id))
            .max_by_key(|i| i.severity == Severity::Error)
            .map(|i| (i.severity, i.text_message.clone()));
        rows.entry((dxf, layer)).or_default().push(ContourRow {
            id: contour.id,
            kind: Kind::of(contour),
            size: size_of(contour),
            issue,
        });
    }
    rows
}

/// Where all of a contour comes from, when it is from one source.
fn source_of(contour: &Contour) -> Option<ShapeFrom> {
    let first = contour.parts.first()?.segment.from;
    contour
        .parts
        .iter()
        .all(|p| p.segment.from == first)
        .then_some(first)
        .flatten()
}

/// The lower and upper corners of a contour's box.
fn box_of(contour: &Contour) -> (Point, Point) {
    let points = contour.points();
    let mut lo = (f64::INFINITY, f64::INFINITY);
    let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for (x, y) in points {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    (lo, hi)
}

fn size_of(contour: &Contour) -> (f64, f64) {
    let (lo, hi) = box_of(contour);
    ((hi.0 - lo.0).max(0.0), (hi.1 - lo.1).max(0.0))
}

/// What a click on a contour's row asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ContourClick {
    /// Pick it alone (Ctrl: as Ctrl+click on the canvas).
    Pick(usize, bool),
    /// Its layer, from its menu.
    Layer,
}

/// A contour must be at least this big on the screen, points, or the view zooms in (§2.1).
const SMALLEST_SHOWN: f32 = 20.0;
/// Nothing is shown smaller than this, mm, when the view zooms in: a zero-length line or a
/// point still gets some of the drawing round it.
const SMALLEST_SPAN_MM: f64 = 1.0;

impl ChiploadApp {
    /// A layer's contour rows at `depth`, only those inside the Browser's visible area built
    /// (§4); the others take their space. The click, and the contour the pointer is on.
    pub(super) fn contour_row_list(
        &self,
        ui: &mut egui::Ui,
        rows: &[ContourRow],
        depth: usize,
        dim: bool,
    ) -> (Option<ContourClick>, Option<usize>) {
        let step = ROW_HEIGHT + ui.spacing().item_spacing.y;
        let top = ui.cursor().top();
        let clip = ui.clip_rect();
        let count = rows.len();
        // The row to scroll to (a Report line about it, §3) is built too.
        let reveal = self
            .reveal_contour
            .and_then(|id| rows.iter().position(|r| r.id == id));
        let visible = |at: f32| ((at - top) / step).floor().max(0.0) as usize;
        let mut first = visible(clip.top()).min(count);
        let mut last = (visible(clip.bottom()) + 1).min(count);
        if let Some(i) = reveal {
            first = first.min(i);
            last = last.max(i + 1);
        }
        let skip = |ui: &mut egui::Ui, rows: usize| {
            if rows > 0 {
                let height = rows as f32 * step - ui.spacing().item_spacing.y;
                ui.allocate_space(egui::vec2(ui.available_width(), height));
            }
        };
        skip(ui, first);
        let mut click = None;
        let mut hovered = None;
        for (i, row) in rows.iter().enumerate().take(last).skip(first) {
            let (out, hover) = self.contour_row(ui, row, depth, dim);
            if Some(i) == reveal {
                out.response.scroll_to_me(Some(egui::Align::Center));
            }
            if out.response.hovered() {
                hovered = Some(row.id);
            }
            if out.response.clicked() {
                let ctrl = ui.input(|i| i.modifiers.command);
                click = Some(ContourClick::Pick(row.id, ctrl));
            }
            out.response.on_hover_text(hover).context_menu(|ui| {
                if ui.button(t!(ui, "sources-select")).clicked() {
                    click = Some(ContourClick::Pick(row.id, false));
                }
                if ui.button(t!(ui, "sources-select-layer")).clicked() {
                    click = Some(ContourClick::Layer);
                }
            });
        }
        skip(ui, count - last);
        (click, hovered)
    }

    /// One contour's row: its number and what it is, its size, a mark when an import issue
    /// is about it; and its hover text.
    fn contour_row(
        &self,
        ui: &mut egui::Ui,
        row: &ContourRow,
        depth: usize,
        dim: bool,
    ) -> (super::browser_row::RowResponse, String) {
        let state = match row.kind {
            Kind::Outer => "outer",
            Kind::Hole => "hole",
            Kind::Open => "open",
            Kind::Invalid => "invalid",
            Kind::Construction => "construction",
        };
        let state = Message::new("sources-contour-state").arg("state", state);
        let units = crate::units::display(ui.ctx()).into();
        let label = t!(
            ui,
            "sources-contour-row",
            id = row.id,
            state = state.render(ui.lang(), units)
        );
        let size = Message::new("sources-contour-size")
            .arg(
                "width",
                chipload_i18n::Value::LengthNumber(row.size.0, chipload_i18n::Digits::Fixed(1)),
            )
            .arg(
                "height",
                chipload_i18n::Value::Length(row.size.1, chipload_i18n::Digits::Fixed(1)),
            )
            .render(ui.lang(), units);
        let icon = match row.kind {
            Kind::Hole => Icon::Circle,
            Kind::Open => Icon::Polyline,
            _ => Icon::Rectangle,
        };
        let selected = self.selected_ids().contains(&row.id);
        let out = Row::new(egui::Id::new(("browser-contour", row.id)), depth, label)
            .icon_tinted(icon, crate::style::Tint::Shapes)
            .trailing(size)
            .dim(dim)
            .selected(selected)
            .alert(matches!(row.issue, Some((Severity::Error, _))))
            .warn(matches!(row.issue, Some((Severity::Warning, _))))
            .show(ui);
        let hover = match &row.issue {
            Some((_, issue)) => issue.render(ui.lang(), units),
            None => t!(ui, "sources-contour-hover"),
        };
        (out, hover)
    }

    /// Open the Browser's folders down to the contour to reveal: Drawing, its file and its
    /// layer (§3).
    pub(super) fn open_to_revealed(&self, ui: &egui::Ui) {
        let Some(id) = self.reveal_contour else {
            return;
        };
        let Some((dxf, layer)) = self
            .contour_rows
            .iter()
            .find(|(_, rows)| rows.iter().any(|r| r.id == id))
            .map(|(key, _)| key.clone())
        else {
            return;
        };
        let group = format!("dxf:{dxf}");
        let layer = chipload_job::Drawing::layer_key(&group, &layer);
        for folder in [
            egui::Id::new("browser-drawing"),
            egui::Id::new(("browser-group", &group)),
            egui::Id::new(("browser-layer", &layer)),
        ] {
            ui.data_mut(|d| d.insert_persisted(folder.with("folder-open"), true));
        }
    }

    /// Contour `id` alone, selected, and in view (§2.1): a click on its row or on a Report
    /// line about it.
    pub(super) fn show_contour(&mut self, id: usize) {
        self.pick_alone(id);
        if let Some((lo, hi)) = self.contours.iter().find(|c| c.id == id).map(box_of) {
            self.bring_into_view(lo, hi);
        }
    }

    /// A Report line about an import issue (§3): its contour, or its place with a ring and
    /// the contour that ends there, if one does.
    pub(super) fn show_issue(&mut self, contour: Option<usize>, at: Option<Point>) {
        if let Some(id) = contour {
            self.show_contour(id);
            self.reveal_contour = Some(id);
            return;
        }
        let Some(at) = at else {
            return;
        };
        let close = |p: Point| chipload_core::primitives::distance(p, at) <= CHAIN_TOL_MM;
        let ending = self.contours.iter().find(|c| {
            c.parts
                .iter()
                .any(|p| close(p.segment.prim.start()) || close(p.segment.prim.end()))
        });
        match ending.map(|c| c.id) {
            Some(id) => {
                self.pick_alone(id);
                self.reveal_contour = Some(id);
            }
            None => self.selection = CanvasSelection::Nothing,
        }
        self.bring_into_view(at, at);
        self.issue_mark = Some(at);
    }

    /// Move the view so the box `lo`..`hi` is inside the canvas, at the same zoom; zoom in
    /// when it is smaller than [`SMALLEST_SHOWN`] on the screen, until it fills about a
    /// third of the canvas (§2.1, decision 4).
    pub(super) fn bring_into_view(&mut self, lo: Point, hi: Point) {
        let Some(rect) = self.canvas_rect() else {
            return;
        };
        let centre = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        let a = self.view.to_screen(lo);
        let b = self.view.to_screen(hi);
        let on_screen = egui::Rect::from_two_pos(a, b);
        let span = on_screen.width().max(on_screen.height());
        if span < SMALLEST_SHOWN {
            let span_mm = (hi.0 - lo.0).max(hi.1 - lo.1).max(SMALLEST_SPAN_MM);
            let wanted = f64::from(rect.width().min(rect.height())) / 3.0;
            let factor = wanted / (span_mm * self.view.scale);
            if factor > 1.0 {
                self.view.zoom_at(rect.center(), factor);
            }
            self.view.keep_at(centre, rect.center());
        } else if !rect.contains_rect(on_screen) {
            self.view.keep_at(centre, rect.center());
        }
    }
}
