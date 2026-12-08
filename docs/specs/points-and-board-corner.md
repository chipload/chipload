# Spec: editable points, a ready fillet radius, the picked point shown, the board's corner at 0,0

Status: **approved 2026-12-08** (the user: "do your recommendations"). From Madaa's second
round in issue #21 (2026-12-07). His G-code findings on the RichAuto A11 (item 1) wait for
his files; typing a line's angle (item 5) is there already (`40<120`, `<45`).

## 1. Editable points (item 2)

A rectangle, polygon (a star too), circle or ellipse keeps its kind so it can be resized;
its points can't be edited. **Make editable points** turns one into a polyline:

- **Rectangle, polygon:** a closed polyline through its corners, the corner radii kept as
  the polyline's radii (still editable per corner).
- **Circle:** a closed polyline of four half-right arcs through its quadrant points, from
  the one on +X, counter-clockwise.
- **Ellipse:** the lines and arcs it is cut as (within `ARC_APPROX_TOL_MM`), as a polyline.
- **A drawn path** (from the shape library): its lines and arcs as a polyline.
- A polyline or spline already has points: refused with the reason.
- The shape keeps its number and layer, so the operations that cut it still do; the cut is
  the same. One undo step.
- **Where:** the canvas's right-click menu on one selected drawn shape of those kinds;
  `chipload shape points P IDS` on the command line (each id; one refused stops all).

## 2. The fillet's radius ready to type (item 3)

When Fillet (Chamfer) starts, the status bar's *Radius* (*Distance*) field takes the
keyboard with its value selected: typing replaces it, the click on a corner uses it. The
value is still kept for the session; Esc or a click elsewhere leaves the field.

## 3. The picked point in the list (item 4)

The point last clicked on the canvas (a click or a drag on it, Ctrl+click too) and the
points picked with Ctrl+click are highlighted in the form's point list (their number on
the selection colour), and the list scrolls to the one last clicked.

## 4. The board's corner at the drawing's 0,0 (item 6)

Work zero already makes the G-code's X0 Y0 the board's corner; this is for drawing, so
the coordinates typed and shown are the board's. Under *Fixed size*, the Stock section
shows **Position** for every project again: *centred on the drawing* (the default) or
*corner at the drawing origin* (`stock.origin = bottom_left`; *centred on the drawing
origin* is listed only for a project that has it). The default stays: a new project's stock
fits the drawing (the user, 2026-10-28). No format change.

## 5. Tests

- Points: a rounded rectangle, a star, a circle and an ellipse become polylines with the
  same id and layer and the same outline (points on the old outline); a polyline refused;
  `shape points` on the command line.
- Fillet: starting the tool puts the keyboard in the radius field.
- Point list: a clicked point is marked.
- Stock: *corner at the drawing origin* puts the board's corner at 0,0.

## 6. Decisions (as recommended)

1. Reply to Madaa asking for his project, G-code and the A11's origin and limits, and a
   lines-only test (a user post with `arcs = false`).
2. Make editable points, on the right-click menu and `shape points`.
3. The fillet's field ready to type; the picked point highlighted in the list.
4. *Corner at the drawing origin* offered again under *Fixed size*; the default unchanged.

## As built

- `chipload_pipeline::drawing_edit::editable_points`; `shape points P IDS`; the menu item
  *Make editable points* (`edit_menu.rs`), shown for one selected shape of those kinds.
- The fillet's field: `units::focus_next` gives the keyboard to the field before it is
  drawn, as egui selects a field's text only then. The headless harness drops a field's
  selection (a clicked one too), so its test checks the focus and the typing, not the
  selection; check that in the window.
- The point list: `drag.marked_point` (a click, a drag or a Ctrl+click on a point), handed
  to the form through egui's memory (`shape_form::marked_points_id`).
- Stock: *Fixed size, centred* is now *Fixed size*, with *Position* under it.
