# Spec: a RichAuto post, and arcs that go down or up written as lines

Status: **approved** (2026-12-16, the user: "go ahead as recommended"), built.
Asked for in issue #21 (Madaa, RichAuto A11 on a 1500 × 3000 mm router).

## 1. Why

Programs from the GRBL and LinuxCNC posts moved X and Y on Madaa's A11, but Z went up at
the start and stayed there. His air cuts (four programs that each removed one difference
from a reference program that runs: line endings, comments, the dwell, the header) didn't
fix it. His last reference program, from another program, ramps down with straight G1
moves (`G1 Y511.547 Z-3.333`) and writes only flat arcs (`G2 X… Y… I… J…`). Chipload's
profiles ramp down on a helix: `G2 X… Y… Z-1.000 I… J…`. The A11, by his tests, doesn't
move Z on an arc.

## 2. What changes

- **A post setting `helical_arcs`** (optional, default true, so every existing post and
  user post writes what it did; no format version bump). With `arcs = true` and
  `helical_arcs = false`, a run of chords that goes down or up stays as those chords (G1
  with Z, each within the arc tolerance of the helix); flat runs still become G2/G3. The
  toolpath is the same: the chords are what the arcs were merged from
  (`arcs::merge_arcs_with`).
- **A built-in post `richauto`** for RichAuto DSP handheld controllers (A11, A11E):
  the GRBL post's dialect (G21/G20, G90 G17 G94, M3 S, G4 P in seconds, parenthesis
  comments, `.nc`), one file per tool (no M6), `helical_arcs = false`, and the note that
  it isn't tested on a real controller yet.

## 3. Tests

- The helix of a pocket's entry: with `helical_arcs = false` no arc has a Z, the flat arcs
  are the same as with it, and the program ends at the same point.
- Golden `v44_bracket_richauto`: the bracket through `post use --post richauto`, no G2/G3
  with a Z, checked by the checker.
- The post's note says it isn't tested; it names its controllers.

## 4. Left open

- Madaa also saw that a GRBL program can't be paused to a restart point on the A11; to
  look at once the RichAuto post runs.
- The note goes when a tester reports a successful air cut.
