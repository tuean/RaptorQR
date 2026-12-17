//! QR symbol decoding via rxing (pure-Rust ZXing port).

use std::borrow::Cow;

use rxing::common::HybridBinarizer;
use rxing::multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader};
use rxing::{BarcodeFormat, BinaryBitmap, DecodeHints, LuminanceSource, MultiUseMultiFormatReader};

/// A luminance source that borrows the caller's buffer instead of owning a
/// fresh `Vec<u8>`.
///
/// rxing's `detect_multiple_in_luma_with_hints` takes the luma plane by value,
/// which forces the scanner to hand over its buffer and allocate a new one on
/// the next tick. Implementing the (small) source trait here lets the scanner
/// keep its scratch buffer and just lend the slice for the duration of a scan.
struct LumaSlice<'a> {
    data: Cow<'a, [u8]>,
    width: usize,
    height: usize,
    inverted: bool,
}

impl LuminanceSource for LumaSlice<'_> {
    // GenericMultipleBarcodeReader crops the bitmap to isolate neighbouring
    // symbols once one has been found.
    const SUPPORTS_CROP: bool = true;

    fn get_row(&self, y: usize) -> Option<Cow<'_, [u8]>> {
        let row = self.data.get(y * self.width..(y + 1) * self.width)?;
        Some(if self.inverted {
            Cow::Owned(self.invert_block_of_bytes(row.to_vec()))
        } else {
            Cow::Borrowed(row)
        })
    }

    fn get_column(&self, x: usize) -> Vec<u8> {
        (0..self.height)
            .map(|y| {
                let v = self.data[y * self.width + x];
                if self.inverted {
                    255 - v
                } else {
                    v
                }
            })
            .collect()
    }

    fn get_matrix(&self) -> Cow<'_, [u8]> {
        if self.inverted {
            Cow::Owned(self.invert_block_of_bytes(self.data.to_vec()))
        } else {
            Cow::Borrowed(self.data.as_ref())
        }
    }

    fn get_width(&self) -> usize {
        self.width
    }

    fn get_height(&self) -> usize {
        self.height
    }

    fn invert(&mut self) {
        self.inverted = !self.inverted;
    }

    fn get_luma8_point(&self, x: usize, y: usize) -> u8 {
        let v = self.data[y * self.width + x];
        if self.inverted {
            255 - v
        } else {
            v
        }
    }

    fn crop(
        &self,
        left: usize,
        top: usize,
        width: usize,
        height: usize,
    ) -> rxing::common::Result<Self> {
        if left + width > self.width || top + height > self.height {
            return Err(rxing::Exceptions::illegal_argument_with(
                "Crop rectangle does not fit within image data.",
            ));
        }
        let mut data = Vec::with_capacity(width * height);
        for y in top..top + height {
            let start = y * self.width + left;
            data.extend_from_slice(&self.data[start..start + width]);
        }
        Ok(Self {
            data: Cow::Owned(data),
            width,
            height,
            inverted: self.inverted,
        })
    }
}

/// Decode every QR code in a luma image; returns their raw payload bytes
/// (binary-safe, unlike `getText`).
///
/// The plane is borrowed (not consumed), so the caller can keep and reuse one
/// buffer across ticks. `try_harder` costs real time (it retries rotated/blurred
/// variants), so the cheap probe path passes `false` and only the full-speed
/// path pays for it.
pub fn scan_qrs(luma: &[u8], width: u32, height: u32, try_harder: bool) -> Vec<Vec<u8>> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let needed = width as usize * height as usize;
    if luma.len() < needed {
        return Vec::new();
    }

    let mut hints = DecodeHints::default();
    hints.PossibleFormats = Some(std::collections::HashSet::from([BarcodeFormat::QR_CODE]));
    // TryHarder helps with slightly blurry screen captures.
    hints.TryHarder = Some(try_harder);

    let source = LumaSlice {
        data: Cow::Borrowed(&luma[..needed]),
        width: width as usize,
        height: height as usize,
        inverted: false,
    };
    let mut scanner = GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
    let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));

    match scanner.decode_multiple_with_hints(&mut bitmap, &hints) {
        Ok(results) => results
            .into_iter()
            .map(|r| r.getRawBytes().to_vec())
            .filter(|b| !b.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}
