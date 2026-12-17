// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's typeface is Inter, built in (docs/specs/look-and-feel.md §9, ADR 0008); the
//! system's fonts fill in what it lacks, loaded at startup. egui's own bundled fonts stay
//! out. The built-in fonts for text (chipload-text) are added only to draw their own names
//! in the font list (docs/specs/more-fonts.md §5).

use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::Command;
use std::sync::Arc;

use eframe::egui::{FontData, FontDefinitions, FontFamily};

/// Well-known locations, tried in order after fontconfig.
const SANS_CANDIDATES: &[&str] = &[
    // Linux
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    // Windows
    "C:\\Windows\\Fonts\\segoeui.ttf",
    "C:\\Windows\\Fonts\\arial.ttf",
    // macOS
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/Library/Fonts/Arial.ttf",
];

const MONO_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "C:\\Windows\\Fonts\\consola.ttf",
    "C:\\Windows\\Fonts\\cour.ttf",
    "/System/Library/Fonts/Supplemental/Courier New.ttf",
    "/Library/Fonts/Courier New.ttf",
];

/// Fonts with the symbols the interface uses (✔ ⚠ ✖ ▸ ▾ …), as a last fallback: Segoe UI
/// and Arial lack some of them.
const SYMBOL_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "C:\\Windows\\Fonts\\seguisym.ttf",
    "/System/Library/Fonts/Apple Symbols.ttf",
];

/// CJK fonts, for the Simplified Chinese interface: on Windows Microsoft YaHei (the first
/// face of its collection), else SimHei or DengXian; on macOS Arial Unicode. Linux answers
/// through fontconfig, which names the face of a collection (Noto Sans CJK SC).
const CJK_CANDIDATES: &[&str] = &[
    // Windows
    "C:\\Windows\\Fonts\\msyh.ttc",
    "C:\\Windows\\Fonts\\simhei.ttf",
    "C:\\Windows\\Fonts\\Deng.ttf",
    "C:\\Windows\\Fonts\\simfang.ttf",
    // macOS
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    "/Library/Fonts/Arial Unicode.ttf",
];

/// A font in a file: the file, and the face within it (0 but in a collection).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Face {
    path: PathBuf,
    index: u32,
}

/// Ask fontconfig (Linux and other Unix desktops) for a font: its file and face.
#[cfg(not(windows))]
fn fontconfig(pattern: &str) -> Option<Face> {
    let output = Command::new("fc-match")
        .args(["-f", "%{file}\n%{index}", pattern])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let mut lines = text.lines();
    let path = PathBuf::from(lines.next()?.trim());
    // The low 16 bits are the face; the high ones a variable font's named instance.
    let index = lines
        .next()
        .and_then(|i| i.trim().parse::<u32>().ok())
        .unwrap_or(0)
        & 0xFFFF;
    is_loadable(&path).then_some(Face { path, index })
}

/// Windows has no fontconfig: its fonts are the candidates' files. An `fc-match` that Git
/// for Windows, Inkscape or GIMP put on the PATH is a console program, and each call
/// flashed a terminal window at startup (the user, 2026-11-03: "three terminal windows
/// that briefly flash and disappear").
#[cfg(windows)]
fn fontconfig(_pattern: &str) -> Option<Face> {
    None
}

/// TrueType/OpenType files and collections of them (.ttc, .otc).
fn is_loadable(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    path.is_file() && matches!(ext.as_deref(), Some("ttf" | "otf" | "ttc" | "otc"))
}

fn find(pattern: &str, candidates: &[&str]) -> Option<Face> {
    fontconfig(pattern).or_else(|| {
        candidates
            .iter()
            .map(PathBuf::from)
            .find(|p| is_loadable(p))
            .map(|path| Face { path, index: 0 })
    })
}

/// How many faces a font file holds: a collection says in its header ("ttcf", then the
/// version, then the count, big-endian); any other file holds one.
fn faces_in(data: &[u8]) -> u32 {
    match data {
        [b't', b't', b'c', b'f', _, _, _, _, a, b, c, d, ..] => {
            u32::from_be_bytes([*a, *b, *c, *d])
        }
        _ => 1,
    }
}

/// The face's file, if it can be read and holds the face: egui stops the program on a
/// face it can't find.
fn read(face: &Face) -> Option<(Vec<u8>, u32)> {
    let data = std::fs::read(&face.path).ok()?;
    (face.index < faces_in(&data)).then_some((data, face.index))
}

/// The egui family that draws in built-in text font `name`.
pub fn text_font_family(name: &str) -> FontFamily {
    FontFamily::Name(format!("text:{name}").into())
}

/// Add every built-in text font as a family of its own (falling back to Inter for
/// anything it lacks), for the font list.
pub fn add_text_fonts(fonts: &mut FontDefinitions) {
    for font in chipload_text::FONTS {
        // A single-line font is an SVG font, which egui can't draw: its name shows in
        // Inter (docs/specs/single-line-text.md §2).
        if font.single_line() {
            fonts
                .families
                .insert(text_font_family(font.name), vec!["inter".into()]);
            continue;
        }
        let key = format!("text:{}", font.name);
        fonts
            .font_data
            .insert(key.clone(), Arc::new(FontData::from_static(font.data())));
        fonts
            .families
            .insert(text_font_family(font.name), vec![key, "inter".into()]);
    }
}

/// Inter 4.1, Regular and SemiBold, unchanged: the window's typeface on every system
/// (docs/specs/look-and-feel.md §9; SIL OFL 1.1, fonts/LICENSE-OFL.txt, ADR 0008).
const INTER_REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../fonts/Inter-SemiBold.ttf");

/// The family of bold text: Inter SemiBold (`style::bold`).
pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// The window's fonts: Inter first, then the system's sans, monospace and symbol fonts for
/// what Inter lacks (✔ ⚠ ✖, scripts beyond Cyrillic and Greek) and for monospace text. A
/// system font that is missing or unreadable is left out: Inter alone is enough to start.
pub fn ui_fonts() -> FontDefinitions {
    let sans = find("sans-serif", SANS_CANDIDATES);
    let mono = find("monospace", MONO_CANDIDATES).filter(|p| Some(p) != sans.as_ref());
    let symbols = find("DejaVu Sans", SYMBOL_CANDIDATES)
        .filter(|p| Some(p) != sans.as_ref() && Some(p) != mono.as_ref());
    let cjk = find("sans-serif:lang=zh", CJK_CANDIDATES).filter(|p| {
        Some(p) != sans.as_ref() && Some(p) != mono.as_ref() && Some(p) != symbols.as_ref()
    });
    let mut fonts = FontDefinitions::empty();
    let mut add = |key: &str, face: Option<Face>| {
        face.as_ref().and_then(read).map(|(data, index)| {
            let mut font = FontData::from_owned(data);
            font.index = index;
            fonts.font_data.insert(key.into(), Arc::new(font));
            key.to_string()
        })
    };
    let sans = add("sans", sans);
    let mono = add("mono", mono);
    let symbols = add("symbols", symbols);
    let cjk = add("cjk", cjk);
    fonts.font_data.insert(
        "inter".into(),
        Arc::new(FontData::from_static(INTER_REGULAR)),
    );
    fonts.font_data.insert(
        "inter-semibold".into(),
        Arc::new(FontData::from_static(INTER_SEMIBOLD)),
    );
    // Arabic words in a text's field (docs/specs/arabic-text.md §2): the built-in Naskh,
    // after whatever the system has.
    let arabic = chipload_text::builtin("Noto Naskh Arabic").map(|font| {
        fonts.font_data.insert(
            "arabic".into(),
            Arc::new(FontData::from_static(font.data())),
        );
        "arabic".to_string()
    });
    let fallbacks: Vec<String> = [sans, symbols, cjk, arabic].into_iter().flatten().collect();
    let chain = |first: &[Option<String>]| -> Vec<String> {
        let mut names: Vec<String> = first.iter().flatten().cloned().collect();
        for name in &fallbacks {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
        names
    };
    let inter = Some("inter".to_string());
    let semibold = Some("inter-semibold".to_string());
    fonts.families.insert(
        FontFamily::Proportional,
        chain(std::slice::from_ref(&inter)),
    );
    fonts
        .families
        .insert(FontFamily::Monospace, chain(&[mono, inter.clone()]));
    fonts
        .families
        .insert(bold_family(), chain(&[semibold, inter]));
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_collection_names_its_faces_and_a_missing_face_is_not_used() {
        // A collection's header: "ttcf", version 2.0, 3 faces.
        let mut collection = b"ttcf\x00\x02\x00\x00\x00\x00\x00\x03".to_vec();
        collection.extend_from_slice(&[0; 12]);
        assert_eq!(faces_in(&collection), 3);
        // A TrueType file (version 1.0), and something too short to say: one face.
        assert_eq!(faces_in(b"\x00\x01\x00\x00\x00\x10"), 1);
        assert_eq!(faces_in(b"ttcf"), 1);
        let dir = std::env::temp_dir().join(format!("chipload-fonts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cjk.ttc");
        std::fs::write(&path, &collection).unwrap();
        assert!(is_loadable(&path));
        let face = |index| Face {
            path: path.clone(),
            index,
        };
        assert_eq!(read(&face(2)).map(|(_, i)| i), Some(2));
        assert!(read(&face(3)).is_none(), "past its last face");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_window_starts_with_inter_whatever_the_system_has() {
        let fonts = ui_fonts();
        assert_eq!(
            fonts.families[&FontFamily::Proportional].first(),
            Some(&"inter".to_string())
        );
    }
}
