# Tool library

Your tools, kept between projects in `tools.json` in your [settings folder](../install.md#your-settings).
A project **copies** the tools it uses, so its G-code never depends on the library: it cuts
the same on another computer, or after you change the library.

## In the app

Your tools are under **Library > Tools** at the top of the [Browser](../window.md#the-browser). **Library** on the ribbon opens it, as does *Library > Tool library*.
- **The tools are listed by number** ("T2001 6 mm 2F"), so tools you number by kind
  (drills 1xxx, end mills 2xxx, …) stand together.
- **Click a tool** to edit it in Properties. Changes are a draft, marked *unsaved* in the
  Browser, until you press **Save**; **Revert** drops them.
- **Drag a tool** onto the project's *Tools* (or right-click it > *Add to project*) to copy it
  into the project.
- **Right-click** a tool for *Make default* (new projects start with it) and *Delete*, or
  *Library > Tools* for *New tool*, *Import…* and *Export…*.

![Library > Tools in the Browser, a library tool in Properties, and the project's tool T3
linked to it](../images/library.png)

### Project tools and the library

Each project tool remembers the library tool it was copied from, by an id that stays when
the library tool is renamed. Its row in the Browser shows that tool's name ("← 6 mm 2F").
In its properties, **Library tool** names it in a dropdown, with a line under it that says
how they stand:

| It says | Meaning | You can |
|---|---|---|
| same as in your library | same values | nothing to do |
| differs from your library: rpm 18000 -> 16000 | one of them was changed | *Update from library* (copies the library's values into the project), or *Save to library* (the other way) |
| library tool "6 mm 2F" is not in your library | deleted there, or the project comes from another computer | *Save to library…* under a name |
| not from your library | made in the project | *Save to library…* under a name |

- **Pick another tool in the dropdown** to give the project tool its values.
- **⋯** beside it: *Save as new…* keeps the project tool's values under another name;
  *Show in library* opens the library tool.
- A new operation gets the library tool's [cutting data](#cutting-data) while the project
  tool still has the library tool's values.
- **After you change a library tool**, its properties list the open project's copies that
  now differ ("T3 in this project differs: diameter 6 mm -> 6.35 mm"), each with **Update in
  this project**.
- **When you open a project**, the report lists each tool that differs from its library
  tool; click a line to open the tool, or **Update all from library** (also in the
  right-click menu of the project's *Tools*, and on the Tools page). Nothing changes
  until you choose: a project keeps the tools it was made with, so a proven job cuts as it
  did.
- A spindle speed that the setup's [material](materials.md) set from the tool's cutting data
  is not a difference, and updating keeps it.

## What a tool has

The project tool's values ([Tools and tool changes](../concepts/tools.md)), plus:
- **Name:** how you find it, e.g. "6 mm 2F upcut".
- **Tool number:** the id it gets in a project, when that number is free there.
- **Flutes:** used for the [chip load](../checking/time.md#chip-load).
- **Cutting data** (optional): your own feeds and step downs, one row per
  [material](materials.md). See below.

## Cutting data

How hard a bit can work depends on how wide it cuts. A **slot**, the full width of the bit,
loads it most: a profile through the stock, a follow path, a V-carve, a bore, and a
pocket's first ring at each depth. A cut at a **stepover**, the rest of a pocket's rings
and a surface, takes only part of the width, so it can go deeper at once. So a row of cutting
data has two sets of values:

| | |
|---|---|
| **Spindle speed** | the speed the row is for; *The tool's* when it's the tool's own |
| **Plunge feed** | going straight down, and drilling |
| **Slot feed**, **Slot step down** | full-width cuts |
| **Clearing feed**, **Clearing step down**, **Stepover** | cuts at a stepover |

There is one row per material you cut with the tool, and one for **Any material**, used
without a material or for a material the tool has no row for. In the tool's properties,
**Cutting data** lists the rows, each folded to a summary (*slot 1500 / 2.5 · clearing
1800 / 5 × 0.4*); open one to edit it, **Remove** it, or **Add a material…** for another row.
A new row starts from the *Any material* row.

The values fill an operation when you choose a material for it, change its tool, or add it,
never by themselves. Each operation takes the ones it uses: a profile its slot values, a
pocket both (its full-width rings go down in slot steps, see [Pocket](../operations/pocket.md#rings)),
a surface the clearing ones. Choosing a material for a whole setup also sets the project
tool's speed from the row. When an operation's own material is for another speed than the
tool runs at, its *Material* row says so.

Without cutting data, a new operation copies the nearest operation above it with the same
tool, or starts from the tool's diameter: 250 mm/min per mm (a 6 mm tool: 1500 mm/min), a third of that to plunge,
1 mm step down. Check the [chip load](../checking/time.md#chip-load) before cutting.

Libraries from before Chipload 0.32 had one set of values per tool, and the values per tool
in each material. The first time 0.32 reads such a library, they become rows: slot and
clearing the same, so nothing cuts differently until you change them. The old files are
kept as `.bak`, and the report says what moved.

## On the command line

```sh
chipload tool list                                     # the tools, and where the file is
chipload tool add "6 mm 2F" --diameter 6 --flutes 2 --rpm 18000
chipload tool cutting "6 mm 2F" --material any --plunge-feed 400 \
  --slot-feed 1500 --slot-step-down 2 --feed 1800 --step-down 4 --stepover 0.4
chipload tool cutting "6 mm 2F" --material Oak --rpm 20000 --slot-feed 1200   # a row there keeps the rest
chipload tool cutting "6 mm 2F" --material Oak --remove
chipload tool add "V 60" --type vbit --diameter 12.7 --angle 60 --tip 0.2
chipload tool add "5 mm drill" --type drill --diameter 5 --rpm 3000
chipload tool set "6 mm 2F" --rpm 20000                # or --rename
chipload tool default "6 mm 2F"
chipload tool use "V 60" part.chipload                 # copy into a project; prints its id there
chipload tool save part.chipload --tool 2 --name "3 mm downcut"   # links tool 2 to it
chipload tool compare part.chipload                # each project tool: same, differs, not in the library, or not from it
chipload tool update part.chipload [--tool 3]      # tools that differ take the library's values
chipload tool renumber part.chipload 1 7          # project tool 1 becomes T7, its operations follow
chipload tool remove "5 mm drill"
```

A new row needs every value but `--rpm` (without it, the tool's own speed); a row that is
there keeps the values you don't give. `tool list` shows each tool's rows.

## Sharing

`chipload tool export tools.json [--name …]` writes your tools, or some of them, to a file.
`chipload tool import FILE` adds a file's tools:
- tools you don't have are added;
- tools with the same name and the same values are left alone;
- each tool keeps its id, so projects made on the other computer stay linked;
- tools with the same name but other values are listed, and kept as yours unless you add
  `--replace`.

The app has the same: right-click *Library > Tools* for *Import…* and *Export…*. The [file
format](../reference/tools-file.md) is documented, so a script can make one, e.g. from a
supplier's catalogue.
