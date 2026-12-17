# Spec: a drawing file's contours in the Browser, and warnings that lead to them

Status: **approved** (2026-12-17, the user: "go ahead as recommended"), built.

As built:
- **§2.1, right-click:** the row's own menu, *Select* and *Select layer*. The canvas's menu
  is built round the place clicked (tabs, points, segments under the pointer), which a
  Browser row hasn't got.
- **§2, open and closed** is kept as the Browser's other folders are (between sessions
  too); a layer with issues is open until closed by hand.
- **§2.1, hover:** no Browser row highlighted its contours on the canvas before; contour
  rows now do, drawn over the rest in the selection colour.
- **§3:** a click on an issue whose place has no contour of its own picks the contour that
  ends there (within the chaining tolerance), or nothing.
- **§4, measured:** a frame of 10 000 contour rows in a 600-point scroll area takes 0.06 ms
  (release, `browser_frame_with_ten_thousand_contours`).
- **§6:** the text output names the contour only where the message doesn't already (a
  duplicate: "… (DC) (contour 9)"); the frozen messages changed by that alone.
- **§8:** the screenshot is `contours.png`, from the frozen `jobs/v4/messy_2_lower`.

Before it was built: draft (2026-12-17), for review. TODO item 2 (the user, 2026-11-03): "a layer
opens to one row per shape (kind, size, open or closed, a warning mark); a click selects it
on the canvas; a Report line about a shape selects it; rows that stay fast with thousands of
shapes."

## 1. Today

- **The Browser** shows each DXF or SVG with its layers and a count beside each
  (`sources.rs`, `drawing_rows`). A layer row selects the layer; it doesn't open. Drawn
  shapes already open to a row each under their layer (drawn-shapes-box.md §4).
- **The Report**'s *Drawing* section is one block of monospace text: the import's facts,
  its issues and a line per contour (`pipeline::report::contour_messages`: id, outer, hole,
  open or invalid, layers, box). Nothing in it can be clicked.
- **The import's issues** (`chipload_dxf::Issue`) have a code, a message and sometimes a
  place (`location`): `open_contour` and `invalid_contour` (each about one contour, which
  the message names), `duplicate` and `zero_length` (a segment, at its start),
  `branch_point` (a point where three or more ends meet). The rest (`entity_skipped`,
  `units_chosen`, `svg_*`, …) are about the file, with no place.
- **The command line** already has it all: `chipload inspect --json` lists every contour
  (id, closed, layers, length, nesting depth, points, shapes) and every issue with its
  `location`. Only the link from an issue to its contour is missing.

So a user with a messy DXF reads "contour 37 is open" and then has to find contour 37 by
eye among hundreds.

## 2. A layer opens to its contours (decisions 1, 2, 5)

A DXF's or SVG's layer row gets an open arrow, as a drawn shapes' layer has. Open, it
lists one row per **contour** on that layer (what is chained and cut, decision 1), in
contour order:

```
▾ part.dxf                      214
  ▾ CUT                         180
      ▭  37  open ⚠   40.0 × 12.5
      ▭  38  hole     6.0 × 6.0
      ▭  39  outer    120.0 × 80.0
  ▸ ENGRAVE                      34
```

- **The row:** the contour's number, what it is (*outer*, *hole*, *open* or *invalid*, the
  Report's own words, `pipeline-report-contour-state`; *construction* for construction
  geometry, a new word), and its size (width × height of its box, in the display units).
- **A mark:** ⚠ in the warning colour on a contour that an import warning is about (open,
  a duplicate or a branch point on it); a red ⚠ on an invalid one (an error). The mark's
  hover says the issue in words.
- **A layer's count** stays the number of shapes, as today; beside it a ⚠ with the number
  of contours with issues, when there are some, so a layer with problems shows while it is
  closed.
- **A layer with issues starts open** right after an import or update, so the problem
  rows show at once (decision 5). Every other layer starts closed. Open and closed is
  remembered while the project is open, not saved.
- **A contour with shapes on several layers** (rare: chaining stays within a layer,
  chaining-per-layer.md) is listed under its first layer.

### 2.1 What a row does (decision 3)

- **Click:** selects that contour alone, as a double-click on the canvas does, and shows
  the Selection in Properties. When it is off the screen, the view moves so it is in the
  middle, at the same zoom; when it is smaller than 20 screen pixels, the view zooms in
  until its box fills about a third of the canvas (decision 4).
- **Ctrl+click:** adds the contour to the selection or takes it away, as Ctrl+click on the
  canvas. With an operation open that cuts the whole DXF, it leaves the contour out of that
  operation or puts it back (leave-out-shapes.md §5, issue #31): the row does what the
  canvas does.
- **Hover:** the contour is drawn highlighted on the canvas while the pointer is on its
  row, as an operation's row highlights its contours.
- **Right-click:** the canvas's right-click menu for that contour, nothing new.

## 3. The Report's issues lead to their place (decisions 3, 4, 6)

- **The Drawing section** keeps its facts as they are, but each issue becomes a line of
  its own, under the facts, in the issue's colour, as the Report's other warnings are. An
  issue with a place is a link (the hand pointer, underline on hover), with the hover
  "Show it on the canvas".
- **A click** on an issue about a contour selects that contour, as a row click does (§2.1),
  and opens its layer in the Browser and scrolls to its row. An issue with a place but no
  contour of its own (a zero-length segment, a duplicate left out, a branch point) moves the
  view there the same way, and a ring marks the place until the next click on the canvas;
  the contour the place lies on, if one does within the chaining tolerance, is selected too.
- **The contour list** in the facts block stays as it is: text to copy. The Browser is
  where contours are clicked.

## 4. Fast with thousands (decision 2)

A traced or exported DXF can hold 10 000 contours on a layer.

- **Rows are a fixed height**, and only the rows inside the Browser's visible area are laid
  out and drawn; the others take their space without being built. Opening a layer of 10 000
  contours costs no more per frame than one of 30.
- **What a row shows is computed once** when the drawing's contours change (state, size,
  issues by contour), not every frame.
- **Measured:** a test with 10 000 contours on one open layer: a Browser frame under 2 ms
  in a release build (ignored timing test, as `frame_with_patch_timing`).

## 5. Pictures and texts (decision 7)

The same rows for traced pictures (a layer of shapes) would follow the same code, but a
picture's contours are rarely looked at one by one, and a text's letters are cut whole.
Left for later: DXF and SVG drawing files only.

## 6. The command line (decision 8)

An issue's JSON gets `"contour": 37` when it is about one contour (open, invalid, and a
duplicate whose twin is in one), next to `location`; and the text output of
`chipload inspect` ends such an issue with "(contour 37)". No new command: `inspect` already
lists the contours.

- `chipload_dxf::Issue` gets `contour: Option<usize>`, set where the contour is known
  (`classify`, and duplicates through `twins`). `SourceIssue`, stored in the project, is
  unchanged: no schema change.

## 7. Tests

- **Rows:** a layer of `messy.dxf` opens to its contours with the right words and sizes;
  the open contour has the ⚠, the closed ones don't; the layer shows its issue count; a
  layer with issues starts open after import.
- **Click:** a row selects its contour alone; Ctrl+click adds and takes away; with a
  profile on the whole DXF open, Ctrl+click on a row leaves it out (as the canvas does).
- **The view:** a row of a contour off the screen moves the view so it is inside; a tiny
  one zooms in.
- **Report:** an `open_contour` line selects its contour and opens its layer; a
  `branch_point` line moves the view to its place and shows the ring.
- **CLI:** `inspect --json` on `messy.dxf` gives the open contour's issue its `contour`.
- **Speed:** the 10 000-contour timing test (§4).

## 8. Docs

- The guide's Window page (the Browser) and Importing page (the Report's issues), with a
  new screenshot of an open layer with a warning row.
- `docs/book/src/scripting.md` (or the inspect reference): the issue's `contour`.

## 9. Decisions

1. **A row per contour, not per DXF entity.** **Recommended**: a contour is what is
   chained, selected on the canvas and cut, and what the warnings name; a single outline
   drawn as 200 lines would be 200 rows of no use. The shapes making a contour are in its
   Properties already.
2. **Every contour listed, drawn only when visible.** **Recommended** over showing the first
   200 with "… and 9 800 more": a list that stops is a dead end exactly when the drawing is
   messy.
3. **A click selects the contour alone, Ctrl+click as on the canvas.** **Recommended**: the
   row behaves as its contour does on the canvas, #31 included.
4. **The view moves to the contour, zooming only when it is tiny.** **Recommended**: a
   zero-length segment or a 0.2 mm gap can't be seen at the zoom of a whole sheet; moving
   without zooming would show nothing. A contour of a normal size keeps the user's zoom.
5. **Layers with issues start open after an import or update.** **Recommended**: the user
   sees the problem rows without hunting; clean layers stay folded.
6. **Issue lines in the Report become links; the contour list stays text.** **Recommended**:
   the warnings are what a user acts on; the long list is reference.
7. **DXF and SVG files only, not pictures and texts, for now.** **Recommended**: that is
   where messy geometry comes from; the rest can follow on the same rows if asked.
8. **CLI: the issue's contour in `inspect`, no new command.** **Recommended**: the command
   line already lists contours; it lacks only the link, which the window needs too.
