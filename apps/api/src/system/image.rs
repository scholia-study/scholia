//! Untrusted image uploads: validated decode and lossy WebP re-encode,
//! shared by article figures and avatars. Re-encoding strips all
//! metadata (EXIF/GPS).

use axum::extract::Multipart;
use image::{DynamicImage, ImageDecoder};

use crate::system::error::AppError;

/// Raw upload cap, enforced both by each route's `DefaultBodyLimit` and
/// explicitly by its handler for a readable error message.
pub const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

const WEBP_QUALITY: f32 = 82.0;

/// An uploaded file: its client-side name, if any, and raw bytes.
pub struct Upload {
    pub filename: Option<String>,
    pub bytes: Vec<u8>,
}

/// Read the multipart `file` part, capped at `MAX_UPLOAD_BYTES`.
pub async fn read_upload(multipart: &mut Multipart) -> Result<Upload, AppError> {
    let too_large = || AppError::BadRequest("Image exceeds the 5 MB upload limit.".into());
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::BadRequest("Malformed upload.".into()))?
    {
        if field.name() == Some("file") {
            let filename = field.file_name().map(|s| s.to_string());
            let bytes = field.bytes().await.map_err(|_| too_large())?;
            if bytes.len() > MAX_UPLOAD_BYTES {
                return Err(too_large());
            }
            return Ok(Upload {
                filename,
                bytes: bytes.to_vec(),
            });
        }
    }
    Err(AppError::BadRequest("Missing `file` field.".into()))
}

/// Decode a JPEG, PNG or WebP upload with its orientation applied, so
/// phone photos don't come out sideways. Decoder limits guard against
/// decompression bombs.
pub fn decode_upload(bytes: &[u8]) -> Result<DynamicImage, AppError> {
    let format = image::guess_format(bytes)
        .map_err(|_| AppError::BadRequest("Unrecognized image format.".into()))?;
    if !matches!(
        format,
        image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP
    ) {
        return Err(AppError::BadRequest(
            "Only JPEG, PNG, and WebP images are accepted.".into(),
        ));
    }

    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes));
    reader.set_format(format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12_000);
    limits.max_image_height = Some(12_000);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);

    let mut decoder = reader
        .into_decoder()
        .map_err(|_| AppError::BadRequest("Image could not be decoded.".into()))?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|_| AppError::BadRequest("Image could not be decoded.".into()))?;
    img.apply_orientation(orientation);
    Ok(img)
}

/// Lossy WebP; `image`'s own WebP encoder is lossless-only.
pub fn encode_webp(img: &DynamicImage) -> Vec<u8> {
    let rgba = img.to_rgba8();
    webp::Encoder::from_rgba(&rgba, rgba.width(), rgba.height())
        .encode(WEBP_QUALITY)
        .to_vec()
}

#[cfg(test)]
pub mod test_support {
    pub fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            width,
            height,
            image::Rgba([120, 80, 200, 255]),
        ));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png)
            .expect("encode test png");
        out.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::{decode_upload, encode_webp, test_support::png_bytes};

    #[test]
    fn reencodes_to_webp() {
        let webp = encode_webp(&decode_upload(&png_bytes(40, 30)).expect("decodes"));
        assert_eq!(
            image::guess_format(&webp).unwrap(),
            image::ImageFormat::WebP
        );
    }

    #[test]
    fn rejects_non_image_bytes() {
        assert!(decode_upload(b"<svg xmlns='http://www.w3.org/2000/svg'/>").is_err());
        assert!(decode_upload(&[0u8; 64]).is_err());
    }
}
