//! Decode, downscale and re-encode as WebP (story 11-3, AC-2). Decoding then encoding pixels
//! drops EXIF and every other metadata block (FR-60.AC-3). The encoder is lossless and pure
//! Rust, so the build needs no C toolchain. An image narrower than a target is not enlarged.

use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ExtendedColorType, ImageEncoder};

use super::ImagesError;

pub const THUMB_WIDTH: u32 = 300;
pub const DETAIL_WIDTH: u32 = 1200;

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

/// Both sizes of the image in `bytes` (JPEG, PNG or WebP).
pub fn encode_pair(bytes: &[u8]) -> Result<Encoded, ImagesError> {
    let img = image::load_from_memory(bytes).map_err(|_| ImagesError::Decode)?;
    Ok(Encoded {
        thumb: encode_width(&img, THUMB_WIDTH)?,
        detail: encode_width(&img, DETAIL_WIDTH)?,
    })
}
