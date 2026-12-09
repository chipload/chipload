# Spec: a text picked with other shapes, and projects that always save

Status: **approved 2026-12-09** (the user: "go ahead as recommended"), built the same day.
From issue #24 (Tom): a V-carve made from a text Ctrl+clicked together with an ellipse
named the text's letters by id, which the project refuses ("shape 54 is a letter of a
text"), so it could no longer be saved.

## 1. A text's letters with other shapes

A text's letters and a picture's traced shapes get new ids each time they are made again,
so an operation never names them by id (job-select-letter, validate_ops.rs).

- **In the window**, when an operation is made from the selection, or *Use selection* gives
  it one, or a style or an inlay is made from it: letters picked together with drawn shapes
  are **grouped first** (the text and the drawn shapes; with one group among them the rest
  join it, as Ctrl+G does), and the operation selects the group. Letters of those texts
  that weren't picked are left out (`exclude`, found again when the text is made again).
  The status bar names the group. One undo step takes back the group and the operation.
- **A picture's traced shapes with other shapes:** refused, with the reason (a picture
  can't join a group): select the picture alone, or only the other shapes.
- **Letters of one text alone** were already a whole text with the rest left out
  (`traced_selection`).

## 2. Profiles and chamfers split by side

A profile (or chamfer) of outlines with holes is made as two, the holes inside and the
outlines outside (styles.md §2.1). They named their shapes by id; for a text that named
its letters, and `op add profile --text 1` on an "A" wrote a project that wouldn't load.

- **Named by id** as before (a whole DXF or group, a layer: with the note that they no
  longer follow it), **unless that would name a text's letter or a picture's traced
  shape:** then one operation, its side for the user to choose, as for any mix that can't
  be told apart.
- *Not chosen:* each of the two keeping the whole source and leaving out the other's
  shapes. It would keep following the source, but a shape added later (a new letter, a
  hole in an updated DXF) would be in both, and one of them would cut it on the wrong side.

## 3. Never a project that won't load

- **Command line:** every command that writes a project checks it first, as loading does,
  and refuses with the problems instead of writing (`save_project`).
- **Window:** a new operation that would name a text's letters or a picture's traced shapes
  by id is not added; the report says why. (An operation still waiting for its shapes is
  added as before: the user gives it some, and the project says what is missing.)
