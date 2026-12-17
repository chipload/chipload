// SPDX-License-Identifier: GPL-3.0-or-later
//! The simulation's surface and the pictures shown under the drawing.

use chipload_core::Point;
use chipload_core::math;
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape};

use super::{GHOST_FADE, Point3, View};

/// The simulated stock, ready to paint (docs/specs/simulation.md §4): an image for the top
/// view (its texture kept alive by the app) and a coarser surface for 3D.
#[derive(Debug, Clone)]
pub struct SimLayer {
    pub texture: eframe::egui::TextureId,
    /// The grid's lower left and upper right corners, drawing coordinates.
    pub min: Point,
    pub max: Point,
    pub surface: SimSurface,
    /// Finer cells where the 3D view looks, drawn instead of the surface's under it
    /// (docs/specs/simulation-detail.md §3).
    pub patch: Option<SimSurface>,
}

/// A height map as a surface: one vertex per cell centre, row 0 at the lowest Y. A solid
/// (docs/specs/two-sided.md §10.2): cells cut through are left out, so holes are holes, and
/// walls go down to the floors where the surface ends, at the board's edges and round holes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimSurface {
    pub origin: Point,
    pub cell: f64,
    pub columns: usize,
    pub rows: usize,
    pub heights: Vec<f32>,
    /// The bottom of the material under each cell.
    pub floors: Vec<f32>,
    pub colors: Vec<Color32>,
    /// The walls' colour.
    pub wall: Color32,
    /// Its points are already as the board lies turned over (the turned simulation): shown
    /// without turning them again.
    pub raw: bool,
    /// Its left, right, bottom and top edges that lie inside the board (a detail patch's):
    /// no walls along them, as the board goes on there.
    pub inner: [bool; 4],
}

/// One quad to draw: how far into the screen it lies, and its four vertices.
type Quad = (f64, [u32; 4]);

/// A rectangle, lower left and upper right corners.
type Span = (Point, Point);

impl SimSurface {
    /// Cell `k` has no material left: its floor reaches its height.
    fn through(&self, k: usize) -> bool {
        f64::from(self.floors[k]) + chipload_core::tolerances::DEPTH_TOL_MM
            >= f64::from(self.heights[k])
    }

    /// The quad with lower-left vertex (i, j) is drawn: inside the grid, no corner cut
    /// through.
    pub(super) fn kept(&self, i: isize, j: isize) -> bool {
        let (columns, rows) = (self.columns as isize, self.rows as isize);
        if i < 0 || j < 0 || i >= columns - 1 || j >= rows - 1 {
            return false;
        }
        let k = (j * columns + i) as usize;
        let c = self.columns;
        ![k, k + 1, k + c, k + c + 1]
            .iter()
            .any(|&k| self.through(k))
    }

    /// Cell `(i, j)`'s centre, the surface's own coordinates.
    fn centre(&self, i: usize, j: usize) -> Point {
        (
            self.origin.0 + (i as f64 + 0.5) * self.cell,
            self.origin.1 + (j as f64 + 0.5) * self.cell,
        )
    }

    /// The area its quads cover: from the first cell centre to the last.
    pub fn quad_span(&self) -> Span {
        (
            self.centre(0, 0),
            self.centre(self.columns.saturating_sub(1), self.rows.saturating_sub(1)),
        )
    }

    /// The quad with lower-left vertex (i, j) lies wholly inside `span` (a patch drawn
    /// instead of it).
    fn under(&self, span: Option<Span>, i: isize, j: isize) -> bool {
        let Some(((x0, y0), (x1, y1))) = span else {
            return false;
        };
        if i < 0 || j < 0 {
            return false;
        }
        let (lo, hi) = (
            self.centre(i as usize, j as usize),
            self.centre(i as usize + 1, j as usize + 1),
        );
        lo.0 >= x0 && lo.1 >= y0 && hi.0 <= x1 && hi.1 <= y1
    }

    /// The surface as projected triangles, far quads first so near ones cover them; only
    /// quads that reach into `clip` (the screen).
    pub fn mesh(&self, view: &View, fade: bool, clip: Rect) -> Mesh {
        let mut mesh = Mesh::default();
        let mut quads = Vec::new();
        self.add_quads(view, fade, None, clip, &mut mesh, &mut quads);
        finish(mesh, quads)
    }

    /// The surface with `patch` drawn instead of the quads under it, sorted together
    /// (docs/specs/simulation-detail.md §3).
    pub fn mesh_with(&self, patch: &SimSurface, view: &View, fade: bool, clip: Rect) -> Mesh {
        let mut mesh = Mesh::default();
        let mut quads = Vec::new();
        self.add_quads(
            view,
            fade,
            Some(patch.quad_span()),
            clip,
            &mut mesh,
            &mut quads,
        );
        patch.add_quads(view, fade, None, clip, &mut mesh, &mut quads);
        finish(mesh, quads)
    }

    /// Its vertices into `mesh` and its quads (surface and walls) into `quads`, leaving out
    /// those wholly inside `skip`.
    fn add_quads(
        &self,
        view: &View,
        fade: bool,
        skip: Option<Span>,
        clip: Rect,
        mesh: &mut Mesh,
        quads: &mut Vec<Quad>,
    ) {
        if self.columns < 2 || self.rows < 2 {
            return;
        }
        let tint = if fade { GHOST_FADE } else { 1.0 };
        let project = |p: Point3| {
            if self.raw {
                view.to_screen3_raw(p)
            } else {
                view.to_screen3(p)
            }
        };
        // Vertex numbers are within u32: at most a few hundred thousand cells each.
        let base = mesh.vertices.len() as u32;
        mesh.reserve_vertices(self.columns * self.rows);
        for j in 0..self.rows {
            for i in 0..self.columns {
                let k = j * self.columns + i;
                let (x, y) = self.centre(i, j);
                let at = project((x, y, f64::from(self.heights[k])));
                mesh.colored_vertex(at, self.colors[k].gamma_multiply(tint));
            }
        }
        // Depth into the screen grows with x·sin(turn) + y·cos(turn) (View::camera), in mm
        // so a patch's quads sort among the surface's.
        let (sin_t, cos_t) = math::sin_cos(view.turn);
        let depth = |i: f64, j: f64| {
            let x = self.origin.0 + (i + 0.5) * self.cell;
            let y = self.origin.1 + (j + 0.5) * self.cell;
            x * sin_t + y * cos_t
        };
        let vertex = |i: usize, j: usize| base + (j * self.columns + i) as u32;
        let drawn = |i: isize, j: isize| self.kept(i, j) && !self.under(skip, i, j);
        // Off the screen: none of the screen inside the box round its corners.
        let seen = |points: [Pos2; 4]| clip.intersects(Rect::from_points(&points));
        let at = |mesh: &Mesh, v: u32| mesh.vertices[v as usize].pos;
        quads.reserve((self.columns - 1) * (self.rows - 1));
        for j in 0..self.rows - 1 {
            for i in 0..self.columns - 1 {
                if !drawn(i as isize, j as isize) {
                    continue;
                }
                let corners = [
                    vertex(i, j),
                    vertex(i + 1, j),
                    vertex(i + 1, j + 1),
                    vertex(i, j + 1),
                ];
                if !seen(corners.map(|v| at(mesh, v))) {
                    continue;
                }
                quads.push((depth(i as f64 + 0.5, j as f64 + 0.5), corners));
            }
        }
        // Walls where the surface ends, facing the viewer; one facing away lies behind the
        // surface or the board and would cover what is seen through a hole. None beside a
        // quad the patch replaces (the patch has its own), nor along an inner edge.
        if view.is_top() {
            return;
        }
        let wall = self.wall.gamma_multiply(tint);
        let floor_at = |i: usize, j: usize| {
            let (x, y) = self.centre(i, j);
            project((x, y, f64::from(self.floors[j * self.columns + i])))
        };
        // A wall from the surface's vertices `a` to `b` down to the floor under them, if
        // any of it is on the screen.
        let mut add_wall = |mesh: &mut Mesh,
                            depth: f64,
                            (a, ia, ja): (u32, usize, usize),
                            (b, ib, jb): (u32, usize, usize)| {
            let (fa, fb) = (floor_at(ia, ja), floor_at(ib, jb));
            if !seen([at(mesh, a), at(mesh, b), fb, fa]) {
                return;
            }
            let index = mesh.vertices.len() as u32;
            mesh.colored_vertex(fa, wall);
            mesh.colored_vertex(fb, wall);
            quads.push((depth, [a, b, index + 1, index]));
        };
        let facing = |n: (f64, f64)| n.0 * sin_t + n.1 * cos_t < 0.0;
        let [inner_left, inner_right, inner_bottom, inner_top] = self.inner;
        // Edges along X, between vertex rows: quads below (j - 1) and above (j).
        for j in 0..self.rows {
            if (j == 0 && inner_bottom) || (j == self.rows - 1 && inner_top) {
                continue;
            }
            for i in 0..self.columns - 1 {
                let (i, ji) = (i as isize, j as isize);
                if self.under(skip, i, ji - 1) || self.under(skip, i, ji) {
                    continue;
                }
                let normal = match (self.kept(i, ji - 1), self.kept(i, ji)) {
                    (true, false) => (0.0, 1.0),
                    (false, true) => (0.0, -1.0),
                    _ => continue,
                };
                if !facing(normal) {
                    continue;
                }
                let i = i as usize;
                add_wall(
                    mesh,
                    depth(i as f64 + 0.5, j as f64),
                    (vertex(i, j), i, j),
                    (vertex(i + 1, j), i + 1, j),
                );
            }
        }
        // Edges along Y, between vertex columns: quads left (i - 1) and right (i).
        for j in 0..self.rows - 1 {
            for i in 0..self.columns {
                if (i == 0 && inner_left) || (i == self.columns - 1 && inner_right) {
                    continue;
                }
                let (ii, jj) = (i as isize, j as isize);
                if self.under(skip, ii - 1, jj) || self.under(skip, ii, jj) {
                    continue;
                }
                let normal = match (self.kept(ii - 1, jj), self.kept(ii, jj)) {
                    (true, false) => (1.0, 0.0),
                    (false, true) => (-1.0, 0.0),
                    _ => continue,
                };
                if !facing(normal) {
                    continue;
                }
                add_wall(
                    mesh,
                    depth(i as f64, j as f64 + 0.5),
                    (vertex(i, j), i, j),
                    (vertex(i, j + 1), i, j + 1),
                );
            }
        }
    }
}

/// How much of its own size the detail patch reaches past the screen on each side
/// (docs/specs/simulation-detail.md §3).
const PATCH_MARGIN: f64 = 0.1;

/// The part of the board (`board`, as it lies) the 3D view shows in `screen`, a tenth wider
/// on each side and clipped to the board: where a detail patch goes
/// (docs/specs/simulation-detail.md §3). None in top view, or when it is the whole board
/// or none of it. `top` and `bottom` are the board's heights.
pub fn patch_area(view: &View, screen: Rect, board: Span, top: f64, bottom: f64) -> Option<Span> {
    if view.is_top() {
        return None;
    }
    let corners = [
        screen.left_top(),
        screen.right_top(),
        screen.left_bottom(),
        screen.right_bottom(),
    ];
    let (mut lo, mut hi) = (
        (f64::INFINITY, f64::INFINITY),
        (f64::NEG_INFINITY, f64::NEG_INFINITY),
    );
    for corner in corners {
        for z in [top, bottom] {
            let (x, y) = view.lying_at(corner, z);
            lo = (lo.0.min(x), lo.1.min(y));
            hi = (hi.0.max(x), hi.1.max(y));
        }
    }
    let (dx, dy) = ((hi.0 - lo.0) * PATCH_MARGIN, (hi.1 - lo.1) * PATCH_MARGIN);
    let lo = ((lo.0 - dx).max(board.0.0), (lo.1 - dy).max(board.0.1));
    let hi = ((hi.0 + dx).min(board.1.0), (hi.1 + dy).min(board.1.1));
    let empty = !(lo.0 < hi.0 && lo.1 < hi.1);
    let whole = lo == board.0 && hi == board.1;
    (!empty && !whole).then_some((lo, hi))
}

/// The quads as triangles into `mesh`, far ones first.
fn finish(mut mesh: Mesh, mut quads: Vec<Quad>) -> Mesh {
    quads.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    mesh.reserve_triangles(2 * quads.len());
    for (_, [a, b, c, d]) in quads {
        mesh.add_triangle(a, b, c);
        mesh.add_triangle(a, c, d);
    }
    mesh
}

impl SimLayer {
    pub(super) fn paint(&self, painter: &Painter, view: &View, fade: bool) {
        if view.is_top() {
            let rect = Rect::from_two_pos(
                view.to_screen((self.min.0, self.max.1)),
                view.to_screen((self.max.0, self.min.1)),
            );
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            let tint = if fade {
                Color32::WHITE.gamma_multiply(GHOST_FADE)
            } else {
                Color32::WHITE
            };
            painter.image(self.texture, rect, uv, tint);
        } else {
            let clip = painter.clip_rect();
            let mesh = match &self.patch {
                Some(patch) => self.surface.mesh_with(patch, view, fade, clip),
                None => self.surface.mesh(view, fade, clip),
            };
            painter.add(Shape::mesh(mesh));
        }
    }
}

/// A picture, traced or a background, drawn in its colours, faded, under the drawing in top
/// view (View > Show images; docs/specs/image-trace.md §6, background-pictures.md §4).
#[derive(Debug, Clone, PartialEq)]
pub struct PictureLayer {
    pub texture: eframe::egui::TextureId,
    /// The project's image it shows.
    pub image: u64,
    /// Untraced, a background to draw over: picked by its edge only
    /// (docs/specs/background-pictures.md §2).
    pub background: bool,
    /// The picture's corners in drawing coordinates, turned as the picture is: its
    /// lower-left, lower-right, upper-right and upper-left (docs/specs/direct-placement.md).
    pub corners: [Point; 4],
}

/// How strongly a picture shows under the drawing: half, so lines over it stay easy to see
/// in the light and the dark look (background-pictures.md decision 3).
const PICTURE_FADE: f32 = 0.5;

impl PictureLayer {
    /// How far a screen point is from the picture's edge, px.
    pub fn edge_distance(&self, view: &View, at: Pos2) -> f32 {
        let screen = self.corners.map(|c| view.to_screen(c));
        (0..4)
            .map(|i| super::paint::segment_distance(at, screen[i], screen[(i + 1) % 4]))
            .fold(f32::INFINITY, f32::min)
    }

    /// On the stock top, in top view and 3D.
    pub(super) fn paint(&self, painter: &Painter, view: &View) {
        // Two triangles, so a turned picture is drawn turned. The picture's top row is
        // v = 0.
        let color = Color32::WHITE.gamma_multiply(PICTURE_FADE);
        let uv = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];
        let mut mesh = eframe::egui::Mesh::with_texture(self.texture);
        for (corner, (u, v)) in self.corners.iter().zip(uv) {
            mesh.vertices.push(eframe::egui::epaint::Vertex {
                pos: view.to_screen(*corner),
                uv: Pos2::new(u, v),
                color,
            });
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
    }
}
