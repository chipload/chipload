# Spec: cove corners, deleting a segment, and Position by any point in every form

Status: **approved and built** (2026-12-16, the user: "go ahead as recommended": every
decision as recommended). From Madaa's issues #25 and #28. See *As built* at the end.

Three small drawing items:

1. **Cove corners** (#28: "inward fillet", "chamfer with an arc"): a corner cut away by an
   arc centred on the corner.
2. **Delete segment** (#25: "span delete"): remove one segment of a polyline, keeping the
   rest.
3. **Position by any point** (#25): the 3 × 3 anchor picker in every drawn shape's form,
   and its hidden third row fixed.

## 1. Cove corners

### 1.1 What a cove is

A **cove** of radius r at a corner P is the shape minus a disc of radius r centred on P.
The corner's point P stays where it is: as with a fillet, it is the corner's defining
point and is no longer on the outline. The outline runs along the incoming side to A, r
back from P, then along the arc of radius r centred on P to B, r along the outgoing side,
then on.

- The arc goes round P **through the shape's inside**: at a convex 90° corner it is a
  quarter circle bowing into the shape (a "ticket" corner). The sweep is the corner's
  inside angle. One rule for every corner, convex or not.
- A cove needs **two straight sides** at its corner. Beside an arc side it is refused,
  with the reason. A fillet there stays possible (fillet-between-shapes.md §4).
- **Fits** when A and B lie on their sides: r plus the neighbouring corners' cut-backs
  (fillet r·tan(θ/2), cove r) is at most the side's length. Otherwise it is refused with
  the most that fits, as for a fillet (polyline-radii.md §2).

What Madaa asked as a chamfer joined by an arc is this shape: both points the same
distance back from the corner, joined by an arc round the corner. So there is one
feature, not two (decision 1).

### 1.2 Stored as a negative radius

Corners already keep a radius each: `radii` on polylines, rectangles and polygons, and a
rectangle's `corner_radius` for all four. A **negative radius is a cove** of that size:
−5 is a 5 mm cove, 5 a 5 mm fillet, 0 sharp. That gives every place that edits radii
coves for free: the Fillet tool, the forms, the point table, `shape set`, Make editable
points and DXF export. A rectangle's "at most half the shorter side" check applies to the
size (|r|).

Validation today refuses a negative radius, so an older Chipload would refuse such a file
rather than misread it. The meaning of a stored value still changes, so the format goes
to **schema 45** (decision 3). The migration from 44 changes nothing (a v44 file has no
negative radius), with a frozen v44 sample and its golden as the rules ask.

### 1.3 Where the user makes one

- **Fillet tool:** a negative value in its *Radius* field makes coves; the status bar
  and the field's hover say so ("−: a cove, cut inwards round the corner"). Clicking a
  corner, or Shift for all corners, works as for fillets.
- **Forms:** *Corner radius* (rectangle, polygon, star), the per-corner fields, and the
  polyline's *Radius* column take negative values.
- **Command line:** `shape set P 3 --corner-radius=-5`, `--radii "0,-5,0,-5"`; the
  polyline's points take a negative radius the same way. A value starting with `-` works
  with or without `=`.
- **Chamfer** stays straight. Its hover points to Fillet with a negative radius for an
  arc.

### 1.4 Cutting

Nothing new: the outline is lines and arcs, as with fillets. Where a profile cuts outside
the shape, a cove is an inside corner for the tool: a tool larger than the cove can't
reach into it, as at any inside corner, and the material-left check of the simulation
shows that. The arc is G2/G3 like any other.

## 2. Delete segment

- **Where:** a drawn polyline's segment. Right-click on a segment of the selected
  polyline, then **Delete segment**. On the command line:
  `shape delete-segment P 3 --segment 2` (segments counted from 1, as the point table
  counts points).
- **What it does:**
  - an **open** polyline loses that segment. At an end, it gets one point shorter; in
    the middle, it becomes **two** polylines. The first piece keeps the id, the second
    gets a new id, the same layer and no name.
  - a **closed** polyline opens there: one open polyline with the same id, starting at
    the deleted segment's end and ending at its start.
  - a corner radius at a point that becomes an end is dropped (an end has no corner).
  - A polyline of one segment can't lose it: deleting the shape is the way (refused with
    that reason).
- **Operations:** a shape selected by id keeps its id. A new second piece is in every
  selector that takes its layer, but not in an operation that names the shape by id
  (decision 5): the status line says so ("#12 is new: add it to operations that should
  cut it").
- **Other shapes:** rectangles, polygons, circles and ellipses first need *Make editable
  points* (points-and-board-corner.md). The menu entry shows on them disabled, with that
  hint. Splines are left out: a spline's segments aren't independent (moving one changes
  its neighbours).
- One undo step.

## 3. Position by any point in every form

### 3.1 The bug

The anchor picker is a grid of nine small buttons inside a single form row. The row is
one line high, so only two of its three rows show. The default anchor (bottom-left) is
in the hidden row, so no square looks chosen (seen in the window's picture, 2026-12-16).

**Fix:** the picker becomes one widget: nine squares painted in a fixed box about two
lines high, clicked by position, the chosen one filled. The form row takes the box's
height, and nothing can clip a row.

### 3.2 In every drawn shape's form

Today the picker is in the polyline's and spline's forms and the Selection panel.
Rectangles, polygons and stars, circles and ellipses show *Centre X, Y* instead.

- Their *Centre* row becomes **Position** with the picker, as for polylines. The eight
  outer squares are the corners and side middles of the shape's box, the outline's own
  bounds, rotation included. The **middle square is the shape's own centre**: a polygon's
  or star's middle, which for an odd number of sides isn't its box's middle. So nothing
  the Centre row did is lost (decision 6).
- *Relative* works as for polylines: typed ΔX, ΔY move the shape.
- The chosen square is shared by every form and remembered for the session, as now.
- Texts and pictures keep their own placement (Corner/Centre and their boxes), not drawn
  shapes' forms.

## 4. Tests

- **Coves:**
  - a rectangle with a cove of 5 at each corner: its outline is lines and quarter
    circles centred on the corners, its area the rectangle's less four quarter discs;
  - a polygon's and a polyline's cove at a 60° and a 120° corner: the arc centred on the
    corner, touching both sides r back;
  - too large: refused with the most that fits;
  - beside an arc side: refused;
  - the Fillet tool with −3 on a corner;
  - `shape set --corner-radius=-5`;
  - v44 migrates unchanged (golden);
  - a profile and a pocket of a coved rectangle pass the checker (a new golden with
    coves).
- **Delete segment:** an open polyline's end segment and middle segment (two shapes, ids,
  layer); a closed polyline opened with its start at the right point; radii at new ends
  dropped; a one-segment polyline refused; the CLI; undo in the window.
- **Anchor picker:** in the window, all nine squares can be clicked, and the bottom row's
  left square moves the shape's lower left corner to typed X, Y; on a pentagon the middle
  square is its centre, not its box's.

## 5. Decisions

1. **One feature for both requests: a cove, a disc cut away round the corner.** Madaa's
   "chamfer with an arc" is this shape. **Recommended.** Alternative: an arc option on
   Chamfer too, which would make the same shape two ways.
2. **Stored as a negative radius** in the radii shapes already have, made with the Fillet
   tool's negative values. **Recommended:** every place that edits radii gets coves without
   new fields. Alternative: a separate *Cove* tool and a per-corner kind (fillet/cove) in
   the file: clearer to find, but more fields and forms.
3. **Schema 45** for the new meaning of a negative radius, the migration changing nothing.
   **Recommended:** an older Chipload then says the file is too new instead of "radius
   must be 0 or more". Alternative: no bump, since older versions refuse such a file
   anyway.
4. **Coves only between two straight sides.** **Recommended:** a cove beside an arc
   would need the arc cut back along a circle round the corner (two circles' meeting), for
   a case nobody asked for.
5. **Delete segment on polylines only;** its second piece gets a new id, which
   operations naming shapes by id don't take; the status line says so. **Recommended.**
   Alternative: add the new piece to every operation that cut the polyline (a hidden
   change to operations).
6. **Position replaces Centre** in the rectangle's, polygon's, circle's and ellipse's
   forms, with the middle square the shape's own centre. **Recommended:** one way to place
   any shape, nothing lost. Alternative: keep Centre and add Position as another row.

## As built

- **Position (§3):** one painted picker widget; *Position* replaces *Centre* in the
  rectangle's, polygon's, circle's and ellipse's forms (`position_row` in shape_form.rs).
- **Delete segment (§2):** `chipload_pipeline::drawing_edit::delete_segment`, the CLI's
  `shape delete-segment P ID --segment N`, and the right-click item on a segment of the
  selected polyline (disabled, with the hint, on a rectangle, polygon, circle or ellipse).
  The status line names a new second piece; when an operation names the polyline by id,
  a note says to add the piece to it.
- **Coves (§1):** in `chipload_core::corners`: a negative radius is a cove (`cove`,
  `most_cove`, `can_cove`; errors `CoveBesideArc` and `CoveTooLarge`, the latter with the
  size that fits). Which side is the shape's inside: a closed path's orientation (its
  signed area, an arc side counted by its middle point); an open polyline's, the side it
  turns to at that corner, so its coves are always the convex kind. The sweep is π less the
  turn on the inside: a quarter circle at a square's corner, three quarters at an inner
  corner of an L.
  - The Fillet tool's *Radius* takes negative values; Shift+click with one coves every
    corner between straight sides and leaves the others. A cove between two shapes is
    refused with its own message. A refusal names the most the clicked corner can take
    (before, the first corner with a problem was reported, which could be a neighbour).
  - The radius fields take negative values; the hovers say what one does. The radii are
    typed with spaces on the command line (`--radii "0 -5 0 -5"`), as for fillets;
    `--radius`, `--corner-radius` and `--radii` take a leading minus without `=`.
  - Schema 45, the migration only changes the version (`v44_to_v45`, tested on the frozen
    v44 star); golden `v45_coves`: a plaque with coved corners, profiled, around a pocket
    with coves (one at an inner corner), a fillet and a sharp corner.
  - Stretching a rectangle with a cove corner radius into a polyline keeps the coves.
