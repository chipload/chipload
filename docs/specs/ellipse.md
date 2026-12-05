# Spec: drawn ellipses

Status: **approved 2026-12-05** (the user: "Go ahead as recommended"; §10 as recommended). Asked for in issue #19 (Tom, item 1): "draw an
ellipse directly as a feature, if possible with X and Y length directly typed in,
switching the axes with tab-key. The handle to turn it around its center (as for
rectangle) would be great too."

Builds on drawing-input.md (keys, typed values, snaps), drawing-variants.md (variants of
a shape's tool), splines.md (a curve cut as lines and arcs), scale-and-stretch.md
(stretch), sign-maker.md (the oval frame, which is an ellipse already).

## 1. What is missing today

- An ellipse can be imported (a DXF's ELLIPSE, an SVG's `<ellipse>`). It becomes lines and
  arcs, and stays that way: no centre, no axes to change.
- The sign maker's **oval** frame is an ellipse, but only as a frame round a sign.
- Drawing one by hand means a spline through points by eye, or a circle stretched with
  *Stretch*. A stretched circle becomes a polyline of fitted arcs today, not something
  you can still resize.

## 2. What the user sees

- **Ellipse** in the DRAW group, beside the circle, and in the Draw menu. Its key is **E**
  (free in the Drawing group).
- **Variants** (drawing-variants.md), as for the rectangle:
  - **Two corners** (the default): the corners of the box it fits in.
  - **Centre and corner:** the centre, then a corner of the box. The box is twice the
    offset.
  - The ribbon button gets the small arrow and the menu of variants; pressing E again
    while waiting for the first click moves to the next variant.
- **Typed values** keep the grammar every tool has (drawing-input.md §2). The second step
  takes `@dx,dy`: the box's size from the first corner, or half of it from the centre.
  Tom's Tab between two fields is decision 4.
- **Readout** beside the cursor: length × width, as for the rectangle.
- **After drawing, the shape is editable:**
  - **Form:** centre X, Y; length (along its own X axis); width (along its own Y axis);
    angle (°).
  - **Handles:** the centre (moves it); the end of each axis (changes that axis, the
    centre staying); the **turn handle** beyond the +X end, as on the rectangle. Shift
    gives 15° steps, as on the rectangle (canvas-handling.md §1).
  - No lengths on the canvas, as for a circle.
- **Snaps on an ellipse:** its centre, the four ends of its axes (as a circle's
  quadrants), and nearest.
- **Everything a shape takes:** select, box (its corner handles scale it evenly), move,
  Compass, mirror, copy and paste, layers, construction, groups, names, and every
  operation that takes a closed shape (profile, pocket, V-carve, follow path…).
- **Editing tools** (offset, fillet, trim, extend, break, union, subtract) work on its
  lines and arcs and give a polyline of arcs, as they do for a circle and a spline.

## 3. Format: schema 44

```json
{"id": 15, "layer": "0", "kind": "ellipse", "center": [80.0, 40.0],
 "length": 120.0, "width": 60.0, "angle": 0.0}
```

- `length` along the ellipse's own X axis and `width` along its own Y axis: the whole
  axes, as a rectangle's sides, so an ellipse and the rectangle round it read the same.
  `angle` turns it counter-clockwise about the centre, radians in the file.
- **Validation:** every value finite; length and width more than `CHAIN_TOL_MM`. Length
  equal to width is allowed: a circle.
- **Schema 44:** older Chiploads would refuse the kind as unknown; the bump makes them
  say "made by a newer Chipload". The migration from 43 to 44 is the identity. A frozen
  v43 sample is added; it migrates and gives its golden G-code unchanged.
  - background-pictures.md adds `trace: none` under the same version, if both are built
    before a release.

## 4. The curve, exactly

- **Points:** the parametric ellipse (a·cos t, b·sin t), with a = length / 2 and
  b = width / 2. It is sampled from t = 0 (the +X end), counter-clockwise. The step is
  chosen so that each chord sags at most a tenth of `ARC_APPROX_TOL_MM`: a chord of
  length L sags L² / 8ρ, where ρ is the radius of the curve at that point.
- **To segments:** lines and arcs are fitted with `fit_path` within the rest of
  `ARC_APPROX_TOL_MM`, as a closed path, counter-clockwise. `fit_path` starts a closed path
  where it always does (its lowest-left point when it has no corner), not at the +X end:
  the sign frames' G-code depends on it. Then they are turned by `angle` and moved to the
  centre.
- **This is the oval frame's code** (`chipload-draw/src/frames.rs`, `oval`). It moves to
  `chipload-core` (a module `ellipse`, beside `spline`), so `chipload-job` can use it, and
  the frames call it from there. The signs' G-code stays byte for byte the same; the
  golden files check that.
- A circle (length = width) gives the same arcs a circle's fit would, not one exact
  circle. That is fine for cutting. A drawn circle stays the better choice for a circle.

## 5. Moving, turning, scaling, mirroring, stretching

- **Move, turn:** the centre moves; the angle adds up.
- **Scale evenly:** length and width are multiplied by the factor.
- **Mirror:** the centre is mirrored; the angle becomes −angle (left-right and up-down
  give the same ellipse, since an ellipse is symmetric about its axes).
- **Stretch** in X and Y (scale-and-stretch.md §3): an ellipse stretched in any
  directions is still an ellipse, exactly. Its new axes come from the 2×2 stretch matrix
  times the ellipse's own (the singular values give the half-axes, the left singular
  vector gives the angle). So a stretched ellipse stays an editable ellipse.
  - **A circle stretched becomes an ellipse too** (decision 5). Today it becomes a
    polyline of fitted arcs.

## 6. Command line

```
chipload shape add part.chipload ellipse --center 80,40 --length 120 --width 60 [--angle-deg 15]
chipload shape set part.chipload 15 --length 100 --angle-deg 0
```

Plus `inspect`, `get` and `set` by path, the JSON Schema, and the MCP tools, as every kind
has.

## 7. DXF export

As for a spline (splines.md §7): one POLYLINE with bulges, the lines and arcs it is cut
with. The exporter writes R12, which has no ELLIPSE entity.

## 8. Steps (one commit each)

1. The curve moved into `chipload-core::ellipse`, the frames calling it. No output
   changes.
2. `kind: ellipse`, schema 44: the model, validation, segments, move, turn, scale, mirror,
   stretch, the CLI, DXF export, the frozen v43 sample, and a golden G-code with an
   ellipse pocketed and profiled.
3. The window: the tool and its variants, the readout, the form, the handles, snaps, the
   Browser's group *Ellipses*, the guide (drawing page, shortcut table) in 7 languages.

## 9. Tests

- **Curve:** every point of the fitted segments lies within `ARC_APPROX_TOL_MM` of the
  exact ellipse, for thin and round ones and at several angles. This is the frames' test,
  moved. The path is closed and counter-clockwise.
- **Model:** validation (zero, negative, NaN); move, turn, scale and mirror give the
  ellipse with the expected values; stretch at 0°, 30° and 90° gives the ellipse whose
  points are the stretched points, within `LAST_DIGIT_NOISE`; a stretched circle gives
  an ellipse.
- **Schema:** the v43 sample migrates and gives its golden G-code; a v44 project with an
  ellipse loads and saves the same.
- **G-code:** the new golden file passes the checker.
- **CLI:** add and set, with and without `--json`; a bad length is refused with its
  path.
- **Window:** drawing by each variant, by clicks and by typed values; the handles (axis
  end, turn with Shift's 15°); snapping to an axis end.

## 10. Decisions (recommendations first)

1. **A drawn kind of its own**, editable afterwards. *Instead:* the tool makes a polyline
   of arcs. That needs no schema change, but you can't resize it afterwards.
2. **Length and width as whole axes, plus an angle**, named as the rectangle's.
   *Instead:* half-axes (`rx`, `ry`), as SVG names them.
3. **Variants: two corners (default), and centre and corner.** *Instead:* only one of
   them. Or also an ellipse by three points (an axis, then the other's end).
4. **No Tab between length and width fields now.** The typed values work the same in
   every tool, and `@120,60` types both lengths at once. Tab-switched fields would be
   new input for the rectangle too, so they should be a small spec of their own, for
   both shapes, if wanted. *Instead:* build them here, for the ellipse and the rectangle.
5. **A stretched circle becomes an ellipse**, and a stretched ellipse stays one.
   *Instead:* keep today's polyline of arcs for circles, and turn stretched ellipses into
   polylines too.
6. **Key E**, free in the Drawing group. *Instead:* no key.
7. **The curve moves to `chipload-core`**, as the spline's did, so job and draw share
   it. *Instead:* `chipload-job` depends on `chipload-draw` (a new edge; legal, but more
   than is needed).
8. **Schema 44 shared** with background-pictures.md's `trace: none`. *Instead:* a version
   each.

## As built

- **Step 2** (schema 44): as specified. Two things found while building:
  - A closed path starts where `fit_path` starts it (§4), not at the +X end.
  - The post picks I and J among the roundings of the centre one step either way, so
    that the written start and end radii agree. A short arc of a large radius (one of
    the ellipse's arcs split by a tab ramp) could not get them within a step that way
    (0.00101 mm). When that happens, the post now looks up to three steps away
    (`WIDE_CENTRE_STEPS`). Every existing golden arc already agreed within a step, so no
    existing program changed; the inch comparison allows the larger centre move.
- **Step 3** (the window): the tool (E, E again for its centre variant), the Draw menu's
  *Ellipse* submenu, the readout and status bar, the form, the handles (the axis ends
  without Shift's steps, since they only move along their axis), no dashed box for one
  selected ellipse (it has its own handles), snaps at its centre and axis ends (its
  fitted arcs offer no ends or centres, as a spline's don't).
  - **In the ribbon** (the user, 2026-12-05, "as recommended"): the DRAW group's small
    buttons are four to a row, and a ninth would need a fifth column, which the English
    ribbon can't fit in the default 1280-pixel window with its names. So the ellipse
    shares the circle's button: it shows whichever of the two was drawn last, and its
    arrow's menu lists both shapes' ways to draw under their names.
