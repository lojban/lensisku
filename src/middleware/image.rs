use actix_web::{
    dev::{JsonBody, Payload},
    error::JsonPayloadError,
    FromRequest, HttpRequest,
};
use futures::future::LocalBoxFuture;
use image::imageops::FilterType;
use image::DynamicImage;
use image::GenericImageView;
use serde::de::DeserializeOwned;
use webp::Encoder;

/// Allow for base64 expansion without increasing the JSON limit of unrelated routes.
/// A single upload carries up to 5 MiB. Item requests may carry two 8 MiB images
/// and 5 MiB of audio. The service still enforces each decoded file limit.
pub(crate) struct ImageJson<T, const MIB: usize = 8>(pub T);

impl<T, const MIB: usize> std::ops::Deref for ImageJson<T, MIB> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: DeserializeOwned + 'static, const MIB: usize> FromRequest for ImageJson<T, MIB> {
    type Error = JsonPayloadError;
    type Future = LocalBoxFuture<'static, Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let body = JsonBody::<T>::new(req, payload, None, true).limit(MIB * 1024 * 1024);
        Box::pin(async move { body.await.map(Self) })
    }
}

const MAX_DIMENSION: u32 = 256;
const WEBP_QUALITY: f32 = 75.0; // Good balance for avatars
const WEBP_TARGET_SIZE: usize = 20 * 1024; // Target 20KB for avatars

pub struct ImageProcessor;

impl ImageProcessor {
    pub fn compress_avatar(data: &[u8], _mime_type: &str) -> Result<(Vec<u8>, String), String> {
        // Load image
        let img =
            image::load_from_memory(data).map_err(|e| format!("Failed to load image: {}", e))?;

        // Resize maintaining aspect ratio
        let resized = Self::resize_maintain_aspect(&img);

        // Convert to WebP with optimized settings
        let rgba = resized.to_rgba8();
        let width = rgba.width();
        let height = rgba.height();

        let encoder = Encoder::from_rgba(&rgba, width, height);
        let mut webp = encoder.encode(WEBP_QUALITY);

        // If resulting WebP is too large, gradually reduce quality until we meet target size
        let mut current_quality = WEBP_QUALITY;
        while webp.len() > WEBP_TARGET_SIZE && current_quality > 30.0 {
            current_quality -= 5.0;
            let encoder = Encoder::from_rgba(&rgba, width, height);
            webp = encoder.encode(current_quality);
        }

        Ok((webp.to_vec(), "image/webp".to_string()))
    }

    fn resize_maintain_aspect(img: &DynamicImage) -> DynamicImage {
        let (width, height) = img.dimensions();

        if width <= MAX_DIMENSION && height <= MAX_DIMENSION {
            return img.clone();
        }

        let ratio = width as f32 / height as f32;
        let (new_width, new_height) = if width > height {
            (MAX_DIMENSION, (MAX_DIMENSION as f32 / ratio) as u32)
        } else {
            ((MAX_DIMENSION as f32 * ratio) as u32, MAX_DIMENSION)
        };

        img.resize_exact(new_width, new_height, FilterType::Lanczos3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jbovlaste::{dto::ImageData, service::validate_image};
    use actix_web::test::TestRequest;
    use base64::{engine::general_purpose::STANDARD, Engine};

    #[actix_web::test]
    async fn webp_json_accepts_full_size_and_rejects_oversized_requests() {
        let req = TestRequest::post().set_json(serde_json::json!({
            "mime_type": "image/webp", "data": STANDARD.encode(vec![0; 5 * 1024 * 1024])
        }));
        let (req, mut payload) = req.to_http_parts();
        let image = ImageJson::<ImageData>::from_request(&req, &mut payload)
            .await
            .unwrap();
        assert_eq!(image.mime_type, "image/webp");
        let (req, mut payload) = TestRequest::post()
            .insert_header(("content-type", "application/json"))
            .insert_header(("content-length", "8388609"))
            .to_http_parts();
        assert!(matches!(
            ImageJson::<ImageData>::from_request(&req, &mut payload).await,
            Err(JsonPayloadError::OverflowKnownLength { .. })
        ));
    }

    #[test]
    fn webp_upload_round_trips_through_definition_and_avatar_processing() {
        let mut data = std::io::Cursor::new(Vec::new());
        DynamicImage::new_rgba8(32, 16)
            .write_to(&mut data, image::ImageFormat::WebP)
            .unwrap();
        let bytes = data.into_inner();
        let mime = crate::utils::detect_image_mime_from_content(&bytes, "upload").unwrap();
        assert_eq!(mime, "image/webp");
        validate_image(&ImageData {
            data: STANDARD.encode(&bytes),
            mime_type: mime.clone(),
        })
        .unwrap();
        let (avatar, content_type) = ImageProcessor::compress_avatar(&bytes, &mime).unwrap();
        assert_eq!(content_type, mime);
        assert_eq!(
            image::load_from_memory(&avatar).unwrap().dimensions(),
            (32, 16)
        );
    }
}
