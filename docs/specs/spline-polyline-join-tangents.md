# Spec: splines to polylines, joining splines, and their end directions

Status: **approved** 2026-12-18 (decisions as recommended); all three steps built 2026-12-18 (see *As built*). TODO item 1 (Drawing, step 2): "spline to
polyline (explode), joining open splines, their end tangents". Builds on
docs/specs/splines.md, which left *Explode* for later (§2 there), and on
docs/specs/explode-and-join.md (*Join ends…*).

## 1. Today

- **A drawn spline** is its points and *closed* (schema 42): a centripetal Catmull–Rom
  curve through the points, cut as lines and arcs within 0.01 mm
  (`chipload_core::spline`). An open spline's end directions follow from its first and
  last pieces: the end point is mirrored to make a neighbour, so the curve leaves its first
  point heading roughly towards the second.
- **Make editable points** (`chipload shape points`, the Edit menu, right-click) turns a
  rectangle, polygon, circle or ellipse into a polyline. It refuses a spline: "already has
  points".
- **Join ends…** (`chipload shape join --gap`) joins **open polylines** whose ends lie
  within the gap on the same layer. Splines are left out.
- **The mirror tool** already joins an open spline with its mirror image into one closed
  spline through all their points (drawing-improvements.md §1).

So a spline can't be turned into lines and arcs to edit (trim it partly, give it a sharp
corner, add a radius); two splines drawn one after the other stay two shapes; and a spline
that starts at the end of a line leaves it at whatever angle its second point gives, so
the join usually shows a slight kink.

## 2. A spline to a polyline (decisions 1, 2)

- **The command is renamed** *Convert to polyline* in the window, wherever *Make editable
  points* is offered today (the Edit menu and the canvas's right-click menu), and in the
  texts that point to it (*Delete segment*'s hover, its refusal). It takes every drawn kind that isn't a
  polyline: rectangle, polygon, circle, ellipse, and now spline. Its hover: "A polyline of
  the same outline, its points to edit one by one". (*Make editable points* said what
  it is for, but not what it does; for a spline, which has points already, it read wrong.)
- **A spline becomes the lines and arcs it is cut with** (`Shape::segments`, within
  0.01 mm), as one polyline with bulges: open or closed as it was, same id, layer, name and
  construction flag, so operations and groups follow it. A curve of 5 points typically
  gives 10 to 30 polyline points; the report says how many.
- **What it cuts doesn't change:** the polyline is the very segments the spline was cut
  with. A test compares the G-code of an operation before and after.
- **The command line** keeps its name, `chipload shape points PROJECT ID`, and now takes a
  spline; `shape polyline` is added as another name for it.
- One undo step; the new polyline stays selected, its points shown.

## 3. Joining splines (decision 3)

*Join ends…* and `shape join --gap` take open splines too, by the rule they have
(each end joins another only when each is the other's only end that close; both move to
their midpoint; same layer):

- **Spline with spline:** one spline through all the points, in order, the two meeting
  points made one (at their midpoint). A chain that comes back to its start closes: a
  closed spline. A spline whose own two ends lie within the gap closes on itself.
- **Spline with polyline:** one polyline; the spline goes in as its lines and arcs (§2).
  The report says that spline was converted.
- **The curve changes near a join:** two splines meeting at a point usually meet at an
  angle; one spline through the same points is smooth there, so it bends a little
  differently near that point. The report gives the largest change, measured
  ("The curve moved by up to 0.42 mm near the joins"), sampled every 0.5 mm along the old
  curves against the new one. Ctrl+Z undoes it.
- **End directions** (§4) of the outer ends are kept; those at the joined ends go (the new
  spline is smooth through them).
- Polylines join exactly as now; their result is unchanged.

## 4. A spline's end directions (decisions 4, 5, 6)

An open spline gets two optional values: the direction it **leaves its first point** and
the direction it **arrives at its last**. Unset, the curve is as today.

- **The curve:** the end piece's tangent at that point takes the given direction; its
  length stays what the automatic one would be (so the curve's size near the end doesn't
  jump). Nothing else changes: the curve still passes through every point, and the inner
  pieces are untouched except the first and last.
- **In the form** (Properties of a selected open spline): *Start direction* and *End
  direction*, an angle in degrees each (0 = +X, counter-clockwise), empty for automatic.
  Beside each, **Along what it meets**: when a line, arc, polyline or spline end lies on
  that end point (within `CHAIN_TOL_MM`), the direction is set to continue it smoothly
  (the other shape's direction at that point, pointing away from it). Greyed out with why
  when nothing meets it there, or more than one thing does.
- **While drawing:** nothing automatic. A spline drawn from the end of a line keeps the
  automatic direction until the user asks (decision 6).
- **A closed spline** has no ends: the fields aren't shown, and a file giving one is
  refused. *Closed* ticked on an open spline with directions drops them (and the status
  line says so).
- **Moving, turning, mirroring, scaling, stretching** turn the directions with the shape:
  a turn adds its angle, a mirror reflects the direction, an even scale keeps it, a
  stretch maps it as the stretch maps a short line along it. Reversing a spline (joining
  may) swaps the two and turns each round by 180°.
- **The command line:** `chipload shape set P 14 --start-direction 90 --end-direction auto`
  (degrees; `auto` clears it; `along` continues what meets that end, refused with why when
  nothing or several do). `shape add … spline` takes them too.

## 5. Format (decision 5)

```json
{"id": 14, "layer": "0", "kind": "spline", "closed": false,
 "points": [[0.0, 0.0], [20.0, 15.0], [45.0, 5.0]],
 "start_direction": 1.5708}
```

- `start_direction`, `end_direction`: optional, radians, counter-clockwise from +X, written
  only when set. Validation: finite; only on an open spline; normalised to (−π, π].
- **No schema bump:** an optional field whose absence means exactly today's curve, as a
  text's `arc` was added. A Chipload 0.45 refuses a shape with an unknown field ("unknown
  field `start_direction`"), so it never cuts the file wrongly; it just can't open it.

## 6. Steps (one commit each)

1. **Convert to polyline** for splines (§2): the rename in the window, `shape points` /
   `shape polyline` taking splines, the G-code-unchanged test.
2. **Joining splines** (§3), in `chipload_job::explode::join` and the report's measured
   change.
3. **End directions** (§4, §5): the curve, format, edits, the form with *Along what it
   meets*, the CLI.

Each with its guide pages (drawings/shapes.md, drawings/explode.md), the texts in all 8
languages, and TODO.

## 7. Tests

- **Convert:** a spline's polyline gives the same segments (point for point within
  `CHAIN_TOL_MM`), open and closed; the G-code of a profile on it is byte-identical before
  and after; id, layer, name, construction and the operation's selector kept; one undo
  step.
- **Join:** two open splines end to end become one through all points; three in a ring
  close; a spline's own ends close it; a spline and a polyline give a polyline whose
  spline part equals the spline's segments; the reported change is the measured one (a
  straight-line case where it is 0, a corner where it is not); branch points and the
  pieces' order as for polylines (property: same outcome in any order).
- **Directions:** the curve leaves its first point along the given angle (the first
  Bézier's first control point lies on that ray) and still passes through every point;
  unset gives today's curve exactly (the frozen goldens don't change); *Along what it
  meets* on a spline drawn from a line's end gives a joint without a kink (the angle
  between the line and the curve's start is 0 within `ANGLE_TOL_RAD`); turned, mirrored,
  scaled and stretched shapes carry their directions; a closed spline with a direction is
  refused; the property test of the fit within tolerance with random directions.
- **Format:** round trip, validation, a 0.45 file loads unchanged.
- **G-code:** a new golden, a follow path along a spline that continues a line along it.

## 8. Decisions (recommendations first)

1. **One command, renamed *Convert to polyline*,** for every drawn kind including splines.
   Alternative: a separate *Explode spline* beside *Make editable points*; two commands
   doing the same thing (the "one best way" rule).
2. **The polyline is the spline's own cut segments** (lines and arcs, 0.01 mm), so nothing
   cut changes. Alternative: a polyline of straight lines only (more points, a slightly
   different cut).
3. **A spline joined with a polyline becomes a polyline;** two splines stay a spline.
   Alternative: leave splines out of mixed joins (they'd just stay apart).
4. **End directions as two optional angles,** with *Along what it meets* to set them from
   the shape at that end. Alternative: a "tangent" snap while drawing only (no value to
   edit afterwards).
5. **No schema bump** (§5): optional, absent means the old curve, older versions refuse
   rather than misread.
6. **Nothing automatic while drawing:** a spline started on a line's end isn't made
   tangent to it unless asked. Alternative: automatic, which would change curves people
   draw today without telling them.

## As built (2026-12-18)

- **Model:** `Geometry::Spline` has `ends: chipload_core::spline::Ends` (`start`, `end`,
  each `Option<f64>`); `chipload_core::spline::beziers_with` / `segments_with` turn the
  end pieces' tangents, keeping their lengths. In the file, `start_direction` and
  `end_direction`, written only when set; validation refuses one on a closed spline and
  one outside (−π, π].
- **Transforms** carry the directions through `chipload_job::edit::mapped_ends` (the map
  applied to a short line along each); a join reversing a piece uses `reversed_ends`.
- **Along what it meets:** `chipload_pipeline::spline_ends::along` looks only at shown open
  shapes whose first or last point lies on that end (found from their points before any
  curve is worked out, so the form can ask every frame); `set_ends` takes `Keep`, `Auto`,
  an angle or `Along`.
- **The form:** each end shows *automatic* with *Set* (starting from the direction it has
  now, so nothing jumps), or the angle with *Auto*; *Along what it meets* beside both. A
  typed empty field, as §4 put it, became these buttons: egui number fields have no empty
  state.
- **The cut's first segment** follows the given direction within the fit: an arc within
  0.01 mm of the curve may start a degree or so off it (the test allows 0.05 rad).
- **Golden:** `v45_spline_along`, a follow path along a line, a spline set along it at both
  ends, and a line; no earlier golden changed.
