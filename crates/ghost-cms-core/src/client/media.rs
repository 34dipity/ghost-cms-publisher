//! The media-upload resource view (images, media, arbitrary files).

use std::str::FromStr;

use super::{ClientCtx, UploadResponse};
use crate::constants::MAX_PAYLOAD_BYTES;
use crate::domain::{FilesResponse, ImagesResponse, MediaResponse};
use crate::error::{CoreError, Operation, Resource, Result};
use crate::transport::{Body, HttpTransport, Method};

/// Inclusive byte limit for one file in a multipart upload.
#[derive(Clone, Copy, Debug)]
pub struct UploadLimit(u64);

impl Default for UploadLimit {
    fn default() -> Self {
        Self(MAX_PAYLOAD_BYTES)
    }
}

impl FromStr for UploadLimit {
    type Err = CoreError;

    fn from_str(value: &str) -> Result<Self> {
        match value.parse::<u64>() {
            Ok(bytes @ 1..=1_000_000_000) => Ok(Self(bytes)),
            _ => Err(CoreError::Config(
                "the upload limit must be 1 to 1000000000 bytes".to_owned(),
            )),
        }
    }
}

impl UploadLimit {
    /// Check the file length without counting multipart headers.
    ///
    /// # Errors
    /// Returns [`CoreError::TooLarge`] when the file exceeds the limit.
    pub const fn check(self, size: u64) -> Result<()> {
        if size > self.0 {
            return Err(CoreError::TooLarge {
                size,
                limit: self.0,
            });
        }
        Ok(())
    }
}

/// Binary asset uploads.
pub struct Media<'a, T: HttpTransport> {
    pub(super) ctx: &'a ClientCtx<T>,
}

impl<T: HttpTransport> Media<'_, T> {
    /// POST a multipart `file` upload to `endpoint` and return the stored URL.
    async fn upload<R: UploadResponse>(
        &self,
        endpoint: &str,
        resource: Resource,
        bytes: Vec<u8>,
        filename: &str,
        content_type: &str,
    ) -> Result<String> {
        self.ctx.upload_limit.check(bytes.len() as u64)?;
        let mut req = self.ctx.request(Method::Post, endpoint)?;
        req.body = Body::Multipart {
            field: "file".to_owned(),
            filename: filename.to_owned(),
            mime: content_type.to_owned(),
            bytes,
        };
        let parsed: R = self.ctx.send_json(req, resource, Operation::Upload).await?;
        parsed
            .first_url()
            .ok_or_else(|| CoreError::empty(resource, Operation::Upload))
    }

    /// `POST /images/upload/` — returns the CDN URL.
    ///
    /// # Errors
    /// Propagates size, transport and API errors.
    pub async fn upload_image(
        &self,
        bytes: Vec<u8>,
        filename: &str,
        content_type: &str,
    ) -> Result<String> {
        self.upload::<ImagesResponse>(
            "images/upload/",
            Resource::Image,
            bytes,
            filename,
            content_type,
        )
        .await
    }

    /// `POST /media/upload/` — audio/video; returns the CDN URL.
    ///
    /// # Errors
    /// Propagates size, transport and API errors.
    pub async fn upload_media(
        &self,
        bytes: Vec<u8>,
        filename: &str,
        content_type: &str,
    ) -> Result<String> {
        self.upload::<MediaResponse>(
            "media/upload/",
            Resource::Media,
            bytes,
            filename,
            content_type,
        )
        .await
    }

    /// `POST /files/upload/` — arbitrary file; returns the CDN URL.
    ///
    /// # Errors
    /// Propagates size, transport and API errors.
    pub async fn upload_file(
        &self,
        bytes: Vec<u8>,
        filename: &str,
        content_type: &str,
    ) -> Result<String> {
        self.upload::<FilesResponse>(
            "files/upload/",
            Resource::File,
            bytes,
            filename,
            content_type,
        )
        .await
    }
}
