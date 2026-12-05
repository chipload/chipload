// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading the picture (spec §4, §8): PNG, JPEG or BMP, within the size limits, checked from
//! the header before decoding, as grey values with transparency blended over white; or in
//! its colours, scaled down, for display (docs/specs/background-pictures.md §4).

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};

use chipload_i18n::{Message, Value};
use image::{DynamicImage, ImageFormat, ImageReader, Limits};

use crate::ImageError;

/// The largest picture file, in bytes.
pub const MAX_BYTES: usize = 20 * 1024 * 1024;
/// The most pixels. Lower than the spec's 40 megapixels: each working copy of the picture
/// holds 8 bytes a pixel, so 20 megapixels already use about half a gigabyte while tracing.
pub const MAX_PIXELS: u64 = 20_000_000;

/// A decoded picture: grey values 0 (black) to 255 (white), row by row from the top.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    pub width: u32,
    pub height: u32,
    pub grey: Vec<f64>,
}

impl Decoded {
    /// The grey value of the pixel in `column`, `row` (row 0 at the top).
    pub(crate) fn at(&self, column: usize, row: usize) -> f64 {
        self.grey[row * self.width as usize + column]
    }
}

/// Whether `bytes` are an HEIF/HEIC file (an iPhone's photos): an ISO base media box `ftyp`
/// at byte 4 naming an HEIF brand.
fn is_heic(bytes: &[u8]) -> bool {
    let brand = bytes.get(8..12);
    bytes.get(4..8) == Some(b"ftyp".as_slice())
        && brand.is_some_and(|b| {
            [
                b"heic", b"heix", b"hevc", b"heim", b"heis", b"mif1", b"msf1",
            ]
            .iter()
            .any(|known| b == known.as_slice())
        })
}

/// A picture in its colours, for display: red, green, blue and alpha, 0 to 255, row by row
/// from the top, as the file has them (transparency kept).
#[derive(Debug, Clone, PartialEq)]
pub struct Colours {
    /// The pixels given, after scaling down.
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// The picture's own size in pixels, before scaling: its proportions on the stock.
    pub picture_width: u32,
    pub picture_height: u32,
}

/// Reads a picture's bytes in its colours, scaled down so its longer side is at most
/// `longest` pixels (at least 1), keeping its proportions; a smaller picture stays as it
/// is. The same limits and formats as `decode`.
pub fn decode_colours(bytes: &[u8], longest: u32) -> Result<Colours, ImageError> {
    let mut picture = read(bytes)?;
    let (picture_width, picture_height) = (picture.width(), picture.height());
    let longest = longest.max(1);
    if picture.width().max(picture.height()) > longest {
        picture = picture.thumbnail(longest, longest);
    }
    let rgba = picture.to_rgba8();
    Ok(Colours {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
        picture_width,
        picture_height,
    })
}

/// Reads a picture's bytes. Hostile input gives an error, never a panic.
pub fn decode(bytes: &[u8]) -> Result<Decoded, ImageError> {
    let picture = read(bytes)?;
    let (width, height) = (picture.width(), picture.height());
    let rgba = picture.to_rgba16();
    let grey = rgba
        .pixels()
        .map(|p| {
            let [r, g, b, a] = p.0.map(|c| f64::from(c) / 65535.0);
            // Rec. 709 luma, blended over white by the alpha.
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            255.0 * (a * luma + (1.0 - a))
        })
        .collect();
    Ok(Decoded {
        width,
        height,
        grey,
    })
}

/// The picture decoded, after its size and format are checked from the header.
fn read(bytes: &[u8]) -> Result<DynamicImage, ImageError> {
    if bytes.len() > MAX_BYTES {
        return Err(ImageError::TooLarge(bytes.len()));
    }
    if is_heic(bytes) {
        return Err(ImageError::Heic);
    }
    let reader = || -> Result<ImageReader<Cursor<&[u8]>>, ImageError> {
        let reader = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| ImageError::Decode(Value::Text(e.to_string())))?;
        match reader.format() {
            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Bmp) => Ok(reader),
            _ => Err(ImageError::UnsupportedFormat),
        }
    };
    let (width, height) = reader()?
        .into_dimensions()
        .map_err(|e| ImageError::Decode(Value::Text(e.to_string())))?;
    if width == 0 || height == 0 {
        return Err(ImageError::Decode(
            Message::new("image-error-no-pixels").into(),
        ));
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(ImageError::TooManyPixels(width, height));
    }
    let mut reader = reader()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(width);
    limits.max_image_height = Some(height);
    reader.limits(limits);
    catch_unwind(AssertUnwindSafe(|| reader.decode()))
        .map_err(|_| ImageError::Decode(Message::new("image-error-decoder-failed").into()))?
        .map_err(|e| ImageError::Decode(Value::Text(e.to_string())))
}
