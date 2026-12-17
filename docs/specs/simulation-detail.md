# Spec: the simulation's detail

Status: **approved** (2026-12-17, the user: "go ahead as recommended"), built. Issue #28 (Madaa): "Is it possible to increase
the resolution in the simulation tool, or let the user choose the resolution that suits
them?"

As built:
- **Measured** (release; `fine_detail_timing`, `frame_with_patch_timing`, both ignored
  tests): on a 1500 × 3000 board with 15 000 moves, Normal (2 mm, 750 × 1500) takes 80 ms
  and Fine (0.54 mm, 2778 × 5556) 830 ms. That is ten times as long, not four: Normal's
  fixed steps leave a big board well under 4 million cells. The hover and the guide say
  "up to about ten times".
- **§3, the frame cost:** a 250 000-cell surface already took 45 ms a frame. A patch
  would have added its cells on top (87 ms). So the 3D mesh now leaves out quads that are
  off the screen. Zoomed in with a patch: 49 ms. Zoomed in without one: 11 ms, faster
  than before.
- **§3, turned over:** turning the whole Fine grid took 185 ms each time the view came to
  rest. The patch now crops first and turns only the crop
  (`Simulation::cropped_turned`), which takes 9 ms. A test checks that this equals
  cropping the turned board.
- **§2, the report:** the level is its own indented line under the numbers, *Detail:
  fine*, so the pipeline's numbers line stays as it is.
- **§3, the patch:** building one takes under 1 ms (300 × 200 mm at 0.54 mm cells).

Builds on docs/specs/simulation.md (decision 2 there: "A GUI setting can follow if the
automatic one proves too coarse") and docs/specs/playback.md. Display only: nothing here
changes a toolpath, the G-code or the project file.

## 1. What limits the detail today

Two grids, each with its own budget:

| | Budget | 600 × 400 board | 1500 × 3000 board |
|---|---|---|---|
| **Simulation grid** (top view picture, numbers): the smallest of 0.1, 0.2, 0.25, 0.5, 1, 2 mm that keeps it at 4 million cells | 4 M cells | 0.25 mm | 2 mm |
| **3D surface:** the simulation grid coarsened by a whole factor, each cell the lowest of those it covers | 250 000 cells | 1 mm | 6 mm |

Madaa's board is 1500 × 3000, and Simulate starts in 3D. So the 6 mm cells of the 3D
surface are most of what looked coarse, more than the 2 mm simulation cells. The top view
already shows every simulation cell. The CLI can pick a cell size (`simulate --cell`); the
window can't.

The 3D surface is projected, sorted and drawn again every frame on the CPU (egui meshes, no
3D engine), so raising its budget makes every frame slower.

## 2. A detail setting: Normal and Fine (decisions 1, 2, 3)

- **Normal:** the cell sizes used today, unchanged.
- **Fine:** the smallest cell size that keeps the grid at 16 million cells (`MAX_CELLS`,
  the most a chosen `--cell` may make today). It is rounded up to 0.01 mm and is never
  under 0.05 mm (`MIN_CELL_MM`) or over Normal's size.

| Board | Normal | Fine |
|---|---|---|
| 200 × 200 | 0.1 mm | 0.05 mm |
| 600 × 400 | 0.25 mm | 0.13 mm |
| 1220 × 2440 | 2 mm | 0.44 mm |
| 1500 × 3000 | 2 mm | 0.54 mm |

- **Cost:** up to four times the cells of Normal's budget, so the simulation takes longer
  (measured: up to ten times, see As built). Measured for playback: 0.6 s for a 600 × 400 board at Normal, so about 2.5 s at
  Fine. It runs in the background with its progress bar, as now. Memory: 8 bytes a cell
  (top and floor heights), 128 MB at 16 million cells, twice that for a back setup cut on
  its front's result. Playback's history is kept on the 3D surface's grid, so Fine doesn't
  make it bigger.
- **Where:** *View > Simulation detail > Normal / Fine*, two radio items, with a hover that
  explains the cost ("Finer cells: up to four times as long to simulate"). The report's
  simulation numbers already give the cell size and gain the level, e.g. "Cells 0.54 mm
  (fine)".
- **Remembered** in the app settings (`sim_detail`: `"normal"` or `"fine"`, optional,
  missing: normal; no format bump, as with `snap`). It's how this computer should
  simulate, not part of the project.
- **Changing it** while in Simulate starts a new simulation at once. In Edit, the next
  simulation uses it.

## 3. The 3D surface follows the view (decision 4)

The 3D budget (250 000 cells) stays the same, but it is spent where you're looking:

- When the 3D view has been still for 0.3 s (no turning, panning or zooming) and shows only
  part of the board, a **detail patch** is built:
  - its area is the part of the board on screen, plus a tenth of its size on each side,
    clipped to the board. That part is the box round the screen's corners projected onto
    the stock top and the stock bottom.
  - its cells come from the simulation grid, coarsened by the smallest whole factor that
    keeps the patch within 250 000 cells (the lowest height of the cells each one covers,
    as now), but never coarser than the whole board's surface.
- **Drawn:** the coarse whole-board surface, without its cells that lie wholly inside the
  patch, and the patch, sorted together far to near as now. Where the two meet, there may
  be a small step one coarse cell wide.
- **While the view moves**, the last patch stays where it is on the board, and the coarse
  surface shows the rest. A new patch replaces it once the view is still again. Zooming
  out until the whole board is on screen drops the patch.
- Building a patch reads at most the 16 million cells of the simulation grid once, a few
  milliseconds, on the main thread. It is not repeated while the view is unchanged.
- **Not used:** for the playback's stock (drawn from the history, as now: the patch is for
  the finished simulation), or when the board is turned over in a two-sided view. The
  patch is built from the turned grid there, as the surface is now.

On a 1500 × 3000 board at Fine, zoomed in until 300 × 200 mm fill the window, the patch
has 0.54 mm cells, against 6 mm today.

## 4. CLI (decision 5)

`chipload simulate part.chipload --detail fine` (or `normal`, the default) uses the same
rule as the window. It conflicts with `--cell`, which still sets the size outright.
`--json` already gives `cell_mm`. The MCP server gets the option with the command, as
always.

## 5. Tests

- **Pipeline:** the Fine cell size for the four boards in §2. It is rounded up to 0.01 mm,
  never under 0.05 mm and never coarser than Normal. Its grid is at most 16 million cells
  at its boundaries (a board whose cell count lands exactly on the budget, and one just
  over). Normal's sizes are unchanged (the existing `auto_cell` tests).
- **Patch (GUI crate, pure function):** the screen's area onto the board, clipped. A patch
  is never coarser than the whole surface. The coarse cells inside it are left out, and
  those outside are kept. With the whole board on screen there is no patch.
- **Window:** *View > Simulation detail > Fine* is remembered in the settings and starts a
  new simulation, whose cell size is Fine's. The report shows "(fine)".
- **CLI:** `--detail fine` gives Fine's cell size. `--detail` together with `--cell` is
  refused.
- **Timing (ignored test, release):** a 1500 × 3000 board at Fine, the simulation's time,
  and one frame's mesh with the patch. The As built section gives the numbers.

## 6. Docs

- **Guide** (docs/book/src/checking/simulation.md): a *Detail* bullet with the setting, what
  it costs, and that zooming in in 3D shows more.
- **Reference:** cli.md regenerated.
- **Texts** in 7 languages: the menu item, the two levels, the hover, the report's level.
- **TODO:** the #28 item.

## 7. Decisions

1. **Two levels, Normal and Fine (16 million cells), not a cell size field.**
   **Recommended**: the right cell size depends on the board, and a level carries over
   from one board to the next. The report shows the size it gave. The CLI's `--cell`
   stays for an exact size. Alternatives: a cell size field in the window (one more number
   to understand, and wrong when the next project's board is bigger); or three levels, the
   third over 16 million cells (more memory than many computers can spare: 64 million
   cells are 512 MB).
2. **In the app settings, not the project.** **Recommended**: it's a matter of how fast
   this computer is, and viewing must not change the project file.
3. **In the View menu, with the level in the report.** **Recommended**: it is set rarely.
   Alternative: a button on the navigation bar, which is full.
4. **The 3D surface follows the view: a detail patch where you look, once the view is
   still.** **Recommended**: the frame cost stays as today, and zooming in shows the full
   detail. Alternative: raise the 3D budget to 1 million cells everywhere. That is simpler,
   but every frame takes about four times as long while turning, and it still gives
   2 to 4 mm on a 1500 × 3000 board.
5. **CLI `simulate --detail normal|fine`.** **Recommended**: the window's rule is usable
   from the CLI first (CLAUDE.md rule 5).
6. **Normal stays exactly as it is.** **Recommended**: no slower simulation for anyone who
   doesn't ask for it, and no changed numbers in existing tests or setup sheets.
