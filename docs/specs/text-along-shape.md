# Spec: text along a shape

Status: **approved 2026-12-05** (the user: "Go ahead as recommended"; §9 as recommended). Asked for in issue #19 (Tom, item 4): "I like
the 'text-on-radius' feature a lot! Do you think it is possible to align a text to a
spline or any given contour with a radius that allows aligning? The ellipse would be a
great example..."

Builds on text-on-arc.md (a text whose line follows a circle), text.md (texts and their
letters), splines.md and ellipse.md (smooth drawn curves), and construction shapes (drawn shapes
that are never cut, drawing-improvements.md).

## 1. What is missing today

A text is written on a straight line, or on a circle (text-on-arc.md). An oval plaque, a
wavy banner or a name along a curved edge needs the words along that curve. Today that
means writing each letter as its own text and placing and turning it by hand.

## 2. What it does

A text can **follow a drawn shape**: an ellipse, a spline, a polyline, an arc, a circle,
a rectangle or a polygon. Its line runs along the shape, and the letters follow when the
shape changes.

- **Which shape:** a drawn shape, by its id. It stays a shape of its own: tick
  *Construction* on it to keep it from being cut, or cut it too (a border the words run
  along).
- **Which way it reads:** along the shape as drawn, or **reversed** (decision 3). The
  letters always stand upright for the reader: on the left of the reading direction.
  - On an ellipse drawn counter-clockwise (as every drawn ellipse is), *reversed* puts
    the words along the top, reading clockwise, letters outside; as drawn puts them
    along the bottom, letters inside and upright. The same two ways a text on an arc
    reads (top and bottom).
- **The shape runs through the letters' middles,** half a capital height above the
  baseline, as for a text on an arc (text-on-arc.md decision 3). An **offset** moves the
  line to the letters' left (outside, for the top of an oval) or, negative, to their
  right, so the words can sit inside or outside a border they follow.
- **Where along it:** the text's position (`x`, `y`) is a point; the text sits at the
  point of the shape nearest to it (decision 4). *Align* says which part of the text is
  there: its start (*Left*), middle (*Center*) or end (*Right*). Dragging the text on the
  canvas slides it along the shape.
- **Several lines** stack as on an arc: the first on the line, the next ones one line
  spacing further to the letters' right (towards the inside of the top of an oval).
- **Spacing:** letters keep their spacing along the line through their middles. On the
  inside of a bend their feet or tops close in, on the outside they spread, as on a
  lettered ring.

## 3. The geometry (from first principles)

The font gives the letters on a straight line (`chipload-text`, as today). Each letter is
then **moved and turned whole, not bent**, as on an arc (text-on-arc.md §3, decision 4):

- **The line:** the shape's lines and arcs (its fitted segments, for an ellipse or a
  spline), in reading order (reversed if asked), moved sideways by the offset: an offset
  curve of lines and arcs, built with the toolpath crate's offsetting. The offset is
  measured to the letters' left.
- **Arc length:** each line and arc has an exact length (a line its length, an arc
  radius × sweep). A distance along the shape is found by adding them up; the point and
  the direction there are exact for that segment. No sampling.
- **Each letter:** the middle of its advance (its spacing in the font) is a distance
  along the line. The letter is moved so its middle (in x, and half a capital height in
  y) lies on the line at that distance, and turned so its baseline lies along the line's
  direction there.
- **The start:** the distance along the line of the point nearest to (`x`, `y`), less
  what *Align* asks (nothing for *Left*, half the line's length for *Center*, all of it
  for *Right*).
- **A closed shape** wraps round: a distance past its end continues from its start. An
  open one doesn't.
- **A sharp corner** (a rectangle's, a polyline's): the letter on it turns with the
  segment its middle lies on, so the words turn the corner in one step. Allowed; a
  smooth shape reads better, and the guide says so.

The letters stay exact lines and arcs, as the font fitting made them; nothing is
approximated again.

**Refused, with the reason:**
- the shape doesn't exist, or isn't a drawn shape (a DXF's or a traced picture's shapes
  get new ids when the file is read or traced again; decision 2);
- a line longer than an open shape from its start, or longer than a closed shape all
  the way round, which would run off its end or onto itself;
- an offset that leaves no line: the offset curve vanishes (an offset to the inside
  larger than the shape's narrowest part).

**Noted, not refused:** letters on a bend tighter than their own height, on the side
where they close in, overlap. Overlapping outlines are joined (text.md), so the cut is
right, but it may not read well. The report says which line and how tight the bend is.

## 4. Format

```json
{"id": 2, "text": "OAK & ASH", "font": "FreeSans", "height": 10, "x": 80, "y": 75,
 "anchor": "center", "rotation": 0, "align": "center", "spacing": 0, "line_spacing": 1.4,
 "layer": "text", "along": {"shape": 15, "reversed": true, "offset": 0}}
```

- **`along`:** optional; without it the text is straight or on its arc, as today.
  `shape` (a drawn shape's id), `reversed` (true or false), `offset` (mm, + to the
  letters' left).
- **`along` and `arc` together** are a problem with its path: a text follows one or the
  other.
- **With `along`**, `x` and `y` are the point it sits nearest to, whatever `anchor` says,
  and `rotation` turns nothing.
- **A shape a text follows can't be deleted silently:** deleting it asks whether the
  text goes straight (keeping its place) or goes too. From the command line,
  `shape delete` refuses with the text's id unless `--straighten-texts` is given.
- **No schema bump** (decision 6), as for `arc`: an optional field with a safe default;
  an older Chipload refuses the file by naming the unknown field.

## 5. In the window and on the command line

- **The quick way:** select a drawn shape and a text, right-click: **Text along this
  shape**. Or with a shape selected, *Text* (key T) asks for the words and puts them
  along it, centred on the shape's middle.
- **The text's form:** *Line:* Straight / On an arc / Along a shape. *Along a shape*
  shows the shape (its name or id, with a pick button: click the shape on the canvas),
  *Reversed* and *Offset*.
- **On the canvas:** the text's Move handle slides it along the shape; its turn handle
  is hidden (the shape turns it). Changing the shape (its handles, Stretch, the form)
  moves the letters with it. Moving both together keeps them together.
- **Command line:**

  ```
  chipload text add P "OAK & ASH" --height 10 --along 15 --reversed --at 80,75
  chipload text set P 2 --along 15 --offset 3      # --straight: back to a straight line
  ```

## 6. Out of scope here

- **The sign wizard** keeps *Words: round* for the round frame only. Words along an oval
  frame could follow later, with this in place (decision 7).
- **Bent letters** (each letter warped along the curve) are left out, as for the arc.
- **A DXF's or a picture's shapes** as the line: explode them first (they become drawn
  shapes).

## 7. Steps (one commit each)

1. The lettering along a shape in `chipload-pipeline` (§3), the format (§4), the
   refusals and the note, `text add/set --along`, deleting a followed shape, the guide's
   text page, a golden G-code: an oval plaque with words along the top and bottom of an
   ellipse, V-carved.
2. The window: the form's *Line* choice, the context menu, T with a shape selected, the
   Move handle along the shape, the delete question, seven languages.

## 8. Tests

- **Placement:** one letter on a straight polyline equals the straight text moved there;
  on a circle shape it equals the same text on an arc (top: reversed; bottom: as drawn);
  left, centre and right alignment; a second line stacked to the letters' right.
- **Arc length:** a point at a distance along a path of lines and arcs lies on the
  path, the right distance from its start (property test).
- **Wrapping:** on a closed shape a text across the start continues past it; on an open
  one it is refused.
- **Following:** the shape moved, stretched or its points changed, the letters follow;
  the text twice gives the same shapes.
- **Refusals:** no such shape, a DXF's shape, too long, an offset that leaves nothing,
  `arc` and `along` together.
- **Note:** letters taller than a tight bend's radius are reported.
- **Format:** a round trip with `along`; without it nothing changes, and every text
  golden stays the same.
- **CLI:** `--along`, `--reversed`, `--offset`, `--straight`; `shape delete` of a
  followed shape refused, and with `--straighten-texts` the text stays straight where it
  was.
- **Window:** the form's choice; the context menu; T with a shape selected; sliding by
  the Move handle; the delete question.

## 9. Decisions (recommendations first)

1. **A text follows a shape by its id, and follows it when it changes,** so the words,
   font and size, and the curve, all stay editable. *Instead:* a command that places the
   letters along a shape once, leaving nothing linked.
2. **Drawn shapes only.** Their ids last; a DXF's or a traced picture's are given again
   when the file is read or traced again. Explode those first. *Instead:* any shape,
   with the text going straight when its shape's id disappears.
3. **Reading direction by *Reversed*, letters always upright on the reader's left.**
   One choice covers top and bottom of a closed shape and either way along an open one.
   *Instead:* *Top / Bottom* as on the arc, which only makes sense for closed shapes.
4. **Placed by the point nearest to the text's position,** so dragging slides it along
   the shape and the existing `x`, `y` say where. *Instead:* a distance along the shape
   from its start, which for an ellipse or a closed spline starts somewhere the user
   doesn't see.
5. **The shape runs through the letters' middles, with an offset,** as on the arc, so
   words along the top and bottom of one ellipse sit in one band. *Instead:* the
   baseline on the shape.
6. **No schema bump,** as for `arc`.
7. **The sign wizard unchanged now;** oval frames with words along them can come later.
   *Instead:* *Words: round* also for the oval frame, in this piece of work.
8. **The text on an arc stays as it is.** It needs no shape and is what plaques use;
   a circle shape followed gives the same letters, which a test checks. *Instead:*
   migrate texts on arcs to texts along circle shapes, and remove `arc`.

## As built

- **Step 1:** `chipload_job::TextAlong`, `Text::along`; `chipload_pipeline::texts_along`
  places the letters before overlapping outlines are joined, as on an arc. Two things
  differ from §3–§5:
  - **The offset line** is each line and arc of the shape moved sideways on its own (a
    line along its normal, an arc to a smaller or larger radius about its centre), not
    the toolpath crate's offsetting, which can split an open path into pieces. On a
    smooth shape (an ellipse, a spline: tangent arcs) that is the exact offset curve; at a
    sharp corner the pieces leave a small gap or overlap there, which only moves the
    letters at that corner. An arc that would shrink to nothing refuses the offset.
  - **Following** works as frames do (sign-maker.md §4): `texts::follow_shapes` writes
    every text along a shape again from the project as it is, when the window records an
    undo step and before the command line saves. A text whose letters are already where
    they belong keeps them, ids and all. A text whose shape is gone (a union, a frame let
    go of) is written straight where it was, with a note; `shape remove` refuses a
    followed shape without `--straighten-texts`.
  - **The shape library** keeps a text with the shape it follows (both renumbered); a
    text saved without its shape is saved straight where it is.
  - `text add --along` without `--at` puts the text halfway along the shape.
  - Golden `v44_oval_plaque`: the round plaque's two texts along a construction ellipse;
    its oval frame follows them.
- **Step 2:** the window. The text's form has *Line* (Straight / On an arc / Along a
  shape); along a shape the **Shape** is chosen from a list of the drawn shapes (their id
  and kind), not with a pick button on the canvas, and *Position* sets the point it sits
  nearest. T with one drawn shape selected writes a new "Text" halfway along it, centred
  and reading left to right there; right-click offers the same (*New text along this
  shape*) and, with texts selected as well, *Text along this shape*, which puts each at
  the point nearest its letters' middle (its position stays that middle). The box of a
  text along a shape has no Turn handle; dragging its Move handle moves its position, so
  the letters slide to the nearest point. Delete on a followed shape asks: *Keep,
  straight* or *Delete too* (or Cancel).
