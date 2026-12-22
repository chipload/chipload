# The property forms: an operation, the job settings, tools, DXFs, pictures, texts, parts (crates/chipload-gui/src/app/forms/).

# Depths, shared by the operations. "Through": a button that sets the end depth through the stock.
forms-start-depth = Start depth
forms-start-depth-hover = Where the cut starts, down from the stock top
forms-end-depth = End depth
forms-end-depth-hover = Where the cut ends, down from the stock top
forms-groove-width = Groove width
forms-groove-width-hover = With a V-bit: how wide the groove is at the surface. Changing it sets the end depth.
forms-through = Through
forms-through-hover = Cut through the stock: the end depth is its thickness plus the depth below it, and follows the thickness when it changes
forms-through-below = Below stock
forms-through-below-hover = How far below the stock bottom the cut goes, into the spoilboard. The setup's Stock sets the most allowed ({ $depth })
forms-oversize = Oversize
forms-oversize-disabled = A profile on the line has no side to cut more on
forms-step-down = Step down
# Indented under "Passes": the depth of each pass.

# Cutting direction (milling).
forms-direction = Direction
forms-climb = climb
forms-conventional = conventional

# Tabs' sloped sides.
forms-flank-angle = flank angle
forms-flank-angle-hover = How steeply the tab's sides slope down from its flat top. 90° is a straight tab: the tool goes straight up and down. Below that the tool follows the slope, so it never plunges after a tab. Going down a flank is a ramp: with a tool that isn't centre-cutting, no steeper than the ramp angle.
forms-flank-straight = straight
forms-flank-feet = feet { $length } each side

# How the tool goes down into the material.
forms-entry = Entry
forms-entry-hover = How the tool goes down into the material. A ramp goes down along the path (a profile spirals down round its ring, a follow path goes down as it goes back and forth, a pocket ramps out and back), a helix (pockets) round a small circle, so the tool needn't be centre-cutting; both use the cutting feed.
forms-entry-plunge = straight plunge
forms-entry-ramp = ramp
forms-entry-helix = helix
forms-entry-ramp-summary = ramp { $angle }
forms-entry-helix-summary = helix r { $radius }, { $angle }
forms-entry-with-lead = { $entry }, lead { $radius }
forms-helix-radius = helix radius
forms-helix-radius-hover = Of the circle the tool centre follows: less than the tool radius, so no core is left standing
forms-ramp-angle-sub = ramp angle
forms-ramp-angle = Ramp angle
forms-ramp-angle-hover = The tool spirals down along the contour, never steeper than this and never more than one step down per lap: no plunge into the part. Each pass goes down at this angle, then runs level; a steeper angle makes the ramp shorter.

# The operation kinds, in the form's title.
forms-kind-profile = Profile
forms-kind-pocket = Pocket
forms-kind-vcarve = V-carve
forms-kind-path = Follow path
forms-kind-chamfer = Chamfer
forms-kind-holes = Holes
forms-kind-surface = Surface
forms-kind-relief = Relief
forms-operation-number = Operation { $number }

forms-name = Name
forms-geometry = Geometry
forms-whole-stock = The whole stock
forms-whole-stock-hover = A surface faces the whole stock, once, whatever the instances
forms-use-selection = Use selection
forms-use-selection-count = Use selection ({ $count })
forms-use-selection-hover = Replace with the contours selected on the canvas.
forms-use-selection-disabled = Select contours on the canvas first

# A profile's side of the line.
forms-side = Side
forms-side-inside = inside
forms-side-outside = outside
forms-side-on = on
forms-side-choose = — choose —

# Section titles and their folded summaries. "Cut": how the operation cuts (noun).
forms-section-cut = Cut
forms-profile-cut-summary = { $start }–{ $end } { $unit }, steps of { $step } { $unit }, { $direction }, spiral ramp { $ramp }°
forms-pocket-cut-summary = { $start }–{ $end } { $unit }, steps of { $step } { $unit }, { $direction }
forms-path-cut-summary = { $start }–{ $end } { $unit }, steps of { $step } { $unit }, on the line
forms-chamfer-side-hover = Where the waste is: outside the shape (a part's outline) or inside it (a hole's or a pocket's rim)
forms-chamfer-cut-summary = { $width } wide, { $depth } deep, { $direction }
forms-chamfer-width = Width
forms-chamfer-width-hover = The chamfer's width at the surface, from the line into the part. The V-bit's flank runs on the line and its tip stays in the waste
forms-chamfer-depth = Depth
forms-chamfer-depth-value = { $depth } with the { $angle }° bit
forms-chamfer-needs-vbit = needs a V-bit with an angle
forms-chamfer-start-hover = Where the edge is, down from the stock top: 0 for the top, more for the edge of a step cut earlier
forms-chamfer-passes = In passes
forms-chamfer-passes-hover = Off: the whole chamfer in one pass. On: equal passes no deeper than this
forms-surface-cut-summary = { $start }–{ $end } { $unit }, steps of { $step } { $unit }, stepover { $stepover } × D
forms-relief-cut-summary = { $start }–{ $end } { $unit }, lines at { $angle }°, stepover { $stepover } × D
forms-relief-angle = Lines at
forms-relief-zigzag = Back and forth
forms-vcarve-cut-one-pass = from { $start }, at most { $end } deep, one pass
forms-vcarve-cut-passes = from { $start }, at most { $end } deep, { $count } passes

# A pocket's clearing, in rings.
forms-section-clearing = Clearing
forms-clearing-summary = rings, stepover { $stepover } × D
forms-clearing-summary-rest = rings, stepover { $stepover } × D, rest after T{ $tool }
forms-stepover = Stepover
forms-stepover-hover = How far each ring moves on, as a fraction of the tool diameter
forms-surface-stepover-hover = How far each pass moves across, as a fraction of the tool diameter
forms-surface-end-depth-hover = How much comes off the top, down from the stock top
forms-surface-margin = Margin
forms-surface-margin-hover = How far the faced area reaches past the selected shapes: the tool's radius reaches their corners
forms-section-entry-lead = Entry and lead
forms-section-entry = Entry

# V-carving.
forms-vcarve-start-depth-hover = The surface carved, down from the stock top (0: the top; more to carve into a pocket floor)
forms-vcarve-end-depth-hover = The deepest the tip goes, from the stock top (end_depth in the file). Wider strokes are carved to it and reported
forms-vcarve-passes-hover = How many passes to the end depth. Each removes as much as the others, so they get shallower on the way down
forms-vcarve-pass-depths = to { $depths }
forms-passes = Passes
forms-passes-hover = How many passes the step down makes to the end depth, all as deep. Changing it sets the step down
forms-depth-passes = Depth passes
forms-depth-passes-hover = How the depth is split into passes: equal load (each pass removes as much as the others, so they get shallower on the way down) or an ordinary step down (equal steps, as in a pocket; each pass removes more than the one before)
forms-depth-passes-equal-load = Equal load
forms-vcarve-step-down-hover = The deepest each pass goes. The passes are equal, the last at the end depth
forms-ignore-kinks = Ignore kinks
forms-ignore-kinks-hover = Corners where the outline bends less than this get no branch of the centre line, so the bit doesn't rise into every kink of a curve. At 20° a kink keeps at most a few hundredths of a millimetre; 0° carves every corner
forms-section-plug = Plug
forms-plug-summary = outline { $start } down, glue gap { $gap }
forms-plug-start = Plug start depth
forms-plug-start-hover = How deep the plug's outline lies in its board: its face lies this deep in the pocket. More than the start depth, less than the end depth
forms-plug-gap = Glue gap
forms-plug-gap-hover = How much deeper than its outline the board is carved: the end depth less the plug start depth. The plug's back stands this far above the base

# The operation's tool. "T3" is tool number 3.
forms-tool = Tool
forms-tool-not-in-project = T{ $tool } (not in the project)
forms-from-library = From your library:
forms-use-cutting-values = Use the tool's cutting values
forms-use-cutting-values-hover = From the library: feed { $feed } / plunge { $plunge } { $feed_unit }, step down { $step_down }, stepover { $stepover }

forms-section-feeds = Feeds
forms-feed = Feed
forms-chip-load = Chip load
forms-chip-load-no-flutes = flutes not set
forms-chip-load-no-rpm = spindle speed not set
forms-chip-load-missing-hover = Set them under the tool's properties: Tools in the Browser, then the tool.
forms-flutes = Flutes
forms-flutes-hover = The tool's cutting edges, for the chip load. Unticked: not known.
forms-plunge-feed = Plunge feed

# Rest machining: clear only what a larger tool left.
forms-rest-after = Rest after
forms-rest-after-hover = Clear only what a larger tool leaves in these shapes: the corners it leaves round and the slots it doesn't fit in. Cut the pocket with that tool first
forms-rest-none = none
forms-rest-endmill = { $diameter } endmill

# Square inside corners.
forms-corners = Corners
forms-corners-hover = Inside corners a round tool leaves round: a dogbone goes into the corner along its middle, a T-bone along the longer wall (the notch is in the shorter one), so a square part fits all the way in
forms-corners-round = round
forms-corners-dogbones = dogbones
forms-corners-tbones = T-bones
forms-corners-disabled = A profile cut on the line has no inside corners
forms-corners-up-to = up to
forms-corners-up-to-hover = Only corners this sharp or sharper (90° corners drawn slightly off still count)
forms-corners-chosen = { $count ->
    [one] { $count } corner chosen on its own
   *[other] { $count } corners chosen one by one
}
forms-corners-chosen-hover = Corners clicked on the canvas and given their own choice, whatever the row above says
forms-corners-reset = Reset
forms-corners-reset-hover = Every corner gets what the row above says again

# Holes: drilled, or bored with an endmill round a helix.
forms-holes-drilled-pecks = drilled, pecks { $peck }
forms-holes-drilled-once = drilled in one go
forms-holes-bore = helical bore, { $step } per turn, { $direction }
forms-holes-cut-summary = { $start }–{ $end } { $unit }, { $method }
forms-holes-drill-end-depth-hover = Where the drill's point ends, down from the stock top: the full diameter stops about 0.3 × the drill's diameter higher
forms-pecks = Pecks
forms-pecks-hover = Drill this deep at a time, rising out of the hole in between to clear the chips
forms-in-pecks = in pecks
forms-peck = peck
forms-step-per-turn = Step per turn
forms-step-per-turn-hover = The most the helix goes down in one turn
forms-bore-ramp-angle-hover = The helix is never steeper than this
forms-drill-feeds-summary = { $feed } { $unit } down
forms-drill-feed = Drill feed

# How a profile holds its part.
forms-holding-none = none
forms-holding-tabs = tabs
forms-holding-skin = onion skin
forms-holding-skin-tabs = onion skin and tabs
forms-holding-summary-tabs = { $holding }: { $count } × { $width } { $unit }, { $height } { $unit } high
forms-holding-summary-skin = { $summary }, skin { $thickness }
forms-section-holding = Holding
forms-hold-the-part = Hold the part
forms-hold-the-part-hover =
    How a part cut out stays in place.
    Tabs: bridges left at the bottom of the cut; the part stays attached until you cut it free.
    Onion skin: a thin skin left all round during the roughing, then a last lap after every ring of the operation cuts through it. The part is free during that lap: add tabs if the parts must not move then.
forms-tab-count = tab count
# Where a profile's tabs go (docs/specs/tabs-along-grain.md): X and Y name the edges.
forms-tab-placement = placement
forms-tab-placement-hover = Where each contour gets its tabs, unless you placed them by hand
forms-tab-around = around
forms-tab-around-hover = Evenly round the contour, slid off corners
forms-tab-along-x = along X
forms-tab-along-x-hover = On the contour's bottom and top edges, which run in X, half on each. With the grain along them the tabs cut loose easily; across them they hold stronger
forms-tab-along-y = along Y
forms-tab-along-y-hover = On the contour's left and right edges, which run in Y, half on each. With the grain along them the tabs cut loose easily; across them they hold stronger
forms-tab-width = width
forms-tab-height = height
forms-tabs-placed = { $count ->
    [one] { $count } tab placed by hand
   *[other] { $count } tabs placed by hand
}
forms-tabs-placed-hover = Tabs dragged, added or removed on the canvas; contours without any get the count above, spaced evenly
forms-tabs-reset = Reset
forms-tabs-reset-hover = Every contour's tabs placed again, as Placement says
forms-skin-thickness = skin thickness
forms-skin-thickness-hover = Left above the end depth until the last lap: at most one step down, and thinner than the tabs

# A profile's finishing pass.
forms-finish-none = none
forms-finish-summary = { $stock } left, then one lap
forms-finishing-pass = Finishing pass
forms-finishing-pass-hover = Rough with this much left on the wall, then cut it away in one light lap at full depth: a cleaner wall without step marks. The lap goes down in the roughing's slot, never on the finished wall.
forms-finishing-lap = finishing lap
forms-finishing-disabled = A profile cut on the line has no wall to finish
# The material left on the wall for the finishing lap.
forms-finish-stock = stock
# A pocket's finishing pass (docs/specs/pocket-finish.md §6).
forms-pocket-finish-summary = walls { $wall }, floor { $floor }
forms-pocket-finish-hover = Rough with a little left on the walls and the floor, then take it off: one level pass over the floor and one lap of each wall at full depth. Cleaner walls without step marks, and a true size for a fit.
forms-pocket-finish-tick = rough, then finish
forms-pocket-finish-rest = A rest pocket is already a light clean-up
forms-pocket-finish-wall = Wall allowance
forms-pocket-finish-wall-hover = Left on every wall, islands too, for the lap at full depth
forms-pocket-finish-floor = Floor allowance
forms-pocket-finish-floor-hover = Left above the end depth, for one level pass over the floor; at most the step down. A pocket cut through has no floor: 0

# A pocket's lead-in and lead-out.
forms-lead = Lead
forms-lead-hover = Arc onto the wall from the cleared pocket and off it again, so the tool never stops against the wall. A lead without room shrinks, or is left out (the report says so).
forms-lead-in-out = lead-in and lead-out
forms-lead-radius = radius

# The G-code's X0 Y0.
forms-work-zero = Work zero X Y
forms-work-zero-hover = The point that becomes X0 Y0 in the G-code. The geometry doesn't move.
forms-zero-drawing-origin = drawing origin
forms-zero-stock-centre = stock centre
forms-zero-stock-bottom-left = stock bottom left
forms-zero-stock-bottom-right = stock bottom right
forms-zero-stock-top-left = stock top left
forms-zero-stock-top-right = stock top right
forms-zero-point = point
forms-zero-on-stock = On the stock
forms-zero-on-stock-hover = Click a corner or the centre: the zero stays there when the stock changes size
forms-zero-drawing-origin-button = Drawing origin
forms-zero-drawing-origin-hover = X0 Y0 where the drawing has its own 0,0
forms-zero-at = Position
forms-zero-at-hover = Where the zero is, in drawing coordinates. Typing a value makes it a point of its own.
forms-zero-note = The G-code's X0 Y0 Z0. Moving it moves no cut, only the numbers in the program. In the view, select it and drag it: it snaps to the stock's corners and centre and to the drawing origin.

# An imported DXF.
forms-file = File
forms-units = Units
forms-dxf-inch = inch (converted to mm)
forms-shapes = Shapes
forms-section-placement = Position, rotation and scale
forms-update-dxf = Update from a DXF or SVG…
forms-update-dxf-hover = A new version of the drawing: operations keep their layers
# A button (verb).
forms-remove = Remove
forms-remove-dxf-hover = Remove this drawing file and its shapes

# A picture traced into shapes.
forms-picture = Picture
forms-picture-pixels = { $width } × { $height } pixels
forms-traced-as = Traced as
forms-traced-outlines = outlines
forms-traced-centre-lines = centre lines
forms-traced-none = none, a background to draw over
forms-position = Position
forms-picture-reset-position = The box's corner at X0 Y0
forms-rotation = Rotation
forms-instance-number = Instance { $number }
forms-instance-cut-hover = An instance that isn't cut stays in the project, drawn dashed.
forms-instance-cut-check = this instance
forms-instance-mirror-hover = Mirrored about the middle of the part's box, before it is turned. Climb stays climb.
forms-instance-angle-hover = Turned about the middle of the part's box, degrees counter-clockwise. In the view its round handle turns it; quarter turns snap within 3°, Alt turns freely.
forms-instance-move-x = moved X
forms-instance-move-y = moved Y
forms-instance-move-hover = How far it lies from the part as drawn, after its mirror and turn. Drag its ghost in the view to move it.
forms-instance-note = Linked to its part: the part's shapes and operations are cut here too.
forms-picture-rotation-hover = Degrees counter-clockwise, any angle, about the picture's centre. The picture is traced as it is, then its shapes are turned.
forms-turn-ccw-hover = 90° counter-clockwise
forms-turn-cw-hover = 90° clockwise
forms-picture-reset-rotation = As the picture is (0°)
forms-width = Width
forms-picture-width-hover = The picture's width before it is turned; the height follows
forms-picture-height = height { $height }
forms-layer = Layer
forms-picture-layer-hover = The layer its shapes are on, for operations that select it
forms-trace-settings = Trace settings…
forms-trace-settings-hover = Threshold, smoothing, outlines or centre lines, with a preview
forms-remove-picture-hover = Remove the picture and its shapes

# A text written in a built-in font.
forms-text = Text
forms-text-hover = What it says; Enter starts a new line
forms-font = Font
forms-text-font-missing = Font "{ $font }" is not on this computer. The text keeps its letters and cuts as they are; to change its words or size, choose another font. Moving and turning it still work.
forms-fonts-looking = Looking for fonts…
forms-font-recent = Recently used
forms-font-builtin = Built in
forms-font-computer = On this computer
forms-font-computer-none = No other fonts found. Install one, or put it in the fonts folder of your settings folder.
forms-font-search = Search
forms-font-hover = A built-in font: plain, script or display (User guide: Text)
forms-height = Height
forms-text-height-hover = The height of a capital letter
forms-anchor = Anchor
forms-anchor-hover = What Position is: the lower-left corner of the text's box, or its centre. A centred text stays centred when its words, font or size change
forms-anchor-corner = lower-left corner
forms-anchor-centre = centre
forms-text-reset-position = At X0 Y0
forms-text-arc = On an arc
forms-text-arc-hover = Write the text along a circle round its position, as on a round plaque
forms-text-arc-radius = Radius
forms-text-arc-radius-hover = The radius of the circle through the letters' middles (half a capital height above the base); a top and a bottom text with the same radius share one ring
forms-text-arc-side = Side
forms-text-arc-side-hover = Top: the letters stand on the outside and read clockwise. Bottom: upright at the bottom, read counter-clockwise
forms-text-arc-top = Top
forms-text-arc-bottom = Bottom
forms-text-arc-angle = Angle
forms-text-arc-angle-hover = How far the text is turned round its circle from straight up (top) or straight down (bottom), counter-clockwise; it sits there by its middle, start or end as aligned
forms-text-arc-angle-reset = Back to straight up or down
forms-text-arc-centre-hover = The centre of the text's circle on the stock, in { $unit }
forms-text-line = Line
forms-text-line-hover = What the text is written along: a straight line, a circle round its position, or a drawn shape
forms-text-straight = Straight
forms-text-along = Along a shape
forms-text-along-hover = Write the text along a drawn shape (an ellipse, a spline, a polyline…); its letters follow when the shape changes
forms-text-along-none = Draw a shape to write along first
forms-text-along-shape = Shape
forms-text-along-shape-hover = The drawn shape the letters' middles follow; tick Construction on it to keep it from being cut
forms-text-along-reversed = Reversed
forms-text-along-reversed-hover = Read against the shape's own direction. The letters stand upright on the reader's left either way: on a drawn ellipse or circle, reversed is along its top
forms-text-along-offset = Offset
forms-text-along-offset-hover = How far the line runs to the letters' left of the shape (outside, along the top of an oval); negative: to their right
forms-text-along-position-hover = The text sits at the point of the shape nearest this, in { $unit }: by its middle, start or end as aligned
forms-text-rotation-hover = Degrees counter-clockwise, any angle, about the text's centre
forms-text-reset-rotation = Level (0°)
forms-align = Align
forms-align-hover = How the lines line up against each other
forms-align-left = left
forms-align-centre = centre
forms-align-right = right
forms-letter-spacing = Letter spacing
forms-letter-spacing-hover = Extra space between letters; 0: the font's own
forms-line-spacing = Line spacing
forms-line-spacing-hover = From one line's base to the next, in capital heights
# After the number: "1.2 × height".
forms-line-spacing-suffix = × height
forms-text-layer-hover = The layer its letters are on, for operations that select it
forms-size = Size
forms-remove-text-hover = Remove the text and its letters

# The job settings. "Stock": the material the parts are cut from.
forms-job-settings = Machine
forms-section-stock = Stock
forms-stock-size = Size
forms-thickness = Thickness
forms-material = Material
forms-material-hover = Your own feeds per tool, from Library > Materials. Choosing one gives every operation, and those you add later, this material and its values. The stock stays as it is
forms-material-none = None
forms-material-not-in-library = { $name } (not in your library)
forms-material-from = From { $name }
forms-material-from-hover = The feeds, step down and stepover are the material's values for this tool
forms-material-changed = Changed from { $name }
forms-material-use = Use { $name }'s
forms-material-use-hover = Cut with the material's values for this tool
forms-material-save = Save to { $name }
forms-material-save-hover = Keep these feeds, step down and stepover as the material's values for this tool, for the next jobs
forms-material-not-in = { $name } has no values for this tool
forms-material-no-values = { $name } (no values for this tool)
forms-op-material-hover = Your own feeds per tool, from Library > Materials: the operation takes this material's values for its tool, and follows them when you change the tool
forms-max-overcut = Max depth below stock
forms-max-overcut-hover = How far a cut may go below the stock (into the spoilboard). Cuts within it are warned about; deeper ones are refused.
forms-stock-position = Stock position
forms-stock-corner-at-origin = corner at drawing origin
forms-stock-corner-at-origin-hover = The board's lower-left corner at the drawing's 0,0: the coordinates you draw with are the board's, all positive
forms-stock-centred-on-origin = centred on drawing origin
forms-stock-centred-on-drawing = centred on the drawing
forms-stock-margin = margin
forms-stock-fits-hover = The drawing's outline plus the margin on each side, centred on the drawing; it follows the drawing
forms-stock-fit = Outline + margin
forms-stock-fit-hover = Centre the stock on the drawing's outline and size it to the outline plus a margin, following it
forms-stock-fixed-size = Fixed size
forms-stock-fixed-size-hover = A size you type, for a board you want to use: centred on the drawing's outline, or its corner at the drawing's origin (below)
forms-drawing-size-note = Drawing { $size }
forms-zero-summary = X0 Y0 { $xy } · Z0 { $z }
forms-material-each-op = Each operation can choose its own, under its tool.
forms-drawing-size-hover = The size of the drawing's outline (what is cut; construction geometry left out). The cut's outline, with the tool, is in the report after Generate
forms-z-zero = Z zero
forms-z-zero-top = stock top
forms-z-zero-bottom = stock bottom
forms-machine-summary = { $post }, safe Z { $safe_z }, { $spindle }
forms-section-machine = Machine
forms-from-profile = From the profile
forms-edit-here = Edit here
forms-edit-here-hover = Change the machine's values for this project only; it stays linked, and shows what differs
forms-safe-z-job = Safe Z (this job)
forms-safe-z-hover = The height for rapid moves sideways, above the stock and its clamps

# The project's tools.
forms-tools = Tools
forms-add-from-library = Add from library…
forms-new-tool = New tool
forms-tool-not-used = not used
# $operations: a list of operation numbers, "1, 3".
forms-tool-used-by = operations { $operations }
forms-tool-not-used-long = Not used by an operation
forms-tool-cuts = Cuts operations { $operations }
forms-tool-number = Number
forms-tool-number-hover = The tool's number: its T in the G-code. The operations that use it follow.
forms-tool-number-taken = T{ $number } is another tool's
forms-remove-tool = Remove tool
forms-remove-tool-disabled = Used by operations { $operations }; give them another tool first
# An icon button that puts a value back.
forms-reset = Reset

# A DXF's position, rotation and scale.
forms-dxf-reset-position = Back to where the file has it (turn and scale stay)
forms-bottom-left = Bottom left
forms-bottom-left-hover = The drawing's corner { $margin } in from the stock's lower-left corner
# A button: centre the drawing on the stock.
forms-centre = Centre
forms-centre-hover = The drawing's centre on the stock's centre
forms-dxf-rotation-hover = Degrees counter-clockwise from the file as drawn, any angle, about the drawing's centre
forms-dxf-reset-rotation = Back to the file's own angle (0°)
forms-scale = Scale
forms-scale-hover = From the file as drawn, about the drawing's centre. Tool sizes, depths and tabs don't scale.
forms-dxf-reset-scale = Back to the file's own size (× 1)

# A part: a group of operations cut one after the other.
forms-part-number = Part { $number }
# Label of the on/off checkbox (verb): whether the part is cut.
forms-part-cut = Cut
forms-part-cut-hover = Off: the part and its operations stay in the project, not cut
forms-part-cut-check = this part and its operations
forms-part-mirror = Mirror
forms-instance-setup = Setup
forms-part-boards = Where it is cut
forms-part-boards-none = Not placed
forms-part-boards-count = { $count } setups
forms-part-stock = Stock
forms-part-stock-hover = What the part is cut from. Nothing moves: on a board of another stock, the part gets a note and a button that moves it
forms-part-stock-any = Any board
forms-part-stock-any-material = Any
forms-part-stock-thickness-hover = Ticked: the part is cut from a board this thick
forms-part-stock-elsewhere = This part's board isn't of its stock
forms-part-stock-move-to = Move to { $setup } ({ $stock })
forms-part-stock-move-new = Move to a new { $stock } setup
forms-part-stock-move-hover = Every instance of the part moves; its cuts through the stock follow that board
forms-part-mirror-hover = Cut the part mirrored about the centre line of its shapes; the drawing stays as drawn. Inside stays inside, climb stays climb
forms-part-mirror-none = Not mirrored
forms-active = Active
forms-active-hover = New operations go into the active part. Right-click a part to activate it
forms-active-yes = yes: new operations go here
forms-activate = Activate
forms-operations = Operations
forms-operations-none = none yet
forms-copies-one = one
forms-copies = Instances
forms-parts-note = Parts are cut one after the other, each with its instances.
forms-setup = Setup
forms-setup-cut = Cut it
forms-setup-cut-hover = Off: kept, but none of its parts is cut
forms-setup-cut-check = this setup and its parts
forms-setup-parts = Parts
forms-setup-board = Board
forms-setup-board-hover = The back of another setup is the same board turned over: it shares that setup's stock and work zero, and its cuts are mirrored
forms-setup-board-own = Its own board
forms-setup-board-back = Back of { $setup }
forms-setup-turn = Turn over
forms-setup-turn-hover = How the board is turned over: about its vertical centre line (left to right) or its horizontal one (top to bottom)
forms-setup-turn-left-right = Left to right
forms-setup-turn-top-bottom = Top to bottom
forms-setup-register = Put back by
forms-setup-register-hover = Dowel pins through holes on the turn axis put the board back exactly; a fence corner needs the board's size to be exact
forms-setup-register-pins = Dowel pins
forms-setup-register-corner = A fence corner
forms-setup-dowels = Dowel holes
forms-setup-dowels-there = Operation { $number }
forms-setup-add-dowels = Add dowel holes
forms-setup-add-dowels-hover = Two holes on the turn axis, in the margin, cut first with { $front }: through the board and 8 mm into the spoilboard, for 8 mm pins
forms-setup-back-side = Back side
forms-setup-back-side-hover = The setup that is this board turned over, for cuts on the other face
forms-setup-back-none = None
forms-setup-add-back = Add the back side
forms-setup-add-back-hover = A new setup that is this board turned over, with a part of its own. Draw the back as seen from the front, through the board: its cuts are mirrored
forms-setup-dowels-open-hover = Open the operation that cuts the dowel holes
forms-setup-remove-dowels-hover = Remove the dowel holes: their operation and their two circles
forms-setup-place-dowels = Place again
forms-setup-place-dowels-hover = Move the dowel holes to where they go now, clear of both sides' cuts as they are now; a work zero at the first pin moves with it. Only before the front is cut: then its holes are drilled
forms-setup-dowels-none = None yet
forms-setup-dowels-none-hover = The back is put back by dowel pins, and { $front } has no holes for them yet
forms-shared-with-front = { $back } is { $front }'s board turned over: it shares that setup's stock and work zero. Change them there.
forms-open-front = Open { $front }
forms-thinner-after-surfacing = Its board is { $thickness } thick after { $front }'s surfacing.
forms-setup-make-active = Make it the active setup, to change its board and zero
forms-remove-setup = Remove setup
forms-copies-hover = The part placed again: each instance cuts the same shapes and operations, moved, turned or mirrored. Add one from the part's right-click menu, or make a grid below. Click an instance on the canvas to move or turn it.
forms-instances-none = Remove all
forms-instances-grid = Make the grid
forms-grid-columns = columns
forms-grid-rows = rows
# Instance to instance distance, in X and in Y.
forms-pitch-x = pitch X
forms-pitch-y = pitch Y
forms-gap = gap
forms-gap-hover = Makes the grid with the pitch that leaves this much between the cuts of neighbours.
forms-order = order

# The machine. "Post": the post-processor that writes the G-code.
forms-post = Post
forms-post-yours = { $name } (yours)
forms-post-folder-hover = Your own post-processors go in { $folder }
forms-post-builtin-hover = The built-in post-processors
forms-gcode-units = G-code units
forms-gcode-units-hover = The units the G-code is written in: mm (G21) or inches (G20), as your controller is set. Everything else in the project stays in mm
forms-gcode-mm = mm (G21)
forms-gcode-inch = inch (G20)
forms-spindle = Spindle
forms-spindle-cw = cw (M3)
forms-spindle-ccw = ccw (M4)
forms-max-feed = Max feed
forms-tool-changes = Tool changes
forms-tool-changes-hover = With several tools: one G-code file per tool (change the tool and set Z zero between files), or one file with M6 tool changes that your sender handles (GRBL itself refuses M6)
forms-tool-change-files = one file per tool
forms-tool-change-program = one file with M6 (your sender handles the change)
forms-travel = Travel X Y Z
forms-max-feed-not-set = not set
forms-path-blend = Path blending
forms-path-blend-hover = How far LinuxCNC may round corners to keep moving (G64 P): 0 stops at every corner; the most is 0.05 mm. Without a tick the post's value.
forms-path-blend-default = { $value } (post default)
forms-travel-not-checked = not checked
forms-revert-hover = "{ $name }" has { $value }: click to take it
forms-post-yours-copied = Yours, copied into the project
forms-post-changed = Your post file has changed
forms-post-update = Update
forms-post-update-hover = Copy the post as it is now into the project
forms-post-file-missing = Yours; the project keeps its copy (the file isn't there)

# A tool's values.
forms-tool-type = Type
forms-diameter = Diameter
forms-diameter-hover = The cutting diameter, not the shank's: for a V-bit the widest part of its cutting edge
forms-spindle-speed = Spindle speed
forms-centre-cutting = Centre cutting
forms-yes = yes
forms-no = no
forms-unknown = unknown
forms-angle = Angle
forms-angle-hover = The included angle of the V; V-carving needs it
forms-tip = Tip
forms-tip-hover = The diameter of the flat tip; not set is taken as pointed
forms-pointed = pointed
forms-corner-radius = Corner radius
forms-corner-radius-hover = The radius of its rounded corners, a bull nose: reliefs cut with its true shape, pockets keep a fillet at their walls. Not set: square corners
forms-square = square

# A rest pass of a pocket: a smaller tool clears what the one before left.
forms-rest-pass-of = operation { $number }
forms-rest-pass-of-named = operation { $number } ({ $name })
forms-rest-pass-facts = { $start }–{ $end } { $unit }, clearance { $clearance } { $unit }, { $direction }
forms-rest-pass = Rest pass
forms-rest-of = Rest of
forms-rest-of-hover = It cuts its pocket's shapes and depths, and clears only what the tool before it leaves
# A button: show the pocket.
forms-open = Open
forms-from-pocket = From the pocket
forms-after-tool = After tool
forms-after-tool-hover = It clears what this tool leaves: the pocket's, or the pass before
forms-cut-it = Cut it
forms-cut-it-hover = Off: kept, but not cut
forms-rest-pass-note = Cut after the pockets next to its pocket that use the same tool, all their rest passes together: the small tool comes in once.
forms-remove-rest-pass = Remove rest pass
forms-floor-pass = Floor pass
forms-floor-of = Floor of
forms-floor-of-hover = It cuts its V-carve's shapes to its end depth, kept clear of the sloped walls
forms-from-vcarve = From the V-carve
forms-floor-pass-facts = { $start }–{ $end } { $unit }, { $inset } { $unit } in from the outline
forms-floor-pass-note = Cut before the V-carves next to its V-carve that use the same V-bit, all their floor passes together. Where the end mill can't reach, the V-bit cleans up along the centre line.
forms-remove-floor-pass = Remove floor pass
forms-floor-hint = Leaves part of the floor: one of at most { $largest } would clear all of it.
forms-floor-hint-library = In your library: { $tools }

# Font styles, headings in the font list.
forms-font-plain = Plain
forms-font-script = Script
forms-font-display = Display
forms-font-single-line = Single-line
forms-font-arabic = Arabic
forms-explode-dxf = Explode…
forms-explode-dxf-hover = Turn this DXF's shapes into drawn shapes you can edit; the link to the DXF file goes

## The Statistics section of an operation (docs/specs/operation-statistics.md)
forms-section-statistics = Statistics
forms-statistics-time = Time
# A length ("1.4 m", "850 mm") and the time its moves take ("5 min 5 s").
forms-statistics-length-time = { $length }, { $time }
forms-statistics-cutting = Cutting
forms-statistics-cutting-hover = Feed moves that go sideways: lines, arcs, ramps and helices, measured in 3D
forms-statistics-plunging = Plunging
forms-statistics-plunging-hover = Feed moves straight down or up: plunges and drilling
forms-statistics-rapids = Rapids
forms-statistics-rapids-hover = Rapid moves (G0), up and down included
forms-statistics-lifts = Lifts
forms-statistics-lifts-hover = How many times the tool goes up at rapid: between paths, and at each peck of a peck drill
forms-statistics-copies = For { $copies } instances, the part included.
forms-statistics-generate = Generate (F5) to see the statistics.
forms-statistics-generating = Generating…
forms-statistics-failed = Not generated: see the Report.
forms-statistics-off = Off: not cut.
# Short, beside the folded section's title.
forms-statistics-out-of-date = out of date
forms-statistics-not-generated = not generated
forms-statistics-off-summary = off
forms-statistics-operations-hover = The operations and their rest and floor passes counted here: those that are cut
forms-statistics-empty = No operations.
forms-statistics-empty-summary = no operations
forms-slot-feed = Slot feed
forms-slot-feed-hover = The feed of the full-width rings: the first ring at each depth, and the first of each branch. Empty: the feed
forms-slot-step-down = Slot step down
forms-slot-step-down-hover = The full-width rings go down in steps no deeper than this to each depth, before the other rings cut the whole step down at once
forms-pocket-step-down-hover = The deepest each depth pass goes; the rings at the stepover cut it at once
forms-material-speed-differs = { $name }'s values are for { $rpm } rpm; the tool runs at { $runs }

# Reliefs and their roughing pass (docs/specs/stl-relief.md §9, §14).
forms-relief-depth = Depth
forms-relief-depth-hover = How deep the relief goes: its model's depth. Changing it here changes the model, and every relief of it
forms-relief-stepover-hover = The distance between lines, as a share of the tool's diameter: smaller is smoother and slower
forms-relief-ridge = Ridges
forms-relief-ridge-hover = The height of the ridges the ball nose leaves between its lines on flat ground. Below 0.02 mm wood doesn't show them; a finer stepover then only takes longer
forms-relief-deep = { $depth } deep with this tool alone: add a roughing pass (right-click the relief) so the ball nose doesn't take it all
forms-section-rim = Rim
forms-rim-none = none
forms-rim-summary = { $width } round the { $shape }, { $angle }° ramp
forms-rim-hover = A flat at the relief's floor round it, then a ramp up to the board's surface, so the model doesn't stand in a trench and every line starts at the surface
forms-rim-shape = Round
forms-rim-outline = outline
forms-rim-box = box
forms-rim-width = Flat width
forms-rim-width-hover = How far the flat at the floor reaches from the outline or from the model's box
forms-rim-corner = Corner radius
forms-rim-ramp = Ramp
forms-rim-ramp-hover = The slope from the flat up to the board's surface, from horizontal: at 45° it reaches out as far as the relief is deep; 90° is a straight wall
forms-relief-angle-hover = The lines' direction from X. Lines at an angle to the model's long edges leave fewer marks
forms-relief-zigzag-hover = Back and forth along the lines, or every line the same way, lifting between them
forms-roughing-pass = Roughing pass
forms-roughing-of = Roughing of
forms-roughing-of-hover = The relief this pass roughs before it is finished
forms-from-relief = From the relief
forms-roughing-facts = { $start }–{ $end } { $unit }, lines at { $angle }°
forms-roughing-step-down-hover = The distance between levels: the material is taken down one level at a time
forms-roughing-allowance = Allowance
forms-roughing-allowance-hover = What is left on the model for the finish, all round: on steep sides too
forms-roughing-note = Cut just before the relief. It never cuts wider than the finish reaches, and the program is checked to keep the allowance off the model.
forms-remove-roughing = Remove roughing pass
forms-smoothing-pass = Smoothing pass
forms-smoothing-of = Smoothing of
forms-smoothing-of-hover = The relief this pass smooths after its roughing
forms-smoothing-facts = { $start }–{ $end } { $unit }
forms-smoothing-angle = Lines at
forms-smoothing-angle-hover = The lines' direction from X. Across the roughing's lines, it takes off the steps they leave
forms-smoothing-allowance-hover = What is left on the model for the finish, all round: usually the roughing's
forms-smoothing-note = Cut after the roughing pass and before the relief, following the surface once. The program is checked to keep the allowance off the model.
forms-remove-smoothing = Remove smoothing pass
forms-add-smoothing = Add smoothing pass
forms-add-smoothing-hover = The roughing tool follows the surface once more, its lines across these, and takes off the steps they leave on slopes
forms-rim-hull = Fuller
forms-rim-hull-hover = How far the rim's outline is filled out: 0 % follows the model's outline, notches and all; higher fills narrow notches first, then wider ones; 100 % goes round the model like a rubber band (its convex hull). The ramp keeps its angle.
forms-picture-white-high = White is high
forms-picture-white-high-hover = The picture's white parts are the relief's top and its black the bottom; untick for a depth map the other way round
forms-picture-smoothing = Smoothing
forms-picture-smoothing-hover = A blur over the heights, its radius on the board: takes pixel noise and a photo's grain away; 0 keeps the picture as it is
forms-picture-background = Background
forms-picture-background-hover = The darkest greys up to this share are background, not the model: the outline goes round the rest, and the rim round that. 0 % takes the whole picture
forms-picture-gamma = Gamma
forms-picture-gamma-hover = The heights bent: above 1 the low ground flatter and the tops steeper, below 1 the other way; 1 as the picture is
forms-picture-kind = Kind
forms-picture-kind-hover = Depth map: the picture's brightness is height. Inflated: its black-and-white shapes, each rising from its edge, for logos and lettering
forms-picture-kind-depth = Depth map
forms-picture-kind-inflate = Inflated
forms-picture-threshold = Threshold
forms-picture-threshold-hover = Greys darker than this are black: the shapes. Automatic picks it from the picture
forms-picture-automatic = Automatic
forms-picture-invert = Invert
forms-picture-invert-hover = White is the shape, not black
forms-picture-profile = Profile
forms-picture-profile-hover = How a shape rises from its edge: round, a cushion; straight, a ridge along each stroke, chiselled
forms-picture-profile-round = Round
forms-picture-profile-straight = Straight
forms-picture-reach = Reach
forms-picture-reach-hover = How far in from the edge a shape keeps rising: anything wider levels off at the full depth. Automatic: the widest shape's half-width, so nothing levels off. For lettering, about half a stroke
forms-kind-flute = Flute
forms-flute-cut-summary = { $depth } deep, ramps { $start } / { $end }, { $shape }
forms-flute-start-hover = Where the flute's ends are, down from the stock top: 0 for the top, more for a flute in a pocket's floor
forms-flute-depth = Depth
forms-flute-depth-hover = How deep the flute is through its middle, down from the stock top
forms-flute-width-value = { $width } wide at the top
forms-flute-passes-hover = Off: the whole flute in one pass. On: equal passes no deeper than this, each following the same ramps
forms-flute-ramp-start = Start ramp
forms-flute-ramp-start-hover = How far along the shape from its first end (as drawn) the flute reaches its depth. 0: a square end
forms-flute-ramp-end = End ramp
forms-flute-ramp-end-hover = How far before the shape's last end the flute starts to rise. 0: a square end
forms-flute-ramp = Ramp
forms-flute-ramp-hover = Straight: an even taper. Curved: steepest at the surface, easing into the floor, so no line shows where the ramp ends
forms-ramp-straight = straight
forms-ramp-curved = curved
forms-kind-pattern = Pattern
forms-section-pattern = Pattern
forms-pattern = Pattern
forms-pattern-summary = { $kind }, { $spacing } apart
forms-pattern-lines = lines
forms-pattern-cross = cross-hatch
forms-pattern-rings = rings
forms-pattern-waves = waves
forms-pattern-spacing = Spacing
forms-pattern-spacing-hover = From one groove's centre to the next
forms-pattern-angle = Angle
forms-pattern-angle-hover = The lines’ direction from the X axis, counter-clockwise
forms-pattern-between = Angle between
forms-pattern-between-hover = The angle between the two sets of lines: 90° gives squares, 60° diamonds
forms-pattern-wavelength = Wavelength
forms-pattern-height = Height
forms-pattern-height-hover = The wave's height, from its top to its bottom
forms-pattern-inside = Inside the edge
forms-pattern-inside-hover = On: the grooves stop half a groove's width in from the line, out of the holes. Off: they run up to the line
forms-pattern-cut-summary = { $depth } deep
forms-pattern-width-value = each groove { $width } wide at the top
forms-pattern-ends = Ends
forms-pattern-ends-hover = 0: square ends. More: each groove ramps in and out over this length, ending in a point with a V-bit
forms-kind-prism = Prism
forms-prism-cut-summary = edges at most { $depth } deep, { $direction }
forms-prism-start-hover = Where the surface is, down from the stock top: 0 for the top, more for a prism in a pocket’s floor
forms-prism-max-depth = Max depth
forms-prism-max-depth-hover = Off: the edges go as deep as the shapes and the bit’s cone need, the ridge at the surface. On: no deeper than this, the top flat: bevelled shapes
forms-prism-flat-top = Flat top
forms-prism-deepest-value = edges at most { $depth } deep with the { $angle }° bit
forms-pattern-dashes = dashes
forms-pattern-herringbone = herringbone
forms-pattern-scales = scales
forms-pattern-sunburst = sunburst
forms-pattern-length = Stroke length
forms-pattern-gap = Gap
forms-pattern-radius = Radius
forms-pattern-pitch = Pitch
forms-pattern-pitch-hover = The distance between strokes round each ring
forms-pattern-whole = Whole strokes only
forms-pattern-whole-hover = On: a stroke the shape's edge or a hole would cut is left out, so every stroke keeps both tapered ends. Off: strokes are clipped at the edge
forms-kind-moulding = Moulding
forms-moulding-cove = cove
forms-moulding-roundover = round-over
forms-moulding-ogee = ogee
forms-moulding-bead = bead
forms-moulding-flute = flute
forms-moulding-shape = drawn shape
forms-moulding-left = left of the path
forms-moulding-right = right of the path
forms-moulding-summary = { $profile }, { $side }
forms-section-profile = Profile
forms-moulding-profile = Profile
forms-moulding-width = Width
forms-moulding-shape-id = Shape
forms-moulding-shape-hover = The drawn open shape read as the section: across to the right, up the page; draw it as construction geometry
forms-moulding-side-hover = Where the profile lies: outside or inside a closed path, left or right of an open one as drawn
forms-moulding-square = square
forms-moulding-round = round
forms-moulding-taper = tapered
forms-moulding-ends = Ends
forms-moulding-ends-hover = How the moulding ends on an open path: square to the end, turned round the end point as a stopped bit leaves it, or fading into the board
forms-moulding-taper-length = Taper length
forms-moulding-cut-summary = stepover { $stepover }, { $direction }
forms-moulding-stepover = Stepover
forms-moulding-stepover-hover = The distance between passes across the profile: smaller, smoother
forms-moulding-preview-hover = The profile in section, true to scale: the board with the profile cut into it, the path at the mark
forms-section-pieces = Pieces
forms-pieces-on = Cut in pieces
forms-pieces-on-hover = A shape larger than your boards, cut as a puzzle: seams split it into pieces that each fit a board, joined by knobs or fingers. Each piece is a program of its own.
forms-pieces-off = one board
forms-pieces-board = Boards
forms-pieces-board-hover = The boards you have: each piece, with its joints and the margin, fits on one.
forms-pieces-grid = Grid
forms-pieces-grid-auto = Fewest that fit
forms-pieces-joint = Joint
forms-pieces-knobs = Puzzle knobs
forms-pieces-fingers = Fingers
forms-pieces-size = Joint size
forms-pieces-size-hover = A knob's head across, or a finger's length. Its tightest curve must suit the cut-out tool: for knobs, at most a fifth of the size is the tool's radius plus the clearance.
forms-pieces-spacing = Spacing
forms-pieces-spacing-hover = From knob to knob, or a finger and a gap, along a seam: at least two joint sizes.
forms-pieces-clearance = Clearance
forms-pieces-clearance-hover = The room between two pieces at a seam, for glue. Each piece gives half.
forms-pieces-shift-x = Seam { $seam } along X
forms-pieces-shift-y = Seam { $seam } along Y
forms-pieces-shift-hover = Move the seam from its even place, to keep it out of a letter or a narrow spot.
