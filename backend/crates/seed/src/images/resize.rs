//! Decode, downscale and re-encode as WebP (story 11-3, AC-2). Decoding then encoding pixels
//! drops EXIF and every other metadata block (FR-60.AC-3). The encoder is lossless and pure
//! Rust, so the build needs no C toolchain. An image narrower than a target is not enlarged.

use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ExtendedColorType, ImageEncoder, ImageReader, Limits};

use super::ImagesError;

pub const THUMB_WIDTH: u32 = 300;
pub const DETAIL_WIDTH: u32 = 1200;
/// Largest original accepted, in bytes; a bigger download is refused before decoding.
pub const MAX_ORIGINAL_BYTES: usize = 25 * 1024 * 1024;
/// Largest original width or height decoded, and the decoder's allocation cap, so a
/// decompression bomb fails instead of exhausting memory.
pub const MAX_DIMENSION: u32 = 10_000;
pub const MAX_DECODE_ALLOC: u64 = 512 * 1024 * 1024;

/// The two encoded sizes of one image.
pub struct Encoded {
    pub thumb: Vec<u8>,
    pub detail: Vec<u8>,
}

fn encode_width(img: &DynamicImage, max: u32) -> Result<Vec<u8>, ImagesError> {
    let (w, h) = (img.width(), img.height());
    let rgba = if w > max {
        let nh = u32::try_from((u64::from(h) * u64::from(max) / u64::from(w)).max(1))
            .map_err(|_| ImagesError::Decode)?;
        img.resize_exact(max, nh, FilterType::Lanczos3).to_rgba8()
    } else {
        img.to_rgba8()
    };
    let mut out = Vec::new();
    WebPEncoder::new_lossless(&mut out)
        .write_image(
            rgba.as_raw(),
            rgba.width(),
            rgba.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|_| ImagesError::Decode)?;
    Ok(out)
}

/// Both sizes of the image in `bytes` (JPEG, PNG or WebP). Inputs over
/// [`MAX_ORIGINAL_BYTES`], [`MAX_DIMENSION`] or [`MAX_DECODE_ALLOC`] are `Decode` errors.
pub fn encode_pair(bytes: &[u8]) -> Result<Encoded, ImagesError> {
    if bytes.len() > MAX_ORIGINAL_BYTES {
        return Err(ImagesError::Decode);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    let mut reader = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ImagesError::Decode)?;
    reader.limits(limits);
    let img = reader.decode().map_err(|_| ImagesError::Decode)?;
    Ok(Encoded {
        thumb: encode_width(&img, THUMB_WIDTH)?,
        detail: encode_width(&img, DETAIL_WIDTH)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = Vec::new();
        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(
                &vec![0u8; (w * h * 3) as usize],
                w,
                h,
                ExtendedColorType::Rgb8,
            )
            .unwrap();
        out
    }

    #[test]
    fn story_11_3_ac2_oversized_inputs_are_refused_before_decoding() {
        assert!(encode_pair(&png(4, 4)).is_ok());
        assert_eq!(
            encode_pair(&png(MAX_DIMENSION + 1, 1)).err(),
            Some(ImagesError::Decode)
        );
        assert_eq!(
            encode_pair(&vec![0u8; MAX_ORIGINAL_BYTES + 1]).err(),
            Some(ImagesError::Decode)
        );
    }
}
