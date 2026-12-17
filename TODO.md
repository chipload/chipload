# TODO

What's planned. Each item gets a spec in `docs/specs/` that is reviewed before it's built
(see `CLAUDE.md`). Pruned 2026-11-20 before 0.39.0 (the user: "prune the todo"): what was
done is in git and in the releases' notes on GitHub, no longer listed here.

## Release 0.45.0 (draft notes, remove after publishing)

Paste above the generated download text, then `---`.

```markdown
## Chipload 0.45.0 "Coves"

Suggestions from Madaa (#21, #25, #28) and Tom (#27), and a whole new language from TonyCandy (#29). Thank you all!

### 简体中文
- **Simplified Chinese**, translated by TonyCandy, a CNC machinist (#29). Chipload follows the computer's language, or choose it in *Edit > Preferences*. The setup sheet comes in Chinese too (`chipload sheet --lang zh`). On Windows the window uses Microsoft YaHei; on Linux, install a Chinese font such as Noto Sans CJK.

### Drawing
- **Cove corners:** a negative radius cuts a corner away with an arc centred on it, a quarter circle at an outside corner and three quarters at an inside one. Type it in *Fillet* (-5, say), in the corner radius of rectangles, polygons and polylines, or on the command line (`--radius -5`). A cove needs straight sides on both sides of the corner.
- **Delete segment:** right-click a segment of a polyline. At an end the polyline gets shorter, in the middle it becomes two, and a closed one opens there. On the command line: `chipload shape delete-segment P 3 --segment 2`.
- **Position by any point:** every shape's form has the 3 × 3 *Position* picker (corners, sides' middles, centre), and its bottom row now shows.
- **Snapping off:** F9, the new *Snap* button beside *Grid*, or *View > Snap to grid and shapes*. Points then go exactly where the pointer is, without holding Alt, which many Linux desktops take for moving windows.

### Simulation
- **Simulation detail:** *View > Simulation detail > Fine* simulates in much finer cells, for example 0.54 mm instead of 2 mm on a 1500 × 3000 mm board. It takes longer. On the command line: `chipload simulate P --detail fine`.
- **Sharper in 3D:** zoom in and hold still for a moment, and the part on screen is drawn in the simulation's own cells. Turning the view is faster when zoomed in, too.

### Machines
- **RichAuto post** (*Machine > Post > RichAuto*): writes every arc that goes up or down as short straight moves, as RichAuto controllers such as the A11 don't move Z on an arc. Flat arcs stay G2/G3.

### Projects
- Projects saved by 0.45.0 open in 0.45.0 or newer (schema 45, for coves). Older projects open as before.
```

## In progress

- **Translations** (docs/specs/translations.md, ADR 0022): the app, its messages and the
  setup sheet in English, German, French, Spanish, Italian, Swedish and Russian (machine-made
  from `crates/chipload-i18n/GLOSSARY.md`; Russian since PR #11), and Simplified Chinese
  (TonyCandy, PR #29; his glossary section and 连接桥 for tabs in PR #30, which also
  checked the texts Claude added). Left:
  - **Native review:** the user reviews Swedish as they use it; German, French, Spanish,
    Italian and Russian are marked *review wanted* (`Language::reviewed`). The translators'
    open suggestions are at the end of the glossary. Everything since 0.31 is machine-made
    in every language, Swedish too. Mark Swedish reviewed once the user has read it.
  - **Still English on purpose:** a DXF's issues as stored in the project (a schema change;
    left unless users ask, 2026-10-25), migration reasons, a library file's rule
    violations, other libraries' texts, a new text's starting word "Text", startup errors
    before the window opens.

## State to remember

- **Releases:** the latest published is 0.44.0 "Flat floors" (2026-12-10, issues #21/#24;
  its guide online), then 0.43.0 "Quick edits" (2026-12-07, issue #21). 0.39.0's tag was moved three times before it built: Windows-only
  test failures, fixed in the tests (a temporary folder made again too soon; clicks at
  pixel positions that Windows' fonts move).
  Built by Actions from a `vX.Y.Z` tag: Linux and Windows x86_64 and ARM64, macOS
  universal, the guide zip, `SHA256SUMS.txt` (docs/releasing.md). Write the third-party
  notices to a temporary file first and copy it over (a stopped `cargo about >` once left
  it empty).
- **The repository is public**, github.com/chipload/chipload, the guide at
  chipload.github.io/chipload (guide-only fixes: a `guide-X.Y.Z-N` tag and
  `packaging/docs/publish-book.sh`). The `gh` token can't comment on issues or pull
  requests; the user posts replies.
- **Windows builds without Actions:** Rust (msvc) and the Build Tools on the Windows side,
  checkout `C:\code\chipload` (docs/releasing.md, *Without GitHub Actions*). Windows text
  widths differ from Linux (Segoe UI).
- **Tested on a real machine:** the GRBL post, on the user's Shapeoko; the LinuxCNC post,
  air-cut by a tester (#17, 2026-12). **Waiting on testers:** the Mach3/4 posts, inch G-code, the macOS, ARM64 Linux and
  Windows builds.
- **Scope** (ADR 0017): a lean power tool, a CamBam replacement for the user's own router,
  powerful but easy; nesting came into scope 2026-11-16.
- **Tests in the sandbox:** process numbers repeat between runs, so a test's temporary
  folder named after the process must be emptied first (done for the CLI tests and the New
  project dialog's).
- **Disk space:** `target/` grows large; `cargo clean` now and then and after a Rust
  update.

## Next, in order

0. **Left from issues #19 and #20** (all else shipped in 0.42.0):
   - words along the sign wizard's oval frame (text-along-shape.md decision 7), later;
   - ~~the A11E post-processor (#20)~~: the `richauto` post, 2026-12-16 (#21);
   - Arabic in the window's text fields: the user tried it, 2026-12-06, and it seemed
     right ("no expert"); a native reader's word would settle it.
0. **Issue #21, second round (Madaa, 2026-12-07):** ~~built~~ 2026-12-08
   (docs/specs/points-and-board-corner.md): *Make editable points* / `shape points`, the
   fillet's radius ready to type, the clicked point marked in the point list, *corner at
   the drawing origin* offered again under *Fixed size*. Typing a line's angle was there
   (`40<120`). Left: his G-code on the RichAuto A11 ("x+/y+ out of soft limit" with
   grbl/mach3, Z stayed up with linuxcnc): the reply asks for his project, G-code, the
   A11's origin and limits, and a lines-only test (helical arcs suspected); the A11E post
   waits on it too. 2026-12-08 his files: the program is in range; the reference that runs
   has CRLF line ends, no comments, no G4, a short header, and (despite its name) no arcs.
   2026-12-09: four test files from his own program (richauto-tests.zip: CRLF; + no
   comments; + no G4; + short header) for him to air-cut in order; then a `richauto` post
   (a line-ending setting in post configs if CRLF matters). 2026-12-10 his air cuts: no
   change; his new reference ramps with G1 Z and has flat G2 only: the A11 doesn't move Z
   on an arc. ~~`richauto` post~~ built 2026-12-16 (docs/specs/richauto-post.md:
   `helical_arcs = false` writes ramps as lines); Madaa to air-cut it. Then: pausing a
   program to a restart point on the A11 (his GRBL program exited instead).
0. **Issue #24 (Tom, 2026-12-08):** V-carve between letters and an outline (raised letters):
   it works with a group. ~~The text Ctrl+clicked with an ellipse named letters by id~~ fixed
   2026-12-09 (docs/specs/texts-with-shapes.md: grouped for the operation, a profile of
   letters or traced shapes one profile with its side to choose, CLI never writes a project
   that won't load, the window never adds an unsaveable operation). Floor passes of a
   V-carve run already go together (guide says so now). The V-bit clears what the floor
   pass leaves in rings 0.05 mm ridge apart (docs/specs/vcarve-floor-cleanup.md, built
   2026-12-09, not pushed); Tom to try.
0. **Issues triaged 2026-12-16** (the user: "go ahead as recommended"): ~~#21 RichAuto
   post~~ built; ~~#27 snapping off without Alt~~ built (docs/specs/snap-toggle.md: F9,
   Snap button, View menu; Linux desktops take Alt+click). Next: the small drawing items,
   spec docs/specs/coves-segments-anchors.md approved (the user: "go ahead as
   recommended"): ~~the anchor picker in every form, its hidden third row~~ built;
   ~~#25 Delete segment~~ built; ~~#28 cove corners as negative radii (schema 45)~~
   built; pushed 2026-12-17, replies posted on #25/#28. ~~The simulation's detail in the window (#28)~~
   built (docs/specs/simulation-detail.md: View > Simulation detail Normal/Fine, `simulate
   --detail`, a 3D detail patch where you look, off-screen quads culled); pushed 2026-12-17,
   reply posted on #28 (close it after the release). #26 (import any G-code to simulate) declined as
   out of scope (CAMotics does it). #23 Chinese: PR #29 merged 2026-12-17 with the texts added since, checked by Tony in PR #30 (glossary, 连接桥); .ttc font collections load (YaHei, Noto CJK).
0. **A flaky window test** (CI on Linux, 2026-12-05, run of 98b2e3b): `the_tabs_switch_
   spaces_and_a_double_click_opens_an_instances_part` once saw the Drawing tab's click
   leave the setup space (spaces.rs:180); passed on the next runs and 40 times locally.
   Look at it if it fails again.
0. **Parked from issue #17** (all else shipped in 0.41.0): the tool library as a list
   with a side panel; Tom: "leave the tool library as it is for now", he'll say when many
   tools make it a problem. Perhaps later: the oval frame as tangent arcs (biarcs).
0. **From the capability review** (2026-11-22, the user: "Do 1, 2 and 4"), specs approved:
   - ~~single-line text~~ built 2026-11-22 (docs/specs/single-line-text.md), pushed, for
     the user to try;
   - ~~more post-processors~~ built 2026-11-22 (docs/specs/more-posts.md): MASSO, Centroid
     Acorn, controllers named; UCCNC waits for a manual that says how it reads I and J and
     its units (§8);
   - ~~signs from a list~~ built 2026-11-22 (docs/specs/batch-signs.md), pushed; from the
     user's testing 2026-11-23: the preview is drawn on a thread of its own, so typing never
     waits (a list's only draws the signs), the list's format stays shown under it, and long lists are quick (a frame's
     box no longer chains the whole drawing; nesting tests boxes before polylines: 100
     signs 15 s → 1 s);
   - ~~*New* with a project open shows the start screen's choices~~ (the user, 2026-11-23),
     cancellable back to the project; New sign after *Don't save* now opens the sign;
   - ~~a polyline closed by another lost its handles~~ (the user, 2026-11-23): the clicked
     shape of a chained outline is the one edited;
   - ~~*Make sign* on a thread of its own~~ (2026-11-23): the dialog says it is being made,
     the window never stops; refused, the dialog stays open;
   - ~~nesting overflow after raising counts step by step~~ (the user, 2026-11-23): a
     part's count covers every board of its stock, so what went to Setup 2 is counted and
     Setup 2 fills before a new board is made;
   - **Layers for drawn shapes** (the user, 2026-11-23): layers feel strange for our own
     shapes; rather a flat list, an exploded DXF becoming shapes. To talk about.
   - ~~`op remove`, `op duplicate`, `op move`~~ on the command line (found missing while
     building; the window had them), 2026-11-22, the rules in `chipload_pipeline::operations`.
1. **Drawing, step 2** (the review of the drawing tools, 2026-11-18; docs/specs/
   drawing-improvements.md), in this order:
   - ~~fillet and chamfer at line-arc corners and between two shapes~~ built 2026-11-21
     (docs/specs/fillet-between-shapes.md, schema 43), pushed, for the user to try;
   - ~~arcs while drawing a polyline~~ built 2026-11-21 (docs/specs/polyline-tangent-arcs.md),
     pushed, for the user to try;
   - ~~text on an arc~~ built 2026-11-21 (docs/specs/text-on-arc.md, the sign wizard's
     round words too), pushed, for the user to try;
   - ~~scale by reference and stretching in X and Y~~ built 2026-11-22
     (docs/specs/scale-and-stretch.md), pushed;
   - spline to polyline (explode), joining open splines, their end tangents;
   - extending arc ends along their circle;
   - an arc's form by centre, radius and angles when a polyline is one arc;
   - snaps: a "from" base point, tracking along a line, a line tangent to two circles;
   - lengths on the canvas for arcs, angles and polygon sides;
   - copies along a path;
   - named values (the drawing roadmap's phase 4; schema).
2. **DXF shapes in the Browser, and warnings that lead to their shape** (the user,
   2026-11-03): a layer opens to one row per shape (kind, size, open or closed, a warning
   mark); a click selects it on the canvas; a Report line about a shape selects it; rows
   that stay fast with thousands of shapes. Spec first.
3. **The walk again:** drive the usual jobs headless (a DXF part with tabs and pockets, a
   V-carved sign, a sheet of instances; now also one drawn from scratch) and count the
   edits and clicks; each that remains becomes an item here.
4. **V-carve: reviewed 2026-11-22** (safety). Sound: every centre-line move and wall is
   verified against the real outline before use; validation holds at every boundary tried
   (zero depth, start at or below end, passes 0/100+, step down, tip >= diameter, angle 0 and
   near 180, depth past the overcut); the cone caps the depth; the floor pass is a checked
   pocket; rapids sideways only at safe Z. New: a property test of the moves as written
   (joined through grooves, in passes, flat tips, small bits, plugs), not only the planned
   paths: no gouge in 1,000 random cases. Its four findings fixed the same day (the user:
   "Go ahead"): the passes share the depth the carve goes to, not the end depth (a fact
   says so); the depth checked against the stock is the planned deepest (with a floor pass
   on wide strokes, the end depth), no longer the end depth; a new V-carve starts at the
   bit's cone depth, at most half the stock; a loop of the centre line starts at its
   shallowest point (a ring of even width still goes in at nearly full depth: a ramp
   along the loop could come later).
5. **V-carve, Ignore kinks by segment length too** (the user, 2026-11-02): a corner whose
   adjoining segments are short ignored at any angle. Spec first (the review is done).
6. **First-run setup:** on the first start, ask for the machine's travel and the first tool.
   A new project without a library now has a travel and a centre-cutting tool (2026-11-20),
   so this is about the user's own values, not the warnings.
7. **Laser and plasma: parked** (2026-11-22, the user). The claim is dropped from CLAUDE.md;
   docs/specs/laser-and-plasma.md is kept for when it comes back.
8. **Leftovers of what was built** (each small; do when it comes up):
   - drawing: the dashed line from a rounded corner's handle to its arc
     (polyline-radii.md §4); a true SPLINE in DXF export (an R2000 writer) or control-point
     splines, if wanted;
   - instances: snapping to the board's corners and to other instances while moved or
     dropped (drawing-and-setup-spaces.md §4); the "too large for any board" mark kept
     only for the session (nest-overflow-and-all.md §6);
   - nesting (nesting.md §11): small parts in holes, `dxf export --as-cut`, a front and back
     nested together; an odd nest on a tall board, waiting for the user's project;
   - pieces: dragging a seam in the view, `plan --piece`;
   - flutes: a marker at each flute's start end; moulding: a step in the relief wizard,
     different ends, linking passes;
   - reliefs: a time estimate in the wizard, dropping a file on it, the board's size in
     step 3; simplifying a large model; an end-mill pass for a wide flat;
   - signs: a second sign beside the first.
9. **Small follow-ups:**
   - Large files and functions (aim: files under 1,000 lines, one job per function). Left
     over 1,000 lines: `app/compass.rs`, `simulate.rs`, `app/modify.rs`, `app/menu.rs`,
     `new_ops.rs`, `pieces.rs`, `relief.rs`, the job's `models/project.rs` and
     `models/shapes.rs`, the checker's `lib.rs`, `app/sources.rs`, `vcarve.rs`, `lap.rs`,
     `pipeline/nest.rs`, and the test files `cli/tests/cli.rs`, `job/tests/jobs.rs`,
     `pipeline/tests/pipeline.rs`, `toolpath/tests/pocket.rs`. How: code moved as is (one
     commit per file, golden files untouched); a split file re-exports its public paths;
     the window's methods in `impl ChiploadApp` blocks by topic; tests in `foo/tests.rs`;
     GUI texts stay literal `t!(ui, "id")` calls.
   - Drop `stock.origin` bottom-left/center from the format, if the user wants it
     (docs/specs/job-settings-layout.md).
   - Image fuzzing is slow (38 inputs a second with arcs and centre lines): find which
     pictures are slow and whether a user could hit it.
   - A JSON Schema for `styles.json`, as the other library files have.
   - The window test `the_tabs_switch_spaces_and_a_double_click_opens_an_instances_part`
     is skipped on Windows: its clicks at pixel positions missed there in the release
     build (Windows' fonts lay the headless window out otherwise; 2026-11-20). Make it
     independent of the layout (click the tabs through their accessibility nodes, find a
     clear point on the instance from the window's own rects), then run it there again.
10. **Later, the user's ideas**, each with its own spec:
    - **STEP import** (2026-10-30): a STEP file seen from a chosen side, its edges as lines
      and arcs, faces square to the view as outlines at their depth. Needs an ADR for the
      reader.
    - **Designs and parameters** (docs/specs/designs.md, parameters.md; a box maker with
      finger joints first): on hold by the user.
    - **A full library panel:** tools and machines beside shapes, now that panels dock.
    - **A chip-load warning per tool:** a range per tool and an amber warning. Ask whether
      it is still wanted.
    - **Chipload in the browser** (docs/specs/web.md): the libraries compile for wasm32
      (checked in CI); the browser app waits (the user, 2026-10-17).

## Ideas, not planned

- **Profiles:** a separate finishing feed; rest passes for profiles, if missed.
- **Pockets:** dogbones with rest passes; a finishing pass with a tool of its own
  (pocket-finish.md decision 1), if wanted.
- **Holes** (docs/specs/holes.md §9): canned cycles G81/G83 as a post option, DXF points as
  hole centres, a clearance for a fit, dwell, chip-breaking pecks, V-bit chamfers,
  counterbores in one operation.
- **Simulation:** comparing with the design (gouges), holders and flute length; a G-code
  panel with the current line during playback.
- **Copy imported shapes** (as drawn polylines); today only drawn shapes copy.
- **A traced outline that crosses itself** (the user, 2026-11-15: a prism of a traced
  picture was refused; not reproduced yet, the user will): a tracer bug to fix with the
  picture; perhaps skip crossing outlines with a warning instead of refusing the operation.
- **A bug-report bundle.**
- **A fixed pin station for two-sided batch work** (the user, 2026-11-10): pin diameter,
  spacing and direction in the machine profile; *drilled for this job* or *the machine's
  station* in *Two-sided…*. Spec when someone works that way.
- **Touchpad scrolling** (offered, not asked for): a preference where a two-finger scroll
  moves the view and a pinch zooms.
- **Cutting data, not now** (docs/specs/cutting-data.md §10): faster feeds at a light
  stepover, the higher load in a ring's inside corners, a tool's flute length, the rows
  copied into a project's tools.
- **Voronoi elsewhere:** whether the segment Voronoi diagram (ADR 0015) can make pocket
  clearing, narrow-part checks or distance queries faster or more robust.
- **Sliding tiles:** one long board slid between tiles on pins (docs/specs/sliding-tiles.md,
  parked).
