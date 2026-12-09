# Spec: the V-bit clears what the floor pass leaves, without ridges

Status: **approved** (2026-12-09, all decisions as recommended), built. Asked for in issue #24 (Tom): "it would be nice
if the V-bit cuts the leftovers from the flat bit with a smaller stepover", with a
simulation of a carved "0" showing ridges in its floor.

## 1. Why

A V-carve's floor pass (vcarve-wide-strokes.md §4) clears a wide stroke's floor with an end
mill. Where the end mill doesn't fit (a floor narrower than it, corners, tapering ends) the
V-bit cleans up along the stroke's centre line at the maximum depth (that spec's decision
7). In a corner that is right: the centre line runs up the bisector. In a long floor strip
narrower than the end mill but wider than the V-bit's tip, one centre line clears only a
tip-wide groove down the middle. Between it and the walls the floor stands in two ridges,
up to (strip width − tip) / 2 ÷ t high, t = tan(half angle). With a 90° bit (t = 1) and a
3 mm strip that is 1.4 mm: what Tom's picture shows.

Reproduced: "0" 80 mm high (FreeSans), 4 mm deep, 90° V-bit with a 0.2 mm tip, a 6 mm end
mill for the floor pass: the floor strips of the 0 are narrower than 6 mm, and the
simulation shows the ridges.

## 2. What "correct" means

After the floor pass and the V-carve, nothing on the floor F (the region where the walls
meet the floor, vcarve-wide-strokes.md §4) stands more than **h = 0.05 mm** above the end
depth, except where no V-bit tip reaches: corners sharper than the tip's radius.

## 3. The clean-up

- **Where:** what the end mill leaves, L = F minus what it reaches (as §4.1 of the wide
  strokes spec computes it), grown by the tip radius so the passes overlap what the end
  mill cut, and clipped to F shrunk by the tip radius w/2: the tip's centre stays where the
  cone touches no wall (the walls slope at the bit's angle, so the cone touches them only
  at the floor line, as the wall pass does).
- **How:** rings of L at the end depth, inward from its edge, spaced by the stepover
  s = w + 2 · h · t, so the ridge between two neighbouring passes is at most h high. A 90°
  bit with a 0.2 mm tip: s = 0.3 mm. A 60° bit (t = 0.577): s = 0.258 mm.
- **Kept:** the centre-line clean-up of corners and tapering ends, run after the rings; it
  climbs the bisectors no ring reaches.
- **Cut:** by the V-carve itself, at the V-carve's feeds, after its walls, ordered nearest
  first as its other paths. Only with a floor pass: without one, the floor left standing
  is the outline carving the user chose (vcarve-wide-strokes.md §2).
- **Checked:** every ring is verified as a pocket's are (inside L, no gouge of F's edge
  shrunk by w/2), and the program by the checker as always.

## 4. What changes for users

- Floors the end mill can't fully clear come out flat. The plan's time grows with the
  area left: roughly the area ÷ s of extra path at the V-carve's feed; the plan says so.
- §4.1's note keeps saying how much of the floor the end mill clears and which end mill
  would clear it all, so a better tool is still suggested: the V-bit is slow at clearing.
- Programs with a floor pass whose end mill leaves floor change (the golden G-code with a
  floor pass, explained in the commit).

## 5. Tests

- The "0" above: in the simulation, no cell of F, away from corners sharper than the tip,
  above end depth + h + the simulation's cell size.
- Every ring inside F shrunk by w/2 (a property test over random strokes and bits).
- An end mill that clears the whole floor: no rings, the program as before.
- No floor pass: no rings.

## 6. Decisions

1. **The ridge left: at most 0.05 mm, fixed.** **Recommended**: less than a light sanding
   takes, and no setting to tune. Alternative: a *Clean-up stepover* on the floor pass.
2. **Keep the centre-line clean-up** for corners and tapering ends, after the rings.
   **Recommended.**
3. **Only with a floor pass.** **Recommended.**
4. **A note in the plan** with the floor area the V-bit clears and its time, so a too-large
   end mill is noticed. **Recommended.**

## As built (2026-12-09)

- `FLOOR_RIDGE_MM` (0.05) in `chipload_core::tolerances`; the stepover s = w + 2·h·t.
- `Floor::left_areas` (floor.rs): per floor area, what the end mill leaves (`left::left_by`)
  grown by the tip radius inside the floor (`left::rest_areas`).
- `cleanup_rings` (vcarve.rs): each such area shrunk by the tip radius + k·s, k = 0, 1, …,
  until empty (at most the end mill's radius + the tip radius in from its edge, where the
  end mill fits), every point and chord middle checked like the walls'.
- Cut after the walls, nearest first; a ring is joined to the one before at the end depth
  when it starts within 10 mm (the centre line's link length) and the cone stays inside
  the outline all along the straight link: the floor there is cut to that depth anyway.
  Every pass cuts the rings, as it does the walls. The centre-line clean-up stays and is
  cut before the walls, as before.
- The floor left standing (`floor_top`, the inlay warnings) counts the rings as cuts.
- Decision 4: the note gives the rings' step and their cutting length over all passes
  (`toolpath-vcarve-floor-rings`); the operation's time in the plan includes them. No
  separate time: the toolpath crate has no duration wording.
- Goldens: v33_vcarve_floor (V-bit file) and v36_inlay (pocket) gain rings, nothing else
  changes; the inlay plug's sheet 3 s longer. v33: 1 min 15 s → 1 min 46 s, 30 → 39 lifts.
- The inlay test's case of floor standing above the plug's face is now cleared.
