# The form for a drawn shape's values, and the lines about an imported shape
# (crates/chipload-gui/src/shape_form.rs).

# The form's heading: the kind of shape and its id (S3).
shape-form-title-path = path S{ $id }
shape-form-title-circle = Circle S{ $id }
shape-form-title-rectangle = Rectangle S{ $id }
shape-form-title-polyline = Polyline S{ $id }

# The drawing layer the shape is on.
shape-form-layer = Layer
shape-form-radius = Radius
shape-form-length = Length (X)
shape-form-width = Width (Y)
shape-form-angle = Angle
# Whether the polyline is a closed loop; the checkbox's text follows.
shape-form-closed = Closed
shape-form-closed-checkbox = back to the first point
shape-form-start-direction = Start direction
shape-form-end-direction = End direction
shape-form-direction-automatic = automatic
shape-form-direction-set = Set
shape-form-direction-set-hover = Give this end a direction of its own, starting from the one it has now (degrees, 0 = +X, counter-clockwise)
shape-form-direction-auto = Auto
shape-form-direction-auto-hover = Back to the direction its end piece gives
shape-form-direction-along = Along what it meets
shape-form-direction-along-hover = Continue the line, arc, polyline or spline that ends at this point, without a kink
shape-form-directions-dropped = Closed, the spline has no ends: its end directions are gone
# Del is the keyboard key.
shape-form-delete = Delete shape  (Del)
shape-form-delete-hover = Operations that use it are flagged until their geometry is chosen again

# How to edit a selected polyline on the canvas. A bulge bends a segment into an arc;
# Alt and Shift are keyboard keys.
shape-form-polyline-help = On the canvas: drag a square to move a point (Shift: 15° steps) · Ctrl+click squares to pick several, then drag one to move them together · drag a line (or its round middle handle) to move that segment · Ctrl+drag it to insert a new point there · Shift+drag it to bend the segment into an arc (bulge) · the dashed box round it moves, turns and scales it · Alt: no snapping

shape-form-corner-radius = Corner radius
shape-form-corner-radius-hover = Rounds all four corners; at most half the shorter side. Negative: coves, each corner cut away by an arc centred on it
# A button that sets the corner radius back to 0.
shape-form-reset = Reset
shape-form-sharp-corners = Sharp corners
# The centre point of a circle or rectangle.
shape-form-centre = Centre

# The column of the points table: how much the segment to the next point is bent.
shape-form-bulge = Bulge
shape-form-bulge-hover = Bend of the segment to the next point: 0 straight, 1 a half circle (counter-clockwise), -1 the other way
shape-form-insert-point = Insert a point after this one
shape-form-delete-point = Delete this point

# An imported shape (from a DXF) can't be edited.
shape-form-imported = Shape S{ $id } (imported, read-only)
# The DXF entity the shape comes from: its type (LINE, ARC, …) and handle.
shape-form-imported-from = Layer { $layer }, { $entity } { $handle }
# Shown when the DXF entity's type is not known.
shape-form-entity = entity
shape-form-position = Position
shape-form-position-hover = The chosen point of the box round it (the lower-left corner to start with); typing a value moves it there
shape-form-relative = Relative
shape-form-relative-hover = Ticked: the numbers typed move the selection by that much. Unticked: they place the chosen point of its box
shape-form-anchor-hover = Click a point of the box round the selection: a corner, a side's middle or the centre. X and Y are that point's
shape-form-size = Size
shape-form-size-hover = The width and height of the box round it; typing one scales it about the middle of its box
shape-form-keep-proportions = Keep proportions
shape-form-keep-proportions-hover = Ticked: a new width or height scales evenly. Unticked: it stretches one way only; circles then become ellipses, arcs polylines fitted to the stretched curve, and corner radii stay
shape-form-keep-sides-hover = Ticked: a new length changes the width in proportion, and a new width the length
shape-form-turn = Turn
shape-form-turn-ccw-hover = Turn a quarter counter-clockwise about the middle of its box
shape-form-turn-cw-hover = Turn a quarter clockwise about the middle of its box
shape-form-turn-by = by{" "}
shape-form-turn-by-hover = Type an angle and press Enter to turn it by that much (counter-clockwise; negative turns clockwise)
shape-form-name = Name
shape-form-name-hover = Its name in the Browser; empty: shown by its number
shape-form-title-slot = Slot S{ $id }
shape-form-title-polygon = Polygon S{ $id }
shape-form-sides = Sides
shape-form-polygon-radius = Radius
shape-form-polygon-radius-hover = From the centre to a corner
shape-form-across-flats = Across flats
shape-form-across-flats-hover = From one side to the opposite one (twice the distance from the centre to a side's middle); changing it changes the radius
shape-form-title-star = Star S{ $id }
shape-form-star = Star
shape-form-star-checkbox = Inner corners between the points
shape-form-star-hover = A star: an inner corner between each two points. Unticked, a regular polygon with the same points
shape-form-points = Points
shape-form-inner = Inner radius
shape-form-inner-hover = How far the corners between the points are from the centre; less than the radius
shape-form-ratio = Ratio
shape-form-ratio-hover = The inner radius as a share of the radius: 0.382 the classic five-pointed star. Changing the radius keeps it
shape-form-polygon-angle = Angle
shape-form-polygon-angle-hover = Where the first corner points, counter-clockwise from +X
shape-form-title-spline = Spline S{ $id }
shape-form-title-ellipse = Ellipse S{ $id }
shape-form-corner-radius-column = Radius
shape-form-corner-radius-column-hover = A radius at a corner rounds it with an arc tangent to both sides; the point stays at the sharp corner. 0: sharp. Negative: a cove, the corner cut away by an arc of that size centred on it (between straight sides)
shape-form-corner-radius-none = No corner to round here: the sides meet smoothly, or run straight on or straight back
shape-form-corners = Corners
shape-form-each-corner = Each corner
shape-form-each-corner-hover = Ticked: a radius for each corner, numbered counter-clockwise from the first (a rectangle's: from its lower left as drawn at 0°). Unticked: one radius for every corner
