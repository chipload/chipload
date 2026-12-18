# Messages of the app services (crates/chipload-pipeline): problems found with the
# post-processor a project uses, planning notes, the time estimate, chip loads and the
# drawing's facts. A length or feed argument brings its own unit ("12.5 mm",
# "1200 mm/min").

# $post is the post-processor's name, $units the G-code units the machine is set to, as
# written in the project file ("inch"). "units" is a key of the post's config file.
pipeline-post-units = post { $post } writes only mm G-code (its config doesn't list "{ $units }" under units)

## Planning notes

pipeline-drawing-outside-stock = The drawing extends outside the stock
# $count is how many times the part is cut. $x0 and $y0 are numbers without their unit; $x1, $y1
# and $stock_y bring it; $stock_x is a number without it.
pipeline-copies-beyond-stock = The { $count } instances cut X{ $x0 } to { $x1 }, Y{ $y0 } to { $y1 }, beyond the stock ({ $stock_x } × { $stock_y }); check the stock or the part's instances.
# As pipeline-copies-beyond-stock, for one part of several; $part is its name.
pipeline-part-copies-beyond-stock = Part { $part }: the { $count } instances cut X{ $x0 } to { $x1 }, Y{ $y0 } to { $y1 }, beyond the stock ({ $stock_x } × { $stock_y }); check the stock or the part's instances.
# $label is an operation's label, $layer a layer's name, $sources where the layer's shapes
# come from (DXF and picture names, joined with pipeline-and).
pipeline-layer-clash = { $label }: layer "{ $layer }" is in { $sources }; it cuts all of them. Limit it to one (select the layer under that DXF in the Browser)
# Names joined: "a.dxf and b.dxf".
pipeline-and = { $list } and { $last }
# Where shapes come from: a DXF's or picture's name, or one without a name.
pipeline-source-named = { $name }
pipeline-source-dxf = DXF { $id }
pipeline-source-image = image { $id }
pipeline-source-drawn = drawn shapes

## The time estimate (after planning and generating)

# A duration: "45 s", "12 min 30 s", "1 h 05 min". $minutes after hours has two digits.
pipeline-duration-seconds = { $seconds } s
pipeline-duration-minutes = { $minutes } min { $seconds } s
pipeline-duration-hours = { $hours } h { $minutes } min
# The durations are pipeline-duration-… texts; $changes is the number of tool changes.
pipeline-estimate = Estimated time: { $total } (cutting { $cutting }, rapids { $rapids }, spindle { $spindle }){ $changes ->
    [0] {""}
    [one] , plus { $changes } tool change
   *[other] , plus { $changes } tool changes
}
# The lines under it start with spaces, written {"  "}: keep them, they indent the line.
# $name is the part's name.
pipeline-estimate-part = {"  "}Part { $number } ({ $name }): { $time }
pipeline-estimate-part-counted = {"  "}Part { $number } ({ $name }): { $time }; { $counts }
# $label is an operation's label.
pipeline-estimate-operation = {"  "}{ $label }: { $time }
# An operation under its part: indented deeper.
pipeline-estimate-part-operation = {"    "}{ $label }: { $time }
# One G-code file of a project written one file per tool.
pipeline-estimate-file = {"  "}File { $number }: { $time }
# The lengths and lifts of an operation or the whole job (docs/specs/operation-statistics.md):
# $cutting, $plunging and $rapids are distances ("12.4 m"), $lifts how many times the tool
# goes up at rapid.
pipeline-counts = cutting { $cutting }, plunging { $plunging }, rapids { $rapids }, { $lifts ->
    [one] { $lifts } lift
   *[other] { $lifts } lifts
}
# $counts is a pipeline-counts text.
pipeline-estimate-counts = {"  "}In all: { $counts }.
pipeline-estimate-operation-counted = {"  "}{ $label }: { $time }; { $counts }
pipeline-estimate-part-operation-counted = {"    "}{ $label }: { $time }; { $counts }
# $rate is a feed ("5000 mm/min").
pipeline-estimate-rapids-assumed = {"  "}At the programmed feeds (rapids at { $rate }, assumed: set the machine's max feed for a better estimate); acceleration and corners make the real time longer.
pipeline-estimate-rapids = {"  "}At the programmed feeds (rapids at the machine's max feed, { $rate }); acceleration and corners make the real time longer.

## Chip load

pipeline-chip-load-title = Chip load (at the cutting feed):
# $label is an operation's label, $load a pipeline-chip-load… text.
pipeline-chip-load-line = {"  "}{ $label }: { $load }
# $load brings its unit ("0.042 mm/tooth").
pipeline-chip-load = { $load }
pipeline-chip-load-no-flutes = set the tool's flutes to see the chip load
pipeline-chip-load-no-rpm = set the tool's spindle speed to see the chip load
pipeline-chip-load-no-tool = no tool
# The hover text next to an operation's chip load. Tool diameters $small_tool (a number)
# and $large_tool (with its unit); chip loads $wood_low, $aluminium_low and
# $aluminium_high (numbers) and $wood_high (with its unit).
pipeline-chip-load-hint = Chip load: how thick a chip each cutting edge takes, feed / (spindle speed × flutes). Too thin and the tool rubs and heats up; too thick and it may break. It depends on the material, the tool and the machine; as a rough guide, wood and plastics with { $small_tool }–{ $large_tool } tools often take { $wood_low }–{ $wood_high }, aluminium { $aluminium_low }–{ $aluminium_high }. Check the tool maker's figures.

## The drawing's facts (after importing)

# $units is "mm" or "inch", as the DXF gives them or the user chose them.
pipeline-report-units = Units: { $units } (from { $from ->
    [dxf] dxf
    [svg] svg
   *[user] user
})
# Numbers without their unit, except $height, which brings it.
pipeline-report-extents = Extents: X { $x0 } .. { $x1 }, Y { $y0 } .. { $y1 } ({ $width } x { $height })
# $items lists DXF entity types with their counts ("LINE 4, ARC 2").
pipeline-report-imported = Imported: { $items }
pipeline-report-flattened = Flattened: { $items }
pipeline-report-ignored = Ignored: { $items }
pipeline-report-no-issues = Issues: none
pipeline-report-issues = Issues ({ $count }):
# One issue of the import (a dxf-… text), indented.
pipeline-report-issue = {"  "}[{ $severity ->
    [warning] warning
   *[error] error
}] { $issue }
# An issue about a piece of a contour (a duplicate): the contour it is on.
pipeline-report-issue-on = { $issue } (contour { $contour })
pipeline-report-contours = Contours ({ $count }):
# A row of the contour table, in a fixed-width font: $id, $state and $layers are padded
# with spaces to line up. The coordinates are numbers without their unit.
pipeline-report-contour = {"  "}#{ $id } { $state } layer { $layers } X { $x0 } .. { $x1 }  Y { $y0 } .. { $y1 }
# A contour's state in the table: keep it short.
pipeline-report-contour-state = { $state ->
    [open] open
    [invalid] INVALID
    [hole] hole
   *[outer] outer
}

## The G-code checker's findings (check-… texts), placed in the program

# A finding on a line of the program; $message is the finding.
pipeline-check-line = line { $line }: { $message }
# A finding in one of several G-code files: $file is the file's number.
pipeline-check-file = file { $file }: { $message }
# A finding on a line of one of several G-code files.
pipeline-check-file-line = file { $file }, line { $line }: { $message }

## Errors: a change or run the project refuses

# The independent checker refused the program; each finding follows on its own line.
pipeline-error-check-failed = G-code check failed:
# One more finding (a pipeline-check-… text) on a line of its own, indented, after $list.
pipeline-error-check-finding =
    { $list }
    {"  "}{ $finding }
# Words of the command line or another library, kept as they are.
pipeline-text = { $text }

## Reports of changes to the drawing

# $x0 and $y0 are lengths without their unit, $x1 and $y1 with it; $width and $length the
# stock's size, the first without its unit.
pipeline-stock-fit = The drawing (X{ $x0 } to { $x1 }, Y{ $y0 } to { $y1 }) extends beyond the stock ({ $width } × { $length }); check the setup's stock.

## Placing a DXF: moving, turning and scaling it

# $count is how many DXFs the project has, $dxfs their numbers and names ("1 part-a, 2 part-b").
pipeline-place-which-dxf = the project has { $count } DXFs ({ $dxfs }): say which to place
pipeline-no-dxf = there is no DXF { $id }
pipeline-place-nothing-imported = the project has no imported drawing to move
# What is placed, when the project has a single DXF (otherwise it is the DXF's name).
pipeline-place-the-drawing = the imported drawing
# $dx and $dy are numbers as typed, without a unit.
pipeline-place-cannot-move = can't move the drawing by ({ $dx }, { $dy })
pipeline-place-already-there = The drawing is already there; nothing moved.
# $what is pipeline-place-the-drawing or a DXF's name; $degrees without its unit.
pipeline-place-turned = Turned { $what } { $degrees }° { $direction ->
    [ccw] counter-clockwise
   *[cw] clockwise
}
pipeline-place-reset = Put { $what } back where the DXF has it
# $factor is a scale factor ("2", "0.5").
pipeline-place-scaled = Scaled { $what } ×{ $factor }
# $scaled is pipeline-place-scaled; $width is a length without its unit, $height with it.
pipeline-place-scaled-size = { $scaled } (now { $width } × { $height })
# $dx is a length without its unit, $dy with it.
pipeline-place-moved = Moved { $what } by X{ $dx } Y{ $dy }
# $done is one of the texts above; $placement a pipeline-placement text.
pipeline-place-done = { $done }; it is now { $placement }.
pipeline-place-moved-starts = Moved { $count } start point(s) with it.
pipeline-place-moved-corners = Moved { $count } corner choice(s) with it.
pipeline-place-moved-tabs = Moved { $count } tab(s) placed by hand with it.
pipeline-place-drawn-stay = Shapes drawn in Chipload stay where they are.
pipeline-place-other-dxfs-stay = The other DXFs stay where they are.
pipeline-place-work-zero-stays = The work zero stays at the point X{ $x }, Y{ $y }; check that it's still where you want it.
pipeline-place-margin = the margin must be 0 or more, got { $got }
pipeline-place-stock-follows = the stock is centred on the drawing and follows it, so aligning the drawing to it changes nothing: choose a stock position at the drawing origin first
pipeline-cut-outline = Cut outline: { $width } × { $length } (X { $x0 } … { $x1 }, Y { $y0 } … { $y1 }, the tool included): the smallest stock that holds the job.
# $got is a number as typed, in degrees, without a unit.
pipeline-place-rotation = the rotation must be a number of degrees, got { $got }
pipeline-place-scale = the scale must be a number greater than 0, got { $got }
# Scale factors: the result, and the smallest and largest allowed.
pipeline-place-scale-range = that would scale the drawing ×{ $factor } from the DXF; it must stay between ×{ $min } and ×{ $max }
# $what is "width" or "height"; $got a length without its unit.
pipeline-place-size = the { $what ->
    [height] height
   *[width] width
} must be greater than 0, got { $got }
pipeline-place-no-size = the imported drawing has no { $what ->
    [height] height
   *[width] width
} to scale
# How a DXF is placed: "scaled ×2, turned 90°, moved X12.000 Y-3.500 from the DXF".
pipeline-placement-as-dxf = as in the DXF
pipeline-placement-from-dxf = { $parts } from the DXF
pipeline-placement-and = { $list }, { $last }
pipeline-placement-scaled = scaled ×{ $factor }
pipeline-placement-turned = turned { $degrees }°
# $dx and $dy are lengths without their unit.
pipeline-placement-moved = moved X{ $dx } Y{ $dy }
# After scaling: $within and $off are lengths, $factor the scale factor.
pipeline-scale-curves = { $count } shape(s) from splines or ellipses were approximated within { $within } at the size before; scaled ×{ $factor }, they may be up to { $off } off their curves. Update from the DXF to approximate them again at this size.
pipeline-scale-contours = { $was } closed contour(s) before, { $now } now: gaps are joined within { $within } at the new size. Check the import report and the operations' selections.
# --units is an option of the command line.
pipeline-scale-units = If the DXF's units are wrong, set them on update instead (--units), so the project records them.

## Adding, updating and removing a DXF

# $file is the DXF's file, $id its number, $name its name in the project.
pipeline-dxf-added = Added { $file } as { $kind } { $id } "{ $name }": { $count } { $count ->
    [one] shape
   *[other] shapes
}.
# $operations are operation numbers ("2, 5"); $name a DXF's name.
pipeline-dxf-pinned = { $count ->
    [one] Operation { $operations } keeps cutting { $name } only: the new DXF has its layers too.
   *[other] Operations { $operations } keep cutting { $name } only: the new DXF has their layers too.
}
pipeline-dxf-removed = Removed { $kind } { $id } "{ $name }" and its { $count } { $count ->
    [one] shape
   *[other] shapes
}.
# $label is an operation's label; $shapes shape numbers ("S3, S4").
pipeline-dxf-shapes-gone = { $label }: shapes { $shapes } no longer exist; choose its geometry again
pipeline-dxf-gone = { $label }: its DXF is gone; choose its geometry again
pipeline-dxf-updated = Updated from { $file }: { $unchanged } unchanged, { $changed } changed, { $added } added, { $removed } removed.
# $placement is a pipeline-placement text.
pipeline-dxf-placed-as-before = Placed as before: { $placement }.
pipeline-dxf-geometry-changed = { $label }: geometry changed (shapes { $shapes }); check its toolpath
pipeline-dxf-layer-updated = { $label }: layer { $layer } now uses the updated drawing; check its toolpath

## Pictures and texts

# $number is an operation's number.
pipeline-left-out-found = Operation { $number }: its { $count } left-out { $count ->
    [one] shape
   *[other] shapes
} found again.
pipeline-left-out-lost = Operation { $number }: { $count } left-out { $count ->
    [one] shape
   *[other] shapes
} not found again: pick the shapes to leave out again.
pipeline-no-image = there is no image { $id }
# $error is the PNG writer's own words.
pipeline-image-png-failed = writing the picture: { $error }
# drawing.images is a place in the project file; $error the decoder's own words.
pipeline-image-unreadable = drawing.images: the picture of image { $id } can't be read: { $error }
# $file is the picture's file; $width a length without its unit, $height with it;
# $threshold a grey level (0–255); $picked "yes" when the threshold was picked from the
# picture; $lines "yes" for centre lines, "no" for outlines.
pipeline-image-traced = Traced { $file } ({ $width } × { $height }, threshold { $threshold }{ $picked ->
    [yes] , picked
   *[no] {""}
}): { $count } { $lines ->
    [yes] { $count ->
        [one] centre line
       *[other] centre lines
    }
   *[no] { $count ->
        [one] shape
       *[other] shapes
    }
} on layer { $layer }.
pipeline-image-background = { $file } ({ $width } × { $height }): no trace, a background to draw over
pipeline-image-nothing-black = Nothing is black: change the threshold, or invert if the picture is light on dark.
# $narrow is a length without its unit, $wide with it.
pipeline-image-strokes = Strokes { $narrow } to { $wide } wide: cut them with a follow path.
pipeline-image-closed-lines = { $count ->
    [one] { $count } closed line: a profile or pocket can cut round it, as round any outline.
   *[other] { $count } closed lines: a profile or pocket can cut round them, as round any outline.
}
pipeline-image-dots = { $count } { $count ->
    [one] dot
   *[other] dots
} too small for a centre line left out.
# $area is the smallest piece's area in mm², without its unit.
pipeline-image-specks = { $count } { $count ->
    [one] speck
   *[other] specks
} smaller than { $area } mm² dropped.
pipeline-image-black-at-border = Black touches the picture's edge and is closed along it; if that's the background, invert.
pipeline-image-without-arcs = { $count ->
    [one] { $count } shape kept as lines: its arcs came too near another shape.
   *[other] { $count } shapes kept as lines: their arcs came too near another shape.
}
pipeline-image-unsimplified = { $count } { $count ->
    [one] shape
   *[other] shapes
} kept as traced: smoothing made them cross.
pipeline-no-text = there is no text { $id }
pipeline-no-group = there is no group { $id }
pipeline-group-imported = shape { $shape } belongs to a DXF or a picture, which keeps its shapes together: only drawn shapes and texts can be grouped
pipeline-group-no-name = a group needs a name
pipeline-ungroup-cut-texts = operation { $op } cuts the group “{ $name }”, which has texts: choose that operation's shapes again, or take the texts out of the group first
# $text is the text's first line in quotes; $error why (a toolpath-error text).
pipeline-text-join-failed = { $text }: couldn't join the letters' overlapping outlines: { $error }
pipeline-text-arc-long = line { $line } of { $text } is longer than its circle ({ $round } round): make the radius larger, or the text smaller
pipeline-text-arc-centre = line { $line } of { $text } would reach its circle's centre: make the radius larger
pipeline-text-along-long = line { $line } of { $text } is { $length } long, longer than the shape it follows ({ $shape } there): make the text smaller, or move it along
pipeline-text-along-offset = line { $line } of { $text } is { $offset } from the shape it follows, which leaves no line where the shape bends tighter: make the offset or the line spacing smaller
pipeline-text-along-tight = Line { $line } of { $text } runs round a bend tighter than its letters are tall ({ $radius } radius): its letters close in and may overlap there.
pipeline-text-along-stays = { $text } keeps its letters where they are; it can't follow its shape: { $why }
pipeline-text-along-let-go = { $text } no longer follows shape { $shape }, which is gone: it is written straight where it was.
pipeline-shape-followed = shape { $id } has texts along it ({ $texts }): add --straighten-texts to write them straight where they are, then remove it
pipeline-text-font-missing = Font "{ $font }" is not on this computer. { $text } keeps its letters and cuts as they are; to change its words or size, choose another font.
pipeline-text-no-font = There is no font "{ $font }" on this computer. Built in: { $fonts }; `chipload text fonts` lists the computer's too.
pipeline-text-moved = Moved { $text }: its { $count } { $count ->
    [one] letter
   *[other] letters
} as they are (its font is not on this computer)
# $text is the text's first line in quotes; $height its height; $width the box's width
# without its unit, $tall its height with it.
pipeline-text-wrote = Wrote { $text } in { $font }, { $height } high ({ $width } × { $tall }): { $count } { $count ->
    [one] shape
   *[other] shapes
} on layer { $layer }.
# $missing are the characters the font has no letter for.
pipeline-text-missing = { $font } has no letter for "{ $missing }": left out.
pipeline-text-missing-arabic = { $font } has no Arabic letters: "{ $missing }" left out. Choose Noto Naskh Arabic or Noto Kufi Arabic.
pipeline-text-dropped = { $count } { $count ->
    [one] outline
   *[other] outlines
} too small to cut left out.

## Errors: operations and tools

# `tool use` is a command of the command line: keep it as written.
pipeline-no-tool-use = the project has no tool { $tool }; copy one in from your library with `tool use`
pipeline-no-tool = the project has no tool { $tool }
# $number is the operation's number as listed, $count how many the project has.
pipeline-no-operation = there is no operation { $number }; the project has { $count }
pipeline-name-copy = { $name } (copy)
pipeline-op-move-same = operation { $number } is already there
pipeline-op-board-surface = a surface of the whole board belongs to its setup and stays first in it
pipeline-tab-no-ring = operation { $number } has no contour within a tool diameter of { $at }; `chipload op tabs` lists its tabs
pipeline-tab-none-there = operation { $number } has no tab within a tool diameter of { $at }; `chipload op tabs` lists its tabs
pipeline-tab-no-tabs = operation { $number } has no tabs: only a profile with tabs has them to place
pipeline-corner-none-there = operation { $number } has no corner at { $at }; `chipload op corners` lists its corners
pipeline-corner-not-profile-or-pocket = operation { $number } has no corners to choose: only profiles and pockets have dogbones
pipeline-no-setup = no setup { $id } in the project
pipeline-setup-name-empty = a setup needs a name
pipeline-last-setup = a project needs at least one setup
pipeline-setup-not-a-back = setup { $id } is not the back of another setup: give --back-of first
pipeline-back-text = { $label } carves the text { $text } on the back: it reads right from the front, where it is drawn, so on the back face it reads mirrored. To read right there, explode it (text explode) and mirror its shapes (shape mirror)
pipeline-mirrored-text = Part { $part } is mirrored: its text { $text } reads backwards on the board, and right when the piece is turned face down
pipeline-surface-over-pins = { $label } faces the back over the dowel pins, { $depth } deep: set the pins at least { $depth } below the back face, or the cutter hits them
pipeline-dowels-there = the front has dowel holes already: operation { $number }
pipeline-dowels-none = the front has no dowel holes to remove
pipeline-dowels-not-two = the dowel holes operation cuts { $count } dowel circles, and placing them again needs its two: remove them and add them again
pipeline-dowels-missing = { $back } is put back by dowel pins, and { $front } has no dowel holes for them: add them, or put it back by a fence corner
pipeline-dowels-no-shapes = there are no shapes on the board to place dowel holes beyond
pipeline-dowels-tight = only { $room } between the cuts and the board's edge on the turn axis, and a dowel hole needs { $needed }: the holes are made there anyway; move them, or make the board larger or the pins smaller, if that doesn't suit
pipeline-dowels-broken = cuts into a dowel hole after it is made, so the pin won't sit firmly: move the hole along the turn axis, clear of the cuts
pipeline-name-dowels = Dowel holes
pipeline-setup-has-parts = setup { $name } has { $count } part(s); move them to another setup first, or remove them with it
pipeline-no-setup-cut = no setup is on with something to cut
pipeline-not-a-pocket = operation { $number } is not a pocket; only pockets rest machine
# $reason is one of the pipeline-rest-… texts.
pipeline-operation-refused = operation { $number }: { $reason }
pipeline-rest-dogbones = it has dogbones, and dogbones and rest machining can't be combined yet; dogbone corners need no rest
pipeline-rest-not-endmill = tool { $tool } is not an endmill
pipeline-not-a-vcarve = operation { $number } is not a V-carve; only V-carves have a floor pass
pipeline-not-a-relief = operation { $number } is not a relief; only reliefs have a roughing pass
pipeline-floor-not-endmill = tool { $tool } is not an end mill; a floor pass cuts with one
pipeline-rest-before-not-endmill = tool { $tool } before it is not an endmill
pipeline-rest-not-smaller = tool { $tool } ({ $diameter }) is not smaller than tool { $before } ({ $before_diameter }) before it
# $dxfs lists the project's DXFs by number and name ("1 part-a, 2 part-b").
pipeline-update-which-dxf = the project has { $count } DXFs ({ $dxfs }): say which to update
# `tool use` is a command of the command line: keep it as written.
pipeline-surface-no-endmill = the project has no endmill: a surface needs one (copy one in with `tool use`)
pipeline-setup-no-parts = The setup has no part to put the surface in: add a part to it first
# $type is the tool's type as written in the project file (drill, vbit).
pipeline-surface-not-endmill = tool { $tool } is a { $type }; a surface needs an endmill

## Errors: drawn shapes

pipeline-shape-not-drawable = only circles, rectangles and polylines can be drawn
# $kind is the shape's kind as written in the project file (circle, rectangle, polyline).
pipeline-shape-kind = shape { $id } is a { $kind }; its kind can't change
pipeline-no-shapes-given = no shapes given
pipeline-shape-twice = shape { $id } is given twice
pipeline-no-shape = there is no shape { $id }
pipeline-shape-imported-copy = shape { $id } was imported from the DXF; only drawn shapes can be copied or mirrored
pipeline-shapes-no-extent = the shapes have no extent
pipeline-shapes-no-item = the shape library has no “{ $name }”
pipeline-shapes-file-empty = “{ $name }” has no shapes
pipeline-shapes-nothing-to-save = select shapes or texts to save
pipeline-shapes-exists = the shape library already has “{ $name }”
pipeline-shapes-flat = the shapes have no width or height to scale to
pipeline-shapes-group-exists = the shape library already has a group “{ $name }”
pipeline-shapes-no-group = the shape library has no group “{ $name }”
pipeline-shapes-group-not-empty = the group “{ $name }” isn't empty: move or delete what is in it first
pipeline-shapes-file-error = { $path }: { $error }
pipeline-shape-imported-transform = shape { $id } isn't a drawn shape: only drawn shapes can be moved, turned or scaled (explode its DXF first)
pipeline-reference-points = the two points are too close together to measure a length between them
pipeline-reference-length = the new length must be greater than 0, got { $got }
pipeline-stretch-size = the size must be greater than 0, got { $got }
pipeline-stretch-flat = the shapes have no extent that way to stretch
pipeline-construction-imported = shape { $id } isn't a drawn shape: only drawn shapes can be construction geometry (explode its DXF first)
pipeline-construction-used = { $label } names construction geometry, which is never cut: it can't run until it cuts other shapes.
pipeline-transform-not-numbers = the move, turn and centre must be numbers
pipeline-shapes-copy-imported = only drawn shapes can be copied, not imported ones
# "Update drawing from DXF" is the command in the app's File menu.
pipeline-shape-imported-change = shape { $id } was imported from the DXF and can't be changed here; change the drawing and use Update drawing from DXF

## Errors: parts and instances

pipeline-no-part = No part { $id } in the project
# $id is an instance's number in the part (2 on).
pipeline-no-instance = Part "{ $part }" has no instance { $id }
pipeline-part-name-empty = A part's name can't be empty
pipeline-part-name-taken = Another part is named "{ $name }"
pipeline-last-part = A project needs at least one part: this is the last one
pipeline-part-has-operations = Part { $name } has { $count ->
    [one] { $count } operation
   *[other] { $count } operations
}: move them to another part first, or remove them with it
pipeline-part-no-operation = No operation { $number } in the project
pipeline-part-cuts-nothing = The part cuts nothing
pipeline-copies-gap = The gap must be 0 or more, got { $got }

## Errors: the simulation

# $min is a length without its unit, $max and $got with it.
pipeline-simulate-cell-size = cell size must be between { $min } and { $max }, got { $got }
# $cell is the size of one cell, a length.
pipeline-simulate-too-many-cells = a { $cell } cell makes { $cells } cells for this stock, more than { $most }; use a larger cell
pipeline-simulate-stock-too-large = the stock is too large to simulate at { $cell } cells (more than { $most } cells)
# $error is the PNG encoder's own words.
pipeline-simulate-png = PNG: { $error }

## Post-processors

pipeline-post-no-settings = no settings folder, so no post "{ $name }"
pipeline-post-no-folder = No post-processor "{ $name }": it isn't built in, and there is no posts folder
# Why a project's copy of a user post can't be compared with its file.
pipeline-post-no-posts-folder = no posts folder
# What a post-processor is, one line each (Settings, Library). $name, $extension,
# the paths and the units (mm, inch) and modes (files, program) are written as in its file.
pipeline-post-name = Name: { $name }
pipeline-post-controllers = For: { $controllers }
pipeline-post-builtin = Built in
pipeline-post-yours = Yours
pipeline-post-settings = Settings: { $path }
pipeline-post-template = Template: { $path }
pipeline-post-extension = File extension: { $extension }
pipeline-post-decimals = Decimals: { $mm } (mm), { $inch } (inch)
pipeline-post-units-list = G-code units: { $units }
pipeline-post-arcs = Arcs: { $arcs ->
    [arcs] G2/G3
   *[lines] as short lines (G1)
}
pipeline-post-tool-changes = Several tools: { $modes }
# $seconds is a time in seconds, without its unit.
pipeline-post-dwell = Spindle dwell: { $seconds } s
pipeline-post-no-dwell = Spindle dwell: none

## The tool library and machine profiles

# $error is why the library file couldn't be read (a job-library-error text).
pipeline-library-defaults = { $error } (using built-in defaults)
pipeline-library-no-profile = no machine profile named "{ $name }"
# What a new project started with. $how is "profile" (asked for) or "default".
pipeline-library-machine = machine: { $name } ({ $how ->
    [default] default profile
   *[profile] profile
})
pipeline-library-tool = tool { $tool }: { $name } (default tool)
pipeline-library-material = material: { $name } (default material)
pipeline-library-thickness = stock thickness: { $thickness } (the default)
pipeline-library-no-tool = no tool named "{ $name }" in your tool library
# What a new project started with, as chosen in the new project dialog or on the command line.
pipeline-start-tool = tool { $tool }: { $name }
pipeline-start-no-tools = no tools: add one under Tools before generating
pipeline-start-material = material: { $name }
pipeline-start-thickness = stock thickness: { $thickness }
pipeline-start-board-fit = board: fitted round the drawing, { $margin } margin
pipeline-start-board-size = board: { $x } × { $y }, centred on the drawing
# $where is "top" or "bottom".
pipeline-start-z-zero = Z zero: { $where ->
    [bottom] the spoilboard (the board's bottom)
   *[top] the top of the board
}
# $error is why the post can't be used (a post-error text).
pipeline-library-post-unusable = post-processor "{ $name }": { $error }
pipeline-library-unknown-post = Machine "{ $name }": this Chipload has no post-processor "{ $post }"; projects using it can't make G-code until it has
pipeline-material-chosen = Material: { $name }
pipeline-material-none = Material { $name } no longer chosen; the feeds stay as they are
pipeline-material-op-set = Operation { $op } ({ $name }): feeds from { $material }
# Choosing a project material set a tool's spindle speed from its row (docs/specs/cutting-data.md §6); $rpm is a number.
pipeline-material-tool-speed = Tool { $tool } runs at { $rpm } rpm, as { $material } says
pipeline-material-op-kept = Operation { $op } ({ $name }): tool { $tool } has no values for { $material }; its feeds are unchanged
pipeline-material-tool-not-in-library = Tool { $tool } isn't in your tool library: save it there first (tool save), then its values can be kept in a material

## Recovery copies

# $reason is the operating system's words, or the text below.
pipeline-recovery-io = Cannot write the recovery copy { $path }: { $reason }
pipeline-recovery-locked = already locked

## Dragging a picture's or text's box

pipeline-box-turn-centre = the turn handle is on the centre
pipeline-box-no-size = the box has no size
# $min is the smallest size, a length.
pipeline-box-too-small = it can't be smaller than { $min }
pipeline-box-no-corner = a box has no corner { $corner }

## G-code files

# One of several G-code files: $name is its file name, $operations the numbers of the
# operations it cuts ("1, 3").
pipeline-gcode-file = { $name } (tool { $tool }, operations { $operations })

## Explode a DXF, join close ends (docs/specs/explode-and-join.md)

pipeline-dxf-exploded = Exploded { $kind } { $id } "{ $name }" into { $count } drawn { $count ->
    [one] shape
   *[other] shapes
}. The project no longer knows the { $kind } file.
# $shapes shape numbers ("S3, S4"); $tolerance a length.
pipeline-explode-split = { $count ->
    [one] Shape { $shapes } was in pieces that don't meet: each piece is a shape now.
   *[other] Shapes { $shapes } were in pieces that don't meet: each piece is a shape now.
}
pipeline-explode-circle-start = { $count ->
    [one] Circle { $shapes } now starts at its right-hand point, counter-clockwise, as drawn circles do: its cut may start elsewhere on it.
   *[other] Circles { $shapes } now start at their right-hand points, counter-clockwise, as drawn circles do: their cuts may start elsewhere on them.
}
pipeline-explode-dropped = { $count ->
    [one] Shape { $shapes } had only segments shorter than { $tolerance } and is gone.
   *[other] Shapes { $shapes } had only segments shorter than { $tolerance } and are gone.
}
pipeline-explode-twins = { $count ->
    [one] Shape { $shapes } was drawn twice, on top of another on its layer, and is gone.
   *[other] Shapes { $shapes } were drawn twice, on top of others on their layers, and are gone.
}
# $label is an operation's label.
pipeline-explode-selects = { $label } now selects shapes { $shapes }.
pipeline-explode-no-dxf = the project has no DXF to explode
pipeline-explode-which-dxf = the project has { $count } DXFs ({ $dxfs }): say which to explode
pipeline-image-exploded = Exploded picture { $id } "{ $name }" into { $count } drawn { $count ->
    [one] shape
   *[other] shapes
}. The picture is gone from the project: it can't be traced again.
pipeline-text-exploded = Exploded text { $id } { $name } into { $count } drawn { $count ->
    [one] shape
   *[other] shapes
}. Its words can't be edited again.
pipeline-explode-no-image = the project has no picture to explode
pipeline-explode-background = picture { $id } is a background, not traced: it has no shapes to explode
pipeline-explode-which-image = the project has { $count } pictures ({ $images }): say which to explode
pipeline-explode-no-text = the project has no text to explode
pipeline-explode-which-text = the project has { $count } texts ({ $texts }): say which to explode
pipeline-join-gap-range = The gap must be { $least } to { $most }, got { $got }.
pipeline-join-imported = Shape S{ $id } comes from a DXF: explode the DXF first.
pipeline-join-none = No ends were joined (gap { $gap }).
pipeline-joined = Joined { $pieces } shapes into { $count }, { $closed } of them closed; widest gap closed { $widest }.
pipeline-joined-touching = Joined { $pieces } shapes into { $count }, { $closed } of them closed; their ends met.
pipeline-join-open = { $count } { $count ->
    [one] end stays
   *[other] ends stay
} open.
# $at a point, $nearest a length.
pipeline-join-open-end = The end at { $at }: the nearest other end is { $nearest } away.
pipeline-join-open-alone = The end at { $at }: no other end on its layer.
pipeline-join-branch = Three or more ends meet at { $at }: not joined there.
pipeline-join-converted = { $count ->
    [one] Spline { $ids } went in as the lines and arcs it is cut with.
   *[other] Splines { $ids } went in as the lines and arcs they are cut with.
}
pipeline-join-curve-moved = The curve moved by up to { $moved } near the joins: one spline through the same points is smooth where they met. Ctrl+Z undoes it.
pipeline-edit-imported = S{ $id } comes from a DXF, a picture or a text: explode the DXF, or draw the shape, to change it
pipeline-offset-distance = the offset distance must be more than 0, got { $got }
pipeline-offset-vanishes = nothing of S{ $id } is left { $distance } inside it
pipeline-offset-side = S{ $id } is { $closed ->
    [closed] closed: offset it outside or inside
   *[open] open: offset it left or right
}
pipeline-offset-failed = S{ $id } couldn't be offset: { $why }
pipeline-new-shapes-cut = { $count ->
    [one] The new shape is
   *[other] The { $count } new shapes are
} on layer { $layer }, which { $ops ->
    [one] operation { $operations } cuts
   *[other] operations { $operations } cut
}.
pipeline-corner-none = S{ $id } has no corners to round or cut
pipeline-corner-not = corner { $corner } of S{ $id } isn't between two straight sides
pipeline-corner-straight = S{ $id } runs straight on at { $corner }: there is no corner
pipeline-corner-too-large = that is too large for the sides of S{ $id }: at most { $most }
pipeline-cove-too-large = that cove is too large for the sides of S{ $id }: at most { $most } deep
pipeline-cove-beside-arc = corner { $corner } of S{ $id } is beside an arc: a cove needs two straight sides
pipeline-corner-size = the radius or distance must be more than 0
pipeline-between-same = pick two different shapes to join
pipeline-between-kind = S{ $id } isn't an open drawn polyline, line or arc: only those are joined to another shape by a fillet or chamfer
pipeline-between-cove = a cove (a negative radius) is made at a corner of one shape: between two shapes, give a radius of 0 or more
pipeline-between-none = no round of { $radius } fits between S{ $a } and S{ $b } on the parts kept
pipeline-between-too-large = no round of { $radius } fits between S{ $a } and S{ $b } on the parts kept: at most { $most }
pipeline-between-chamfer-large = a chamfer of { $distance } needs more of S{ $a } or S{ $b } than the parts kept have
pipeline-between-parallel = S{ $a } and S{ $b } are parallel where picked: there's no corner between them
pipeline-between-middle = the round would need a middle side of S{ $id } longer; only an end side is extended
pipeline-between-turn = the arc of S{ $id } would have to grow by a whole turn
pipeline-between-chamfer-arc = a chamfer between shapes joins two lines, and the side picked on S{ $id } is an arc
pipeline-between-keep = give --keep twice: a point near the part of each shape to keep
pipeline-trim-nothing-crosses = nothing crosses S{ $id } there (a closed shape needs two crossings): delete it instead
pipeline-trim-everything = trimming S{ $id } there would leave nothing of it: delete it instead
pipeline-extend-not-straight = only a straight end of S{ $id } can be extended
pipeline-extend-nothing-ahead = nothing lies ahead of that end of S{ $id }
pipeline-extend-closed = S{ $id } is closed: it has no end to extend
pipeline-break-at-end = that is an end of S{ $id }: there is nothing to break
pipeline-segment-not-polyline = S{ $id } isn't a polyline: convert it first (right-click, Convert to polyline)
pipeline-segment-none = S{ $id } has no segment { $segment } (it has { $count })
pipeline-segment-only = S{ $id } has only one segment: delete the shape instead
pipeline-segment-new-piece = S{ $new } is the new piece of S{ $id }: add it to the operations that name S{ $id }, so it is cut too
pipeline-combine-two = combining needs two shapes or more
pipeline-combine-open = S{ $id } is open: only closed shapes can be combined
pipeline-combine-empty = { $op ->
    [subtract] nothing of S{ $id } is left: the other shapes cover all of it
   *[other] the shapes have no part in common: nothing is left
}
pipeline-combine-failed = the shapes couldn't be combined: { $why }
pipeline-array-count = an array has 2 to { $most } shapes including the original, got { $got }
pipeline-array-spacing = the copies would lie on each other: give a spacing other than 0 where there is more than one column or row
pipeline-array-angle = the angle must be more than 0 and at most 360 degrees, got { $got }
pipeline-align-two = aligning needs two shapes or more, or the stock to align to
pipeline-distribute-three = distributing needs three shapes or more
pipeline-shape-gone = S{ $id } is gone: { $ops ->
    [one] operation { $operations } used it; choose its geometry again
   *[other] operations { $operations } used it; choose their geometry again
}.

## DXF export (docs/specs/dxf-export.md)

pipeline-export-nothing = there is nothing to export: no shapes are shown there
pipeline-export-no-layer = the drawing has no layer { $layer }
# $why is in English.
pipeline-export-unverified = the DXF wasn't written: S{ $id } didn't read back the same ({ $why })
pipeline-export-summary = { $count ->
    [one] 1 entity
   *[other] { $count } entities
} on { $layers ->
    [one] 1 layer
   *[other] { $layers } layers
}, in { $units ->
    [inch] inches
   *[mm] mm
}.
pipeline-export-renamed = Layer { $from } is { $to } in the DXF: a DXF layer name can't hold some of its characters.

# Frames (docs/specs/shape-library.md §3)
pipeline-frame-borders = a frame has at most { $most } borders, got { $got }
pipeline-frame-gap = the gap between borders must be more than 0, got { $got }
pipeline-frame-margin = the margin must be 0 or more, got { $got }
pipeline-frame-nothing = there is nothing to frame: none of those shapes is in the drawing
pipeline-frame-size = a frame's width and height must be more than 0
pipeline-frame-r = the corner size of this frame is at most { $largest }
pipeline-frame-no-fit = no frame of this kind fits round those shapes
pipeline-frame-borders-fit = { $count ->
    [one] a border { $gap } inside doesn't fit in this frame
   *[other] { $count } borders { $gap } apart don't fit in this frame
}
pipeline-frame-border-width = a border's groove width must be 0 or more, got { $got }
pipeline-frame-double-width = a double border needs its groove width: its two lines are twice that apart
pipeline-frame-border-corners = only a rectangular frame's borders can have corners of their own
# Frames that follow what they go round (docs/specs/sign-maker.md §4). $id is the frame's
# outline shape; "let go" means it stays as it is and follows nothing from then on.
pipeline-frame-edited = Frame S{ $id } was changed by hand, so it no longer follows what it goes round.
pipeline-frame-lost = Frame S{ $id } lost its shape S{ $shape }, so it no longer follows what it goes round.
pipeline-frame-follows-nothing = What frame S{ $id } went round is gone; it stays where it is and follows nothing.
pipeline-frame-follows-not = Frame S{ $id } can't be drawn again round what it goes round ({ $why }); it stays as it was and follows nothing.
pipeline-frame-not-live = shape { $id } isn't part of a frame that follows what it goes round
pipeline-frame-size-follows = frame S{ $id } takes its size from what it goes round: change its margin instead
pipeline-library-converted = Your library was updated: the materials' values are now in the tools' cutting data (the old files are kept as .bak).

# Names of new operations, numbered per kind; the user can rename them. A profile cuts
# along a contour, a pocket clears the area inside it, a V-carve cuts with a V-shaped bit,
# a follow path runs the tool along the line itself, holes are drilled or bored, a
# surface faces the whole stock flat (crates/chipload-pipeline/src/new_ops.rs).
pipeline-name-profile = Profile { $number }
pipeline-name-pocket = Pocket { $number }
pipeline-name-vcarve = V-carve { $number }
pipeline-name-path = Follow path { $number }
pipeline-name-chamfer = Chamfer { $number }
pipeline-name-flute = Flute { $number }
pipeline-name-pattern = Pattern { $number }
pipeline-name-prism = Prism { $number }
pipeline-name-moulding = Moulding { $number }
pipeline-name-holes = Holes { $number }
pipeline-name-surface = Surface { $number }
pipeline-name-relief = Relief { $number }
pipeline-name-inlay-pocket = Inlay pocket
pipeline-name-inlay-plug = Inlay plug
# New sign… (docs/specs/sign-maker.md §3): the operations' names, and why a sign can't be made.
pipeline-name-sign-letters = Letters
pipeline-name-sign-carving = Carving
pipeline-name-sign-background = Background
pipeline-name-sign-borders = Borders
pipeline-name-sign-edge = Edge chamfer
pipeline-name-sign-cut-out = Cut out
pipeline-name-sign = Sign
pipeline-sign-raised-imported = a raised sign round a picture's or a DXF's shapes can't be made yet: its background pocket needs them in the sign's group, which takes only drawn shapes and texts
pipeline-sign-round-oval = round words go on the round frame, with new words: choose the oval frame
pipeline-sign-size = a sign's size must be greater than 0 both ways, got { $width } × { $height }
pipeline-sign-size-small = the words don't fit a sign of { $width } × { $height }, not even 1 mm high: make it larger, or take off borders or margin
pipeline-sign-round-size = round words need a round frame: give the same width and height
pipeline-sign-single-line-style = a single-line font is engraved along its strokes: choose the engraved style, or an outline font for a raised or inlaid sign
pipeline-sign-engrave-depth = the engraving depth must be greater than 0, got { $got }
pipeline-sign-list-empty = the list has no signs: one sign per line
pipeline-sign-list-long = the list has { $count } signs; at most { $most } at a time
pipeline-sign-list-gap = the gap between signs must be 0 or more, got { $got }
pipeline-sign-list-inlay = a list of signs is engraved or raised; inlaid signs are made one at a time, each plug in a board of its own
pipeline-sign-list-board = { $count } signs need a board of { $width } × { $height }: fit the board round the signs, or make it larger
pipeline-sign-list-layer-letters = { $name } letters
pipeline-sign-list-layer-borders = { $name } borders
pipeline-sign-list-layer-outline = { $name } outline
pipeline-sign-words = a sign needs some words
pipeline-sign-vbit = tool { $tool } isn't a V-bit with its angle: a sign's letters and grooves are cut with one
pipeline-sign-end-mill = tool { $tool } isn't an end mill: a sign is cut out with one
pipeline-sign-border-width = a sign's borders need their groove width, more than 0, got { $got }
pipeline-sign-raised-border = a raised sign needs a border: the background is cleared inside the innermost one
pipeline-sign-relief = the background's depth must be more than 0, got { $got }
pipeline-sign-edge = the edge chamfer's width must be more than 0, got { $got }
pipeline-sign-board = the board's thickness must be more than 0 and its margin 0 or more
pipeline-sign-groove-wide = a groove { $width } wide is wider than V-bit { $tool } can cut
pipeline-sign-edge-wide = a chamfer { $width } wide is more than V-bit { $tool } can cut: at most { $widest }
pipeline-setup-inlay-plug = Inlay plug board
pipeline-inlay-vbit = an inlay is V-carved: tool { $tool } must be a V-bit with an angle
# A selection of outlines with their holes gets two profiles: the holes cut inside, then
# the outlines outside. $name is the numbered name above.
pipeline-name-holes-of = { $name } (holes)
pipeline-name-outline-of = { $name } (outline)
# The two profiles name their shapes rather than following a layer or a whole drawing.
pipeline-new-by-shapes = { $holes } and { $outline } select their shapes one by one: shapes added to the drawing later aren't cut by them
# A style names a library tool the library no longer has (an import from another computer).
pipeline-style-tool-missing = style "{ $style }" cuts with "{ $tool }", which isn't in your library: choose another tool for the style
pipeline-style-tool-unknown = the style names tool { $tool }, which is neither in your library nor among its own tools

## 3D models (docs/specs/stl-relief.md)
pipeline-no-model = no model { $id } in the project
pipeline-model-unreadable = the model can't be read
# $error is the base64 decoder's own words.
pipeline-model-unreadable-data = model { $id }'s file can't be read from the project: { $error }
pipeline-model-no-width = model { $id } has no width with this axis up: choose another up axis
pipeline-model-nothing-kept = nothing of model { $id } is left above its cut level: keep more of it
pipeline-model-no-outline = the model's outline can't be drawn
# $units is mm or inch: the unit the file was read in. $x, $y, $z are its size.
pipeline-model-read-binary = Model { $id }: { $count } triangles (binary STL), { $x } × { $y } × { $z } read in { $units }
pipeline-model-read-picture = Model { $id }: a picture of { $width } × { $height } pixels, read as a depth map (white high)
pipeline-model-read-inflated = Model { $id }: a picture of { $width } × { $height } pixels, its shapes inflated
pipeline-model-not-picture = the depth-map settings are for a picture, and this file is an STL
pipeline-model-read-text = Model { $id }: { $count } triangles (text STL), { $x } × { $y } × { $z } read in { $units }
pipeline-model-dropped = { $count } triangles without an area were left out
pipeline-model-open = the surface has { $count } open edges: the tool falls through any gap to the relief's floor
# $bytes is the file's size.
pipeline-model-large = the model is { $bytes } bytes, and is kept in the project: the project gets as large
# $x, $y are its width and height on the board, $z the relief's depth.
pipeline-model-placed = Model { $id } on the board: { $x } × { $y }, { $z } deep; its outline { $outlines ->
    [one] is one shape
   *[other] is { $outlines } shapes
}

# Relief… (docs/specs/relief-wizard.md §6)
pipeline-relief-ball = tool { $tool } isn't a ball nose or an end mill with a corner radius: a relief is finished with one
pipeline-relief-needs-end-mill = a background or cut-out needs an end mill: give one, or a roughing end mill
pipeline-relief-end-mill = tool { $tool } isn't an end mill: the background or cut-out is cut with one
pipeline-relief-margin = the background's margin must be more than 0 and its corners' radius not below 0, got { $margin }
pipeline-relief-sink = the relief's start depth below the board's surface must be 0 or more, got { $got }
pipeline-relief-nothing = nothing to make the relief of
# Layer rules (docs/specs/fewer-clicks.md §4).
pipeline-rule-added = style "{ $style }" on layer { $layer }: { $operations }
pipeline-rule-skipped = layer { $layer } skipped for style "{ $style }": an operation already cuts it
pipeline-rule-failed = style "{ $style }" not used on layer { $layer }: { $reason }
pipeline-rule-unmatched = no layer rule matches layers { $layers }
pipeline-rule-none = no style has a layer rule: give a style a layer pattern first
pipeline-pieces-zero-off = piece { $piece }: the work zero lies off its board, so its zero is the board's bottom-left corner
pipeline-pieces-empty = piece { $piece } has nothing to cut
pipeline-pieces-no-such = there is no piece { $piece }
pipeline-pieces-split = { $label } is split at a seam of piece { $piece }: the cutter plunges into the cut there
pipeline-pieces-board-larger = piece { $piece } needs a board of { $x } × { $y }, larger than the { $board_x } × { $board_y } boards
pipeline-pieces-none = the setup is not cut in pieces

# Nesting (docs/specs/nesting.md)
pipeline-nest-pieces = A setup cut in pieces can't be nested: its pieces don't take instances
pipeline-nest-two-sided = A two-sided setup can't be nested yet: the back's parts are placed by the front's and would be left behind
pipeline-nest-no-parts = The setup has no part that is on to nest
pipeline-nest-needs-board = The board follows the drawing; nesting needs a board of a fixed size: give its size (--board 1220x610)
pipeline-nest-no-room = No room is left on the board to nest on: a margin of { $margin } leaves nothing
pipeline-nest-count = { $part } is cut at least once: switch the part off instead
pipeline-nest-not-verified = The nest didn't pass the checks, a fault in nesting, and nothing was changed: { $reason }
pipeline-nest-surface-travel = The board surface reaches { $reach } along { $axis }, past the machine's travel of { $travel }: make the board smaller, or switch the surface off
pipeline-nest-board-fails = The board doesn't pass the checks before any part is placed, so nothing was nested: { $reason }
pipeline-nest-done = { $placed } of { $count } placed, in { $width } × { $height } of the board's { $board_width } × { $board_height } ({ $share } %)
pipeline-nest-no-better = No better nest found; the board is as it was.
pipeline-nest-unplaced = { $part }, instance { $instance } is larger than an empty board: switched off
pipeline-nest-all-summary = Every setup nested again: { $placed } placed, boards used: { $boards }
pipeline-nest-all-unchanged = Every setup nested again: no better nest found; the boards are as they were.
pipeline-nest-all-board = { $board }: { $count } placed
pipeline-nest-all-board-made = { $board }, a new board: { $count } placed
pipeline-nest-all-empty = { $board } is empty now: nothing on it is cut
pipeline-nest-all-none = no setup can be nested: each is a back, has a back, is cut in pieces or follows the drawing
pipeline-nest-overflow = { $count } more on { $board }
pipeline-nest-overflow-made = { $count } more on { $board }, a new board like the first
pipeline-nest-board-fixed = The board followed the drawing; it is now { $width } × { $height }, its corner at the drawing's origin
pipeline-nest-travel = The board is { $board } along { $axis }, the machine travels { $travel }: only that much of it is used

# A part's stock picks its board (docs/specs/parts-and-setups.md §4).
pipeline-stock-thickness = { $thickness }
pipeline-stock-material = { $material }
pipeline-stock-both = { $thickness } { $material }
pipeline-stock-any = any stock
pipeline-part-stock-moved = { $part } is cut from { $stock }: { $board }
pipeline-part-stock-made = Made { $board } ({ $stock }) for { $part }
pipeline-part-stock-nowhere = Part { $id } has no setup of its stock to go to: it asks for none, or is already on one
pipeline-part-wrong-stock = { $part } is to be cut from { $wants }, but this board is { $board }
pipeline-mirror-line = the mirror line needs two different points
pipeline-mirror-joined = { $count ->
    [one] 1 half was
   *[other] { $count } halves were
} joined with its mirror image into a closed shape
pipeline-layer-empty = a layer needs a name
pipeline-points-already = S{ $id } already has points to edit: select it and drag them, or use its form

# Splines' end directions (docs/specs/spline-polyline-join-tangents.md §4)
pipeline-along-not-open-spline = S{ $id } isn't an open spline: only an open spline has ends to give a direction
pipeline-along-nothing = Nothing ends at S{ $id }'s { $end ->
    [start] first
   *[end] last
} point to follow: a line, arc, polyline or spline has to end exactly there
pipeline-along-several = { $count } shapes end at S{ $id }'s { $end ->
    [start] first
   *[end] last
} point: which one to follow would be a guess; type the angle instead
