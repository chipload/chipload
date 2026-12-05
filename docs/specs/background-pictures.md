# Spec: a picture as a background to draw over

Status: **approved 2026-12-05** (the user: "Go ahead as recommended"; §10 as recommended). Asked for in issue #19 (Tom, item 2): "Some
pictures are meant as template, to draw Splines along whatever contours. Do you think it
is possible to add a possibility to import an image without vectorizing, simply as
'background'. The images imported for vectorizing look as if they were edited for the
vectorizing tool, so these are not really usable. It would be great if the dialog
directly offers you to scale the picture. Simply draw a line between 2 points where you
know the distance, and type in the distance."

Builds on image-trace.md (pictures in the project), image-arcs-centrelines.md (the
`trace` setting), scale-and-stretch.md §2 (scale by reference, which already scales a
selected picture in the window), direct-placement.md (a picture's place and turn),
explode-pictures-and-texts.md decision 2 (an "untraced underlay", left for later).

## 1. What is missing today

- A picture is always traced. Its outlines or centre lines become shapes on its layer.
  A photo of a part, a scanned sketch or a template to draw splines over comes out as a
  mess of traced loops, which have to be deleted.
- The canvas shows a picture as **grey**, sampled for the trace. That is what Tom saw as
  "edited for the vectorizing tool". The colours are gone.
- **Scaling by two points already exists:** *Scale* in the MODIFY group, with the
  picture selected: click two points, type their real distance. It isn't offered when a
  picture comes in, so it is easy to miss.

## 2. What the user sees

- **File > Import image…**: the window's *Trace* choice gets a third option: **None
  (background to draw over)**, beside *Outlines* and *Centre lines*.
  - With *None*, the black-and-white settings (threshold, blur, specks, smoothing, arcs)
    are hidden. The preview shows the picture in its colours. The width field stays.
  - *Import* adds the picture, with no shapes and no layer used.
  - **Then the Scale tool starts** with the new picture selected (decision 4). The status
    bar says: "Click two points whose distance you know, then type it." Esc leaves the
    picture at the width it was imported with.
- **On the canvas** a background picture is drawn **in its colours, faded** (decision 3),
  under every shape, toolpath and the grid's lines. *View > Show images* hides it, as it
  hides pictures today.
- **Drawing over it:** clicks inside the picture go to the drawing tools and to the
  shapes, as if it weren't there. Snaps ignore it. You draw splines, polylines and arcs
  on top.
- **Selecting it:** its row in the Browser's Drawing folder, or a click on its **edge**
  (within the pick tolerance), never inside. Once selected it has the box with handles,
  as a picture has today: move, scale by its corners, turn. Delete removes it. The
  properties show its file, place, width and turn, and its *Trace* choice.
- **Tracing it later:** *Edit…* in its properties opens the image window. Choosing
  *Outlines* or *Centre lines* there traces it, as an imported picture is traced. Going
  back to *None* removes its traced shapes. Operations that used their layer then select
  nothing and say so, as they do today when a trace gets emptier.
- **It never reaches the machine:** no shapes, so no operation can use it. The G-code,
  the setup sheet and the simulation never show it.

## 3. Format: schema 44

```json
{"id": 3, "file": "chair.jpg", "sha256": "…", "data": "…", "layer": "chair",
 "x": 0.0, "y": 0.0, "width": 450.0, "rotation": 0.0,
 "threshold": "auto", "invert": false, "blur": 0.0, "min_area": 1.0,
 "smoothing": 0.1, "trace": "none", "arcs": true}
```

- **`trace: "none"`**: a new value beside `outline` and `centre_line`. The other trace
  settings are kept as they are, unused, so switching back to a trace starts from them.
  `layer` is kept for the same reason.
- **Schema 44:** older Chiploads would refuse the value as unknown; the bump makes them
  say "made by a newer Chipload". The migration from 43 to 44 is the identity, shared
  with ellipse.md if both are built before a release. A frozen v43 sample with a traced
  picture is added; it migrates and gives its golden G-code unchanged.
- **Validation:** as for every picture. A `trace: none` picture has no shapes with its
  `image` id; any found are a problem with their path (the file was edited by hand).

## 4. Colours on the canvas

- `chipload-image` reads pictures as grey only today (`decode`). It gets a second reader
  for **display**: RGBA, scaled down to a longest side the caller gives (the canvas's
  `MAX_TEXTURE_PX`), so a 40-megapixel photo doesn't become a 40-megapixel texture. Same limits, same refusal
  of HEIF, the same formats.
- **Every picture shows in colour** on the canvas, traced ones too (decision 2). A traced
  picture is still traced from its grey values, and the image window's preview stays
  black and white, as that is what the trace sees.
- **Faded:** drawn at 50 % over the canvas background, so lines drawn over it stay easy
  to see in the light and the dark look.

## 5. Command line

```
chipload image add part.chipload chair.jpg --trace none --width 450 [--at 0,0]
chipload image set part.chipload 3 --trace outline      # trace it now
chipload image set part.chipload 3 --trace none         # its traced shapes go
chipload image set part.chipload 3 --reference "12,40 310,44" --length 400
```

- `--reference "X1,Y1 X2,Y2" --length L` scales the picture so the distance between the
  two points becomes L, the first point staying where it is: the window's *Scale* tool,
  for a picture. scale-and-stretch.md §2 left it out of the CLI ("pictures already take
  `--width`"); it comes now, so the window's flow has its command (rule 5).
- `image list` shows *none* in its trace column; `--json` gives `"trace": "none"`.
- The report of `add` says "no trace: a background to draw over" in place of the loop
  counts.

## 6. Where it lives

- **`chipload-image`:** the RGBA reader for display (no file I/O, as now).
- **`chipload-job`:** `ImageTrace::None`, schema 44, the migration, the validation.
- **`chipload-pipeline`:** `add_image` and `retrace` make no shapes for `None` and remove
  the old ones; scaling a picture by reference (one function, used by the CLI and the
  window).
- **CLI and GUI:** thin, as always.

## 7. Edge cases

- **A huge photo** (40 megapixels): accepted as today; the texture is scaled down, the
  project embeds the file as it is. The project's size grows by the file's size, as for
  any picture.
- **Reference points the same, or closer than `CHAIN_TOL_MM`:** refused ("the two
  points are at the same place").
- **A picture turned by an angle:** scaled about the first point, its turn kept.
- **Explode** (explode-pictures-and-texts.md) on a background picture: nothing to explode.
  The command says so and leaves it.
- **A picture model** for a relief (picture-relief.md) is a separate thing and unchanged.

## 8. Steps (one commit each)

1. `trace: none`, schema 44: the model, the pipeline (no shapes, retrace removes them),
   the CLI's `--trace none`, the frozen v43 sample, tests. If the ellipse came first, the
   version is already 44 and only the value is added.
2. `image set --reference --length` and the pipeline function behind it.
3. Colour on the canvas: the RGBA reader, every picture in colour, faded.
4. The window: *None* in the image window, the Scale tool after import, selection by the
   edge, the guide's picture page and the Browser, in 7 languages.

## 9. Tests

- **Pipeline:** `add_image` with `None` makes no shapes; `retrace` from `outline` to
  `None` removes the shapes, and back to `outline` makes them again from the kept
  settings; the G-code of a project with a background picture equals the one without it.
- **Scale by reference:** the distance between the two points afterwards is the length;
  the first point stays, also for a turned picture; same points refused.
- **Reader:** RGBA of a small PNG, JPEG and BMP, exact pixels; a large picture scaled
  down to the longest side asked for; HEIF refused.
- **Schema:** the v43 sample migrates and gives its golden G-code; a v44 project with a
  background picture loads and saves the same.
- **CLI:** add, set, `--reference`, with and without `--json`.
- **Window:** importing with *None* starts the Scale tool on the picture; a click inside a
  background picture selects nothing and a drawing tool takes it; a click on its edge
  selects it.

## 10. Decisions (recommendations first)

1. **A trace choice "None"** on the picture, not a new kind of thing in the project. It
   is the same picture, placed and turned the same, and it can be traced later.
   *Instead:* a separate list of background pictures, which could never be traced.
2. **Every picture in colour on the canvas**, traced ones too. Grey was only ever what
   the trace sees. *Instead:* colour only for background pictures, traced ones grey as
   today.
3. **Faded at 50 %, no setting.** *Instead:* an opacity slider per picture, kept in the
   project.
4. **The Scale tool starts after importing a background picture**, Esc to skip it. It's
   the step Tom asked for, with the tool that exists. *Instead:* a reference line drawn in
   the image window itself, before importing. That duplicates the Scale tool in a second
   place.
5. **Selected by its edge or in the Browser, never by a click inside.** Drawing over it
   is the point, so its inside must stay free for the drawing tools. *Instead:* a click
   inside selects it, and it gets a *Lock* setting so clicks pass through.
6. **`image set --reference --length` in the CLI now**, since the window offers it right
   after import. *Instead:* keep pictures to `--width` in the CLI, as decided in
   scale-and-stretch.md.
7. **Schema 44 shared** with ellipse.md. *Instead:* a version each.

## As built

- **Step 1** (`trace: none`): as specified. In the code the value is
  `ImageTrace::Untraced` (written `none`), since `None` reads as an `Option`. A shape
  naming a background picture is the problem `job-image-untraced`. *Explode* on one is
  refused with a message (§7). The window shows *none* in a picture's properties; its
  image window gets the choice in step 4.
- **Step 2** (`image set --reference --length`): as specified. The picture's lower-left
  corner, centre and size all scale about the first point by the same factor, so the
  corner alone moves and the turn is kept; no picture needs reading. `--reference`
  can't go with `--width`. `place --image` still takes only `--at`, `--rotate` and
  `--width`.
- **Step 3** (colour): `chipload_image::decode_colours`, beside `decode` and sharing its
  checks, scales a large picture down by averaging boxes of pixels (`thumbnail`), keeping
  transparency. The canvas places the picture by its own pixel size, not the scaled one.
  The fade went from 35 % to 50 %, for every picture.
- **Step 4** (the window): *None (background to draw over)* in the image window's *Trace*
  choice, now its first row; the settings below it are hidden for *None* and the preview
  shows the picture in its colours. Importing one starts the Scale tool on it, with a
  note in the report; the status bar shows the Scale tool's own prompt. A click within
  the pick tolerance of a background picture's edge selects it (only when pictures are
  shown and in top view); a traced picture is still picked by its shapes. The Browser
  lists it as it lists every picture.
