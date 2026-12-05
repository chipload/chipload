# Spec: Arabic and other right-to-left text

Status: **approved 2026-12-05** (the user: "Go ahead as recommended"; §9 as recommended, harfrust approved), **built the same day** (see *As built*). Asked for in issue #20 (Madaa): "When I add text
in Arabic, it doesn't show up. Would be great to have Arabic support in the text tool."

Builds on text.md (texts and their letters; §7 left right-to-left scripts and shaping
out), system-fonts.md (the computer's fonts), more-fonts.md (built-in fonts, ADR 0020,
0021), text-on-arc.md and text-along-shape.md.

## 1. What happens today

- **None of the 17 built-in fonts has Arabic letters.** A text of Arabic words is refused
  ("nothing to cut: the font has no letters for this text"), on the command line and in
  the window (the report says so, and the text keeps its old words). Arabic words mixed
  with Latin ones are left out with a note.
- **A computer font with Arabic letters** gives the wrong result: the letters are placed
  one after another, left to right, each in its standalone form. Arabic is written right
  to left, and most letters join their neighbours, with a different form at the start,
  middle and end of a word (and some pairs, such as lam–alef, become one sign). Laying
  out characters one by one can't do that.
- **The window's text field** shows Arabic as empty boxes: the window's own fonts have no
  Arabic letters either.

Hebrew has the same first and last problems (right to left; no joining), and the same
fix covers it in a font that has Hebrew letters.

## 2. What it does

- **Arabic words come out as written:** right to left, every letter in its joined form,
  with the font's ligatures and mark positions (vowel signs above and below), in any font
  that has Arabic letters.
- **Two built-in Arabic fonts** (decision 2), so it works on every computer and the
  project opens the same everywhere:
  - **Noto Naskh Arabic** (regular and bold): the everyday book style, for plaques and
    signs;
  - **Noto Kufi Arabic** (regular and bold): the angular style, bold and even, which
    carves and V-carves cleanly.

  Both are SIL OFL-1.1 (approved for fonts, ADR 0008), from Google's Noto project.
- **Mixed lines** (Arabic with numbers or Latin words, as in a shop sign with a phone
  number) follow the Unicode bidirectional algorithm: numbers and Latin words read left to
  right inside a right-to-left line. A line's direction is that of its first letter that
  has one.
- **Align** keeps its meaning on the page: *Left* lines up the lines' left ends, *Right*
  their right ends. A new text whose first line is right to left starts with *Right*
  (decision 4).
- **On an arc and along a shape,** the line's letters are laid out as above, then placed
  along the line from its left end, as now. On the top of a circle an Arabic word reads
  right to left as on a straight line.
- **Letter spacing** adds space between joined letters too, which would break the joins.
  On a line with joining letters, *Letter spacing* is applied only between words (decision
  5), and the form says so.
- **Built-in Latin fonts are unchanged:** a line with no right-to-left or joining text
  is laid out exactly as today (decision 3), so every text in every project cuts the same.
- **The window's text field** shows Arabic: the two Arabic fonts are added to the window's
  fonts as fallbacks.

## 3. How (from public sources)

- **Shaping** (choosing each letter's form, ligatures, marks and kerning from the font's
  OpenType tables) is done by a shaping library, **harfrust** (MIT; the Rust shaper of the
  HarfBuzz project), used through its API (decision 1). It is already in the program: the
  window's library, egui, uses the same version for its own text. `chipload-text` gives
  it the font's bytes and the line, and gets glyphs with their advances and offsets.
- **Direction and order** follow the Unicode Bidirectional Algorithm (UAX #9), through
  **unicode-bidi** (MIT or Apache-2.0): each line is split into runs of one direction,
  each run is shaped, and the runs are put in visual order.
- **Each glyph's outline** is read and fitted to lines and arcs as now (ttf-parser), at
  the place the shaper gives it, offsets included.
- **Which lines are shaped:** a line containing a letter of a right-to-left or joining
  script (Arabic, Hebrew, Syriac, Thaana, N'Ko and the like: Unicode bidi class R or AL,
  or joining type D, R, L or C). Other lines go the present way.

The letters stay exact lines and arcs, as the font fitting makes them.

## 4. Format

Nothing new: a text's words, font and alignment are stored as now. The two fonts are new
names that older Chipload versions don't know: a project using them opens there with
the font missing (its letters kept and cut, the words locked, as for a computer font
that is missing; system-fonts.md). No schema bump.

## 5. Messages

- A text whose font has no letter for any of its characters names the script and the fonts
  that have it: *"FreeSans has no Arabic letters: choose Noto Naskh Arabic or Noto Kufi
  Arabic."* The same for a mixed line where some words are left out.
- The single-line font has no Arabic letters; the note says so, as above.

## 6. Out of scope here

- **Vertical text and the scripts that need other shaping** (Devanagari, Thai and the
  others work in any font that has them once shaping is in place, but they get no built-in
  font and no tests here; Chinese and Japanese need very large fonts).
- **The window in Arabic** (its menus and forms right to left): a translation of its own.
- **Kashida** (stretching the joins to fill a line) and justified lines.
- **The sign wizard's frames round right-to-left words:** they are round the letters'
  box, which works the same.

## 7. Steps (one commit each)

1. Shaping and direction in `chipload-text` (§3), the two fonts, the messages, the
   window's fallback fonts, ADR 0034 (shaping library), the guide's text page and fonts
   list, `THIRD-PARTY-LICENSES.txt`, a golden G-code: an Arabic sign V-carved in Noto Kufi
   Arabic.
2. Mixed lines, *Align* for a new right-to-left text, letter spacing between words, the
   arc and the shape, with their tests.

## 8. Tests

- **Shaping:** "مرحبا" in Noto Naskh Arabic gives the font's joined forms (the glyph ids
  the font's own tables give, checked against the shaper's), right to left: its first
  letter rightmost. "لا" is one ligature.
- **Unchanged:** every existing text golden and lettering test gives the same shapes;
  a Latin line goes the old way (the same outlines bit for bit).
- **Mixed:** "هاتف 0123 456" keeps its digits in order, left to right, at the line's left
  end after the Arabic word.
- **Marks:** a vowel sign sits above its letter (its box within the letter's width).
- **Arc and shape:** an Arabic word on the top of a circle reads right to left.
- **Messages:** an Arabic text in FreeSans names the Arabic fonts.
- **Window:** the text field shows Arabic (the fallback font is loaded); a new Arabic text
  starts aligned right.
- **Hostile input:** a line of 10 000 marks on one letter, a font with broken tables:
  refused with a typed error, never a panic.

## 9. Decisions (recommendations first)

1. **Shaping by harfrust**, already built into the program through egui, maintained by
   the HarfBuzz project, MIT. It reads fonts with its own parser (read-fonts, MIT or
   Apache-2.0, also already in the program), beside ttf-parser that reads the outlines.
   A **new dependency of `chipload-text`, which needs your approval.** *Instead:*
   rustybuzz (MIT), which shares our ttf-parser but is the older port, now in maintenance
   only.
2. **Built-in Noto Naskh Arabic and Noto Kufi Arabic,** regular and bold (four files; their
   size to be measured before adding, each a few hundred kB at most). *Instead:* Naskh only (half the size); or none, computer fonts
   only (a project wouldn't open the same on another computer).
3. **Shape only the lines that need it,** so no existing text changes by a hair.
   *Instead:* shape every line, which brings ligatures (fi, fl) and the font's full
   kerning to Latin text too, but changes existing projects' letters (golden changes, and
   a text cut again comes out slightly different).
4. **Align stays left/right on the page; a new right-to-left text starts at Right.**
   *Instead:* Align as *Start/End* of the reading direction (a change for every text).
5. **Letter spacing between words only, on a joined line.** *Instead:* refuse letter
   spacing on such a line.

## As built

- **One commit** for both steps: mixed lines come with the bidirectional runs, and the
  rest was small.
- `chipload_text::shaping`: a line with a letter of bidi class R or AL is split into runs
  (`unicode-bidi`), each shaped (`harfrust` 0.12, the version egui uses); other lines go
  the old way, bit for bit. Shaped glyphs carry the shaper's offsets; a mark (no advance)
  takes its letter's place along the line (the glyph with an advance in its cluster), so
  on an arc it turns with it. A line of more than 4 × 2000 glyphs is refused.
- **Letter spacing** on a shaped line is added after each space, nowhere else.
- **The capital height** of a font with no H and no stated capital height (Noto Naskh
  Arabic) is its alef's height. `face_name` takes an alef where there is no H, so an
  Arabic-only font on the computer is listed too.
- **Fonts:** `Style::Arabic` ("arabic"), its own group in the font list; Noto Naskh
  Arabic 2.021 and Noto Kufi Arabic 2.110, Regular and Bold, about 595 kB together. The
  Noto fonts draw an Arabic letter's dots as glyphs of their own, so a word has more
  glyphs than letters.
- **Messages:** `text-error-no-arabic` when nothing could be written and Arabic letters
  were missing; `pipeline-text-missing-arabic` when some were left out.
- **A new text** whose first line's first letter with a direction is right to left gets
  *Align: Right*: `text add` without `--align`, and the window's text field when its words
  turn right to left while *Left* is set. Digits have no direction of their own, so
  "0123 هاتف" starts right to left.
- **The window** adds Noto Naskh Arabic to its fallback fonts, so Arabic shows in the text
  field.
- Golden `v44_arabic_sign`: "مرحبا بكم" in Noto Kufi Arabic, V-carved.
