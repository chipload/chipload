// SPDX-License-Identifier: GPL-3.0-or-later
//! Pictures read in their colours for display (docs/specs/background-pictures.md §4, §9).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Cursor;

use chipload_image::{ImageError, decode_colours};
use image::{ImageBuffer, ImageFormat, Rgba};

/// A picture of `w` × `h` pixels with `colour(column, row)`, in `format`.
fn picture(w: u32, h: u32, format: ImageFormat, colour: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let rgba = ImageBuffer::from_fn(w, h, |x, y| Rgba(colour(x, y)));
    let mut bytes = Vec::new();
    let mut cursor = Cursor::new(&mut bytes);
    if format == ImageFormat::Jpeg {
        image::DynamicImage::ImageRgba8(rgba)
            .to_rgb8()
            .write_to(&mut cursor, format)
            .unwrap();
    } else {
        rgba.write_to(&mut cursor, format).unwrap();
    }
    bytes
}

/// Four quarters: red, green, blue and half-transparent white.
fn quarters(x: u32, y: u32, w: u32, h: u32) -> [u8; 4] {
    match (x < w / 2, y < h / 2) {
        (true, true) => [255, 0, 0, 255],
        (false, true) => [0, 255, 0, 255],
        (true, false) => [0, 0, 255, 255],
        (false, false) => [255, 255, 255, 128],
    }
}

#[test]
fn a_png_and_a_bmp_are_read_pixel_for_pixel() {
    for format in [ImageFormat::Png, ImageFormat::Bmp] {
        let bytes = picture(6, 4, format, |x, y| quarters(x, y, 6, 4));
        let colours = decode_colours(&bytes, 100).unwrap();
        assert_eq!((colours.width, colours.height), (6, 4), "{format:?}");
        let expected: Vec<u8> = (0..4)
            .flat_map(|y| (0..6).flat_map(move |x| quarters(x, y, 6, 4)))
            .collect();
        assert_eq!(colours.rgba, expected, "{format:?}");
    }
}

#[test]
fn a_jpeg_keeps_its_colours() {
    let bytes = picture(16, 16, ImageFormat::Jpeg, |_, _| [200, 40, 10, 255]);
    let colours = decode_colours(&bytes, 100).unwrap();
    assert_eq!((colours.width, colours.height), (16, 16));
    for pixel in colours.rgba.chunks(4) {
        let close = |a: u8, b: u8| a.abs_diff(b) <= 4;
        assert!(
            close(pixel[0], 200) && close(pixel[1], 40) && close(pixel[2], 10),
            "{pixel:?}"
        );
        assert_eq!(pixel[3], 255);
    }
}

#[test]
fn a_large_picture_is_scaled_down_to_the_longest_side_asked_for() {
    let bytes = picture(400, 100, ImageFormat::Png, |x, y| quarters(x, y, 400, 100));
    let colours = decode_colours(&bytes, 80).unwrap();
    assert_eq!((colours.width, colours.height), (80, 20));
    assert_eq!((colours.picture_width, colours.picture_height), (400, 100));
    assert_eq!(colours.rgba.len(), 80 * 20 * 4);
    // Each quarter keeps its colour away from the borders between them.
    assert_eq!(&colours.rgba[..4], &[255, 0, 0, 255]);
    let last = colours.rgba.len() - 4;
    assert_eq!(&colours.rgba[last..], &[255, 255, 255, 128]);
    // Upright too.
    let tall = picture(30, 300, ImageFormat::Png, |_, _| [0, 0, 0, 255]);
    let colours = decode_colours(&tall, 60).unwrap();
    assert_eq!((colours.width, colours.height), (6, 60));
}

#[test]
fn heif_and_other_formats_are_refused_as_for_tracing() {
    let mut heic = vec![0, 0, 0, 24];
    heic.extend_from_slice(b"ftypheic");
    heic.extend_from_slice(&[0; 16]);
    assert_eq!(decode_colours(&heic, 100), Err(ImageError::Heic));
    assert_eq!(
        decode_colours(b"GIF89a.....", 100),
        Err(ImageError::UnsupportedFormat)
    );
}
