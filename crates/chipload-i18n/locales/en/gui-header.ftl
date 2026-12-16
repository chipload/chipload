# The header: the top bar and the ribbon of grouped buttons (crates/chipload-gui/src/app/header.rs).

# Export's hover text. $count is the number of parts that are cut (always more than one),
# $part the name of the part the preview shows.
header-export-hover = Save the checked G-code
header-export-hover-parts = Save the checked G-code of every part that is cut ({ $count } parts)
header-export-hover-parts-shown = Save the checked G-code of every part that is cut ({ $count } parts); the preview shows only "{ $part }"
header-export-generating-hover = Save the G-code once it is generated
header-export-first-hover = Generate first

# The top bar's icon buttons.
header-open-hover = Open a project
header-save-hover = Save the project
header-undo = Undo
header-redo = Redo
# The colour theme button: what is set now, a click goes on to the next.
header-theme-system-hover = Colour theme: as the system is set. Click for the next.
header-theme-light-hover = Colour theme: light. Click for the next.
header-theme-dark-hover = Colour theme: dark. Click for the next.

# The tab with the open project's file name.
header-new-project = New project
header-tab-unsaved-hover =
    { $path }
    Unsaved changes
header-tab-not-saved-hover = Not saved yet

# The ribbon's groups: their captions (shown in capitals) open the menu of the same name.
header-group-file = File
header-group-draw = Draw
header-group-operation = Operation
# FILE: short words under icons.
header-new = New
header-new-hover = A new project or sign, a drawing imported, or a project opened: the start screen's choices
header-open = Open
header-import = Import
header-import-hover = New project from a DXF or SVG
header-save = Save

# DRAW: short words under icons, and what each does.
header-circle = Circle
header-circle-hover = Draw a circle: centre, then a point on it
header-rectangle = Rectangle
header-rectangle-hover = Draw a rectangle: two opposite corners
header-polyline = Polyline
header-polyline-hover = Draw a polyline: click points
header-text = Text
header-text-hover = Write a text: click where it starts, then type it in Properties
header-sign = Sign
header-sign-hover = New sign…: words, a frame, the style and the tools in one dialog; the sign is drawn and every operation that cuts it is added
header-two-sided = Two-sided
header-two-sided-hover = Two-sided…: a back side for the board, turned over, with dowel pins to put it back exactly, in one dialog
header-image = Image
header-image-hover = Trace a picture into shapes, for V-carving or a follow path
header-add-dxf = DXF/SVG
header-add-dxf-hover = A DXF or SVG into this project, beside what is there: placed and updated on its own
# "FILE > Import": the ribbon group FILE and its Import button.
header-add-dxf-first-hover = Import a DXF or SVG first (FILE > Import)
header-model = 3D model
header-model-hover = An STL model for a relief carving, in this project (or a new one)
# OPERATION: "Follow" is the short word under the icon for a Follow path operation.
header-follow = Follow
# $operation is what the operation does (a hover text of its own).
header-needs-selection-hover = { $operation }. Select shapes first.
header-select-shapes-first = Select shapes first
header-new-profile = New Profile
header-new-pocket = New Pocket
header-new-vcarve = New V-carve
header-new-follow-path = New Follow path
header-new-chamfer = New Chamfer
header-new-holes = New Holes
header-new-surface = New Surface
header-new-relief = New Relief

# LIBRARY
header-machines = Machines
header-relief = Relief
header-relief-hover = A relief of a 3D model in one step: turned, cut, sized, roughed, with its background or cut-out
header-tool-library = Tool library

# VIEW
header-measure = Measure
header-measure-hover = Two clicks give the distance, ΔX, ΔY and the angle. What is shown is on the canvas's bar.

# Generate and Export at the ribbon's right end.
header-export = Export
header-cancel = Cancel
header-cancel-hover = Stop generating
header-generate = Generate
header-generate-hover = Plan the toolpaths, write and check the G-code
# Generate is greyed out: the project has no operations yet.
header-generate-no-operations = Nothing to generate yet: select shapes, then add an operation (Profile, Pocket, …)
header-arc = Arc
header-arc-hover = Draw an arc: start, end, then a point it passes through
header-slot = Slot
header-slot-hover = Draw a slot: the centres of its ends, then its width
header-polygon = Polygon
header-polygon-hover = Draw a regular polygon: the centre, then a corner (the number of sides on the status bar)
header-group-modify = Modify
header-group-wizards = Wizards
header-offset = Offset
header-offset-hover = A shape at a distance from the selected ones: move to the side, click or type the distance
header-fillet = Fillet
header-fillet-hover = Round a corner of any drawn shape with an arc: click the corner, no need to select the shape first (it is marked when the cursor is near); Shift+click rounds every corner. A negative radius cuts it inwards round the corner: a cove
header-chamfer = Chamfer
header-chamfer-hover = Cut a corner of any drawn shape straight across: click the corner, no need to select the shape first (it is marked when the cursor is near); Shift+click cuts every corner. For an arc cut inwards round the corner, use Fillet with a negative radius (a cove)
header-trim = Trim
header-trim-hover = Remove the piece of a drawn shape under the cursor, up to where other shapes cross it: click the piece
header-extend = Extend
header-extend-hover = Grow an open drawn shape's straight end until it meets the next shape: click near the end
header-break = Break
header-break-hover = Split a drawn shape at the point clicked: an open one in two, a closed one opens there
header-union = Union
header-union-hover = Join the selected closed shapes into one: everything any of them covers
header-subtract = Subtract
header-subtract-hover = Cut the selected closed shapes out of the shape you click next
header-intersect = Intersect
header-intersect-hover = Keep what the selected closed shapes all cover
header-array = Array
header-array-hover = Copies of the selected drawn shapes in a grid: columns, rows and spacing under Selection
header-polar-array = Polar array
header-polar-array-hover = Copies of the selected drawn shapes round a centre you click: count and angle under Selection
header-new-flute = New Flute
header-new-pattern = New Pattern
header-new-prism = New Prism
header-new-moulding = New Moulding
header-rectangle-centre-hover = Draw a rectangle: its centre, then a corner
header-ellipse = Ellipse
header-ellipse-hover = Draw an ellipse: two corners of the box it fits in
header-ellipse-centre-hover = Draw an ellipse: its centre, then a corner of its box
header-rectangle-aligned-hover = Draw a rectangle: one edge's two ends, then its width
header-variants-hint = The arrow, or a right-click: other ways to draw it
header-circle-two-hover = Draw a circle: the two ends of a diameter
header-circle-three-hover = Draw a circle: three points on it
header-arc-centre-hover = Draw an arc: its centre, where it starts, then where it ends
header-polygon-side-hover = Draw a regular polygon: the centre, then the middle of a side (across flats)
header-polygon-edge-hover = Draw a regular polygon: the two ends of one side; it lies to the side's left
header-spline = Spline
header-spline-hover = Draw a spline: click the points a smooth curve passes through
header-mirror = Mirror
header-mirror-hover = Mirror the selected drawn shapes about a line: click its two points, or click a straight line such as a centre line
header-scale = Scale
header-scale-hover = Scale the selection by a length: click two points, then type the length their distance should have, or click a third point at that distance. The first point stays
header-slot-arc-hover = Draw an arc slot: the centre of its arc, where its centre line starts and ends, then its width
