# Messages of the planner (crates/chipload-toolpath): rules a project must meet before it
# can be cut. Most are shown after the operation's label, as "Operation 3 (Outline): …";
# see job-operation-problem. Words in the texts that name fields or values of the project
# file (safe_z, z_zero, max_feed, entry: ramp, center_cutting, …) are written in the file
# that way and are never translated. A length or feed argument brings its own unit
# ("12.5 mm", "1200 mm/min").

## The project as a whole

toolpath-no-operations = Job has no operations
toolpath-all-disabled = Every operation is disabled: nothing to cut
# $tool is a tool's number.
toolpath-tool-undefined = Tool { $tool } is not defined in the job
# Under the tool's spindle speed field.
toolpath-no-rpm-short = no spindle speed
toolpath-no-rpm = Tool { $tool } has no spindle speed (rpm)
# Under the machine's safe height; $top is the height of the stock's top.
toolpath-safe-z-short = must be above the stock top (Z { $top })
# $zero is "top" or "bottom", as written in the project file.
toolpath-safe-z = safe_z { $safe } must be above the stock top (Z { $top }); z_zero is '{ $zero }'

## Depths and sizes

# $below is how far below the stock's bottom it goes, $allowed the setting "max depth
# below stock".
toolpath-too-deep = end depth { $end } is { $below } below the stock ({ $thickness } thick), more than the allowed { $allowed } (max depth below stock)
toolpath-clearance-radius = clearance { $clearance } must be less than the tool radius { $radius }
toolpath-finish-radius = finishing stock { $stock } must be less than the tool radius { $radius }
toolpath-tab-height = tab height { $height } must be less than the cut depth { $cut } (end depth minus start depth)
# $field is "feed" or "plunge_feed", as written in the project file.
toolpath-max-feed = { $field } { $feed } exceeds machine max_feed { $max }
toolpath-helix-for-path = helix entry is for pockets; a follow path can ramp in (entry: ramp)
toolpath-helix-for-chamfer = helix entry is for pockets; a chamfer can plunge or ramp in (entry: ramp)
toolpath-helix-radius = helix radius { $radius } must be less than the tool radius { $tool_radius }, or it leaves a core standing in the middle
# $most is a number of tool diameters, $longest that as a length.
toolpath-lead-radius = lead radius { $radius } is more than { $most } × the tool diameter ({ $longest })

## Tools

# $tool is a tool's number, $type a kind of tool (job-tool-type).
toolpath-surface-endmill = tool { $tool } is a { $type }; a surface needs an endmill
toolpath-vcarve-vbit = V-carving needs a V-bit, tool { $tool } is a { $type }
toolpath-chamfer-vbit = a chamfer needs a V-bit, tool { $tool } is a { $type }
toolpath-vbit-no-angle = tool { $tool } is a V-bit with no angle; set its angle
toolpath-pocket-endmill = pockets need an endmill, tool { $tool } is a { $type }
toolpath-path-drill = tool { $tool } is a drill, which can't follow a path; use an endmill or a V-bit
toolpath-holes-vbit = tool { $tool } is a V-bit, which can't cut holes; use a drill or an endmill
# $method is the holes' method as written in the project file, "drill" or "bore"; $type
# a kind of tool with its article (job-tool-type-article).
toolpath-holes-method = the method is { $method ->
    [drill] drill, which needs a drill
   *[bore] bore, which needs an endmill
}; tool { $tool } is { $type }
# Angles in degrees.
toolpath-flank-not-centre-cutting = tool { $tool } is not centre-cutting and the tabs' flanks ({ $flank }°) are steeper than the ramp angle ({ $ramp }°); going down a flank is a ramp, so make them no steeper than { $ramp }°
toolpath-plunge-not-centre-cutting = tool { $tool } is not centre-cutting and this operation plunges straight down; ramp in instead (entry: ramp) or use a centre-cutting tool
toolpath-ramp-too-short = tool { $tool } isn't centre-cutting, so it ramps only along a path at least its diameter ({ $diameter }) long; this one is { $length }: use a centre-cutting tool

## Rest machining

# $tool is the number of the larger tool the pocket rests after.
toolpath-rest-no-tool = rest after tool { $tool }, which the project doesn't have
toolpath-rest-not-endmill = rest after tool { $tool }, a { $type }; a pocket's tool is an endmill
# Two tool diameters.
toolpath-rest-not-larger = rest after tool { $tool } ({ $large }) needs a tool larger than this pocket's ({ $small })
toolpath-rest-dogbones = dogbones and rest machining can't be combined yet; dogbone the large tool's pocket
toolpath-rest-passes-dogbones = dogbones and rest passes can't be combined yet; dogbone corners need no rest
toolpath-rest-pass-no-tool = tool { $tool } is not defined in the job
toolpath-rest-pass-endmill = tool { $tool } is a { $type }; a rest pass cuts with an endmill
toolpath-rest-pass-larger = tool { $tool } ({ $diameter }) must be smaller than tool { $before } ({ $before_diameter }) before it
toolpath-rest-pass-no-rpm = tool { $tool } has no spindle speed (rpm)
toolpath-floor-pass-endmill = tool { $tool } is a { $type }; a floor pass cuts with an end mill
toolpath-floor-no-fit = contours { $contours }: the { $diameter } end mill doesn't fit in the floor; the V-bit cleans it along the centre line

## Planning notes: warnings that don't stop the G-code

# A note about an operation after its label ("Operation 3 (Outline): …"); $note is one
# of the notes below.
toolpath-labelled = { $label }: { $note }
# A note about one contour of an operation: "Operation 3 (Outline), contour #4: …".
toolpath-labelled-contour = { $label }, contour #{ $contour }: { $note }
# Lists built one item at a time: "1, 2, 3" and "1, 2 and 3". $list is the items so far.
toolpath-comma = { $list }, { $item }
toolpath-and = { $list } and { $last }
# An operation's number in a list of operations.
toolpath-number = { $number }
# An operation's number and its kind in a list: "3 (pocket)".
toolpath-operation-kind = { $number } ({ $kind ->
    [profile] profile
    [pocket] pocket
    [vcarve] V-carve
    [path] follow path
    [chamfer] chamfer
    [flute] flute
    [pattern] pattern
    [prism] prism
    [moulding] moulding
    [holes] holes
    [relief] relief
   *[surface] surface
})
# $layers is the contour's layer names, $from and $to its two ends ("(10.000, 5.000) mm").
toolpath-skipped-open = skipped open contour #{ $contour } on { $layers } { $from } to { $to }
toolpath-into-spoilboard = cuts { $below } below the stock (into the spoilboard)
# A cut with Through ticked: deeper than the stock on purpose, said as a plain note.
toolpath-through-spoilboard = cuts through, { $below } into the spoilboard
toolpath-through-corner = goes only { $below } below the board, less than the tool's corner radius ({ $radius }): the round corner leaves a fillet along the bottom edge that can hold the part; go at least { $radius } below
toolpath-corner-ridges = the stepover is wider than the tool's flat bottom ({ $flat }): ridges up to { $ridge } high stay on the floor
# $operations lists operation numbers with their kind: "1 (pocket), 3 (profile) and 4 (holes)".
toolpath-plunge-unknown = Tool { $tool } isn't marked center_cutting and { $count ->
    [one] operation { $operations } plunges
   *[other] operations { $operations } plunge
} straight down: make sure it is a centre-cutting tool, or ramp in (entry: ramp)
# $operations is a list of operation numbers ("1, 2 and 4"); $label the surface's label.
toolpath-surface-after = { $label } faces the stock after { $count ->
    [one] operation { $operations } has
   *[other] operations { $operations } have
} cut it: surfacing usually comes first
toolpath-surface-twice = { $label } faces the whole board again after operation { $other }: one board surface per setup is usually enough
# $tool is the number of the larger tool the pocket rests after.
toolpath-rest-no-earlier = rests after tool { $tool }, but no earlier pocket cuts these shapes with it as deep; the rest of the pocket will be left uncut
toolpath-rest-pass-plunge = plunges straight down with tool { $tool }, which isn't marked centre-cutting; use a helix or a ramp if it isn't
# $groups is how many separate runs of operations use the tool; $operations their numbers
# ("1, 2, 5").
toolpath-tool-returns = Tool { $tool } is used in { $groups } groups (operations { $operations }); moving them next to each other saves a tool change
toolpath-vbit-angle-unknown = Tool { $tool } is a V-bit with no angle: how wide it cuts isn't known, so a profile offsets it by its full radius and the simulation takes it as 90°; set its angle
toolpath-vbit-no-tip = tool { $tool } has no tip diameter set; V-carving takes it as pointed
# Angles in degrees.
toolpath-flank-unknown-centre-cutting = the tabs' flanks ({ $flank }°) are steeper than the ramp angle ({ $ramp }°); tool { $tool } isn't marked center_cutting, make sure it is a centre-cutting tool

## Planning notes: profiles

# $loops is how many separate loops the contour is cut as.
toolpath-narrow-loops = tool does not fit through a narrow part; cut as { $loops } separate loops and material remains in between
# $point is a start point the user set ("(10.000, 5.000) mm").
toolpath-start-far-contour = start point { $point } is { $distance } from contour #{ $contour }; the nearest point is used
toolpath-start-twice-contour = start point { $point } is on contour #{ $contour } too, which already has one; it is ignored
toolpath-tabs-inside = tabs on an inside profile will hold the cut-out slug
# $contours is a list of contour numbers ("#3, #4").
toolpath-tabs-on-curves = some tabs on contours { $contours } sit on a corner or curve (no straight stretch nearby)
# $pairs lists the tabs that meet, by number ("1 and 2, 3 and 4"); $flank is in degrees.
toolpath-tabs-joined = tabs { $pairs } meet below their top (flanks at { $flank }°): they hold as one longer tab
toolpath-finish-lap-cuts = the finishing lap cuts up to { $most } in corners or narrow parts (finishing stock { $stock })
# A pocket's finishing pass (docs/specs/pocket-finish.md §5); $at is a point.
toolpath-pocket-finish-narrow = the pocket is too narrow near { $at } to rough with { $wall } left on the walls: lower the wall allowance, or use a smaller tool
toolpath-pocket-finish-roughing = roughing with { $wall } left on the walls
# $style is the operation's corner style.
toolpath-corner-unreached = corner at { $point }: the tool can't reach into it; { $style ->
    [dogbone] no dogbone
   *[tbone] no T-bone
}

## Planning notes: pockets
## $contours is a list of contour numbers ("#3, #4"): the pocket's boundary and its islands.

toolpath-corners-not-rounded = contours { $contours }: ring corners not rounded; rounding would leave material
toolpath-pocket-narrow = contours { $contours }: the tool does not fit through a narrow part; cleared as { $areas } areas and material remains in between
# $width is a number without its unit; $height brings the unit; $near is a point.
toolpath-uncut = contours { $contours }: uncut material in { $count ->
    [one] { $count } place
   *[other] { $count } places
}, largest about { $width } x { $height } near { $near }; reduce the stepover to clear it
toolpath-lead-reduced = contours { $contours }: lead radius reduced to { $used } (no room for { $radius })
toolpath-no-lead = contours { $contours }: no room for a lead (not even { $least }); the wall is cut without one
toolpath-helix-reduced = contours { $contours }: helix radius reduced to { $used } (no room for { $radius })
toolpath-no-helix-room = contours { $contours }: no room for a helix (not even { $least }); ramping in instead
toolpath-no-helix-narrow = contours { $contours }: no room for a helix (the pocket is too narrow); ramping in instead
toolpath-no-helix-way = contours { $contours }: no room for a helix (its way to the first path passes a wall or island); ramping in instead
toolpath-start-far-wall = contours { $contours }: start point { $point } is { $distance } from the wall; the nearest point is used
toolpath-start-twice-wall = contours { $contours }: start point { $point } is on a wall that already has one; it is ignored
toolpath-rest-nothing-left = the larger tool reaches the whole pocket; nothing is left to rest machine
# $width is a number without its unit; $height brings the unit.
toolpath-rest-too-small = rest machining: material in { $count ->
    [one] { $count } place
   *[other] { $count } places
} is too small for this tool too (largest about { $width } × { $height })

## Planning notes: V-carving, follow paths and holes

# $across is the V-bit's diameter, $cap the deepest it carves, $wide the widest stroke it
# carves at that depth, $need the depth the widest stroke needs.
toolpath-vcarve-floor-left-bit = contours { $contours }: wider than the V-bit ({ $across } across) reaches at most { $cap } deep ({ $wide } at the surface): it cuts the walls, and the floor between them is left at the surface. Add a floor pass with an end mill to clear it
toolpath-vcarve-floor-left = contours { $contours }: wider than a carve at most { $cap } deep reaches ({ $wide } at the surface): the V-bit cuts the walls, and the floor between them is left at the surface. Add a floor pass with an end mill to clear it
toolpath-vcarve-floor-cleared = contours { $contours }: with the { $diameter } end mill, { $cleared } % of the floor is cleared; one of at most { $largest } would clear all of it
toolpath-vcarve-floor-cleared-none = contours { $contours }: with the { $diameter } end mill, { $cleared } % of the floor is cleared; parts of it are too narrow for any end mill
toolpath-vcarve-floor-rings = contours { $contours }: the V-bit clears the floor the end mill leaves in rings { $step } apart, { $length } of cutting
# $narrow is a length of centre line, $tip the V-bit's tip diameter.
toolpath-vcarve-narrow = contours { $contours }: { $narrow } of centre line is narrower than the tip ({ $tip }) and isn't carved
toolpath-plug-too-deep = an inlay plug at most { $deepest } deep fits V-bit { $tool }, got { $got }
toolpath-plug-copies = an inlay plug carves the whole board, so its part can't have instances
toolpath-plug-floor-wide = the floor pass's end mill (tool { $tool }) is wider than V-bit { $bit }: round the plug board's edges it would cut off the board. Use a smaller end mill
toolpath-plug-no-floor = inlay plug without a floor pass: the board between the walls is left standing and the plug won't go in. Add a floor pass
toolpath-plug-no-pocket = inlay plug: no pocket for it in another setup (a V-carve of the same shapes with a { $angle }° bit)
toolpath-plug-wont-seat = inlay plug: its pocket is { $pocket } deep, not more than the plug's face ({ $face }): the plug would hit the pocket's floor before its walls meet
toolpath-plug-pocket-kinks = inlay plug: its pocket ignores kinks below { $degrees }°, so the two don't meet in those corners
toolpath-plug-not-mirrored = inlay plug: its part isn't mirrored, so the plug would go in the wrong way round. Mirror the part left to right
toolpath-plug-gap = inlay plug: a glue gap of { $gap } is small (less than { $least }): the plug's back may meet the base before its walls do
toolpath-plug-thin-back = inlay plug: only { $back } of board is left under the channel (less than { $least })
toolpath-plug-flat-tip = inlay plug: the V-bit's tip is { $tip } wide, so plug and pocket don't quite meet within { $short } of a right-angled corner; glue and pressing take that up
toolpath-inlay-pocket-no-floor = inlay pocket: without a floor pass, the floor of its wide strokes is left at the surface and the plug can't go in. Add a floor pass
toolpath-inlay-pocket-floor = inlay pocket: its floor pass leaves part of the floor standing, up to { $top } below the surface, above the plug's face ({ $face }): the plug may rest on it before its walls meet. Use a smaller end mill for the floor pass
toolpath-plug-floor-left = inlay plug: its floor pass leaves part of the channel standing, up to { $top } below the surface, above its outline level ({ $outline }): turned over, it would stand into the base. Use a smaller end mill for the floor pass
toolpath-path-too-short = contour #{ $contour } is too short to follow ({ $length }); skipped
toolpath-groove-no-angle = tool { $tool } is a V-bit without an angle: the groove's width is unknown
toolpath-groove-width = the V-groove is { $width } wide at the top
toolpath-flute-width = the flute is { $width } wide at the top
toolpath-flute-closed = closed contour #{ $contour } skipped: a flute runs along open shapes (a follow path cuts a closed groove)
toolpath-flute-ramps-shortened = contour #{ $contour } is { $length } long, shorter than its two ramps: both shortened in proportion
toolpath-pattern-overlap = the spacing ({ $spacing }) is narrower than a groove ({ $width }): the grooves overlap
toolpath-pattern-too-narrow = contour #{ $contour } is too narrow for the pattern: nothing cut there
toolpath-pattern-too-many = more than { $most } grooves: make the spacing wider
toolpath-pattern-width = each groove is { $width } wide at the top
toolpath-prism-flat-top = contour #{ $contour } is wider than the V-bit can ridge: its edges go down to { $deepest } and its middle stays flat
toolpath-prism-close = contour #{ $contour }'s trench reaches contour #{ $other }: its edge goes { $deeper } deeper there; set a max depth, or space the shapes further apart
toolpath-prism-vbit = a prism needs a V-bit, tool { $tool } is a { $type }
toolpath-prism-deepest = the deepest edge is { $depth }
toolpath-prism-below-stock = the deepest edge is { $depth }, below the stock ({ $thickness }): set a max depth, or use a wider-angled V-bit
toolpath-vcarve-below-stock = the carve goes { $depth } deep, below the stock ({ $thickness }) by more than the allowed { $allowed } (max depth below stock): set a smaller end depth
toolpath-vcarve-passes-over = the carve goes { $depth } deep at most, so its { $count } passes share that depth
toolpath-moulding-no-width = the profile has no width across the path
toolpath-moulding-too-wide = the profile is { $width } wide: at most { $most }
toolpath-moulding-profile-shape = shape S{ $shape } can’t be a profile: it is missing or closed (draw an open shape for the section)
toolpath-moulding-stepover = the stepover ({ $stepover }) is wider than the tool ({ $diameter })
toolpath-moulding-bridge = the tool can’t reach all of the profile (a curve tighter than the tool): it stays up to { $gap } above it there
toolpath-moulding-offset = offsetting the moulding’s path
toolpath-moulding-offset-near = an offset of the moulding’s path came too near the path at ({ $x }, { $y })
toolpath-moulding-tool = a moulding needs a ball nose or an endmill, tool { $tool } is a { $type }
toolpath-moulding-below-stock = the profile goes { $depth } deep, below the stock ({ $thickness })
toolpath-moulding-deepest = the profile is { $depth } deep, in { $passes } passes
toolpath-path-past-cone = a V-bit cuts no deeper than its cone, { $deepest } here, or its shank would rub; this path goes { $depth } deep: make it shallower, or use an end mill
toolpath-chamfer-past-cone = tool { $tool } makes a chamfer at most { $widest } wide, or its shank would rub; this one is { $width }: make it narrower, or use a wider V-bit
toolpath-holes-not-circles = skipped { $count ->
    [one] { $count } shape that isn't a circle
   *[other] { $count } shapes that aren't circles
}
# $diameter is the holes' diameter, $tool the tool's, $within how far they may differ.
toolpath-holes-not-drill-size = { $count ->
    [one] hole { $diameter }
   *[other] { $count } holes of { $diameter }
}: not the { $tool } drill's size (within { $within }); not drilled
toolpath-holes-too-small-to-bore = { $count ->
    [one] hole { $diameter }
   *[other] { $count } holes of { $diameter }
}: too small for the { $tool } tool to bore (it bores { $smallest } and more); not cut
toolpath-holes-core = { $count ->
    [one] { $count } hole leaves
   *[other] { $count } holes leave
} a loose core (hole more than twice the tool); hold it down or use a pocket

## Errors: why no toolpath could be made

toolpath-error-cancelled = Generation cancelled
# An error after where it happened: $context is an operation's label, or one of the
# context texts below.
toolpath-error-context = { $context }: { $error }
toolpath-error-label-contour = { $label }, contour #{ $contour }
# $part is a part's name, $copy the instance's number.
toolpath-error-part-copy = part { $part }, instance { $copy }
toolpath-error-copy = instance { $copy }
# $at is an operation's number in the cut list ("3", "3.1" for a rest pass).
toolpath-error-no-operation = No operation { $at } in the job

## Errors: selecting shapes

# $shapes are shape numbers ("S4, S7").
toolpath-error-shape-missing = shape { $shapes } is not part of any contour (deleted, or a duplicate or zero-length segment the import removed)
toolpath-error-construction = { $shapes } is construction geometry: it is never cut. Make it an ordinary shape, or choose other shapes
# $layers are layer names, separated by commas.
toolpath-error-partly-selected = contour #{ $contour } is only partly selected (layers { $layers }); fix the drawing or the selector
# $reason is why the drawing's contour can't be machined, as the DXF import found it (in English).
toolpath-error-contour-invalid = contour #{ $contour } is invalid: { $reason }
# $selector is what the operation selects, built from the toolpath-error-selector texts.
toolpath-error-selects-nothing = selector { $selector } matches nothing
# $contours are contour numbers ("#3, #4").
toolpath-error-selects-open = selector { $selector } matches only open contours ({ $contours }); this operation needs closed ones; a Follow path cuts open shapes, single-line text too
toolpath-error-selector-layer = layer '{ $layer }'
toolpath-error-selector-shapes = shapes { $shapes }
toolpath-error-selector-and = { $first } and { $second }
# $id is the number of a DXF, a picture or a text in the project.
toolpath-error-selector-dxf = DXF { $id }
toolpath-error-selector-image = image { $id }
toolpath-error-selector-text = text { $id }
toolpath-error-selector-model = model { $id }
# $shapes are the shapes left out ("S3, S5").
toolpath-error-selector-but = { $source } but { $shapes }
toolpath-error-selector-of = { $what } of { $source }
# $a and $b are contour numbers.
toolpath-error-same-shape = contours #{ $a } and #{ $b } are the same shape; select only one of them

## Errors: operations and tools

toolpath-error-pass-depths = depths must satisfy 0 <= start ({ $start }) < end ({ $end }) and step_down ({ $step_down }) must be positive
# $tool is a tool's number.
toolpath-error-rest-tool = rest after tool { $tool }, which the project doesn't have
# $diameter is the hole's, $tool the tool's diameter.
toolpath-error-blind-bore = hole { $diameter } is blind and more than twice the { $tool } tool; use a pocket
# $tool is the tool's number, $type its kind as written in the project file (endmill, drill, vbit).
toolpath-error-no-hole-fits = no selected circle can be cut with tool { $tool } ({ $diameter } { $type })
toolpath-error-no-hole-drill-size = no selected circle can be cut with tool { $tool } ({ $diameter } { $type }): a drill cuts circles of its own size (within { $within }), and { $count ->
    [one] the circle is { $least }
   *[other] the circles are { $least } to { $most }
}
toolpath-error-no-hole-to-bore = no selected circle can be cut with tool { $tool } ({ $diameter } { $type }): it bores holes of { $smallest } and more, and { $count ->
    [one] the circle is { $least }
   *[other] the circles are { $least } to { $most }
}
toolpath-holes-deep-no-pecks = drilled { $depth } deep in one go, more than 3 × the drill: the chips can pack and the drill bind; drill in pecks (one diameter, { $peck }, is a common start)
toolpath-error-no-depth = no depth to cut to
toolpath-error-no-angle = tool { $tool } has no angle
# $got is an angle in degrees, without its unit.
toolpath-error-vbit-angle = the V-bit angle must be more than 0 and less than 180 degrees, got { $got }
# $got is a length, without its unit.
toolpath-error-stepover = stepover must be positive, got { $got }

## Errors: profiles, ramps and tabs

toolpath-error-ring-no-length = a profile ring has no length
toolpath-error-lap-no-course = a wall lap has no course
# $angle is in degrees, without its unit; $length is how far the ring goes around.
toolpath-error-ring-ramp = The ring is too short to ramp down { $drop } at { $angle }° ({ $length } around); use a steeper ramp angle or a straight plunge with a centre-cutting tool
# $reach is how much of the path the ramp may use.
toolpath-error-ramp-reach = The path is too short to ramp down { $drop } at { $angle }° (only { $reach } to ramp along); use a steeper ramp angle or a straight plunge with a centre-cutting tool
toolpath-error-path-ramp = The path is too short to ramp down { $drop } at { $angle }° ({ $length } long); use a steeper ramp angle or a straight plunge with a centre-cutting tool
# $angle is in degrees, without its unit.
toolpath-error-helix-turns = a helix of radius { $radius } at { $angle }° would need { $turns } turns to go down { $drop }; use a larger radius or a steeper angle
# $offset is how far inside the line the tool's centre would run.
toolpath-error-tool-does-not-fit = Tool does not fit inside the contour (its centre would run { $offset } inside the line)
toolpath-error-offset-verification = Offset failed verification (path not at tool radius from the contour); the contour may be degenerate
# $farthest is how far the finishing lap runs from the roughing path.
toolpath-error-roughing-reach = the roughing can't reach part of the wall (the finishing lap runs { $farthest } from the roughing path, a tool radius or more): use less finishing stock or a smaller tool
# $fits is how many tabs would fit.
toolpath-error-tabs-fit = { $count } tabs of { $width } don't fit on a { $length } path ({ $fits ->
    [0] not even one fits
   *[other] at most { $fits } fit
})
toolpath-tab-on-start = the tab at { $at } covers the ring's start or comes within half a tool diameter of it, where every pass goes down; move the tab or the ring's start
toolpath-tabs-too-close = the tabs at { $at } and { $other } are too close: they need their width plus two tool diameters between their centres
toolpath-tab-no-ring = { $label }: the tab placed at { $at } is on none of its contours any more (did the drawing change?); move or remove it
# $from is a distance along the ring without its unit, $to one with it.
toolpath-error-tab-carry = could not carry a tab ({ $from } to { $to } along the ring) onto the roughing ring
# $what is one of the three texts after it.
toolpath-error-tab-verification = Tab toolpath failed verification: { $what }
# $z is a height, $at a distance along the ring.
toolpath-error-tab-below = Z{ $z } at { $at } along the ring is below the tab
toolpath-error-tab-back = the tool goes back along the ring at { $at }
toolpath-error-tab-end-below = Z{ $z } at the tab end { $end } along the ring is below the tab top Z{ $top }
# $label is the operation's label; $at the corner's point.
toolpath-error-corner-leg = { $label }: the leg at corner { $at } did not go into the ring as out and back
toolpath-corner-cuts = { $label }: the { $style ->
    [dogbone] dogbone
   *[tbone] T-bone
} at corner { $at } cuts into contour #{ $contour } as well: check the part there, or choose another bone for this corner
toolpath-corner-cuts-own = { $label }: the { $style ->
    [dogbone] dogbone
   *[tbone] T-bone
} at corner { $at } cuts into another wall of its own contour #{ $contour } as well: check the part there, or choose another bone for this corner (a T-bone along the other wall, or round)
toolpath-corner-choice-unmatched = { $label }: the corner chosen at { $at } is no corner of its shapes any more (did the drawing change?); remove the choice or choose again
# $x and $y are a point's coordinates, without their unit.
toolpath-error-arc-off-circle = arc output: ({ $x }, { $y }) is not on the circle it was tagged with

## Errors: pockets

# $contours are contour numbers ("#3, #4"): the pocket's boundary and its islands.
toolpath-error-islands-enclose = contours { $contours }: overlapping islands enclose an area between them, which pockets don't support yet
toolpath-error-pocket-no-fit = contours { $contours }: tool (diameter { $diameter }) does not fit in the pocket
toolpath-error-pocket-no-fit-clearance = contours { $contours }: tool (diameter { $diameter }, clearance { $clearance }) does not fit in the pocket
toolpath-error-not-nested = contours { $contours }: pocket offsets are not nested
toolpath-error-too-many-rings = contours { $contours }: more than { $most } pocket rings
toolpath-error-pocket-verification = contours { $contours }: pocket toolpath failed verification (too close to a wall or island); the drawing may be degenerate
toolpath-error-nothing-to-clear = Nothing to clear: the selected islands cover the selected boundaries (contours { $contours })
toolpath-error-island-outside = pocket offset produced an island outside every area
toolpath-error-shrink-hole = pocket offset made a hole while shrinking a single loop
toolpath-error-open-loop = pocket offset returned an open loop where a closed one was expected
toolpath-error-rest-outside = the rest machining area lies outside the pocket
toolpath-error-left-hole-outside = material left: a hole outside every piece
toolpath-error-left-holes-enclose = material left: holes enclose an area
toolpath-error-left-wrong-area = material left: a boolean gave the wrong area
toolpath-error-left-invalid = material left: invalid geometry from the offset library

## Errors: V-carving, centre lines and letters

# What a centre line is for, inside the texts below.
toolpath-error-medial-name = { $name ->
    [vcarve] V-carve
   *[centre-line] centre line
}
# $name is toolpath-error-medial-name; $error the Voronoi library's own words.
toolpath-error-medial-failed = contours { $contours }: the { $name } centre line could not be built ({ $error }); does the outline touch or cross itself?
toolpath-error-medial-cell = { $name } centre line: a cell without its chord
# $reach is how far from the origin the centre line works.
toolpath-error-medial-far = a { $name } outline at { $at } is too far from the drawing origin (the centre line works within ±{ $reach })
toolpath-error-medial-step = The { $name } centre line
toolpath-error-vcarve-verification = contours { $contours }: V-carve verification failed: the cut would cross the outline near { $at }
toolpath-error-join-gave = joining two overlapping outlines gave { $outlines } outlines
toolpath-error-join-changed = joining overlapping outlines changed what is filled near { $at }
toolpath-error-joined-cross = joined outlines cross each other
toolpath-error-outline-unreadable = an outline the geometry library can't read

## Errors: instances and parts

# $width is the cut's width; $got the pitch, without its unit.
# $copy and $other_copy are instances' numbers; the X and Y numbers are without their unit.
# $part and $other_part are parts' names; $x0 and $y0 are without their unit.
toolpath-error-parts-overlap = Part "{ $part }" instance { $copy } overlaps part "{ $other_part }" instance { $other_copy } (X{ $x0 } to { $x1 }, Y{ $y0 } to { $y1 }): move them apart

## Errors: inside the geometry library

# $what is toolpath-error-step or toolpath-error-medial-step.
toolpath-error-library-failed = { $what } failed inside the geometry library
toolpath-error-step = { $step ->
    [pocket-offset] Pocket offset
    [joining-letters] Joining letters
    [checking-joined-letters] Checking joined letters
    [material-left-union] Material left union
    [material-left-offset] Material left offset
    [material-left-boolean] Material left boolean
    [comparing-shapes] Comparing shapes
    [merging-islands] Merging islands
    [subtracting-an-island] Subtracting an island
    [piece-outline] A piece's outline
    [piece-reach] A piece's reach
   *[offset] Offset
}

## Reliefs (docs/specs/stl-relief.md)
# $error is the base64 decoder's words.
toolpath-model-unreadable = model { $id } can't be read from the project: { $error }
toolpath-relief-drill = tool { $tool } is a drill: a relief needs a ball nose, an endmill or a V-bit
toolpath-relief-shape = tool { $tool }'s shape isn't known: a V-bit needs its angle, a tapered ball nose its angle and ball
toolpath-relief-no-area = a relief needs closed shapes for its area: its model's outline, or others
# $depth is how far the path cut into the model, at ($x, $y).
toolpath-relief-gouge = the relief's path would cut { $depth } into the model at ({ $x }, { $y }); nothing is made
toolpath-relief-past-board = its rim's ramp reaches { $by } past the board's edge, where it is cut off; a larger board or a narrower rim or steeper ramp keeps it whole
toolpath-relief-rim-narrow = its rim's flat of { $width } is narrower than the roughing tool { $tool } needs ({ $need }, its diameter and the allowance on both sides): round the model it stops short of the floor and the finish takes what it leaves; a flat of { $need } lets it reach
toolpath-relief-ramp-gouge = the relief's path would cut { $depth } into its rim's ramp at ({ $x }, { $y }); nothing is made
toolpath-relief-roughing-tool = tool { $tool } can't rough a relief: it takes an end mill or a plain ball nose
toolpath-relief-roughing-room = the roughing tool { $tool } has no room in the relief's area, kept within the finish's reach
toolpath-relief-deep = cuts { $depth } deep with tool { $tool } alone; a roughing pass (op add-roughing) takes most of it first
toolpath-pieces-joint-too-small = joints of { $size } are too small for the cut-out tool: its tightest curve needs a radius of { $radius } (tool radius plus clearance); make the joints at least { $least }, or cut out with a smaller tool
toolpath-pieces-no-cut-out = a setup in pieces needs an outside profile that cuts its outline out: the pieces are that outline cut at the seams
toolpath-pieces-board-too-small = even { $max } × { $max } pieces don't fit boards of { $x } × { $y }: give larger boards or a grid
toolpath-pieces-no-seam = seam { $seam } along { $axis } is shifted, but there are only { $seams } seams that way
toolpath-pieces-seams-close = two seams, or a seam and the outline's edge, come closer than { $least } (three joint sizes): shift the seams apart or use fewer pieces
toolpath-error-instances-overlap = { $part }: instances { $other } and { $instance } cut into each other; move them apart
