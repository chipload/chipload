// SPDX-License-Identifier: GPL-3.0-or-later
//! V-carving: a V-bit follows the centre line (medial axis) of closed shapes, as deep as
//! makes its cut exactly as wide as the shape. See docs/specs/v-carve.md.
//!
//! The medial axis comes from a segment Voronoi diagram of the outline split into chords
//! (boostvoronoi, ADR 0015). It only says where the tool goes: how wide it cuts at every point
//! is the exact distance to the real outline (arcs, not chords), and every move is verified
//! against that distance afterwards.

use chipload_core::Point;
use chipload_core::chain::Contour;
use chipload_core::math;
use chipload_core::order::Ordered;
use chipload_core::primitives::distance;
use chipload_core::tolerances::{
    CHAIN_TOL_MM, DEPTH_TOL_MM, FLOOR_LEFT_SHARE, FLOOR_RIDGE_MM, VCARVE_TOL_MM,
};
use chipload_i18n::{Digits, Message, Value};

use crate::ToolpathError;
use crate::cavalier::{Area, geometry};
use crate::floor::Floor;
use crate::medial::{Graph, Outline, fine_ring, medial_axis};
use crate::model::Move;
use crate::pocket::build_region;
use crate::start::nearest_ties;

/// A V-bit's cutting geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VBit {
    /// Included angle, radians, 0 < angle < π.
    pub angle: f64,
    /// Flat tip, mm (0: pointed).
    pub tip_diameter: f64,
    /// Largest cutting diameter, mm.
    pub diameter: f64,
}

impl VBit {
    /// How much wider the cut gets at the surface per mm of depth, on each side.
    pub fn slope(&self) -> f64 {
        math::tan(self.angle / 2.0)
    }

    /// Radius of the cut at the surface with the tip `depth` below it.
    pub fn radius_at(&self, depth: f64) -> f64 {
        self.tip_diameter / 2.0 + depth * self.slope()
    }

    /// Tip depth for a cut of `radius` at the surface; negative when the tip is wider.
    pub fn depth_for(&self, radius: f64) -> f64 {
        (radius - self.tip_diameter / 2.0) / self.slope()
    }

    /// The deepest it cuts with its cone: beyond, the shank would rub.
    pub fn deepest(&self) -> f64 {
        self.depth_for(self.diameter / 2.0)
    }
}

/// The longest chord of the centre line when it is cleaned up after a floor pass, mm: where
/// the end mill stops reaching is found on each.
const CLEANUP_STEP_MM: f64 = 0.5;

/// A dead-end branch of the centre line (into a corner) shorter than this, mm, is cut out
/// and back from the line it hangs off, instead of as a cut of its own with a lift to safe Z
/// before and after (docs/specs/vcarve-fewer-lifts.md §3.1, decision 2).
const SPUR_OUT_AND_BACK_MM: f64 = 5.0;

/// Two cuts of one walk of the centre line closer than this along it, mm, are joined
/// through the groove already cut instead of with a lift (vcarve-fewer-lifts.md §3.2,
/// decision 3).
const LINK_ALONG_MM: f64 = 10.0;

/// The cut's radius along a walk wobbles where the outline's curves reach the Voronoi
/// diagram as chords; wobbles smaller than this, mm, are smoothed away, never wider than
/// the exact cut (docs/specs/vcarve-smooth.md §2). Half the V-carve tolerance: the other
/// half is how far the centre line's radius may stray between its points (`set_cut`).
const SMOOTH_STEP_MM: f64 = VCARVE_TOL_MM / 2.0;

/// One continuous cut: points and the tip depth below the carved surface at each (>= 0).
#[derive(Debug, Clone, PartialEq)]
pub struct CarvePath {
    pub points: Vec<Point>,
    pub depths: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VcarvePlan {
    /// What is cut, in cut order: the centre line's pieces (where the stroke is at least as
    /// wide as the tip) and the walls.
    pub paths: Vec<CarvePath>,
    /// The same as continuous walks, in cut order: each walk of the centre line whole,
    /// with the tip depth wherever it is (negative where the stroke is narrower than the
    /// tip, which isn't cut), and the walls. Moves are made from these, so a pass can join
    /// two pieces of one walk without a lift (docs/specs/vcarve-fewer-lifts.md).
    pub walks: Vec<CarvePath>,
    /// How many of `walks` each area has, in cut order: an area (a letter, the dot of an
    /// i) gets all its passes before the next (docs/specs/v-carve.md decision 13).
    pub areas: Vec<usize>,
    /// Warnings: strokes narrower than the tip.
    pub notes: Vec<Message>,
    /// Without a floor pass: the contours whose floor between the walls is left at the
    /// surface, all of them in one note for the operation, a fact rather than a warning
    /// (the user, 2026-11-07; docs/specs/vcarve-wide-strokes.md §6).
    pub floor_left: Option<Message>,
    /// The deepest any path goes, mm below the carved surface.
    pub deepest: f64,
    /// Some region was too wide to carve from its centre line: it has walls at the cap, and
    /// a floor pass would clear its floor at the end depth (vcarve-wide-strokes.md §3).
    pub wide: bool,
    /// With a floor pass: each wide region's floor its end mill and the V-bit don't clear
    /// (docs/specs/vcarve-wide-strokes.md §4.1).
    pub floors: Vec<FloorLeft>,
    /// How deep the highest of the floor left standing is, mm below the carved surface: 0
    /// for a wide stroke without a floor pass, the floor's depth less the highest leftover
    /// with one. None when every floor is cleared (docs/specs/vcarve-inlay.md §12).
    pub floor_top: Option<f64>,
    /// With a floor pass: each wide region's floor the V-bit clears in rings where the end
    /// mill doesn't reach (docs/specs/vcarve-floor-cleanup.md).
    pub cleanups: Vec<FloorCleanup>,
}

/// The V-bit's rings over a region's floor where its end mill doesn't reach.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorCleanup {
    /// The region's contours, as "#3, #4".
    pub contours: String,
    /// How long the rings are together, mm, in one pass.
    pub length: f64,
    /// How far apart they are, mm.
    pub step: f64,
}

/// One region's cuts, before they are put in order.
struct Carved {
    axis: Graph,
    /// The walls of a wide stroke at the cap.
    walls: Vec<CarvePath>,
    /// The rings over the floor its floor pass leaves, at the cap.
    rings: Vec<CarvePath>,
    outline: Outline,
}

/// A region's floor that its floor pass leaves partly standing.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorLeft {
    /// The region's contours, as "#3, #4".
    pub contours: String,
    /// The share of the floor cleared, 0 to 1.
    pub cleared: f64,
    /// The largest end mill diameter that would clear it all, mm.
    pub largest: f64,
}

/// Paths for the regions the selected closed contours make (as pockets do: outer minus the
/// contours inside it). `max_depth` is the cap below the carved surface; `start` is where the
/// tool is, for the cut order. `floor`: the radius of the floor pass's end mill, if there is
/// one (docs/specs/vcarve-wide-strokes.md §4). `ignore_kinks`: corners where the outline
/// turns by less than this (radians) get no branch (docs/specs/vcarve-smooth.md §3).
pub fn plan_vcarve(
    contours: &[&Contour],
    bit: &VBit,
    max_depth: f64,
    start: Point,
    floor: Option<f64>,
    ignore_kinks: f64,
) -> Result<VcarvePlan, ToolpathError> {
    plan_vcarve_at(contours, bit, max_depth, start, floor, ignore_kinks, 0.0)
}

/// [`plan_vcarve`] with the outline `below` the carved surface instead of at it: an
/// inlay's plug (docs/specs/vcarve-inlay.md §2.2). `max_depth` is below the outline;
/// every depth in the plan is below the carved surface, `below` deeper
/// ([`VcarvePlan::lower`]), and so is how high the floor left stands, which above the
/// outline the cone's flank still bounds.
pub fn plan_vcarve_at(
    contours: &[&Contour],
    bit: &VBit,
    max_depth: f64,
    start: Point,
    floor: Option<f64>,
    ignore_kinks: f64,
    below: f64,
) -> Result<VcarvePlan, ToolpathError> {
    if !(bit.angle > 0.0 && bit.angle < std::f64::consts::PI) {
        return Err(geometry(Message::new("toolpath-error-vbit-angle").arg(
            "got",
            Value::Number(bit.angle.to_degrees(), Digits::Fixed(3)),
        )));
    }
    let cap = max_depth.min(bit.deepest());
    let cap_radius = bit.radius_at(cap);
    // Each area's centre line and walls, cut nearest first after the loop.
    let mut regions: Vec<Carved> = Vec::new();
    let mut cleanups = Vec::new();
    // The rings over a floor: so close that the ridge between two stands no higher than
    // FLOOR_RIDGE_MM (docs/specs/vcarve-floor-cleanup.md §3).
    let step = bit.tip_diameter + 2.0 * FLOOR_RIDGE_MM * bit.slope();
    let mut notes = Vec::new();
    let mut floors = Vec::new();
    let mut floor_left_ids: Vec<usize> = Vec::new();
    let mut floor_top: Option<f64> = None;
    let mut wide = false;
    let mut standing = |top: f64| floor_top = Some(floor_top.map_or(top, |t: f64| t.min(top)));
    for region in build_region(contours)? {
        let mut walls = Vec::new();
        let mut rings = Vec::new();
        let ids = ids_text(&region.contour_ids);
        let outline = Outline::new(&region.area);
        let mut axis = medial_axis(&region.area, &outline, &ids, "V-carve", VCARVE_TOL_MM)?;
        axis.prune(&outline, VCARVE_TOL_MM);
        axis.prune_kinks(&outline, ignore_kinks, VCARVE_TOL_MM);
        let widest = axis.widest(&outline);
        if widest > cap_radius + VCARVE_TOL_MM {
            wide = true;
            // Too wide to reach both sides: the centre line where the stroke is narrow
            // enough, walls along the outline where it is wider (vcarve-wide-strokes.md §3).
            // Within half the tolerance over the cap the centre line still reaches.
            let reach = cap_radius + VCARVE_TOL_MM / 2.0;
            axis.set_cut(&outline, cap_radius + VCARVE_TOL_MM, VCARVE_TOL_MM);
            walls.extend(wall_rings(&region.area, &outline, cap_radius, cap, &ids)?);
            let inset = cap_radius - bit.tip_diameter / 2.0;
            let floor_of = match floor {
                Some(radius) => {
                    Floor::new(&region.area, inset, bit.slope(), bit.tip_diameter / 2.0)?
                        .map(|f| (f, radius))
                }
                None => None,
            };
            match floor_of {
                Some((floor, radius)) => {
                    // The V-bit cleans up along the centre line where the end mill can't
                    // reach (§4.1, decision 7).
                    axis.densify(CLEANUP_STEP_MM);
                    let full = axis.clone();
                    let reached = floor.reach(radius)?;
                    axis.keep_where(|p, r| r <= reach || !reached.reaches(p));
                    let cleanup =
                        |at: &crate::floor::Reach| full.chords_where(reach, |p| !at.reaches(p));
                    let cleaned = cleanup(&reached);
                    // And in rings over the floor the end mill leaves, overlapping what it
                    // cuts by the tip's radius (docs/specs/vcarve-floor-cleanup.md §3).
                    let tip_radius = bit.tip_diameter / 2.0;
                    let clear = floor.left_areas(radius, tip_radius)?;
                    let most = radius + tip_radius;
                    rings = cleanup_rings(
                        &clear, &outline, cap_radius, cap, tip_radius, step, most, &ids,
                    )?;
                    let length: f64 = rings.iter().map(|r| path_length(&r.points)).sum();
                    if length > 0.0 {
                        cleanups.push(FloorCleanup {
                            contours: ids.clone(),
                            length,
                            step,
                        });
                    }
                    let mut carved = axis.radius_chords();
                    for ring in &rings {
                        carved.extend(ring.points.windows(2).map(|w| (w[0], w[1], cap_radius)));
                    }
                    let high = floor.highest_left(&reached, &carved, cap, cap + below);
                    if high > DEPTH_TOL_MM {
                        standing(cap - high);
                    }
                    let left = floor.left_share(&reached, &cleaned);
                    if left > FLOOR_LEFT_SHARE {
                        floors.push(FloorLeft {
                            contours: ids.clone(),
                            cleared: 1.0 - left,
                            largest: 2.0 * floor.largest_clearing(radius, cleanup)?,
                        });
                    }
                }
                None => {
                    axis.keep_within(reach);
                    if floor.is_none() {
                        floor_left_ids.extend(&region.contour_ids);
                        standing(0.0);
                    }
                }
            }
        } else {
            axis.set_cut(&outline, cap_radius, VCARVE_TOL_MM);
        }
        axis.verify(&region.area, &outline, &ids)?;
        let narrow = axis.narrow_length(bit.tip_diameter / 2.0);
        if narrow > VCARVE_TOL_MM {
            notes.push(
                Message::new("toolpath-vcarve-narrow")
                    .arg("contours", ids.as_str())
                    .arg("narrow", fixed3(narrow))
                    .arg("tip", fixed3(bit.tip_diameter)),
            );
        }
        regions.push(Carved {
            axis,
            walls,
            rings,
            outline,
        });
    }
    // One note for every wide region: the cap and the width are the operation's.
    floor_left_ids.sort_unstable();
    floor_left_ids.dedup();
    let floor_left = (!floor_left_ids.is_empty()).then(|| {
        let note = if bit.deepest() < max_depth {
            Message::new("toolpath-vcarve-floor-left-bit").arg("across", fixed3(bit.diameter))
        } else {
            Message::new("toolpath-vcarve-floor-left")
        };
        note.arg("contours", ids_text(&floor_left_ids))
            .arg("cap", fixed3(cap))
            .arg("wide", fixed3(2.0 * cap_radius))
    });
    let (paths, walks, areas) = areas_in_order(regions, bit, cap, start, cap_radius);
    let deepest = paths
        .iter()
        .flat_map(|p| p.depths.iter().copied())
        .fold(0.0, f64::max);
    let mut plan = VcarvePlan {
        paths,
        walks,
        areas,
        notes,
        floor_left,
        deepest,
        wide,
        floors,
        floor_top,
        cleanups,
    };
    if below > 0.0 {
        plan.lower(below);
    }
    Ok(plan)
}

/// The areas' cuts and walks in cut order, and how many walks each area has: the area
/// nearest the tool first (`area_gap`; equally near, the first), its centre line walked
/// from where the tool is, then its walls nearest first, then the rings over its floor,
/// nearest first, each joined to the one before at the cap where they are no farther than
/// `LINK_ALONG_MM` apart and the cone stays within the outline (`radius` from it) between
/// them: the floor there is cut to the cap anyway, so the link cuts nothing it shouldn't;
/// the next area from where that one ends.
fn areas_in_order(
    mut regions: Vec<Carved>,
    bit: &VBit,
    cap: f64,
    start: Point,
    radius: f64,
) -> (Vec<CarvePath>, Vec<CarvePath>, Vec<usize>) {
    let mut paths = Vec::new();
    let mut walks = Vec::new();
    let mut areas = Vec::new();
    let mut at = start;
    while !regions.is_empty() {
        let here = at;
        let pick = nearest_ties(
            regions
                .iter()
                .enumerate()
                .map(|(i, c)| (i, area_gap(&c.axis, &c.walls, &c.rings, here))),
        )
        .into_iter()
        .next()
        .unwrap_or(0);
        let Carved {
            axis: graph,
            walls,
            rings,
            outline,
        } = regions.remove(pick);
        let before = walks.len();
        for mut walked in graph.walk(at) {
            start_loop_shallowest(&mut walked);
            smooth_radii(&mut walked, SMOOTH_STEP_MM);
            let pieces = carve_pieces(&walked, bit, cap);
            if pieces.is_empty() {
                continue;
            }
            paths.extend(pieces);
            walks.push(CarvePath {
                points: walked.iter().map(|w| w.0).collect(),
                depths: walked.iter().map(|w| bit.depth_for(w.1).min(cap)).collect(),
            });
        }
        if let Some(&end) = paths.last().and_then(|p| p.points.last())
            && walks.len() > before
        {
            at = end;
        }
        let walls = nearest_first(walls, &mut at);
        paths.extend(walls.iter().cloned());
        walks.extend(walls);
        let rings = linked(
            nearest_first(rings, &mut at),
            &outline,
            radius,
            LINK_ALONG_MM,
        );
        paths.extend(rings.iter().cloned());
        walks.extend(rings);
        if walks.len() > before {
            areas.push(walks.len() - before);
        }
    }
    (paths, walks, areas)
}

/// A closed walk (a loop of the centre line: an O, the bowl of an a, a ring) started at its
/// shallowest point, where the stroke is narrowest, so the tool goes in there rather than
/// plunging to the depth of wherever the walk began (the review of 2026-11-22). A loop that
/// is no shallower anywhere than where it starts, by more than the tolerance, is left as
/// it is. Open walks start at a corner already, at depth 0.
fn start_loop_shallowest(walk: &mut Vec<(Point, f64)>) {
    let n = walk.len();
    if n < 3 || distance(walk[0].0, walk[n - 1].0) > CHAIN_TOL_MM {
        return;
    }
    let mut k = 0;
    for (i, w) in walk.iter().enumerate().take(n - 1) {
        if w.1 < walk[k].1 {
            k = i;
        }
    }
    if k == 0 || walk[k].1 >= walk[0].1 - VCARVE_TOL_MM {
        return;
    }
    walk.pop();
    walk.rotate_left(k);
    walk.push(walk[0]);
}

/// How far an area is from `at`: to its centre line's nearest node with an edge, or its
/// walls' or rings' nearest point.
fn area_gap(graph: &Graph, walls: &[CarvePath], rings: &[CarvePath], at: Point) -> f64 {
    let degrees = graph.degrees();
    let nodes = graph
        .nodes
        .iter()
        .zip(&degrees)
        .filter(|&(_, &d)| d > 0)
        .map(|(&p, _)| p);
    let wall_points = walls
        .iter()
        .chain(rings)
        .flat_map(|w| w.points.iter().copied());
    nodes
        .chain(wall_points)
        .map(|p| distance(at, p))
        .fold(f64::INFINITY, f64::min)
}

impl VcarvePlan {
    /// Every depth `by` deeper: the carving of an outline that lies `by` below the carved
    /// surface (an inlay's plug, docs/specs/vcarve-inlay.md §2.2). Where a walk was too
    /// narrow for the tip, its depth may now be above the outline and still below the
    /// surface: it is cut there, the cone as wide as the outline is.
    pub fn lower(&mut self, by: f64) {
        for path in self.paths.iter_mut().chain(self.walks.iter_mut()) {
            for d in &mut path.depths {
                *d += by;
            }
        }
        self.deepest += by;
        self.floor_top = self.floor_top.map(|top| top + by);
    }

    /// The walks, area by area (`areas`).
    pub fn area_walks(&self) -> Vec<&[CarvePath]> {
        let mut rest = self.walks.as_slice();
        let mut split = Vec::new();
        for &n in &self.areas {
            let (area, after) = rest.split_at(n.min(rest.len()));
            split.push(area);
            rest = after;
        }
        split
    }
}

/// Moves for the areas: each area all its passes before the next, pass by pass, each no
/// deeper than its level (depths below the carved surface, ascending; the last is the
/// deepest). A later pass only runs where the previous one stopped short. Starts and ends
/// retracted to `safe_z`.
pub fn vcarve_moves(
    areas: &[&[CarvePath]],
    levels: &[f64],
    surface_z: f64,
    safe_z: f64,
    feed: f64,
    plunge_feed: f64,
) -> Vec<Move> {
    let mut moves = vec![Move::rapid_z(safe_z)];
    for paths in areas {
        area_moves(
            &mut moves,
            paths,
            levels,
            surface_z,
            safe_z,
            feed,
            plunge_feed,
        );
    }
    moves
}

/// One area's passes. In each, every walk is cut where it is deeper than the pass before
/// reached (the first: where the stroke is as wide as the tip), no deeper than the pass's
/// level, in runs joined through the groove already cut (`pass_runs`); a lift to safe Z
/// only between runs.
fn area_moves(
    moves: &mut Vec<Move>,
    walks: &[CarvePath],
    levels: &[f64],
    surface_z: f64,
    safe_z: f64,
    feed: f64,
    plunge_feed: f64,
) {
    let mut above = 0.0;
    for &level in levels {
        for walk in walks {
            for run in pass_runs(walk, above, level, LINK_ALONG_MM) {
                let Some(&first) = run.points.first() else {
                    continue;
                };
                let z_of = |d: f64| surface_z - d;
                moves.push(Move::rapid_xy(first));
                let mut z = z_of(run.depths[0]);
                moves.push(Move::feed_z(z, plunge_feed));
                let mut at = first;
                for (&p, &d) in run.points.iter().zip(&run.depths).skip(1) {
                    let next = z_of(d);
                    // Steeper than 45° down: the plunge feed (decision 10).
                    let rate = if z - next > distance(at, p) {
                        plunge_feed
                    } else {
                        feed
                    };
                    moves.push(Move::feed_xyz(p, next, rate));
                    (at, z) = (p, next);
                }
                moves.push(Move::rapid_z(safe_z));
            }
        }
        above = level;
    }
}

/// What one pass cuts of `walk`: where its depth is more than `above` (what the passes
/// before reached; 0 for the first, so nothing narrower than the tip), no deeper than
/// `level`, starting and ending at `above` where the depth crosses it. Two such pieces at
/// most `link` apart along the walk are one run: between them the walk is no deeper than
/// `above`, so it is cut to its full depth already, and the tool follows it at that depth,
/// travelling through the groove without cutting; where the stroke is narrower than the
/// tip, a little above the surface, the cone as wide as the stroke
/// (docs/specs/vcarve-fewer-lifts.md §3.2). Out into a corner's tip and back to where the
/// cut stopped, it turns there instead. Depths below the carved surface.
fn pass_runs(walk: &CarvePath, above: f64, level: f64, link: f64) -> Vec<CarvePath> {
    let cut = |d: f64| d > above + DEPTH_TOL_MM;
    // The walk with the points where the depth crosses `above`, each marked as cut or not.
    let mut marked: Vec<(Point, f64, bool)> = Vec::new();
    for (i, (&p, &d)) in walk.points.iter().zip(&walk.depths).enumerate() {
        if i > 0 {
            let (q, e) = (walk.points[i - 1], walk.depths[i - 1]);
            if cut(e) != cut(d) && (d - e).abs() > 0.0 {
                let t = (above - e) / (d - e);
                let at = (q.0 + (p.0 - q.0) * t, q.1 + (p.1 - q.1) * t);
                marked.push((at, above, true));
            }
        }
        marked.push((p, if cut(d) { d.min(level) } else { d }, cut(d)));
    }
    let empty = || CarvePath {
        points: Vec::new(),
        depths: Vec::new(),
    };
    let mut runs = Vec::new();
    let mut run = empty();
    let mut gap: Vec<(Point, f64)> = Vec::new();
    for (p, depth, is_cut) in marked {
        if !is_cut {
            if !run.points.is_empty() {
                gap.push((p, depth));
            }
            continue;
        }
        if let Some(&last) = run.points.last()
            && !gap.is_empty()
        {
            let mut from = last;
            let mut along = 0.0;
            for &(g, _) in &gap {
                along += distance(from, g);
                from = g;
            }
            along += distance(from, p);
            if distance(last, p) <= CHAIN_TOL_MM {
                // Out into a corner's tip and back: it turns where the cut stopped.
            } else if along <= link {
                for &(g, e) in &gap {
                    run.points.push(g);
                    run.depths.push(e);
                }
            } else {
                runs.push(std::mem::replace(&mut run, empty()));
            }
        }
        gap.clear();
        // Not the same point twice (where it turned): no move of no length.
        let repeat = run
            .points
            .last()
            .is_some_and(|&last| distance(last, p) <= CHAIN_TOL_MM)
            && run
                .depths
                .last()
                .is_some_and(|&e| (e - depth).abs() <= DEPTH_TOL_MM);
        if !repeat {
            run.points.push(p);
            run.depths.push(depth);
        }
    }
    runs.push(run);
    runs.retain(|r| r.points.len() >= 2);
    runs
}

/// Pass depths below the carved surface, the last exactly `depth`.
///
/// Without a step down, `passes` passes that each remove the same cross-section
/// (docs/specs/v-carve.md decision 12): a V groove's cross-section grows as its depth
/// squared, so pass k of n goes to `depth` × √(k / n). With a step down, equal steps none
/// deeper than it, as in a pocket (docs/specs/vcarve-step-down.md). Where a stroke is
/// shallower than a pass, that pass finds nothing left to cut.
pub fn carve_levels(depth: f64, passes: u32, step_down: Option<f64>) -> Vec<f64> {
    match step_down {
        Some(step) if step > 0.0 => {
            // A validated job keeps this to at most MAX_VCARVE_PASSES.
            let count = ((depth - DEPTH_TOL_MM) / step).ceil().max(1.0) as u32;
            even_levels(depth, count, |k, n| f64::from(k) / f64::from(n))
        }
        _ => even_levels(depth, passes.max(1), |k, n| {
            (f64::from(k) / f64::from(n)).sqrt()
        }),
    }
}

/// `count` levels down to `depth`, level k at `depth` × `share(k, count)`, the last exactly
/// `depth`.
fn even_levels(depth: f64, count: u32, share: impl Fn(u32, u32) -> f64) -> Vec<f64> {
    (1..=count)
        .map(|k| {
            if k == count {
                depth
            } else {
                depth * share(k, count)
            }
        })
        .collect()
}

/// Pieces of `path` where `keep(depth)`, cut at `level` where the depth crosses it.
fn split_where(path: &CarvePath, keep: impl Fn(f64) -> bool, level: f64) -> Vec<CarvePath> {
    let mut pieces = Vec::new();
    let mut current = CarvePath {
        points: Vec::new(),
        depths: Vec::new(),
    };
    let n = path.points.len();
    for i in 0..n {
        let (p, d) = (path.points[i], path.depths[i]);
        if i > 0 {
            let (q, e) = (path.points[i - 1], path.depths[i - 1]);
            if keep(e) != keep(d) && (d - e).abs() > 0.0 {
                let t = (level - e) / (d - e);
                let at = (q.0 + (p.0 - q.0) * t, q.1 + (p.1 - q.1) * t);
                current.points.push(at);
                current.depths.push(level);
                if !keep(d) {
                    pieces.push(std::mem::replace(
                        &mut current,
                        CarvePath {
                            points: Vec::new(),
                            depths: Vec::new(),
                        },
                    ));
                }
            }
        }
        if keep(d) {
            current.points.push(p);
            current.depths.push(d);
        }
    }
    pieces.push(current);
    pieces.retain(|piece| piece.points.len() >= 2);
    pieces
}

/// Smooth a walk's cut radii (vcarve-smooth.md §2): the radius goes up and down only by
/// at least `step` between turning points, never above the exact radius, at most `step`
/// below it. The turning points are the highs and lows that `step` or more separates from
/// the next (a zigzag with that threshold); between two, the radius is made to only rise or
/// only fall by taking, at each point, the least exact radius between it and the turning
/// point it heads for.
fn smooth_radii(walk: &mut [(Point, f64)], step: f64) {
    let n = walk.len();
    if n < 3 {
        return;
    }
    let r: Vec<f64> = walk.iter().map(|w| w.1).collect();
    // The turning points, with the ends. Before the first swing of `step`, the lowest and
    // highest points so far: the one the swing leaves from is the first turning point.
    let mut turns = vec![0];
    let (mut low, mut high) = (0, 0);
    let mut candidate = 0;
    let mut rising: Option<bool> = None;
    for i in 1..n {
        match rising {
            None => {
                if r[i] < r[low] {
                    low = i;
                }
                if r[i] > r[high] {
                    high = i;
                }
                if r[i] - r[low] >= step {
                    if low != 0 {
                        turns.push(low);
                    }
                    rising = Some(true);
                    candidate = i;
                } else if r[high] - r[i] >= step {
                    if high != 0 {
                        turns.push(high);
                    }
                    rising = Some(false);
                    candidate = i;
                }
            }
            Some(true) => {
                if r[i] >= r[candidate] {
                    candidate = i;
                } else if r[candidate] - r[i] >= step {
                    turns.push(candidate);
                    candidate = i;
                    rising = Some(false);
                }
            }
            Some(false) => {
                if r[i] <= r[candidate] {
                    candidate = i;
                } else if r[i] - r[candidate] >= step {
                    turns.push(candidate);
                    candidate = i;
                    rising = Some(true);
                }
            }
        }
    }
    if turns.last() != Some(&(n - 1)) {
        turns.push(n - 1);
    }
    // The start less than a step from the first turning point: that one goes, so the walk
    // rarely begins with a reversal smaller than the step. Between turning points there is
    // none; only a walk's first or last move may turn back by less (when the start, a bump
    // and a dip all lie within a step, no profile within a step of the exact one avoids it).
    if turns.len() > 2 && (r[turns[1]] - r[0]).abs() < step {
        turns.remove(1);
    }
    for pair in turns.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if r[b] >= r[a] {
            // Rising to b: each point no more than any after it, up to b.
            let mut least = r[b];
            for i in (a..=b).rev() {
                least = least.min(r[i]);
                walk[i].1 = least;
            }
        } else {
            // Falling to b: each point no more than any before it, from a.
            let mut least = r[a];
            for i in a..=b {
                least = least.min(r[i]);
                walk[i].1 = least;
            }
        }
    }
}

/// A walked path (points and cut radius) as cuts: the tip depth for each radius, without the
/// parts narrower than the tip.
fn carve_pieces(walked: &[(Point, f64)], bit: &VBit, cap: f64) -> Vec<CarvePath> {
    let path = CarvePath {
        points: walked.iter().map(|w| w.0).collect(),
        depths: walked.iter().map(|w| bit.depth_for(w.1).min(cap)).collect(),
    };
    split_where(&path, |d| d >= -DEPTH_TOL_MM, 0.0)
        .into_iter()
        .map(|mut piece| {
            for d in &mut piece.depths {
                *d = d.max(0.0);
            }
            piece
        })
        .filter(|piece| piece.depths.iter().any(|&d| d > DEPTH_TOL_MM))
        .collect()
}

/// The walls of a region too wide to carve from its centre line: the region shrunk by the
/// cut's radius at the surface, `radius`, each loop a closed path at `depth`, its cone
/// touching the outline at the surface (vcarve-wide-strokes.md §3.1). Every point and the
/// middle of every chord is checked to keep the cone inside the outline.
fn wall_rings(
    area: &Area,
    outline: &Outline,
    radius: f64,
    depth: f64,
    ids: &str,
) -> Result<Vec<CarvePath>, ToolpathError> {
    closed_rings(&area.shrunk(radius)?, outline, radius, depth, ids)
}

/// The rings over the floor a floor pass leaves (docs/specs/vcarve-floor-cleanup.md §3):
/// each of the `clear` areas shrunk by the tip's radius, then by a `step` more and more
/// until nothing is left, at `depth`, checked as the walls are (`radius`: the cut's radius
/// at the surface). No area is wider than `most` from its edge, so the steps end there.
#[allow(clippy::too_many_arguments)]
fn cleanup_rings(
    clear: &[Area],
    outline: &Outline,
    radius: f64,
    depth: f64,
    tip_radius: f64,
    step: f64,
    most: f64,
    ids: &str,
) -> Result<Vec<CarvePath>, ToolpathError> {
    let mut rings = Vec::new();
    if step <= 0.0 {
        return Ok(rings);
    }
    for area in clear {
        let mut k = 0.0;
        loop {
            let inset = tip_radius + k * step;
            if inset > most + step {
                break;
            }
            let inner = if inset > 0.0 {
                area.shrunk(inset)?
            } else {
                vec![area.clone()]
            };
            if inner.is_empty() {
                break;
            }
            rings.extend(closed_rings(&inner, outline, radius, depth, ids)?);
            k += 1.0;
        }
    }
    Ok(rings)
}

/// Each loop of `areas` a closed path at `depth`, every point and the middle of every chord
/// checked to keep the cone (`radius` wide at the surface) inside the outline.
fn closed_rings(
    areas: &[Area],
    outline: &Outline,
    radius: f64,
    depth: f64,
    ids: &str,
) -> Result<Vec<CarvePath>, ToolpathError> {
    let mut rings = Vec::new();
    for inner in areas {
        for pline in std::iter::once(&inner.outer).chain(&inner.holes) {
            let mut points = fine_ring(pline, VCARVE_TOL_MM);
            let Some(&first) = points.first() else {
                continue;
            };
            points.push(first);
            for w in points.windows(2) {
                let middle = ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
                for p in [w[0], middle] {
                    if outline.distance(p) + VCARVE_TOL_MM < radius {
                        return Err(geometry(
                            Message::new("toolpath-error-vcarve-verification")
                                .arg("contours", ids)
                                .arg("at", Value::Point(p.0, p.1, Digits::Fixed(3))),
                        ));
                    }
                }
            }
            let depths = vec![depth; points.len()];
            rings.push(CarvePath { points, depths });
        }
    }
    Ok(rings)
}

/// `rings` (closed, in cut order) each joined to the one before where it starts at most
/// `gap` from where that ends and the cone stays within the outline between them: at
/// least `radius` from it, everywhere along the straight link.
fn linked(rings: Vec<CarvePath>, outline: &Outline, radius: f64, gap: f64) -> Vec<CarvePath> {
    let mut joined: Vec<CarvePath> = Vec::new();
    for ring in rings {
        if let Some(last) = joined.last_mut()
            && let (Some(&a), Some(&b)) = (last.points.last(), ring.points.first())
            && distance(a, b) <= gap
            && clear_between(a, b, outline, radius)
        {
            last.points.extend(ring.points);
            last.depths.extend(ring.depths);
            continue;
        }
        joined.push(ring);
    }
    joined
}

/// Whether the straight line from `a` to `b` stays at least `radius` from the outline, to
/// the tolerance, checked at every tolerance's length along it.
fn clear_between(a: Point, b: Point, outline: &Outline, radius: f64) -> bool {
    let n = (distance(a, b) / VCARVE_TOL_MM).ceil().max(1.0);
    let mut i = 0.0;
    while i <= n {
        let t = i / n;
        let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        if outline.distance(p) + VCARVE_TOL_MM < radius {
            return false;
        }
        i += 1.0;
    }
    true
}

/// How long a path is along its points, mm.
fn path_length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| distance(w[0], w[1])).sum()
}

/// The closed `rings` in cut order: each the nearest to where the tool is (`at`), started at
/// its point nearest that; `at` ends where the last one closes. Equally near
/// (`nearest_ties`): the first ring, the lowest then leftmost point.
fn nearest_first(mut rings: Vec<CarvePath>, at: &mut Point) -> Vec<CarvePath> {
    let mut ordered = Vec::new();
    while !rings.is_empty() {
        let here = *at;
        let gap = |ring: &CarvePath| {
            ring.points
                .iter()
                .map(|&p| distance(here, p))
                .fold(f64::INFINITY, f64::min)
        };
        let pick = nearest_ties(rings.iter().enumerate().map(|(i, r)| (i, gap(r))))
            .into_iter()
            .next()
            .unwrap_or(0);
        let mut ring = rings.remove(pick);
        // Closed: the last point repeats the first. Start at the nearest instead.
        ring.points.pop();
        ring.depths.pop();
        let near = ring
            .points
            .iter()
            .enumerate()
            .map(|(k, &p)| (k, distance(here, p)));
        let k = nearest_ties(near)
            .into_iter()
            .min_by_key(|&k| (Ordered(ring.points[k].1), Ordered(ring.points[k].0)))
            .unwrap_or(0);
        ring.points.rotate_left(k);
        ring.depths.rotate_left(k);
        if let (Some(&p), Some(&d)) = (ring.points.first(), ring.depths.first()) {
            ring.points.push(p);
            ring.depths.push(d);
            *at = p;
        }
        ordered.push(ring);
    }
    ordered
}

/// A length with 3 decimals, for notes.
/// An edge's length along its points, mm.
fn edge_length(edge: &crate::medial::Edge) -> f64 {
    edge.points.windows(2).map(|w| distance(w[0], w[1])).sum()
}

fn fixed3(mm: f64) -> Value {
    Value::Length(mm, Digits::Fixed(3))
}

fn ids_text(ids: &[usize]) -> String {
    ids.iter()
        .map(|i| format!("#{i}"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl Graph {
    /// The largest distance to the outline along the axis: how wide the widest part is.
    fn widest(&self, outline: &Outline) -> f64 {
        self.edges
            .iter()
            .filter(|e| e.alive)
            .flat_map(|e| e.points.iter().map(|&p| outline.distance(p)))
            .fold(0.0, f64::max)
    }

    /// within the outline, checked at points between the stored ones against the exact
    /// distance; and every point is inside the region.
    fn verify(&self, area: &Area, outline: &Outline, ids: &str) -> Result<(), ToolpathError> {
        for edge in self.edges.iter().filter(|e| e.alive) {
            for k in 0..edge.points.len().saturating_sub(1) {
                let (a, b) = (edge.points[k], edge.points[k + 1]);
                let (ra, rb) = (edge.radii[k], edge.radii[k + 1]);
                for step in 0..=4 {
                    let t = f64::from(step) / 4.0;
                    let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    let r = ra + (rb - ra) * t;
                    let room = outline.distance(p);
                    let inside = area.contains(p) || room <= VCARVE_TOL_MM;
                    if !inside || r > room + VCARVE_TOL_MM {
                        return Err(geometry(
                            Message::new("toolpath-error-vcarve-verification")
                                .arg("contours", ids)
                                .arg("at", Value::Point(p.0, p.1, Digits::Fixed(3))),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// Length of axis where the stroke is narrower than the tip, not counting the tips of
    /// corners (from the corner, where the width is 0, up to where the tip fits).
    fn narrow_length(&self, tip_radius: f64) -> f64 {
        if tip_radius <= 0.0 {
            return 0.0;
        }
        let mut total = 0.0;
        for edge in self.edges.iter().filter(|e| e.alive) {
            let corner_at = |k: usize| edge.radii[k] <= CHAIN_TOL_MM;
            let mut run = 0.0;
            let mut from_corner = false;
            for k in 0..edge.points.len() {
                let narrow = edge.radii[k] < tip_radius - CHAIN_TOL_MM;
                if narrow && run == 0.0 {
                    from_corner = corner_at(k);
                }
                if k > 0 && narrow && edge.radii[k - 1] < tip_radius - CHAIN_TOL_MM {
                    run += distance(edge.points[k - 1], edge.points[k]);
                }
                let ends = k + 1 == edge.points.len();
                if !narrow || ends {
                    let to_corner = narrow && corner_at(k);
                    if !(from_corner || to_corner) {
                        total += run;
                    }
                    run = 0.0;
                    from_corner = false;
                }
            }
        }
        total
    }

    /// The dead-end branch from `node` along unused edge `e`: its edges in order, when it
    /// reaches an end of the axis (a corner) within `limit` mm, through nodes with no other
    /// unused edge.
    fn spur(
        &self,
        node: usize,
        e: usize,
        used: &[bool],
        left: &[usize],
        limit: f64,
    ) -> Option<Vec<usize>> {
        let mut chain = vec![e];
        let mut length = edge_length(&self.edges[e]);
        let mut at = self.edges[e].other(node);
        loop {
            if length > limit || chain.len() > self.edges.len() {
                return None;
            }
            match left[at] {
                1 => return Some(chain),
                2 => {
                    let onward = (0..self.edges.len()).find(|&f| {
                        !used[f] && !chain.contains(&f) && self.edges[f].ends.contains(&at)
                    })?;
                    length += edge_length(&self.edges[onward]);
                    at = self.edges[onward].other(at);
                    chain.push(onward);
                }
                _ => return None,
            }
        }
    }

    /// Cut the short dead-end branches at `node` out and back (vcarve-fewer-lifts.md
    /// §3.1): out along each to its corner and back along it to `node`, added to `path`.
    /// Not the last edge left at `node`: the walk goes on along that one anyway.
    fn spurs_out_and_back(
        &self,
        node: usize,
        path: &mut Vec<(Point, f64)>,
        used: &mut [bool],
        left: &mut [usize],
    ) {
        loop {
            if left[node] < 2 {
                return;
            }
            let found = (0..self.edges.len())
                .filter(|&e| !used[e] && self.edges[e].ends.contains(&node))
                .find_map(|e| self.spur(node, e, used, left, SPUR_OUT_AND_BACK_MM));
            let Some(chain) = found else {
                return;
            };
            let mut out: Vec<(Point, f64)> = Vec::new();
            let mut at = node;
            for &e in &chain {
                used[e] = true;
                let edge = &self.edges[e];
                left[edge.ends[0]] -= 1;
                left[edge.ends[1]] -= 1;
                let walked = edge.from(at);
                let skip = usize::from(!out.is_empty());
                out.extend(walked.into_iter().skip(skip));
                at = edge.other(at);
            }
            let skip = usize::from(!path.is_empty());
            let back: Vec<(Point, f64)> = out.iter().rev().skip(1).copied().collect();
            path.extend(out.into_iter().skip(skip));
            path.extend(back);
        }
    }

    /// Every alive edge once, in continuous paths found by a greedy walk: each starts at the
    /// nearest end of the axis with an edge left (a corner, at depth 0), else the nearest
    /// node with an odd number of edges left, else any; ties by (y, x). The walk goes on
    /// where it can, so dead ends are left for later paths to start from; short dead ends
    /// (corners) on its way are cut out and back as it passes them.
    fn walk(&self, start: Point) -> Vec<Vec<(Point, f64)>> {
        let mut used: Vec<bool> = self.edges.iter().map(|e| !e.alive).collect();
        let mut left: Vec<usize> = self.degrees();
        // Ends of the axis: corners, where the cut starts at depth 0.
        let end: Vec<bool> = left.iter().map(|&d| d == 1).collect();
        let mut at = start;
        let mut paths = Vec::new();
        while left.iter().any(|&d| d > 0) {
            let key = |n: usize| {
                let p = self.nodes[n];
                (
                    !end[n],
                    left[n].is_multiple_of(2),
                    distance(at, p),
                    p.1,
                    p.0,
                )
            };
            let Some(mut node) = (0..self.nodes.len())
                .filter(|&n| left[n] > 0)
                .min_by(|&a, &b| {
                    let (ka, kb) = (key(a), key(b));
                    ka.0.cmp(&kb.0)
                        .then(ka.1.cmp(&kb.1))
                        .then(ka.2.total_cmp(&kb.2))
                        .then(ka.3.total_cmp(&kb.3))
                        .then(ka.4.total_cmp(&kb.4))
                })
            else {
                break;
            };
            let mut path: Vec<(Point, f64)> = Vec::new();
            // Onwards where the walk can go on, so dead ends (corners) are left for later
            // paths to start from, at depth 0.
            let next = |node: usize, used: &[bool], left: &[usize]| {
                let open: Vec<usize> = (0..self.edges.len())
                    .filter(|&e| !used[e] && self.edges[e].ends.contains(&node))
                    .collect();
                open.iter()
                    .copied()
                    .find(|&e| left[self.edges[e].other(node)] > 1)
                    .or_else(|| open.first().copied())
            };
            self.spurs_out_and_back(node, &mut path, &mut used, &mut left);
            while let Some(e) = next(node, &used, &left) {
                used[e] = true;
                let edge = &self.edges[e];
                left[edge.ends[0]] -= 1;
                left[edge.ends[1]] -= 1;
                let walked = edge.from(node);
                let skip = usize::from(!path.is_empty());
                path.extend(walked.into_iter().skip(skip));
                node = edge.other(node);
                self.spurs_out_and_back(node, &mut path, &mut used, &mut left);
            }
            if let Some(&(end, _)) = path.last() {
                at = end;
            }
            paths.push(path);
        }
        paths
    }
}

#[cfg(test)]
mod tests;
