# Help > Keyboard shortcuts (crates/chipload-gui/src/app/shortcuts.rs).

shortcuts-window = Keyboard shortcuts

# The window's group headings: menus (File, Edit, View, Help), the Generate button, and
# what is done on the canvas or while drawing a shape.
shortcuts-group-file = File
shortcuts-group-edit = Edit
shortcuts-group-generate = Generate
shortcuts-group-view = View
shortcuts-group-help = Help
shortcuts-group-canvas = Canvas
shortcuts-group-drawing = Drawing

# What each keyboard shortcut does.
shortcuts-copy-selector = Copy the selection as a selector (JSON)
shortcuts-save-as = Save as
shortcuts-redo = Redo
shortcuts-copy = Copy the selected drawn shapes
shortcuts-cut = Cut the selected drawn shapes (copy, then delete)
shortcuts-paste = Paste them (at the cursor, over the canvas)
shortcuts-new = New project
shortcuts-open = Open a project
shortcuts-import = New project from a DXF or SVG
shortcuts-save = Save
shortcuts-export = Export G-code: asks the first time, then writes the same file
shortcuts-export-as = Export G-code as… (always asks)
shortcuts-quick-menu = Quick menu: add an operation or apply a style for the selection
shortcuts-compass = The Compass on the selection: move, turn, copy and arrays
shortcuts-quit = Quit
shortcuts-undo = Undo
shortcuts-move-up = Move the operation up
shortcuts-move-down = Move the operation down
shortcuts-generate = Generate the toolpath and G-code
shortcuts-fit = Fit the view
shortcuts-top-view = Top view
shortcuts-grid = Show or hide the grid
shortcuts-snap = Snapping on or off
shortcuts-simulate = Simulate or edit
shortcuts-measure = Measure: two clicks give the distance and angle
shortcuts-panels = Hide every panel for the largest canvas, or bring them back
shortcuts-this-list = This list

# Mouse actions and keys that aren't menu shortcuts: the keys column (key names as on the
# keyboard), then what they do.
shortcuts-click = Click
shortcuts-click-select = Select a contour
shortcuts-ctrl-click = Ctrl+click
shortcuts-ctrl-click-what = Add a contour to the selection, or take it out
shortcuts-right-click = Right-click
shortcuts-right-click-what = Select a contour or its layer; reset a moved ring start
shortcuts-scroll = Scroll
shortcuts-scroll-what = Zoom at the cursor
shortcuts-drag = Drag
shortcuts-drag-what = Select with a box: left to right what lies inside, right to left what it touches; Shift adds, Ctrl adds or removes
shortcuts-pan-drag = Right or middle drag, Space+drag
shortcuts-pan-drag-what = Pan
shortcuts-delete = Delete
shortcuts-delete-what = Delete what is selected: drawn shapes, a text, a picture or a DXF on the canvas; an operation, a rest pass, a tool or a library entry in the Browser
shortcuts-escape = Escape
shortcuts-escape-clear = Clear the selection
# A ring: a profile's closed path; its start can be dragged on the canvas.
shortcuts-drag-start = Drag a ring's start
shortcuts-drag-start-what = Move where the ring starts
shortcuts-drop = Drop a file
shortcuts-drop-what = Open a .chipload project, or start one from a .dxf or .svg
shortcuts-click-point = Place a point (snaps to ends, centres and middles)
shortcuts-alt = Alt
shortcuts-alt-what = Hold: don't snap
shortcuts-enter = Enter, double-click
shortcuts-enter-what = Finish a polyline; with no tool, draw with the last one again
shortcuts-backspace = Backspace
shortcuts-backspace-what = Take back the last point
shortcuts-escape-stop = Stop drawing
shortcuts-drag-handle = Drag a handle
shortcuts-drag-handle-what = Move a point, the centre or a corner; turn a rectangle
shortcuts-drag-middle = Drag a polyline's line
shortcuts-drag-middle-what = Move that segment
shortcuts-ctrl-drag-middle = Ctrl+drag a polyline's line
shortcuts-ctrl-drag-middle-what = Insert a point there
shortcuts-shift-drag-middle = Shift+drag a polyline's line
shortcuts-shift-drag-middle-what = Bend the segment into an arc
shortcuts-draw-polyline = Draw a polyline
shortcuts-draw-circle = Draw a circle
shortcuts-draw-rectangle = Draw a rectangle
shortcuts-draw-ellipse = Draw an ellipse
shortcuts-type-value = Type a number
shortcuts-type-value-what = An exact point: x,y  @dx,dy  length  length<angle
shortcuts-shift = Shift
shortcuts-shift-what = Hold: the line in steps of 15°
shortcuts-drag-shape = Drag a drawn shape
shortcuts-drag-shape-what = Move it, or the selected shapes with it; it snaps, Shift keeps to 15° steps
shortcuts-orbit-drag = Drag in the 3D view
shortcuts-orbit-drag-what = Orbit; Shift+drag pans
shortcuts-draw-arc = Draw an arc
shortcuts-draw-slot = Draw a slot
shortcuts-draw-polygon = Draw a polygon
shortcuts-offset = Offset the selected shapes
shortcuts-trim = Trim drawn shapes
shortcuts-construction = Construction geometry: for the next shapes drawn, or the selection
shortcuts-group = Group the selection
shortcuts-ungroup = Ungroup
shortcuts-draw-spline = Draw a spline
shortcuts-mirror = Mirror about a line
