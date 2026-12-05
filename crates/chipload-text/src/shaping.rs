// SPDX-License-Identifier: GPL-3.0-or-later
//! Lines in right-to-left and joining scripts (Arabic, Hebrew…), laid out by the font's own
//! rules (docs/specs/arabic-text.md §3): the Unicode Bidirectional Algorithm (UAX #9,
//! through `unicode-bidi`) splits a line into runs of one direction in visual order, and
//! each run is shaped (each letter's form, ligatures, marks and kerning from the font's
//! OpenType tables, through `harfrust`). Other lines are laid out as before, letter by
//! letter, so nothing written before changes.

use harfrust::{Direction, FontRef, ShaperData, UnicodeBuffer};
use ttf_parser::GlyphId;
use unicode_bidi::{BidiClass, BidiInfo, bidi_class};

/// A glyph where it goes on its line, mm: its pen position plus the shaper's offset (`x`,
/// `y` above the baseline), how far the pen moves after it, and the middle of the letter
/// it belongs to along the line (a mark's is its letter's), where it is placed on an arc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    pub glyph: GlyphId,
    pub x: f64,
    pub y: f64,
    pub advance: f64,
    pub middle: f64,
}

/// A shaped line: its glyphs left to right, its width, and the characters the font has no
/// letter for.
pub(crate) struct Shaped {
    pub glyphs: Vec<Placed>,
    pub width: f64,
    pub missing: Vec<char>,
}

/// Whether `line` holds a letter of a right-to-left script (bidi class R or AL: Arabic,
/// Hebrew, Syriac, Thaana, N'Ko…), which needs shaping.
pub(crate) fn needs_shaping(line: &str) -> bool {
    line.chars()
        .any(|c| matches!(bidi_class(c), BidiClass::R | BidiClass::AL))
}

/// More glyphs than this on one line is refused as hostile input: a text is at most
/// `MAX_CHARS` characters, and a shaper may decompose each into a few glyphs.
const MOST_GLYPHS: usize = 4 * crate::MAX_CHARS;

/// `line` shaped in face `index` of font file `data`, its glyphs scaled by `scale` (mm per
/// font unit) and `spacing` mm added after each space. None when the font can't be read
/// for shaping, or the line comes out implausibly long.
pub(crate) fn shaped(
    data: &[u8],
    index: u32,
    line: &str,
    scale: f64,
    spacing: f64,
) -> Option<Shaped> {
    let font = FontRef::from_index(data, index).ok()?;
    let shaper_data = ShaperData::new(&font);
    let shaper = shaper_data.shaper(&font).build();
    let bidi = BidiInfo::new(line, None);
    let mut glyphs = Vec::new();
    let mut missing: Vec<char> = Vec::new();
    let mut pen = 0.0;
    for paragraph in &bidi.paragraphs {
        let (levels, runs) = bidi.visual_runs(paragraph, paragraph.range.clone());
        for run in runs {
            let text = &line[run.clone()];
            let mut buffer = UnicodeBuffer::new();
            buffer.push_str(text);
            buffer.guess_segment_properties();
            let rtl = levels.get(run.start).is_some_and(|l| l.is_rtl());
            buffer.set_direction(if rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            let out = shaper.shape(buffer, harfrust::ShapeOptions::new());
            if glyphs.len() + out.len() > MOST_GLYPHS {
                return None;
            }
            // Right to left, the shaper gives the glyphs in visual order already. A mark has
            // no advance; it goes with the letter of its cluster.
            let run_start = glyphs.len();
            let mut clusters: Vec<u32> = Vec::new();
            for (info, position) in out.glyph_infos().iter().zip(out.glyph_positions()) {
                let cluster = text
                    .get(info.cluster as usize..)
                    .and_then(|s| s.chars().next());
                let id = u16::try_from(info.glyph_id).unwrap_or(0);
                if id == 0 {
                    if let Some(c) = cluster.filter(|c| !c.is_control() && !missing.contains(c)) {
                        missing.push(c);
                    }
                    continue;
                }
                let advance = f64::from(position.x_advance) * scale;
                glyphs.push(Placed {
                    glyph: GlyphId(id),
                    x: pen + f64::from(position.x_offset) * scale,
                    y: f64::from(position.y_offset) * scale,
                    advance,
                    middle: pen + advance / 2.0,
                });
                clusters.push(info.cluster);
                pen += f64::from(position.x_advance) * scale;
                // Letter spacing would break the joins: between words only.
                if cluster.is_some_and(char::is_whitespace) {
                    pen += spacing;
                }
            }
            let run = &mut glyphs[run_start..];
            let letters: Vec<(u32, f64)> = run
                .iter()
                .zip(&clusters)
                .filter(|(g, _)| g.advance != 0.0)
                .map(|(g, &c)| (c, g.middle))
                .collect();
            for (g, c) in run.iter_mut().zip(&clusters) {
                if g.advance == 0.0
                    && let Some(&(_, middle)) = letters.iter().find(|(k, _)| k == c)
                {
                    g.middle = middle;
                }
            }
        }
    }
    Some(Shaped {
        glyphs,
        width: pen,
        missing,
    })
}
