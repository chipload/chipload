# The Browser's Drawing folder: the project's DXFs with their layers, its pictures, texts
# and drawn shapes (crates/chipload-gui/src/app/sources.rs).

# The folder's name: everything that is drawn, a noun.
sources-drawing = Drawing
sources-drawing-hover = Drawing files, pictures, texts and drawn shapes; right-click to add one
sources-add-dxf = Add DXF or SVG…
sources-add-dxf-hover = Another part: a DXF or SVG placed and updated on its own
# "File > Import DXF" names a menu item.
sources-add-dxf-disabled-hover = File > Import DXF or SVG starts a project from one
sources-import-image = Import image…
sources-import-image-hover = Trace a picture into shapes, for V-carving
sources-add-text = Add text
sources-add-text-hover = Write a text, then click where it starts
sources-no-shapes = No shapes yet.
# The name of drawing files (DXF, SVG) in the file dialog's filter.
sources-dxf-filter = Drawings (DXF, SVG)

# Rows of the folder. $file: the picture's file name; $text: what the text says.
sources-image-title = { $file } (image { $id })
sources-text-title = { $text } (text { $id })
# Rows for the shapes drawn in the app, by kind.
sources-rectangles = Rectangles
sources-circles = Circles
sources-polylines = Polylines
sources-other-paths = Other paths

sources-dxf-hover = Click selects the whole file: an operation made from it follows its updates. Its position and scale show in Properties; right-click for more
sources-image-hover = Click selects the whole picture: an operation made from it follows its retracing. Its size and place show in Properties; double-click for its trace settings
sources-text-hover = Click selects the whole text: an operation made from it follows its changes. What it says, its font, size and place are in Properties
sources-drawn-hover = Click selects these shapes; Ctrl+click adds them
sources-layer-hover = Click selects this layer of this file: an operation made from it cuts only this file's layer

# Right-click menu items, verbs.
sources-select = Select
sources-show = Show
sources-hide = Hide
sources-show-only-layer = Show only this layer
sources-show-all-layers = Show all layers
sources-show-only-layer-hover = Only the layers of this name are shown, in every DXF, picture, text and kind of drawn shape (Alt+click the eye). Again: every layer shown. Hidden shapes are still cut.
sources-place = Place…
sources-place-hover = Move, turn or scale this drawing file, in its properties
sources-update-from-dxf = Update from a DXF or SVG…
sources-update-from-path = Update from a path…
sources-remove-dxf-hover = Remove this drawing file and its shapes
sources-trace-settings = Trace settings…
sources-trace-settings-hover = Threshold, smoothing, outlines or centre lines; its size and place are in its properties
sources-remove-image-hover = Remove the picture and its shapes
sources-remove-text-hover = Remove the text and its letters

# Followed by the project's problems, one per line.
sources-project-incomplete = The project is not complete:
# Followed by the error on its own line.
sources-remove-dxf-failed = Could not remove the drawing file:
sources-explode = Explode into shapes…
sources-explode-hover = Turn this file's shapes into drawn shapes you can edit; the link to the file goes
sources-explode-image-hover = Turn the traced shapes into drawn shapes you can edit; the picture goes
sources-explode-text-hover = Turn the letters into drawn shapes you can edit; the words can't be edited again
sources-explode-failed = Could not explode the drawing file:
sources-join-failed = Could not join the shapes:
sources-drawn-layer-hover = Click to select these shapes; the eye hides them
sources-shape-hover = Click to select it; Ctrl+click adds or removes; right-click to rename, copy or delete
sources-rename = Rename…
sources-copy-shape = Copy
sources-delete-shape = Delete
sources-polygons = Polygons
sources-splines = Splines
sources-ellipses = Ellipses

# A drawing file's contour in the Browser (docs/specs/dxf-shapes-in-browser.md): $id its
# number, $state one of the words below.
sources-contour-row = #{ $id }  { $state }
sources-contour-state = { $state ->
    [hole] hole
    [open] open
    [invalid] invalid
    [construction] construction
   *[outer] outer
}
sources-contour-size = { $width } × { $height }
sources-contour-hover = Click selects this contour alone and shows it on the canvas; Ctrl+click adds it or takes it away, as on the canvas
sources-select-layer = Select layer
