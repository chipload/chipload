# Spec: quicker editing on the canvas (issue #21)

Status: **approved 2026-12-06** (the user: "Go ahead as recommended"), **built the same
day** (see *As built*). Asked for in issue
#21 (Madaa): node editing, linked length and width, placing by a side, one layer shown,
common commands on the right-click menu. What already exists is listed in §1; this spec
is what's missing.

## 1. What is there already

- **Points:** a polyline's or spline's form lists its points (X and Y to type, insert one
  after, delete one); Ctrl+drag on a segment inserts a point, Shift+drag bends it into an
  arc; Break splits a shape at a point, Trim takes away a piece; Ctrl+click picks several
  points to drag together.
- **Start points:** an operation's start marker is dragged along its contour.
- **Keep proportions:** in a polyline's or spline's *Size*, the *Selection* section, the
  Scale tool and a 3D model's form.
- **Placing:** *Position* (the lower-left corner of the box), the Compass (relative moves,
  snapping a point onto a point), `place --align`, `shape move --dx --dy`.
- **Layers:** the Browser's eye hides a layer; a layer clicked selects its shapes for a new
  operation; profiles and pockets skip open lines, Follow path cuts them.
- **Text into vectors:** *Explode* (`text explode`).
- **Bézier handles** are left out (decision 5): Chipload cuts lines and arcs (G2/G3); smooth
  curves are splines through points, tangent arcs and corner radii.

## 2. The right-click menu on a selection

With drawn shapes (or a text, a picture, a group) selected, right-clicking one of them adds,
above the menu's other items:

- **Cut**, **Copy**, **Paste** (Ctrl+X, new; Ctrl+C, Ctrl+V as they are), **Delete** (Del).
  Paste from this menu puts the copy's box centred where the menu was opened.
- **Layer ▸**: the drawing's layers, the selection's own ticked, and *New layer…*; a
  choice moves the selected drawn shapes to that layer (one undo step). Only for drawn
  shapes: a DXF's, a picture's or a text's shapes keep their layer.
- **Properties**: opens the Properties panel on the selection.

On the empty canvas the menu offers *Paste* (at the click) when something was copied.

## 3. Points on the canvas

On a selected polyline or spline:

- **Del** with points picked (Ctrl+click) deletes those points instead of the shape, one
  undo step. A polyline keeps at least 2 points (3 closed), a spline as many; deleting
  more is refused with the reason in the status bar.
- **Right-click a point:** *Delete point* (*Delete N points* when it is one of N picked)
  and **Start the cut here**: every operation cutting that contour that has a start
  marker starts at the point (its start marker moved there, as a drag leaves it). Greyed
  out when no operation cuts it.
- The start marker already has a colour of its own, so no other mark is added.

## 4. Placing by a side

*Position* (in a polyline's or spline's form and in the *Selection* section) gets:

- **An anchor**, a 3 × 3 picker: a corner, the middle of a side, or the centre of the box.
  The X and Y shown and typed are that point's. Lower left to start with, as today.
- **Relative**, a tick: the fields show 0 and a number typed moves the selection by that
  much; then they show 0 again.
- The anchor and the tick are remembered while the window is open.
- **Command line:** `shape move P IDS --to X,Y [--anchor bottom-left|bottom|bottom-right|
  left|centre|right|top-left|top|top-right]`, the box's anchor moved to the point (instead
  of `--dx --dy`).

## 5. One layer shown

**Alt+click** a layer's eye in the Browser: only the layers of that name are shown, in every
DXF, picture, text and drawn shape kind; every other layer is hidden (their parents shown
where they hold that layer). Alt+click it again while that is so: every layer is shown.
The layer row's right-click menu offers the same, *Show only this layer* / *Show all
layers*. Saved as the eye's hiding is (`drawing.hidden`), so no format change.

## 6. Length and width linked

A rectangle's and an ellipse's form get **Keep proportions** after *Width*: ticked, a new
length changes the width in proportion and the other way round. Unticked to start with
(decision 6), as one side is what is usually typed; remembered per shape while the window
is open.

## 7. Tests

- Menu: Cut, Copy, Paste at the click, Delete, Layer (an existing one and a new one),
  Properties; Paste on the empty canvas.
- Points: Del deletes picked points; the least points refused; *Start the cut here*
  moves the profile's start to the corner.
- Position: each anchor's numbers, a typed anchor point moving the box, relative moves;
  `shape move --to --anchor`.
- Layers: Alt+click shows one layer across a DXF and drawn shapes, again shows all.
- Keep proportions: length scales width on a rectangle and an ellipse; off, it doesn't.

## 8. Decisions (all as recommended)

1. The right-click menu gets Cut, Copy, Paste, Delete, Layer and Properties.
2. Points: Del deletes picked points; a point's right-click has *Delete point* and *Start
   the cut here*.
3. Position gets an anchor picker and a *Relative* tick.
4. Alt+click a layer's eye shows only that layer; again shows all.
5. No Bézier handles: lines, arcs and splines cover smooth shapes and stay exact G-code.
6. Keep proportions on the rectangle's and ellipse's forms, unticked to start with.

## As built

- `chipload_pipeline::anchors`: `BoxAnchor` (its names, the point of a box),
  `move_shapes_to`, `set_layer`; `shape move --to --anchor`, `shape layer IDS --to NAME`.
- **The menu** (`app/edit_menu.rs`): its items come first on the canvas's right-click menu,
  after a point's items; Ctrl+X is new (`Action::Cut`, egui's Cut event).
- **Start the cut here** moves, for each operation that cuts the selected shape's contour,
  its start marker whose ring passes nearest the point (no distance rule: a sharp inside
  corner's ring can lie farther than the tool from it).
- **Points:** a refused delete leaves the points picked, the reason in the status bar.
- **Position:** the anchor picker and *Relative* are shared by every form for the session;
  a relative move is made when the field is left, so typing "15" doesn't move by 1 first.
