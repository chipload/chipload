// SPDX-License-Identifier: GPL-3.0-or-later
//! Arabic and other right-to-left text (docs/specs/arabic-text.md §8): shaped by the font's
//! rules, right to left, mixed lines in Unicode's order, the fonts named when missing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use chipload_core::primitives::Primitive;
use chipload_text::{Align, Layout, Lettering, TextError, builtin, letters, starts_right_to_left};

fn layout<'a>(text: &'a str, font: &'a str) -> Layout<'a> {
    Layout {
        text,
        font,
        height: 10.0,
        spacing: 0.0,
        line_spacing: 1.6,
        align: Align::Left,
    }
}

/// The box round the outlines of letter `n` (as `letter` numbers them).
fn letter_box(l: &Lettering, n: usize) -> ((f64, f64), (f64, f64)) {
    let mut lo = (f64::INFINITY, f64::INFINITY);
    let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for (outline, _) in l.outlines.iter().zip(&l.letter).filter(|(_, k)| **k == n) {
        for p in outline {
            let (a, b) = Primitive::bounds(p);
            lo = (lo.0.min(a.0), lo.1.min(a.1));
            hi = (hi.0.max(b.0), hi.1.max(b.1));
        }
    }
    (lo, hi)
}

#[test]
fn the_arabic_fonts_are_built_in() {
    for name in [
        "Noto Naskh Arabic",
        "Noto Naskh Arabic Bold",
        "Noto Kufi Arabic",
        "Noto Kufi Arabic Bold",
    ] {
        let font = builtin(name).unwrap();
        assert_eq!(font.style.name(), "arabic");
        let l = letters(&layout("مرحبا", name)).unwrap();
        assert!(l.missing.is_empty(), "{name}: {:?}", l.missing);
        // A capital height stands in: the alef, about as tall as the height asked for.
        assert!(l.height > 8.0 && l.height < 20.0, "{name}: {}", l.height);
    }
}

#[test]
fn an_arabic_word_is_joined_and_reads_right_to_left() {
    // مرحبا: meem, reh, hah, beh, alef. Visual order runs left to right, so the alef
    // (the word's last letter) is the leftmost glyph and the meem the rightmost.
    // The font draws the beh's dot as a glyph of its own: six glyphs, the dot sharing its
    // letter's place.
    let l = letters(&layout("مرحبا", "Noto Naskh Arabic")).unwrap();
    assert_eq!(l.places.len(), 6);
    let xs: Vec<f64> = l.places.iter().map(|p| p.1).collect();
    assert!(xs.windows(2).all(|w| w[0] <= w[1]), "left to right: {xs:?}");
    // The alef, alone at the left: tall and narrow.
    let ((x0, y0), (x1, y1)) = letter_box(&l, 0);
    assert!(y1 - y0 > 2.0 * (x1 - x0), "the alef stands tall");
    // Joined letters touch or overlap their neighbours: the meem's box reaches the reh's.
    let last = l.places.len() - 1;
    let meem = letter_box(&l, last);
    let reh = letter_box(&l, last - 1);
    assert!(meem.0.0 <= reh.1.0 + 0.05, "{meem:?} {reh:?}");
    // The same in each run: written twice, the same shapes.
    assert_eq!(l, letters(&layout("مرحبا", "Noto Naskh Arabic")).unwrap());
}

#[test]
fn lam_alef_is_one_sign() {
    // Not a lam and an alef side by side: the font's own lam–alef, much narrower.
    let together = letters(&layout("لا", "Noto Naskh Arabic")).unwrap();
    let apart = letters(&layout("ل ا", "Noto Naskh Arabic")).unwrap();
    assert!(
        together.width < apart.width - 2.0,
        "{} {}",
        together.width,
        apart.width
    );
}

#[test]
fn a_mixed_line_keeps_its_numbers_left_to_right() {
    // "Phone 0123": the Arabic word on the right, the digits on its left, in their order.
    let mixed = letters(&layout("هاتف 0123", "Noto Kufi Arabic")).unwrap();
    let zero = letters(&layout("0", "Noto Kufi Arabic")).unwrap();
    let three = letters(&layout("3", "Noto Kufi Arabic")).unwrap();
    let size = |b: ((f64, f64), (f64, f64))| (b.1.0 - b.0.0, b.1.1 - b.0.1);
    let close = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01;
    assert!(
        close(size(letter_box(&mixed, 0)), (zero.width, zero.height)),
        "0 leftmost"
    );
    assert!(
        close(size(letter_box(&mixed, 3)), (three.width, three.height)),
        "then 1, 2, 3"
    );
    assert!(starts_right_to_left("هاتف 0123"));
    // Digits have no direction of their own: the first letter decides.
    assert!(starts_right_to_left("0123 هاتف and more"));
    assert!(!starts_right_to_left("Phone هاتف"));
    assert!(starts_right_to_left("12 هاتف\nPhone"));
}

#[test]
fn a_vowel_mark_sits_above_its_letter() {
    // Beh, its dot and the fatha: three glyphs. The widest is the beh, the highest the
    // fatha.
    let l = letters(&layout("بَ", "Noto Naskh Arabic")).unwrap();
    assert_eq!(l.places.len(), 3);
    let boxes: Vec<_> = (0..3).map(|n| letter_box(&l, n)).collect();
    let width = |b: &((f64, f64), (f64, f64))| b.1.0 - b.0.0;
    let beh = *boxes
        .iter()
        .max_by(|a, b| width(a).total_cmp(&width(b)))
        .unwrap();
    let fatha = *boxes.iter().max_by(|a, b| a.1.1.total_cmp(&b.1.1)).unwrap();
    assert!(fatha.0.1 > beh.0.1 + 1.0, "above: {fatha:?} {beh:?}");
    let middle = (fatha.0.0 + fatha.1.0) / 2.0;
    assert!(middle > beh.0.0 && middle < beh.1.0, "over it");
    // Marks share their letter's place: on an arc they turn together.
    assert!(
        l.places.iter().all(|p| p.1 == l.places[0].1),
        "{:?}",
        l.places
    );
}

#[test]
fn letter_spacing_goes_between_words_only() {
    let plain = letters(&layout("لا لا", "Noto Naskh Arabic")).unwrap();
    let spaced = letters(&Layout {
        spacing: 5.0,
        ..layout("لا لا", "Noto Naskh Arabic")
    })
    .unwrap();
    assert!(
        (spaced.width - plain.width - 5.0).abs() < 1e-9,
        "{} {}",
        spaced.width,
        plain.width
    );
    // A joined word keeps its joins.
    let word = letters(&layout("مرحبا", "Noto Naskh Arabic")).unwrap();
    let word_spaced = letters(&Layout {
        spacing: 5.0,
        ..layout("مرحبا", "Noto Naskh Arabic")
    })
    .unwrap();
    assert_eq!(word, word_spaced);
}

#[test]
fn a_font_without_arabic_letters_names_the_arabic_fonts() {
    assert_eq!(
        letters(&layout("مرحبا", "FreeSans")),
        Err(TextError::NoArabic("FreeSans".into()))
    );
    let message = TextError::NoArabic("FreeSans".into()).message().english();
    assert!(message.contains("Noto Naskh Arabic"), "{message}");
    // Mixed: the Latin is written, the Arabic left out and listed.
    let l = letters(&layout("Café مرحبا", "FreeSans")).unwrap();
    assert!(l.missing.contains(&'م'));
    // Nothing that isn't Arabic is blamed on it.
    assert_eq!(letters(&layout("☃", "FreeSans")), Err(TextError::NoLetters));
    assert_eq!(
        letters(&layout("مرحبا", "Relief SingleLine")),
        Err(TextError::NoArabic("Relief SingleLine".into()))
    );
}

#[test]
fn many_marks_on_one_letter_are_written_or_refused_never_a_panic() {
    let text: String = std::iter::once('ب')
        .chain(std::iter::repeat_n('\u{064E}', 1999))
        .collect();
    let _ = letters(&layout(&text, "Noto Naskh Arabic"));
}
