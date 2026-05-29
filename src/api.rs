use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::Duration;
use thiserror::Error;
use tracing::instrument;

const DEFAULT_BASE_URL: &str = "https://api.pexels.com";

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("Pexels API error ({status}): {body}")]
    Api {
        status: reqwest::StatusCode,
        body: String,
    },
}

pub struct PexelsClient {
    api_key: String,
    base_url: String,
    http: Client,
}

impl PexelsClient {
    pub fn new(api_key: String) -> Self {
        Self::with_base_url(api_key, DEFAULT_BASE_URL.to_string())
    }

    pub fn with_base_url(api_key: String, base_url: String) -> Self {
        Self {
            api_key,
            base_url,
            http: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("Failed to build reqwest client"),
        }
    }

    #[instrument(skip(self, query), fields(path = %path))]
    pub async fn get<Resp: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Resp, ApiError> {
        let url = format!("{}{path}", self.base_url);
        let response = self
            .http
            .get(&url)
            .header("Authorization", &self.api_key)
            .query(query)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body = match response.text().await {
                Ok(text) => text,
                Err(e) => format!("<failed to read response body: {e}>"),
            };
            tracing::warn!(status = %status, "API request failed");
            return Err(ApiError::Api { status, body });
        }

        Ok(response.json::<Resp>().await?)
    }
}

// ---------------------------------------------------------------------------
// Photos API types
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize)]
pub struct PhotosResponse {
    #[serde(default)]
    pub total_results: Option<u64>,
    pub page: u32,
    pub per_page: u32,
    pub photos: Vec<Photo>,
    #[serde(default)]
    pub next_page: Option<String>,
    #[serde(default)]
    pub prev_page: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Photo {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub url: String,
    pub photographer: String,
    pub photographer_url: String,
    pub photographer_id: u64,
    #[serde(default)]
    pub avg_color: Option<String>,
    pub src: PhotoSrc,
    #[serde(default)]
    pub alt: Option<String>,
    #[serde(default)]
    pub liked: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PhotoSrc {
    pub original: String,
    pub large2x: String,
    pub large: String,
    pub medium: String,
    pub small: String,
    pub portrait: String,
    pub landscape: String,
    pub tiny: String,
}

// ---------------------------------------------------------------------------
// Videos API types
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize)]
pub struct VideosResponse {
    #[serde(default)]
    pub total_results: Option<u64>,
    pub page: u32,
    pub per_page: u32,
    pub videos: Vec<Video>,
    #[serde(default)]
    pub next_page: Option<String>,
    #[serde(default)]
    pub prev_page: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Video {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub url: String,
    pub image: String,
    pub duration: u32,
    pub user: VideoUser,
    pub video_files: Vec<VideoFile>,
    #[serde(default)]
    pub video_pictures: Vec<VideoPicture>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct VideoUser {
    pub id: u64,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct VideoFile {
    pub id: u64,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default)]
    pub file_type: Option<String>,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub fps: Option<f32>,
    pub link: String,
    #[serde(default)]
    pub size: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct VideoPicture {
    pub id: u64,
    pub picture: String,
    pub nr: u32,
}

// ---------------------------------------------------------------------------
// Collections API types
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize)]
pub struct CollectionsResponse {
    pub collections: Vec<Collection>,
    pub page: u32,
    pub per_page: u32,
    pub total_results: u64,
    #[serde(default)]
    pub next_page: Option<String>,
    #[serde(default)]
    pub prev_page: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Collection {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    pub private: bool,
    pub media_count: u64,
    pub photos_count: u64,
    pub videos_count: u64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CollectionMediaResponse {
    pub id: String,
    pub media: Vec<CollectionMedia>,
    pub page: u32,
    pub per_page: u32,
    pub total_results: u64,
    #[serde(default)]
    pub next_page: Option<String>,
    #[serde(default)]
    pub prev_page: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum CollectionMedia {
    Photo(Photo),
    Video(Video),
}

// ---------------------------------------------------------------------------
// Display formatting — terse, AI-friendly summaries
// ---------------------------------------------------------------------------

impl fmt::Display for Photo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let alt = self.alt.as_deref().unwrap_or("");
        write!(
            f,
            "id={} {}x{} by {} \"{alt}\"\n  page: {}\n  original: {}",
            self.id, self.width, self.height, self.photographer, self.url, self.src.original
        )
    }
}

impl fmt::Display for PhotosResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(total) = self.total_results {
            writeln!(
                f,
                "{} results — page {} (per_page {})",
                total, self.page, self.per_page
            )?;
        } else {
            writeln!(f, "page {} (per_page {})", self.page, self.per_page)?;
        }
        for (i, p) in self.photos.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{p}")?;
        }
        if let Some(next) = &self.next_page {
            write!(f, "\n\nnext_page: {next}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Video {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "id={} {}x{} {}s by {}\n  page: {}\n  thumb: {}",
            self.id, self.width, self.height, self.duration, self.user.name, self.url, self.image
        )?;
        let best = self
            .video_files
            .iter()
            .max_by_key(|v| v.width.unwrap_or(0).saturating_mul(v.height.unwrap_or(0)));
        if let Some(file) = best {
            let dims = match (file.width, file.height) {
                (Some(w), Some(h)) => format!(" {w}x{h}"),
                _ => String::new(),
            };
            let q = file.quality.as_deref().unwrap_or("?");
            write!(f, "\n  download ({q}{dims}): {}", file.link)?;
        }
        Ok(())
    }
}

impl fmt::Display for VideosResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(total) = self.total_results {
            writeln!(
                f,
                "{} results — page {} (per_page {})",
                total, self.page, self.per_page
            )?;
        } else {
            writeln!(f, "page {} (per_page {})", self.page, self.per_page)?;
        }
        for (i, v) in self.videos.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{v}")?;
        }
        if let Some(next) = &self.next_page {
            write!(f, "\n\nnext_page: {next}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Collection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let desc = self.description.as_deref().unwrap_or("");
        write!(
            f,
            "id={} \"{}\" {} items ({} photos, {} videos){}{}",
            self.id,
            self.title,
            self.media_count,
            self.photos_count,
            self.videos_count,
            if desc.is_empty() { "" } else { "\n  " },
            desc
        )
    }
}

impl fmt::Display for CollectionsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{} collections — page {} (per_page {})",
            self.total_results, self.page, self.per_page
        )?;
        for (i, c) in self.collections.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{c}")?;
        }
        if let Some(next) = &self.next_page {
            write!(f, "\n\nnext_page: {next}")?;
        }
        Ok(())
    }
}

impl fmt::Display for CollectionMediaResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "collection {} — {} items, page {} (per_page {})",
            self.id, self.total_results, self.page, self.per_page
        )?;
        for (i, m) in self.media.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            match m {
                CollectionMedia::Photo(p) => write!(f, "[photo] {p}")?,
                CollectionMedia::Video(v) => write!(f, "[video] {v}")?,
            }
        }
        if let Some(next) = &self.next_page {
            write!(f, "\n\nnext_page: {next}")?;
        }
        Ok(())
    }
}
