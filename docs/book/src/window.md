# The window

## The header

At the top, a slim **top bar**:
- **Left:** Open, Save, Undo and Redo, then the **menus**: *File*, *Edit*, *View*, *Draw*,
  *Modify*, *Operation*, *Wizards*, *Library* and *Help*. A click opens a menu; while one
  is open, moving the pointer over another title opens that one.
- **Middle:** the project's name on a tab. A dot on it means unsaved changes.
  Closing, opening or starting a project with unsaved changes asks first, in the middle of
  the window: **Save** (then go on), **Don't save** or **Cancel**.
- **Changed by another program:** when the project's file is saved by another program (an
  [AI assistant](assistants.md), a script), the app loads the new version within a couple of
  seconds and says so in the report. **Ctrl+Z** goes back to what you had. If you have
  unsaved changes, it asks first: **Load it** (your changes stay one Ctrl+Z away) or **Keep
  mine** (your next Save overwrites the file).
- **Right:** the **colour theme** (a click goes System → Light → Dark) and the version.

Under it, the **ribbon** groups the buttons:

| Group | Buttons | Its menu also has |
|---|---|---|
| FILE | New, Open, Import (a DXF, SVG or STL as a new project), Save | open recent, add a picture, a DXF/SVG or a [3D model](drawings/models.md), save as, update drawing, export, the *…from path* items, quit |
| DRAW | the shape tools as small buttons (Circle, Rectangle, Polyline, Arc, Slot, Polygon, Spline, Text: hover for the name and key), Image, DXF/SVG (add a DXF or SVG), 3D model (add an STL for a [relief](drawings/models.md)) | Frame… ([a frame for a sign](drawings/signs.md)) |
| MODIFY | small buttons: Offset, Fillet, Chamfer, Trim, Extend, Break, Union, Subtract, Intersect, Array, Polar array ([Editing operations](drawings/shapes.md#editing-operations)), and the [Compass](drawings/shapes.md#the-compass) (Q) | the same |
| OPERATION | Profile, Pocket, V-carve, Follow, Holes (for the selected shapes), and as small buttons Surface (the whole stock), Relief (of the selected [3D model](drawings/models.md), or the first), Style (one of your [styles](library/styles.md), for the selected shapes) and [Chamfer](operations/chamfer.md) (under Style), [Flute](operations/flute.md) and [Pattern](operations/pattern.md) (beside them); [Prism](operations/prism.md) and [Moulding](operations/moulding.md) are in the Operation menu and the S menu | New Chamfer, New Flute, New Pattern, New Prism, New Moulding, New Relief, *Apply style ▸*, Generate |
| WIZARDS | Sign: [a whole sign in one step](drawings/signs.md#a-sign-in-one-step), its drawing and its operations; Two-sided: [a back side with its dowel pins](concepts/setups.md#in-the-window); Inlay…: [a V-carve inlay](operations/vcarve.md) of the selected shapes; Relief: [a whole relief in one step](drawings/models.md#a-relief-in-one-step) | New sign…, Two-sided…, New inlay…, Relief… |

The *View* menu has fit, top and 3D view, Z scale, reverse left-right orbit, what is shown,
the legend, the panels (open, hide, reset) and update automatically; **Measure** is on the
canvas's navigation bar.

**Generate** (F5) and **Export** sit at the right end; Generate is greyed out until the
project has an operation. When the buttons with their names
don't fit, in a longer language or a narrow window, the large buttons show their icons
alone; hover over one for its name. Narrower still, the groups scroll sideways.

Each group has the menu of its name in the top bar. Two menus have no group: **Edit**
(undo, redo; copy, paste, mirror, join, delete and group the selected shapes, copy as
selector; **Preferences…**, which opens *Preferences* in the Browser:
units, language, colour theme, the setup sheet) and **Help** (the user guide, keyboard
shortcuts, about). On a Mac the menus show Cmd for the keys written Ctrl in this guide.

The **status bar** at the bottom gives hints on the left. On the right it shows the
cursor's position, how many times the part is cut (its instances), the cycle time once generated, the
post-processor and the units.

## The Browser

The **Browser** on the left holds your library and the whole project as a tree:

- **Library**, at the top and folded at the start: what is kept on this computer for
  every project. It is there also with no project open.
  - **Tools** and **Machines:** your [tool library](library/tools.md) and [machine
    profiles](library/machines.md).
  - **Materials** and **Styles:** your [materials](library/materials.md) and
    [styles](library/styles.md), operations saved by name.
  - **Post-processors:** the built-in ones and [yours](posts.md#your-own-post); click one
    for what it writes, and *Use in this project*.
- **Preferences**, below the Library: the [setup sheet](checking/sheet.md), updating the
  toolpath by itself, the [units](concepts/units.md#mm-or-inches-on-screen), the language,
  the colour theme and checking for [new versions](install.md#new-versions).
- **The project**, named after its file.
  - **Machine:** the post-processor, G-code units, safe Z, travel and tool changes, shown
    on the right when clicked. A red dot means one of them has a problem.
  - **Tools:** the project's tools, each with the library tool it came from at the right
    ("← 6 mm 2F", "(changed)" when the values differ). See [Tool
    library](library/tools.md#project-tools-and-the-library).
  - **Drawing:** what the shapes come from. Each DXF or SVG has its layers under it; then
    come each picture, and the shapes drawn in Chipload by kind (circles, rectangles,
    polylines). See [Several drawings](drawings/several.md).
    - **A file's layer opens to its contours,** a row each: its number, *outer*, *hole*,
      *open* or *invalid*, and its size. A contour that an import warning is about is
      marked in the warning colour (red for an error), and its hover says the warning; a
      layer shows ⚠ and how many of its contours have one, and starts open after an import
      when it has any. Click a row to select that contour alone: the view moves to it,
      and zooms in on one too small to see. Ctrl+click adds it or takes it away, and with
      an operation open leaves it out of that operation, as on the canvas. The pointer on a
      row shows its contour on the canvas.

      ![The Browser: a DXF's layers open to their contours, the open contour #7 picked, with
      its warning mark](images/contours.png)
  - **Stock**, **Work zero** and the **parts**, each part with its operations, in cutting
    order, then its [instances](drawings/instances.md) once it has more than one. With two
    boards or more they move under **Setups**, each setup with its own stock, work zero and
    parts. A line marks each tool change. A floor pass is
    cut before its V-carve and a rest pass after its pockets, so the line above them names
    their tools in the order they are cut: *tool change → T2 → T1*. See
    [Setups](concepts/setups.md) and [Parts](operations/parts.md).

![The Browser: two DXFs with their layers, the second hidden, a picture, and four
operations; the first DXF's placement window is open](images/drawing.png)

**Rows:**
- **Click** a row to select it.
  - A DXF, picture or layer selects its shapes for a new operation, and Ctrl+click adds
    to the selection.
  - An operation, a part, a setup, its stock or work zero, a tool, *Tools*, *Machine*, a DXF (or one of its layers)
    or a picture shows its settings on the right, in [Properties](#properties).
- **Double-click** a picture for its trace settings, or a part to make it the active part.
- **Right-click** a row for the rest:
  - **A DXF:** *Place…* (its properties), *Update from a DXF…* and *Remove*.
  - **A picture:** *Trace settings…* and *Remove*.
  - **An operation:** *Move up* and *Move down* (also Alt+↑ and Alt+↓), *Duplicate*,
    *Save as style…* (a [style](library/styles.md)), for a pocket *Add rest pass ▸* (a
    [rest pass](operations/rest.md) shows under it), for a relief *Add roughing pass ▸*
    ([roughing](drawings/models.md#roughing-first)) and *Add smoothing pass*
    ([smoothing](drawings/models.md#smoothing-the-steps), greyed out until it has a roughing
    pass), and *Delete*. On the command line: `chipload op move P --op 4 --to 2`, `op
    duplicate P --op 2`, `op remove P --op 3`.
  - **A style:** *Apply to the selection* and *Delete*.
  - **A rest pass, floor pass, roughing or smoothing pass:** *Remove* (or Delete with it
    selected); a roughing pass also *Add smoothing pass*.
  - **A project tool:** *Delete*, greyed while an operation or a rest or floor pass cuts
    with it (its hover says which).
  - **The Drawing folder:** *Add DXF or SVG…*, *Import image…* and *Add 3D model…*.
  - **A 3D model:** *Select*, *Hide* or *Show*, *New relief*, *Properties* and *Remove*.
  - **A part:** *Activate*, *Export G-code of this part…*, *Add instance*, *Add mirrored instance*, *New
    operation* (for the selected shapes), *Move up*, *Move down*, *Move to setup ▸* and
    *Delete part* (with its operations).
  - **An instance:** *Mirror*, *Turn 90°* and *Remove*.
  - **The project, or the empty space below the Browser's rows:** *New part* (on the active
    setup), *Add a setup*, *Face the board…*, *Nest…* and *Nest again* (the active setup's),
    and *Export all setups…* with two or more.
  - **A setup:** *Export G-code of this setup…*, *Face the board…*, *Nest…*, *Nest again*
    (once nested), *New part*, *Add a setup*, *Add the back side* and, with two or more,
    *Delete*. **The Setups folder:** *Add a setup* and *Export all setups…*.
  - **A library tool:** *Add to project*, *Make default*, *Delete*. **A library machine:**
    *Use in this project*, *Make default*, *Delete*. **Library > Tools or Machines:** *New*,
    *Import…*, *Export…*.
- **Del** deletes what Properties shows: an operation or a rest pass picked in the
  Browser, a text opened there, a project tool nothing cuts with, a library tool, machine
  or style (as its *Delete*: the library has no undo, its file keeps a `.bak`), or else what is selected on the canvas (drawn shapes, or a
  text, a picture or a DXF as a whole). Parts and setups take their operations with them,
  so they are deleted only from their right-click menu. **Ctrl+Z** brings anything back.
- **The triangle** opens and closes a folder, and so does a click on a plain folder like
  *Tools*.

**The eye** hides a DXF, layer, picture or kind of drawn shape on the canvas: it isn't
drawn and can't be clicked. **Hidden shapes are still cut.** **Alt+click** a layer's eye
to show only the layers of that name, in every DXF, picture, text and kind of drawn
shape; Alt+click it again to show every layer. A layer's right-click menu has the same,
*Show only this layer* and *Show all layers*.

**The tick** in front of an operation, a part or an instance turns it on or off. One that is
off isn't in the program, and its row is dimmed; a part that is off takes its operations and
instances with it.

**The active part** is in bold, marked *active*. New operations from the ribbon go into
it, whatever is open. Its name is also in the status bar.

**On an operation's row:**
- **Right end:** its tool, and how many hidden contours it cuts ("3 hidden · T1").
- **A red dot** marks a problem.
- **Hover** the row for its kind, its geometry, its depths, its time once generated and
  its first problem.
- **Drag** the row onto another to move it there, or onto a part to move it to the end of
  that part.

**Drag a library tool** onto the project's *Tools* to copy it into the project.

## The canvas

The canvas shows the stock, the drawing and the toolpath on a soft gradient. It follows the
colour theme: dark, or light grey.

- **Two kinds of space, a tab each,** along the canvas's top left. *Drawing* has a pencil
  and the app's green when shown; a setup's tab has a board (a back the turn-over mark)
  and its own teal, underlined while another space is shown. When the canvas is too narrow
  for every name, the tabs not shown keep only their icon (hover for the name):
  - **Drawing:** every part's shapes where they are drawn, to draw and change. The part
    you work on is in full colour, the others dimmed (still clicked and edited; clicking
    one makes its part the active one). The toolpath is that part's, where it is drawn.
    When the part is cut where it is drawn, its board shows faintly behind it, to draw
    against; no instances are shown here.
  - **A tab per setup** ("Setup 1", a back "Setup 2 (back)"): its board with its name
    above it, and every
    [instance](drawings/instances.md) on it drawn where it is cut, with its badge
    (`Side #2`, and a mirror mark when mirrored) and the setup's toolpath. No drawn shapes: here you place, turn, copy and
    [nest](drawings/nesting.md) the instances. Double-click an instance to open its part
    in *Drawing*. Drag a part's row from the Browser onto the board to place it there
    again. Right-click empty canvas for the setup's own menu, as on its Browser row:
    export it, face or nest its board, a new part or setup, its back side. The other setups lie beside the board as before.
  - **+** adds a setup.
  - **What you select picks the tab:** a part, an operation, a shape, a text or a
    picture shows *Drawing*; a setup, its stock, its work zero or an instance shows that
    setup's tab. The project and the tools leave the tab as it is. A drawing tool (or its
    key) started from a setup's tab goes to *Drawing* first.
  - **Each space keeps its own view:** zoom into a corner of the drawing, look at the
    boards, and coming back finds the corner as you left it. The setups' tabs share one
    view: their boards lie in one row that stays put, whichever is active.
  - **A simple project,** one board with each part on it once where drawn, looks the same
    in both: projects open on *Drawing*, and you can draw, add operations, generate and
    export without leaving it.

- **The grid** lies on the stock top, in top view and in 3D.
  - Its fine lines are where clicks snap while drawing. A stronger line comes every ten.
  - It follows the zoom, and the status bar gives its step ("grid 5 mm").
  - **G** or *View > Show grid* hides it, and Chipload remembers that.
  - **F9**, the **Snap** button or *View > Snap to grid and shapes* turns snapping to the
    grid and the drawing off and on ([snapping](drawings/shapes.md#snapping)).
- **Rulers** run along the canvas's top (X) and left (Y) edges in top view, in drawing
  coordinates (0 at the drawing origin, as the shapes' *Position* fields), in mm or inches
  as the app shows lengths; the unit is in their corner.
  - Their ticks fall on the grid's lines, and the stronger lines are numbered.
  - The cursor's place is marked on both.
  - *View > Show rulers* hides them, and Chipload remembers that.
- **The axes:** a red line along X and a green one along Y run through the program's zero.
  Short thick strokes point the positive way, and in 3D a blue one points up Z. In top view
  a round handle sits at their foot: click it to select the
  [work zero](concepts/stock.md#work-zero), then drag it.
- **Edit and Simulate:** the canvas works in one of two modes.
  - **Edit** (projects open in it) is the drawing board: the drawing and the toolpath's
    lines; selecting, box selection, drawing, handles, tabs and start points.
  - **Simulate** (the switch's **Simulate** half, *View > Simulate* or F6) shows the
    [simulated stock](checking/simulation.md) and the playback slider. The canvas is then
    a viewer: a drag pans (in 3D it orbits) and never selects; a click on an operation's
    number opens it. Properties stay editable: change a depth and watch the cut change. A
    blue frame round the canvas says you are in Simulate.
  - **The switch**, first on the navigation bar: **Edit | Simulate**, the mode you are in
    filled.
  - Starting a drawing or editing tool, or selecting something in the Browser, goes back to
    Edit. F6 or **Edit** does too.
  - **Each mode keeps its own view:** top or 3D, the toolpath, the drawing and the pictures
    as you left them there. The first time, Simulate starts in 3D with only the
    simulation shown (the toolpath, drawing and pictures hidden).
- **The navigation bar** floats at the bottom, each button an icon over its name:
  - the mode: **Edit | Simulate** (F6 switches);
  - how you look: **Measure** (M), **Fit** (F), **Top** (T) and **3D**. When the canvas changes size (the
    window, or a panel opening or folding), a fitted view is fitted again, and a view you
    zoomed or moved keeps showing the same area;
  - what is shown: **Toolpath**, **Drawing** (in Simulate; Edit always shows the drawing),
    **Images** and **Grid** (G). What the toolpath is of follows the tab: *Drawing*
    shows [that part alone](operations/parts.md), where it is drawn; a setup's tab every
    instance on its board.
  - When the canvas is too narrow for the names, the buttons show only their icons; hover
    over one to see its name.
- **Drawing off** (in Simulate) hides the drawing's contours, to see the simulated stock or
  the toolpath alone. Back in Edit the drawing shows again.
- **The corner:**
  - In 3D, the top right corner has a cube that turns with the view. Click a face (TOP,
    FRONT, RIGHT, BACK, LEFT) to look straight at it.
  - In top view, the corner has an X–Y sign instead.
- **The toolpath's numbers:** each operation's first plunge has a circle and the
  operation's number. Click it to open that operation.
- **The legend** (bottom left) explains the colours.
- **The mouse:** the wheel zooms. In Edit, in top view, on *Drawing*, a left drag on empty canvas
  selects with a box: from left to right it takes what lies wholly inside, from right to left also what
  it touches; Shift adds to the selection, Ctrl adds or takes out. A left drag on a drawn
  shape [moves it](drawings/shapes.md#editing). To pan, drag with the right or middle
  button, or hold Space and drag (the way on a touchpad; the status bar's hint starts with
  it). In 3D, a left drag orbits: the model turns with the mouse, about the point of the board where the drag starts (or the middle of the window when you start off the board), so what you are looking at stays in view. To have a left-right
drag move the view round the model instead, tick *View > Reverse left-right orbit in 3D*. In Simulate a left drag pans (in 3D it orbits). On a
  touchpad, a two-finger scroll or a pinch zooms.

![The canvas in 3D: the simulated stock on the grid, the cube in the corner and the
navigation bar](images/simulation-3d.png)

## Properties

The **Properties** panel on the right shows what is open, under a title:
- **Machine:** the machine and its post.
- **A setup:** its name, whether it is cut (with several) and its parts.
- **Stock:** the setup's board, its thickness, size and margin, and its material.
- **Work zero:** the stock's corners and centre to click, the drawing origin, its position
  and Z zero.
- **Preferences:** the settings folder, whether a [setup sheet](checking/sheet.md) is
  written with the G-code, updating the toolpath automatically, the units (mm or inch), the
  colour theme, the language and whether to check for [new versions](install.md#new-versions).
- **A post-processor:** its name, files, extension, decimals, arcs and tool changes.
- **Tools:** every tool, with *Add from library…* and *New tool*; **a tool** alone, with
  how it stands to the library tool it came from, *Save to library* and *Remove tool*.
- **A library tool or machine:** its values, with *Save* and *Revert* while it has changes.
- **A DXF:** its file, units and size, its [position and scale](drawings/placement.md),
  *Update from a DXF…* and *Remove*.
- **A picture:** its width, lower-left corner and layer. A change applies when you finish
  the edit, and traces the picture again. *Trace settings…* opens its
  [window](drawings/images.md).
- **A part:** its name, on or off, and its [instances](drawings/instances.md).
- **An instance:** on or off, its mirror, its rotation and how far it is moved.
- **An operation:** its settings, under its kind and number ("Pocket · Operation 1"): its
  name, shapes, tool and side, then its sections (*Cut*, *Feeds*, *Holding*, …) folded,
  each with what it holds in a few words beside its title. Click a title to open it; it
  stays open. A section with a problem opens by itself.

**Properties shows one thing at a time:** the item you clicked in the Browser (Machine,
an operation, a tool, a part, a DXF or picture), or what you picked on the canvas, never
both. A new project, empty or imported, starts on its setup: its stock's thickness first,
ready to type, then its material, then the rest. Picking on the canvas (a click, a box, a layer from the right-click menu or the
Browser, a shape just drawn) shows the **Selection**:
- what is selected, by contour number;
- a drawn shape's exact values, to edit, and the tools for the selection (align, arrays,
  construction);
- *Copy as selector*, which copies the selection as JSON for a project file (also under
  *Edit*, and Ctrl+Shift+C).

The selection stays on the canvas when you open something else. An operation's *Use
selection* button counts it ("Use selection (3)") and takes it as the operation's geometry.
With nothing picked, Properties says how to pick something.

![Properties: a drawn polyline selected, with its points, above the project's settings](images/properties.png)

## The Report

The **Report** says what the last action did: its result first, green, amber or red, then
any warnings, each opening its operation when clicked. After a generate, the time table
follows: the total (hover it for what the estimate leaves out) and a line for each part,
operation and file. Everything else, such as the cut outline, notes about operations,
where the work zero is and the drawing's facts, is under **Details**, closed at first and
kept open once you open it. A drawing whose import had issues shows its facts on their
own, open.

## Arranging the panels

The **Browser**, **Properties**, **Shapes** (the [shape library](drawings/shape-library.md))
and the **Report** are panels round the canvas, each with a tab. At the start, the Browser
is on the left, Properties and Shapes are two tabs on the right, and the Report is folded
along the bottom. Arrange them as suits you:

- **Tabs together:** drag a panel's tab onto another panel's tabs. Its tab joins theirs,
  and a click on a tab brings it to the front.
- **Side by side or stacked:** drag a tab onto a panel's edge: left, right, above or below.
  It splits that panel, for example Shapes under Properties to see both at once. Dropped on
  the canvas's edge, it becomes a panel along that side of the window. Dropped on the
  canvas's middle, it goes beside the canvas: the canvas is always a canvas of its own.
- **Sizes:** drag the line between two panels. The Properties panel works down to about 250
  pixels: its labels and fields get narrower, a button or a note beside a field moves under
  it, and a long section summary ends in "…". Narrower than that, it scrolls sideways.
- **Folding:** the triangle at the left of a panel's tabs folds it to its tab bar, and
  opens it again. The Report starts folded; a warning or an error opens it, and folded,
  its tab shows how many warnings it holds.
- **Closing:** the × on a tab closes the panel. *View > Panels* lists them all with a tick
  for those open: tick one to open it again where it goes at the start.
- **The largest canvas:** **P** hides every panel, and brings them back as they were. Also
  *View > Hide the panels*.
- **Back to the start:** *View > Panels > Reset layout*.

The arrangement is kept for the next start, the same for every project, in `layout.json`
in your [settings folder](install.md#your-settings). Should that file not be readable (one
from a newer Chipload, say), the panels start as they do at first, the status bar says so,
and the file is left as it is until you arrange the panels again.

