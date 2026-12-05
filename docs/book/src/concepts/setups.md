# Setups

A **setup** is one board clamped once on the machine: its stock, its work zero, and the
parts cut from it. Most projects have one and never need to think about it. A project needs
more when its parts come from more than one board, or from one board clamped more than once:

- a box with sides from 12 mm plywood and a bottom from 6 mm;
- a big sheet whose parts lie far apart, each group with its own zero nearby.

Each setup is a **program of its own**, run on its own, with its own setup sheet: the
operator clamps the board, sets the zero and runs that program, then the next. Chipload never
puts two boards in one program, because re-measuring in the middle of a program is where
crashes come from.

## What a setup holds

- **Its board:** size, thickness, fit, Z zero, max overcut and material, as
  [Stock and work zero](stock.md) describes. A board that fits the drawing fits **its own
  parts**: the shapes its operations cut.
- **Its work zero.**
- **Its parts**, each with its operations and instances ([Parts](../operations/parts.md)).

The drawing, the machine, the tools and the materials are the project's, shared by every
setup: you draw all parts in one drawing, a layer per part, and each setup's board is placed
around its own.

## Running

With one setup the files are named as always (`part.nc`, `part-1-T1.nc`, …). With more, each
file names its setup first: `part-S1.nc`, `part-S2-1-T1.nc`, and each setup's sheet beside
them, named as they are (`part-S2.html`). `run` writes every setup that is on; `--setup N` only one.
`plan`, `sheet` and `simulate` work on the active setup, or the one `--setup N` names.

## In the window

The Browser shows **Parts**, each part with its operations, and **Setups**, each with its
**Stock**, its **Work zero** and the instances cut from it ("Side #2"), with one board
(*Setup 1*) as with several. Drag a part onto a setup to cut it there (with Ctrl, to cut it
there too), an instance onto another to cut it there.

Right-click the project, or the empty space below the Browser's rows, for the project's
menu: **New part** (on the active setup), **Add a setup** (another board: it starts like
the first, empty, and becomes the active one), **Face the board**, **Nest…** and **Nest
again** for the active setup, and **Export all setups…** with two or more. Click a setup for its name, whether it is cut and its parts; right-click it for
what is done to that board: **New part** in it, **Nest…**, **Add the back side**.

Each setup has a tab over the canvas, beside *Drawing* ([the canvas](../window.md#the-canvas)):
its board with its instances where they are cut, no drawn shapes. With two or more, the
setup you click is the **active setup**: it is shown in full colour, generated, simulated
and exported, its board where it is cut. The boards lie in **one row**, in the setups'
order from left to right (50 mm apart; a back right beside its front, 10 mm apart with a
turn-over mark between them); every other setup is a **sheet** in it, its board faint with
the outlines of what is cut from it and its name above. **The row stays put:** click a
sheet, a setup's tab or its Browser row, and that setup becomes the active one where it
lies on screen; only its colours change. Sheets are only drawn beside the board: the project, the G-code
and the setup sheet keep each board where it is. Right-click a part for **Move to setup ▸**. The machine, shared by
every setup, is under **Machine**.

The same menu opens with a right-click on empty canvas in the setup's tab.

Right-click a setup for **Export G-code of this setup…**: it becomes the active setup, is
planned if it isn't shown already, and its program and sheet are written. **Export G-code**
writes the active setup's program, named `-S1`, `-S2` as `run` names them,
with its own sheet. **File › Export all setups…** (also in the *Setups* menu) writes every
setup's programs and sheets at once, as `chipload run` does: each setup is planned and
checked first, and nothing is written unless all of them pass. A setup whose parts still
have operations can't be removed: move them or delete them first.

![Two setups: the 6 mm bottom active, the 12 mm sides a ghost](../images/setups.png)

## On the command line

```sh
chipload setup add box.chipload --name "6 mm bottom" --thickness 6   # empty: place parts on it
chipload setup part box.chipload 2 --to 2        # part 2 is cut from setup 2's board
chipload setup list box.chipload
chipload setup set box.chipload 2 --name "Bottom" --off
chipload setup activate box.chipload 1
chipload setup remove box.chipload 2 --with-parts
chipload set box.chipload setups.1.stock.thickness=6     # a board's values, by path
chipload run box.chipload -o box.nc --setup 2
```

In paths, a setup's board is `setups.N.stock…` and its zero `setups.N.work_zero`, counting
from 0. The older `stock.…` and `machine.work_zero` still work and mean the active setup's.

## Pieces

A setup can also be cut as a puzzle of boards, for a shape larger than your boards: see
[Pieces](pieces.md).

## The back side (experimental)

A setup can be the **back of another**: the same board turned over, for parts cut on both
faces. It shares its front's board and work zero: change the thickness of the front, and the
back follows. A board that fits fits the shapes of both sides.

```sh
chipload setup add sign.chipload --back-of 1 --turn left-right   # "Setup 1 back", with a part
chipload setup add sign.chipload --back-of 1 --pins --zero       # with its dowel holes, 8 mm pins
chipload setup set sign.chipload 2 --turn top-bottom --register corner
chipload setup set sign.chipload 2 --own-board    # a board of its own again, as it is now
```

`--turn` is how the board is turned over: **left-right** about its vertical centre line, or
**top-bottom** about its horizontal one. `--register` is how it is put back in place:
**pins** (dowel pins on the turn axis, the default) or **corner** (pushed into the same
corner of a fence). A board has one back, and a back can't be turned over again. Removing
the front gives its back a board of its own.

You draw the back as seen **from the front**, looking through the board: the back's
shapes lie where they are on the board, and the view, the toolpath and the markers stay the
front's. The back's program is mirrored when it is made, about the board's centre line, so
it cuts those shapes on the turned board. Climb stays climb and inside stays inside on the
back face.

The back's board is as thick as the front leaves it: a surfacing pass on the front makes the
back that much thinner, and its cuts through the stock follow.

Its work zero is the front's, on the board as it lies after turning: a stock corner is the
corner of the turned board in that place, so push the board against the same stops.

### Dowel holes

Pins put the turned board back exactly where it was. `setup dowels` draws two circles on the
layer *dowels*, on the line the board turns about, one at each end just beyond where both
sides cut (an outside profile reaches a tool's width past its outline), and adds a holes operation **Dowel holes** first in the front (after a
surface pass). It cuts them through the board and on into the spoilboard for the pins:

```sh
chipload setup dowels sign.chipload --setup 2 --zero        # 8 mm pins, 8 mm deep
chipload setup dowels sign.chipload --setup 2 --diameter 6 --depth 10
chipload setup dowels sign.chipload --setup 2 --remove      # the operation and its circles
chipload setup dowels sign.chipload --setup 2 --place       # place them again, where they go now
```

The holes stay where they are made: once the front is cut they are drilled, so nothing
moves them by itself. When the board, its margin or the cuts change before then, **Place
again** in the back's form (`--place`) moves the two circles to where they would go now,
clear of both sides' cuts. The operation stays as it is, and a work zero at the first pin
moves with it. When *Generate* is refused because the back cuts into a pin, the report
offers the same: **Place the dowel holes again**.

A back put back by pins whose front has no dowel holes (none, or all switched off) is
warned about, but never stopped: ⚠ beside it in the Browser, *None yet* in its form and in
its front's, a line in the report after generating, and *no dowel holes (warning)* in
`setup list`.

`--zero` puts the front's work zero at the first pin's centre (the bottom one, or the left
one when the board turns top to bottom): a pin lands on itself when the board is turned, so
front and back share it exactly. Pins of 8 mm are the default because a 6 mm end mill bores
them; with a drill of the pins' size in the project, it drills them.

The holes may go deeper than *Max depth below stock*, but only they, and only inside their
circles: the checker knows them from the project and refuses any other cut that deep. A
dowel hole moved off the turn axis is refused, as it would miss its pin on the turned board.

A board fitted round the drawing grows round the holes, its margin beyond each pin, along
the turn axis only: saw it to the size the setup sheet gives. On a board of its own size
the holes are centred between the cuts and the board's edge; when there is less room than
a hole and a millimetre each side, they are made anyway, with a warning, and where to put
them is yours to decide: move them along the axis by hand, or make the board larger. The
pins stand in the board while its back is cut, so the checker refuses a back side's program that comes
within a pin, and a front cut made after the holes that cuts into one is noted, since the
pin would no longer sit firmly. Move the holes along the axis, or place them again.

**Surfacing the back** goes over the pins, edge to edge. That is allowed: a surface pass
on the back may pass over them as deep as it cuts, and no other cut may. Its operation gets
a warning, and the back's setup sheet says to tap the pins down at least that far below the
back face before you start (*Tap the pins down at least 0.5 mm below the back face*).

### The setup sheets

The front's sheet says that a back follows, so the board stays where it is until the front is
done. The back's sheet starts with **Turn the board over**: which way to turn it, the pins to
put in (or the fence corner to push it into, with the size it must have), and its picture
shows the board as it lies on the machine, back face up.

A text carved on the back gets a note: it reads right from the front, where you drew it, so
on the back face it reads mirrored. To have it read right there, explode it (`text
explode`) and mirror its shapes (`shape mirror`).

### In the window

**Two-sided** in the ribbon's WIZARDS group (*Wizards > Two-sided…*) makes the back side
of the active setup in one dialog. So do **Add the back side…** on a setup's right-click,
and *Add the back side* and *Add dowel holes* in a front's form. It asks:

- **Front:** the setup cut first;
- **Turn over:** *Left to right* or *Top to bottom*;
- **Put back by:** *Dowel pins* or *A fence corner*;
- with pins, **Pin diameter** (8 mm), **Into the spoilboard** (8 mm), **Cut with** (a drill
  of the pins' size, else the largest end mill that bores them, or any tool of the project
  or your library, a library tool copied in when you click *Make*) and **Work zero: At the
  first pin** (on).

A picture draws the board, the area both sides cut, the turn axis and the pins. Under it,
for a board fitted round the drawing, the dialog says how much longer the board gets to
hold the pins; for a board of its own size with less room than they need, it warns, and
*Make* still makes them. **Make the back side**
adds the back setup with its part and the dowel holes, as one undo step, and opens the
back's form. Opened on a setup that has a back, it **changes** that back instead: its turn,
how it is put back, and its dowel holes, made again.

The back is a new setup right after its front, "… back", with a part of its own. In the
Browser it is listed under its front, last, with the turn-over icon: the same board, turned
over. Its **Stock** and **Work zero** rows have a lock and say "from" the front: they are
the front's, the zero mirrored across the turn line, set on the front and followed here.
On the canvas the back's zero has a lock beside it and can't be dragged; with the front
active and its zero selected or dragged, the back's zero shows faintly where it lies on
the board, named, so you see both move together. Its form has:

- **Board:** *Its own board*, or *Back of …* any setup that has no back yet;
- **Turn over:** *Left to right* or *Top to bottom*;
- **Put back by:** *Dowel pins* or *A fence corner*;
- **Dowel holes:** with pins, **Add dowel holes** (it opens *Two-sided…*), or the
  operation that cuts them as a link, with **Place again** and **Remove** beside it (the
  operation and its two circles, one undo step).

The front's form has a **Back side** row: *None* with **Add the back side**, or the back as
a link, with its dowel holes.

While a two-sided board is shown, the canvas draws its **turn axis**: a long dashed line
across the board, marked *⟲ Turn axis*, on the line the board turns about, where the dowel
holes go. *View > Show turn axis* hides it.

A back's **Stock** and **Work zero** are its front's: their forms say so, with a button to
open the front's, and how thick the board is after the front's surfacing. On the command
line, `chipload set` refuses a back's `stock` or `work_zero` and names the front's path to
set instead. You pick and edit
the back's shapes in the same view as the front's, where you drew them; only its G-code and
its setup sheet are turned over.

Simulating a back setup shows the whole part: its front cut first, then the back from
below ([Simulation](../checking/simulation.md)).

In Simulate, **Turn over** on the navigation bar makes the other side the active setup:
the back, shown back face up as it lies, or the front again.

This is an experiment (docs/specs/two-sided.md): try it, and say what should change.

