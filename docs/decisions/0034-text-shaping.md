# 0034: Shaping right-to-left text with harfrust and unicode-bidi

Status: **accepted** (2026-12-05, the user approved docs/specs/arabic-text.md as
recommended: "Go ahead as recommended").

## Context

Issue #20 asked for Arabic text. Arabic is written right to left, most letters join their
neighbours with a different form at the start, middle and end of a word, some pairs become
one sign (lam–alef), and vowel marks sit above and below. `chipload-text` laid out
characters one by one, left to right, which can't do any of that. Choosing each letter's
form from a font's OpenType tables is a large, well-specified job (shaping), done by
HarfBuzz and its Rust ports; ordering a line of mixed directions is the Unicode
Bidirectional Algorithm (UAX #9).

## Decision

- Shape with **harfrust** (MIT), the HarfBuzz project's Rust shaper, at the version egui
  already uses (0.12), through its API. It reads fonts with `read-fonts` (MIT OR
  Apache-2.0), also already in the program through egui; `ttf-parser` still reads the
  outlines.
- Order runs with **unicode-bidi** (MIT OR Apache-2.0), a new crate.
- Only lines with a right-to-left letter (bidi class R or AL) are shaped; every other line
  is laid out as before, so no existing text changes.
- Bundle **Noto Naskh Arabic** and **Noto Kufi Arabic**, Regular and Bold, static and
  unhinted as the Noto project releases them, under the SIL Open Font License 1.1
  (approved for fonts, ADR 0008): `crates/chipload-text/fonts/LICENSE-OFL-NotoArabic.txt`
  and THIRD-PARTY-LICENSES.txt.

## Consequences

- Arabic, Hebrew and the other right-to-left scripts write correctly in any font that has
  their letters, built in or on the computer.
- The binary grows by the four fonts (about 0.6 MB) and the two crates.
- *Instead* rustybuzz (MIT), which shares `ttf-parser`, was not chosen: it is the older
  port, in maintenance only.
