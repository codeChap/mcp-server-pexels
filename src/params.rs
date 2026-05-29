use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    Landscape,
    Portrait,
    Square,
}

impl Orientation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Landscape => "landscape",
            Self::Portrait => "portrait",
            Self::Square => "square",
        }
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PhotoSize {
    Large,
    Medium,
    Small,
}

impl PhotoSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Large => "large",
            Self::Medium => "medium",
            Self::Small => "small",
        }
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CollectionMediaType {
    Photos,
    Videos,
}

impl CollectionMediaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Photos => "photos",
            Self::Videos => "videos",
        }
    }
}

/// Parameters for `search_photos`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchPhotosParams {
    #[schemars(description = "Search query (e.g. \"mountains at sunset\")")]
    pub query: String,

    #[schemars(description = "Photo orientation: landscape, portrait, or square")]
    pub orientation: Option<Orientation>,

    #[schemars(description = "Minimum photo size: large (24MP), medium (12MP), or small (4MP)")]
    pub size: Option<PhotoSize>,

    #[schemars(
        description = "Hex color (e.g. \"ff0000\") or one of: red, orange, yellow, green, \
                       turquoise, blue, violet, pink, brown, black, gray, white"
    )]
    pub color: Option<String>,

    #[schemars(description = "Locale (e.g. \"en-US\", \"es-ES\")")]
    pub locale: Option<String>,

    #[schemars(description = "Page number (default 1)")]
    pub page: Option<u32>,

    #[schemars(description = "Results per page, max 80 (default 15)")]
    pub per_page: Option<u32>,
}

/// Parameters for `curated_photos`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct CuratedPhotosParams {
    #[schemars(description = "Page number (default 1)")]
    pub page: Option<u32>,

    #[schemars(description = "Results per page, max 80 (default 15)")]
    pub per_page: Option<u32>,
}

/// Parameters for `get_photo`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetPhotoParams {
    #[schemars(description = "Pexels photo ID")]
    pub id: u64,
}

/// Parameters for `search_videos`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchVideosParams {
    #[schemars(description = "Search query (e.g. \"ocean waves\")")]
    pub query: String,

    #[schemars(description = "Video orientation: landscape, portrait, or square")]
    pub orientation: Option<Orientation>,

    #[schemars(description = "Minimum video size: large (4K), medium (1080p), or small (480p)")]
    pub size: Option<PhotoSize>,

    #[schemars(description = "Locale (e.g. \"en-US\")")]
    pub locale: Option<String>,

    #[schemars(description = "Page number (default 1)")]
    pub page: Option<u32>,

    #[schemars(description = "Results per page, max 80 (default 15)")]
    pub per_page: Option<u32>,
}

/// Parameters for `popular_videos`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct PopularVideosParams {
    #[schemars(description = "Minimum video width in pixels")]
    pub min_width: Option<u32>,

    #[schemars(description = "Maximum video width in pixels")]
    pub max_width: Option<u32>,

    #[schemars(description = "Minimum video height in pixels")]
    pub min_height: Option<u32>,

    #[schemars(description = "Maximum video height in pixels")]
    pub max_height: Option<u32>,

    #[schemars(description = "Minimum duration in seconds")]
    pub min_duration: Option<u32>,

    #[schemars(description = "Maximum duration in seconds")]
    pub max_duration: Option<u32>,

    #[schemars(description = "Page number (default 1)")]
    pub page: Option<u32>,

    #[schemars(description = "Results per page, max 80 (default 15)")]
    pub per_page: Option<u32>,
}

/// Parameters for `get_video`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetVideoParams {
    #[schemars(description = "Pexels video ID")]
    pub id: u64,
}

/// Parameters for `featured_collections`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct FeaturedCollectionsParams {
    #[schemars(description = "Page number (default 1)")]
    pub page: Option<u32>,

    #[schemars(description = "Results per page, max 80 (default 15)")]
    pub per_page: Option<u32>,
}

/// Parameters for `collection_media`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct CollectionMediaParams {
    #[schemars(description = "Collection ID (from featured_collections)")]
    pub id: String,

    #[schemars(description = "Filter by media type: photos or videos. Omit to get both.")]
    pub media_type: Option<CollectionMediaType>,

    #[schemars(description = "Page number (default 1)")]
    pub page: Option<u32>,

    #[schemars(description = "Results per page, max 80 (default 15)")]
    pub per_page: Option<u32>,
}
