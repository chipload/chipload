# Setup sheet

With the G-code, Chipload writes a **setup sheet** for the operator: an HTML page next to
it with the program's name, `part.html` beside `part.nc`. With a file per tool, each file
gets its copy (`part-1-T1.html`, `part-2-T2.html`, the same sheet), so LinuxCNC's *Setup*
tab (QtDragon and others) shows it beside whichever program is loaded. Open it in a
browser, or print it. It holds:

- **Time:** the estimated cycle time.
- **Stock and zero:** the stock's size and thickness, where X0 Y0 and Z0 are, and the
  instances. With several [parts](../operations/parts.md), each part with its instances. Which
  parts are cut [mirrored](../operations/parts.md#mirrored-parts), and for an
  [inlay's plug](../operations/vcarve.md#inlays) how to glue it into its pocket and take its
  back off.
- **A top view:** the stock, the part, each file's or tool's cuts, the tabs, and the X0
  Y0 mark.
- **Files and tools in order:** for each file or tool change, the tool to put in, the
  operations it cuts, and the time.
- **Operations:**
  - with several parts, under each part's name;
  - their kind, side and direction;
  - their depths and passes;
  - feeds with the chip load;
  - entry, tabs and time.
- **Watch out:** every warning and check warning.
- **Turn the board over**, on a back side's sheet ([Setups](../concepts/setups.md#the-back-side-experimental)):
  how to turn the board and put it back in place; its picture shows the board as it lies,
  back face up.

The sheet is written:
- in the app, by *File > Export G-code* when *Preferences > Setup sheet*
  in the Browser is on (the default; it applies to every project);
- on the command line, by `chipload run` unless you add `--no-sheet`;
- alone, by `chipload sheet part.chipload -o sheet.html`.

Its lengths and feeds are in the app's [units](../concepts/units.md#mm-or-inches-on-screen)
(the command line writes mm). When the machine's G-code is in inches, the top of the
sheet says so: *G-code in inches (G20)*.

Its words are in the app's [language](../languages.md); the command line writes English
unless you add `--lang de` to `chipload sheet` (or `--sheet-lang de` to `chipload run`;
also `fr`, `es`, `it`, `sv`). Names, numbers and the G-code are never translated.
