# Drawing shapes with the mouse: the status bar while drawing, and snapping
# (crates/chipload-gui/src/draw.rs). Esc, Enter and Backspace are keyboard keys; the
# grid is the step clicks are rounded to, e.g. "1 mm".

draw-status-circle-start = Drawing a circle: click the centre (grid { $grid }, Esc cancels)
draw-status-circle = Drawing a circle radius { $radius }: click a point on the circle (grid { $grid }, Esc cancels)
draw-status-rectangle-start = Drawing a rectangle: click a corner (grid { $grid }, Esc cancels)
draw-status-ellipse-start = Drawing an ellipse: click a corner of its box (grid { $grid }, Esc cancels)
# The rectangle's size so far: along X, then along Y.
draw-status-rectangle = Drawing a rectangle { $length } x { $width }: click the opposite corner (grid { $grid }, Esc cancels)
draw-status-ellipse = Drawing an ellipse { $length } x { $width }: click the opposite corner of its box (grid { $grid }, Esc cancels)
draw-status-polyline-start = Drawing a polyline { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: click the first point (grid { $grid }, Esc cancels)
draw-status-polyline = Drawing a polyline { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: click the next point; Enter or double-click finishes it open, the first point closes it, Backspace removes the last point (grid { $grid }, Esc cancels)

# Why a click did nothing.
draw-no-size-circle = the circle would have no size
draw-no-size-rectangle = the rectangle would have no size
draw-no-size-ellipse = the ellipse would have no size
draw-polyline-too-short = a polyline needs at least 2 points
draw-arc-behind = no tangent arc reaches a point straight behind: click to the side, or switch to lines (L)

# The point the cursor snapped to, on contour #4.
draw-snap-end = end of #{ $contour }
draw-snap-centre = centre of #{ $contour }
draw-snap-middle = middle of #{ $contour }
draw-snap-intersection = intersection of #{ $contour } and #{ $other }
draw-snap-intersection-self = intersection on #{ $contour }
draw-snap-quadrant = quadrant of #{ $contour }
draw-snap-perpendicular = perpendicular to #{ $contour }
draw-snap-tangent = tangent to #{ $contour }
draw-snap-nearest = on #{ $contour }

# A value typed while drawing that can't be used.
draw-entry-unreadable = can't read that: type x,y  @dx,dy  a length, or length<angle
draw-entry-needs-point = the first point: type x,y
draw-entry-no-direction = move the cursor away from the last point to give the direction
draw-status-arc-start = Drawing an arc: click where it starts (grid { $grid }, Esc cancels)
draw-status-arc-end = Drawing an arc, chord { $length }: click where it ends (grid { $grid }, Esc cancels)
draw-status-arc = Drawing an arc radius { $radius }: click a point it passes through, or type its radius (grid { $grid }, Esc cancels)
draw-status-slot-start = Drawing a slot: click the centre of one end (grid { $grid }, Esc cancels)
draw-status-slot-end = Drawing a slot { $length } between the ends: click the centre of the other end (grid { $grid }, Esc cancels)
draw-status-slot = Drawing a slot width { $width }: click to give its width, or type it (grid { $grid }, Esc cancels)
draw-arc-on-a-line = the three points lie on a line: use the polyline tool
draw-no-size-slot = the slot would have no length or no width
draw-entry-radius-too-small = the radius must be at least half the distance between the ends
draw-entry-no-side = move the cursor to the side the arc should bow to
draw-status-polygon-start = Drawing a polygon: click the centre (grid { $grid }, Esc cancels)
draw-status-polygon = Drawing a polygon radius { $radius }: click a corner (grid { $grid }, Esc cancels)
# Editing drawn shapes (docs/specs/drawing-editing.md).
modify-offset-pick = Offset: select the shapes to offset (click one; Ctrl adds), Esc ends
modify-offset-status = Offset { $distance } { $side }: click, or type the distance (Alt: off the grid, Esc ends)
modify-offset-done = Added { $count ->
    [one] an offset
   *[other] { $count } offsets
} at { $distance }.
modify-side-outside = outside
modify-side-inside = inside
modify-side-left = to the left
modify-side-right = to the right
modify-corners-round = Round corners
modify-corners-sharp = Sharp corners
modify-corners-hover = Round: the exact offset, arcs round the corners. Sharp: the sides extended until they meet, as a frame.
modify-offset-count = Count
modify-fillet-status = Fillet: click a corner (Shift+click: every corner of its shape), or click a shape, then another, to round between them; a negative radius makes coves; Esc ends
modify-chamfer-status = Chamfer: click a corner (Shift+click: every corner of its shape), or click a line, then another, to cut between them; Esc ends
modify-between-second = Now click the second shape, on the part to keep; Esc forgets the first
modify-fillet-radius = Radius
modify-fillet-radius-hover = 0 makes a corner sharp again. Negative: a cove, the corner cut away by an arc of that size centred on it (between straight sides)
modify-chamfer-distance = Distance
modify-trim-status = Trim: click the piece of a drawn shape to remove; it shows before you click (Esc ends)
modify-extend-status = Extend: click near the end of an open drawn shape to grow it to the next shape (Esc ends)
modify-break-status = Break: click a drawn shape where it should split (Esc ends)
modify-extend-closed = a closed shape has no end to extend
modify-combine-pick = Select two closed drawn shapes or more first
modify-subtract-status = Subtract: click the shape to cut the selected ones out of (Esc ends)
modify-construction-on = The next shapes drawn are construction geometry (K turns it off).
modify-construction-off = The next shapes drawn are ordinary shapes.
modify-array-pick = Select the drawn shapes to copy first
modify-array-status = Array: set the copies under Selection, then Create (Esc ends)
modify-polar-status = Polar array: click the centre, set the copies under Selection, then Create (Esc ends)
array-columns = Columns
array-rows = Rows
array-dx = Column spacing
array-dy = Row spacing
array-count = Count
array-center = Centre
array-angle = Angle
array-angle-hover = 360° spreads the copies evenly round; less puts the first and last at its ends; negative goes clockwise
array-step = Step
array-step-hover = From one copy to the next, along X and Y
array-rotate = Turn the copies
array-create = Create
arrange-align = Align
arrange-left = Left sides lined up
arrange-centre = Centres lined up, across
arrange-right = Right sides lined up
arrange-top = Tops lined up
arrange-middle = Middles lined up, up and down
arrange-bottom = Bottoms lined up
arrange-stock = To the stock
arrange-stock-hover = Line the shapes up with the stock's sides or middle instead of with each other
arrange-first-hover = The first shape picked stays put; the others line up with it
arrange-all-hover = Lined up with the box round them all: no shape was picked first
arrange-distribute = Distribute
arrange-across = Even gaps across, the leftmost and rightmost staying put
arrange-up = Even gaps up and down, the lowest and highest staying put

# Draw > Frame… (docs/specs/shape-library.md §5)
modify-frame-status = Frame round the selection: set it under Selection, then Add (Esc ends)
modify-frame-size-status = Frame to a size: set it under Selection, or select what it goes round (Esc ends)
frame-title = Frame
frame-around = Round the selection, centred on it.
frame-to-size = To a size, centred on the stock.
frame-margin = Margin
frame-margin-hover = From the selection's box to the innermost line
frame-width = Width
frame-height = Height
frame-corner = Corner
frame-corner-hover = The corner size: the rounding, notch, step or chamfer, how far the top or the bottom rises, the plaque's bulge, the banner's V
frame-corner-auto = auto ({ $size })
frame-corner-auto-hover = Set it yourself; off: a tenth of the shorter side
frame-borders = Borders
frame-gap = Gap
frame-gap-hover = From the outline to the first border line, and between border lines
frame-layer = Layer
frame-border-layer = Border layer
frame-size = { $width } × { $height }
frame-add = Add
frame-kind-rectangle = Rectangle
frame-kind-rounded = Rounded
frame-kind-notched = Notched: corners cut in by quarter circles
frame-kind-chamfered = Chamfered
frame-kind-oval = Oval
frame-kind-arched = Arched top
frame-kind-plaque = Plaque: the short sides bulge out
frame-kind-stepped = Stepped: corners cut in by squares
frame-kind-double-arch = Arched top and bottom
frame-kind-gable = Gable: a pointed top
frame-kind-shield = Shield
frame-kind-banner = Banner: forked ends
frame-kind-octagon = Octagon
# The rectangular frames' corners (docs/specs/sign-maker.md §5).
frame-corners = Corners
frame-corners-sharp = Sharp
frame-corners-round = Round
frame-corners-notch = Notch
frame-corners-chamfer = Chamfer
frame-corners-step = Step
frame-border-corners = Border corners
frame-border-corners-same = As the outline
frame-border-corners-hover = The border lines' own corners, at the same gap; as the outline: they follow its shape
frame-double = Double lines
frame-double-hover = Each border two grooves, with a ridge as wide as a groove between them
frame-border-width = Groove width
frame-border-width-hover = How wide a border's groove is at the surface (the V-bit's width at the depth it cuts). The margin is measured to its inner edge; 0: to the line.
# A frame that follows what it goes round (docs/specs/sign-maker.md §4), under Selection.
frame-live-title = Frame
# $texts: how many texts it goes round; $others: how many pictures and other shapes.
frame-live-follows = { $texts ->
    [0] Follows { $others ->
        [one] one shape
       *[other] { $others } shapes
    }: drawn again when it changes.
    [one] Follows its text: drawn again when the words, font or size change.
   *[other] Follows { $texts } texts: drawn again when they change.
}
frame-live-fixed = Drawn to a size.
frame-detach = Detach
frame-detach-hover = Make the frame plain shapes that follow nothing. Editing one of its shapes by hand does the same.
draw-status-rectangle-centre-start = Drawing a rectangle by its centre: click the centre (grid { $grid }, Esc cancels)
draw-status-ellipse-centre-start = Drawing an ellipse by its centre: click the centre (grid { $grid }, Esc cancels)
draw-status-rectangle-centre = Drawing a rectangle { $length } x { $width }: click a corner (grid { $grid }, Esc cancels)
draw-status-rectangle-aligned-start = Drawing an aligned rectangle: click one end of an edge (grid { $grid }, Esc cancels)
draw-status-rectangle-aligned-edge = Drawing an aligned rectangle, edge { $length }: click the edge's other end (grid { $grid }, Esc cancels)
draw-status-rectangle-aligned = Drawing an aligned rectangle { $length } x { $width }: click to give its width, or type it (grid { $grid }, Esc cancels)
draw-variant-rectangle-corners = Two corners
draw-variant-ellipse-corners = Two corners
draw-variant-rectangle-centre = Centre and corner
draw-variant-ellipse-centre = Centre and corner
draw-variant-rectangle-aligned = Aligned (three points)
draw-circle-on-a-line = the three points lie on a line: no circle goes through them
draw-status-circle-two-start = Drawing a circle by two points: click one end of a diameter (grid { $grid }, Esc cancels)
draw-status-circle-two = Drawing a circle diameter { $diameter }: click the diameter's other end (grid { $grid }, Esc cancels)
draw-status-circle-three-start = Drawing a circle by three points: click a first point on it (grid { $grid }, Esc cancels)
draw-status-circle-three-second = Drawing a circle by three points: click a second point on it (grid { $grid }, Esc cancels)
draw-status-circle-three = Drawing a circle radius { $radius }: click a third point on it (grid { $grid }, Esc cancels)
draw-variant-circle-centre = Centre and radius
draw-variant-circle-two = Two points (a diameter)
draw-variant-circle-three = Three points
draw-no-size-arc = the arc would have no size: move round from the start
draw-status-arc-centre-start = Drawing an arc by its centre: click the centre (grid { $grid }, Esc cancels)
draw-status-arc-centre-radius = Drawing an arc radius { $radius }: click where it starts (grid { $grid }, Esc cancels)
draw-status-arc-centre = Drawing an arc radius { $radius }, { $angle }°: click where it ends, or type <angle; go round the other way for the other side (grid { $grid }, Esc cancels)
draw-status-polygon-side-start = Drawing a polygon by a side: click the centre (grid { $grid }, Esc cancels)
draw-status-polygon-side = Drawing a polygon { $flats } across flats: click the middle of a side (grid { $grid }, Esc cancels)
draw-status-polygon-edge-start = Drawing a polygon on an edge: click one end of a side (grid { $grid }, Esc cancels)
draw-status-polygon-edge = Drawing a polygon, side { $length }: click the side's other end; the polygon lies to its left (grid { $grid }, Esc cancels)
draw-variant-arc-three = Three points
draw-variant-arc-centre = Centre, start, end
draw-variant-polygon-corner = Centre and corner
draw-variant-polygon-side = Centre and side
draw-variant-polygon-edge = On an edge
draw-status-spline-start = Drawing a spline { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: click the first point (grid { $grid }, Esc cancels)
draw-status-spline = Drawing a spline { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: click the next point; the curve passes through each. Enter or double-click finishes it open, the first point closes it, Backspace removes the last point (grid { $grid }, Esc cancels)
draw-spline-too-short = a spline needs at least 2 points
modify-mirror-pick = Mirror: click the drawn shapes to mirror (Ctrl adds), then the line (Esc ends)
modify-mirror-first = Mirror: click the first point of the mirror line, or click a straight line to mirror about it (Esc ends)
modify-mirror-second = Mirror: click the second point of the mirror line; Shift keeps it to 15° steps (Esc ends)
modify-mirror-keep = Keep the original
modify-mirror-keep-hover = Checked: add mirrored copies, and join a half whose ends lie on the line with its mirror image into one shape. Unchecked: flip the shapes in place
modify-scale-pick = Scale: click what to scale (Ctrl adds), then two points (Esc ends)
modify-scale-first = Scale: click the first point of a length; it stays where it is (Esc ends)
modify-scale-second = Scale: click the second point of the length; Shift keeps it to 15° steps (Esc goes back)
modify-scale-third = Scale: type the new length and press Enter, or click a point at that distance from the first (Esc goes back)
modify-scale-done = Scaled ×{ $factor }.
draw-no-size-slot-arc = the arc slot would have no width, be wider than its radius allows, or its ends would meet
draw-status-slot-arc-start = Drawing an arc slot: click the centre of its arc (grid { $grid }, Esc cancels)
draw-status-slot-arc-radius = Drawing an arc slot radius { $radius }: click where its centre line starts (grid { $grid }, Esc cancels)
draw-status-slot-arc-end = Drawing an arc slot radius { $radius }, { $angle }°: click where it ends, or type <angle; go round the other way for the other side (grid { $grid }, Esc cancels)
draw-status-slot-arc = Drawing an arc slot width { $width }: click to give its width, or type it (grid { $grid }, Esc cancels)
draw-variant-slot-straight = Straight (two ends)
draw-variant-slot-arc = Arc (centre, ends, width)

# Drawing a polyline's tangent arcs (docs/specs/polyline-tangent-arcs.md).
draw-status-polyline-arc = Drawing a polyline { $count ->
        [one] { $count } point
       *[other] { $count } points
    }, an arc of radius { $radius } on from the last side: click where it ends; L draws lines, Enter or double-click finishes it open, the first point closes it, Backspace removes the last point (grid { $grid }, Esc cancels)
draw-status-polyline-arc-first = Drawing a polyline { $count ->
        [one] { $count } point
       *[other] { $count } points
    }: an arc needs a side to go on from, so the first side is a line (start on a shape's end to go on from it); click the next point (grid { $grid }, Esc cancels)
