# Spec: stars from the polygon tool

Status: **approved 2026-12-05** (the user: "Go ahead as recommended"; §9 as recommended), **built the same day** (see *As built*). Asked for in issue #20 (Madaa): "Many CAM
programs let you draw a star from the polygon options. Would be a nice addition."

Builds on drawing-input.md §5 (the regular polygon), polyline-radii.md §4a (a radius per
corner of a polygon) and scale-and-stretch.md (Scale, Stretch, side handles).

## 1. What is missing today

A star (a sheriff's badge, a Christmas decoration, a compass rose, a sign's ornament) has to be
drawn today as a polyline, point by point, with the angles worked out by hand. It isn't
editable afterwards: more points or a fatter star mean drawing it again.

## 2. What it does

A **polygon can be a star**: its `sides` points on the circle of `radius`, as today, and
between each two of them an inner corner on a smaller circle, the **inner radius**.

- **The points** sit where a polygon's corners sit (the first at `angle`); the inner
  corners lie halfway between them in angle. A star of 5 points has 10 corners.
- **The inner radius** is a length, more than 0 and less than the radius. The window
  also shows it as a **ratio** of the radius (decision 3), as there the star's shape is
  what one thinks of: 0.38 is the classic five-pointed star, whose edges line up across
  it; 0.5 a fat one; 0.2 a thin one.
- **Rounded corners:** the polygon's `radii` stay, one per corner, now counted over all
  2 × `sides` corners from the first point, counter-clockwise: points and inner corners
  alternate. One radius for every corner rounds them all, as on a polygon. Fillet on a
  star's corner sets its radius, as on a polygon, and it stays a star.
- **At least 3 points** (a 2-pointed "star" is a rhombus, which a polygon can't be
  either). The most is the polygon's, 1000 sides.
- **Its kind** shows as *Star* in the Browser, in the status bar and in `shape list`.

## 3. The geometry

From first principles: corner k (k = 0 … 2n − 1) of a star of n points lies at angle
`angle + k·π/n` from the centre, at distance `radius` for even k (a point) and `inner`
for odd k (an inner corner). The outline is the closed polyline through them, its corners
rounded by `radii` exactly as a polygon's are (polyline-radii.md §4a: a tangent arc,
refused when it doesn't fit, with the most that fits).

- **Counter-clockwise,** as every drawn closed shape, so an outside profile is outside.
- **Exact lines and arcs,** nothing approximated.
- **Offset, Union and the other MODIFY tools** work on its segments as on a polygon's.
  An inward offset of a star isn't a star (its inner corners move along their bisectors
  at another rate), so it becomes a polyline, as an inward offset of a rounded polygon
  does today.

## 4. Format

```json
{"id": 4, "layer": "0", "kind": "polygon", "center": [50, 50], "radius": 40, "sides": 5,
 "angle": 1.5708, "inner": 15.2}
```

- **`inner`:** optional, mm. Without it the polygon is regular, as today. With it, a star.
- **`radii`:** with `inner`, 2 × `sides` values (or one value, or none), as §2 says.
- **Problems, with their paths:** `inner` 0 or less, or `radius` or more; not finite;
  `radii` of the wrong count.
- **No schema bump** (decision 4): schema 44 isn't released yet, and an older Chipload
  refuses a shape with a field it doesn't know (shapes refuse unknown fields), so it
  never reads a star as a polygon.

## 5. In the window and on the command line

- **Drawing:** the polygon tool's status bar gets **Star** (a checkbox) beside *Sides*,
  and with it **Inner** (the ratio, 0.38 to start with, then the last one chosen). The
  number of sides becomes the number of points. The three ways to draw a polygon stay: by
  its centre and a point, by its centre and the middle of a side (a star: the inner corner,
  so the inner radius), on an edge (a star: one point to the next one, the star to its
  left). Decision 2.
- **The form:** a polygon's form gets *Star* (a checkbox) and *Inner radius* (a length)
  with *Ratio* beside it (either sets the other). Ticking *Star* on a polygon makes it a
  star with ratio 0.38; unticking it removes `inner` and keeps the points. A star's
  *Across flats* is greyed out (a star has none).
- **Handles:** as on a polygon (the centre moves it, a point sizes and turns it), and one
  more on the first inner corner that drags the inner radius only. Scale and Stretch: a
  star scaled the same both ways stays a star (both radii scale); stretched one way it
  becomes a polyline, as a polygon does.
- **The ribbon:** no new button; *Star* is a choice of the polygon tool, from the arrow on
  its button too (*Star*: the polygon tool with Star ticked).
- **Command line:**

  ```
  chipload shape add P star --center 50,50 --radius 40 --points 5 [--inner 15.2 | --ratio 0.38] [--angle-deg 90]
  chipload shape set P 4 --inner 20        # also --ratio; --no-star: a polygon again
  ```

  `shape add P star` without `--inner` or `--ratio` takes 0.38, and without `--angle-deg`
  90°, a point straight up.

## 6. Out of scope here

- **Stars whose edges join further points** (a pentagram drawn as one line crossing
  itself): a crossing outline can't be cut as a pocket or a profile. Draw lines for that.
- **Unequal points** (a compass rose with long and short points): later, as *two inner
  radii* or a polyline.

## 7. Steps (one commit)

The format, the geometry, `shape add/set star`, the window (status bar, form, handle,
ribbon arrow), seven languages, the guide's shapes page, and a golden G-code: a
five-pointed star with rounded inner corners, profiled outside.

## 8. Tests

- **Geometry:** corners where §3 puts them; counter-clockwise; a ratio of 0.38 on five
  points gives the classic star (its edges collinear across it, within tolerance); radii
  round the right corners in the right order.
- **Refusals:** inner 0, at the radius, beyond it, NaN; 2 points; radii of the wrong count.
- **Format:** a round trip with `inner`; a polygon without it unchanged, and every golden
  stays the same.
- **Editing:** Fillet on a point and on an inner corner keeps a star; scaled stays one;
  stretched becomes a polyline; inward offset becomes a polyline; the inner handle changes
  only the inner radius.
- **CLI:** `shape add star` with `--inner`, with `--ratio`, with neither; `shape set
  --no-star`.
- **Window:** Star ticked while drawing; the form's Star, Inner radius and Ratio.

## 9. Decisions (recommendations first)

1. **A star is a polygon with an inner radius,** so it keeps size, points, angle and
   radii editable, and the Fillet, Scale and handles a polygon has. *Instead:* a shape
   kind of its own, `star`, with the same fields: more code, the same result.
2. **Drawn with the polygon tool** (a *Star* choice on its status bar and its button's
   arrow), as other programs offer it. *Instead:* a ribbon button of its own: one more
   button in a full DRAW group.
3. **Stored as a length, shown as a ratio too,** because a length is what a drawing
   stores and a ratio is what keeps the shape when the star is resized. *Instead:* store
   the ratio, so scaling the radius keeps the star's shape without touching `inner`.
4. **No schema bump** while schema 44 is unreleased; older programs refuse the field.
5. **The classic 0.38 to start with** (more exactly 0.382, the ratio at which a
   five-pointed star's edges line up). *Instead:* 0.5.

## As built

- `Geometry::Polygon::inner` (`chipload_job`), `polygon_corners(…, inner)` giving a star's
  2 × n corners, `STAR_RATIO` (0.381966…). `kind_name` is `star`. The problem
  `job-star-inner` refuses an inner radius of 0 or less, at the radius or beyond, or
  not finite.
- **Command line:** a star's number of points is `--sides` (as a polygon's), not
  `--points`, which already names a polyline's points: `shape add P star --center
  --radius --sides [--inner | --ratio] [--angle-deg] [--radii]`; `shape set … --inner,
  --ratio, --no-star`. Between a star and a polygon the number of corners changes, so
  rounded corners must be given anew with `--radii`.
- **The point handle** resizes and turns a star keeping its ratio; resizing in the form
  (*Radius*) and with `shape set --radius` does the same.
- **The ribbon:** *Star* is on the polygon tool's status bar only, not a variant on its
  button's arrow (the arrow's variants are the three ways to draw, which a star uses
  too). Stars show with the polygon's icon.
- Golden `v44_star`: five points, the inner corners rounded 4 mm, profiled outside.
