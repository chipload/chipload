# The menu bar and its menus (crates/chipload-gui/src/app/menu.rs).

menu-language = Language
menu-language-system = System
menu-language-review = { $language } (review wanted)
# File menu.
menu-new-project = New…
menu-open = Open…
menu-open-recent = Open recent
# Empties the list of recent projects.
menu-clear-list = Clear list
menu-import-dxf = Import DXF, SVG or STL…
menu-import-image = Import image…
menu-import-image-hover = Trace a picture into shapes, for V-carving
menu-open-path = Open path…
menu-import-image-path = Import image from path…
menu-several-dxfs = Several drawing files: update one from the Browser (right-click it)
menu-add-dxf = Add DXF or SVG to project…
menu-add-dxf-hover = A DXF or SVG into this project, beside what is there: placed and updated on its own
menu-add-dxf-path = Add DXF or SVG from path…
menu-save = Save
menu-save-as = Save as…
menu-save-path = Save to path…
menu-export = Export G-code
menu-export-as = Export G-code as…
menu-export-all = Export all setups…
menu-export-all-hover = Every setup's G-code and setup sheet at once, named -S1, -S2 …; nothing is written unless every setup plans
menu-export-path = Export G-code to path…
menu-export-dxf = Export drawing as DXF…
menu-export-dxf-hover = The shapes the canvas shows, on their layers, for a laser cutter, a CAD program or a quote
menu-construction = Construction
menu-construction-hover = Construction geometry: shown dotted and snapped to, but never cut. For guide lines and circles to draw against
menu-toggle-construction = Construction geometry on or off
menu-quit = Quit

# Edit: undo, and the selected drawn shapes.
menu-undo = Undo
menu-redo = Redo
menu-only-drawn = Only drawn shapes; imported ones change only with their file
menu-copy = Copy
menu-paste = Paste
menu-mirror-left-right = Mirror left–right
menu-mirror-up-down = Mirror up–down
menu-mirror-hover = Flip the selected drawn shapes about the middle of their box
menu-delete-shapes = Delete
menu-delete-shapes-hover = Deletes what is selected: drawn shapes, or a text, a picture or a DXF as a whole; a shape picked out of an imported drawing changes only with its file
# A selector: the selection written as JSON, for scripts.
menu-copy-selector = Copy as selector

# Job menu.
menu-cancel-generation = Cancel generation
menu-generate = Generate

# View menu.
menu-fit-view = Fit view
menu-top-view = Top view
menu-measure = Measure
menu-measure-hover = Two clicks give the distance, ΔX, ΔY and the angle
menu-3d-view = 3D view
menu-z-scale = Z scale in 3D
menu-reverse-orbit = Reverse left-right orbit in 3D
menu-reverse-orbit-hover = A left-right drag moves the view round the model, as Chipload did before, instead of turning the model with the mouse
# View > Simulation detail (docs/specs/simulation-detail.md §2): two levels of cell size.
menu-sim-detail = Simulation detail
menu-sim-detail-normal = Normal
menu-sim-detail-fine = Fine
menu-sim-detail-hover = Fine: smaller cells, up to 16 million, so the simulation takes up to about ten times as long. In 3D, zoom in to see the detail.
menu-show-grid = Show grid
menu-snap = Snap to grid and shapes
menu-show-grid-hover = Lines on the snap grid, a stronger one every ten
menu-show-rulers = Show rulers
menu-show-rulers-hover = Rulers along the canvas's top and left edges in top view: drawing coordinates, the cursor marked
menu-show-turn-axis = Show turn axis
menu-show-turn-axis-hover = The line a two-sided board is turned over about, dashed across the board
menu-show-legend = Show legend
menu-fold-panels = Hide the panels
menu-open-panels = Show the panels
menu-panels-hover = The largest canvas: every panel hidden, and back as it was
menu-panels = Panels
menu-reset-layout = Reset layout
menu-reset-layout-hover = The panels back where they start: the Browser on the left, Properties and Shapes on the right, the Report below
menu-auto-update = Update toolpath automatically
menu-auto-update-hover = Generate by itself half a second after each change
menu-show-toolpath = Show toolpath
menu-show-toolpath-hover = Hide the toolpath to see the drawing or the simulated stock
menu-show-drawing = Show drawing
menu-show-drawing-hover = Hide the drawing to see the stock or the toolpath alone
menu-show-images = Show images
menu-show-images-hover = The pictures traced into shapes, faintly over the stock
# The stock: the material being cut, as the simulation shows it.
menu-simulate = Simulate
menu-simulation-hint = Show the stock as the program leaves it: every move cut with the tool's shape (darker is deeper; red is below the stock). Display only.
# The unit's name, as a choice next to "mm".
menu-units-inch = inch
# Draw menu.
menu-draw-circle = Circle
menu-draw-rectangle = Rectangle
menu-draw-ellipse = Ellipse
menu-draw-polyline = Polyline
menu-draw-text = Text
menu-draw-text-hover = Write a text, then click where it starts
menu-draw-frame = Frame…
menu-draw-frame-hover = A frame for a sign: round the selection, or to a size, with border lines
menu-frame-selection = Frame round the selection…
menu-frame-selection-hover = A frame round the selected shapes, drawn only: no operations. WIZARDS > Sign makes a whole sign
menu-wizard-sign = New sign…
menu-wizard-sign-hover = A whole sign in one step: the words, a frame that follows them, and every operation that cuts it
menu-wizard-two-sided = Two-sided…
menu-wizard-two-sided-hover = A back side for the board with its dowel pins in one step, or the back side there is changed
menu-wizard-relief = Relief…

# Help menu.
menu-user-guide = User guide
menu-shortcuts = Keyboard shortcuts
menu-about = About and licences

# The status bar under the canvas. What the toolpath is of, with several parts:
menu-status-part-of = part { $part } of { $count }
menu-status-all-parts = all parts
# $time: how long the program runs, e.g. "12 min 30 s".
menu-status-cycle = cycle { $time }
menu-status-time-hover = Estimated cycle time (the report has the details)
menu-status-active-part = active part: { $name }
menu-status-active-part-hover = New operations go into the active part (Browser, right-click a part)
menu-status-units-hover = Lengths are shown in these (View > Units)
# $step: the grid's step with its unit, e.g. "10 mm".
menu-status-grid = grid { $step }
menu-status-grid-hover = The grid's step: clicks while drawing snap to it (G hides it)
menu-status-post-hover = The post-processor (Machine)
# Pieces in all, from every part that is cut.
menu-status-pieces = { $count ->
    [one] { $count } piece
   *[other] { $count } pieces
}
menu-status-copies = { $count ->
    [one] cut once
   *[other] cut { $count } times
}
# The cursor in program coordinates (from the work zero), after the drawing's X and Y.
menu-status-work = (work X { $x }  Y { $y })
# $target: what the cursor snapped to, e.g. "end of #4".
menu-snapped-to = — snapped to { $target }
menu-generating = Generating…
# $snapped: empty, or "— snapped to …" with a space before it.
menu-dragging = Dragging to ({ $x }, { $y }){ $snapped } (Alt: no snapping; Shift: 15° steps; on a segment Ctrl inserts a point, Shift bends it)
menu-dragging-instance = Moving the instance (Shift: 15° steps; Esc puts it back)
# The status bar's hint: items parted by " · "; what is in [brackets] is shown as a
# key cap (keys or a mouse action), so keep the brackets round the keys.
menu-status-hint = [Space+drag] moves the view · [click] selects a drawing, picture, text or group whole · [double-click] one contour · [Ctrl+click] adds or leaves out · [Esc] clears
menu-status-simulate-hint = Simulate: [drag] to pan (3D: orbit) · click an operation's number to open it · [F6] back to Edit
menu-join-ends = Join ends…
menu-join-ends-hover = Join open drawn polylines and splines whose ends almost meet into one: the selected ones, or all when none is selected
menu-join-ends-disabled-hover = There are no drawn shapes. A DXF's shapes can be joined once it is exploded (right-click it in the Browser).
menu-draw-arc = Arc
menu-draw-slot = Slot
menu-draw-polygon = Polygon
menu-polygon-sides = Sides
menu-polygon-star = Star
menu-polygon-star-hover = Draw a star: an inner corner between each two points; Sides is then the number of points
menu-polygon-inner = Inner
menu-polygon-inner-hover = The inner corners' distance from the centre, as a share of the radius: 0.382 the classic five-pointed star, 0.5 a fat one, 0.2 a thin one
menu-modify-offset = Offset
menu-modify-fillet = Fillet
menu-modify-chamfer = Chamfer
menu-modify-trim = Trim
menu-modify-extend = Extend
menu-modify-break = Break
menu-modify-union = Union
menu-modify-subtract = Subtract
menu-modify-intersect = Intersect
menu-modify-array = Array
menu-modify-polar-array = Polar array

## The menu bar in the top bar (docs/specs/menu-bar.md)
menu-bar-file = File
menu-bar-edit = Edit
menu-bar-view = View
menu-bar-draw = Draw
menu-bar-modify = Modify
menu-bar-operation = Operation
menu-bar-wizards = Wizards
menu-bar-library = Library
menu-bar-help = Help
menu-preferences = Preferences…
menu-preferences-hover = Preferences in the Browser, below the Library: units, language, colour theme, the setup sheet, updating automatically
menu-draw-spline = Spline
menu-modify-mirror = Mirror about a line
menu-modify-scale = Scale by a length
menu-polyline-radius = Radius
menu-polyline-radius-hover = Every corner of the polyline being drawn is rounded by this radius (0: sharp); a corner whose sides are too short gets the most that fits
menu-polyline-line = Line
menu-polyline-line-hover = The next sides are straight lines
menu-polyline-arc = Arc
menu-polyline-arc-hover = The next sides are arcs, each going on smoothly from the side before it; the click sets where it ends

# The canvas's right-click menu on a selection (docs/specs/editing-shortcuts.md).
edit-menu-cut = Cut
edit-menu-paste-here-hover = Paste the copied shapes centred here
edit-menu-layer = Layer
edit-menu-new-layer = New layer…
edit-menu-new-layer-hover = Type a name and press Enter: the selected drawn shapes go to that layer
edit-menu-layer-moved = { $count ->
    [one] The shape is on layer "{ $layer }" now.
   *[other] { $count } shapes are on layer "{ $layer }" now.
}
edit-menu-layer-refused = Can't change the layer
edit-menu-properties = Properties
edit-menu-properties-hover = Show the selection in the Properties panel
edit-menu-delete-points = { $count ->
    [one] Delete point
   *[other] Delete { $count } points
}
edit-menu-start-here = Start the cut here
edit-menu-start-here-hover = Every operation that cuts this contour starts at this point
edit-menu-start-here-disabled-hover = No operation with a start point cuts this contour
edit-menu-delete-segment = Delete segment
edit-menu-delete-segment-hover = Take this segment out: at an end the polyline gets shorter, in the middle it becomes two, a closed one opens here
edit-menu-delete-segment-disabled-hover = Right-click a segment of a polyline. A rectangle, polygon, circle, ellipse or spline needs Convert to polyline first
edit-menu-segment-deleted = Segment of S{ $id } deleted
edit-menu-segment-split = S{ $id } is now two: S{ $new } is the new piece
edit-menu-points-least = The shape needs at least { $least } points: deleting these would leave fewer
edit-menu-points-deleted = { $count ->
    [one] Point deleted.
   *[other] { $count } points deleted.
}
edit-menu-points-refused = Can't delete the points
edit-menu-started-here = The cut starts at the point now.
edit-menu-make-points = Convert to polyline
edit-menu-make-points-hover = A polyline of the same outline, its points to edit one by one; it keeps its number, so its operations still cut it
edit-menu-points-made = S{ $id } is a polyline now: drag its points, or edit them in its form
edit-menu-points-not-made = Can't convert to a polyline
