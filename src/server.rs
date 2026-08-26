use rmcp::{
    ErrorData as McpError, ServerHandler, handler::server::tool::ToolRouter,
    handler::server::wrapper::Parameters, model::*, tool, tool_handler, tool_router,
};
use tracing::debug;

use crate::api::{
    CollectionMediaResponse, CollectionsResponse, PexelsClient, Photo, PhotosResponse, Video,
    VideosResponse,
};
use crate::params::{
    CollectionMediaParams, CuratedPhotosParams, FeaturedCollectionsParams, GetPhotoParams,
    GetVideoParams, PopularVideosParams, SearchPhotosParams, SearchVideosParams,
};

#[derive(Clone)]
pub struct PexelsServer {
    client: std::sync::Arc<PexelsClient>,
    tool_router: ToolRouter<Self>,
}

impl PexelsServer {
    fn validate_per_page(per_page: Option<u32>) -> Result<(), McpError> {
        if let Some(n) = per_page
            && (n == 0 || n > 80)
        {
            return Err(McpError::invalid_params(
                format!("per_page must be between 1 and 80, got {n}"),
                None,
            ));
        }
        Ok(())
    }

    fn push_opt<T: ToString>(
        query: &mut Vec<(&'static str, String)>,
        key: &'static str,
        val: Option<T>,
    ) {
        if let Some(v) = val {
            query.push((key, v.to_string()));
        }
    }
}

#[tool_router]
impl PexelsServer {
    pub fn new(client: PexelsClient) -> Self {
        Self {
            client: std::sync::Arc::new(client),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Search Pexels photos by query, with optional filters for orientation, \
                       size, color, and locale."
    )]
    async fn search_photos(
        &self,
        Parameters(p): Parameters<SearchPhotosParams>,
    ) -> Result<CallToolResult, McpError> {
        debug!(query = %p.query, "search_photos");
        Self::validate_per_page(p.per_page)?;

        let mut query: Vec<(&str, String)> = vec![("query", p.query)];
        if let Some(o) = p.orientation {
            query.push(("orientation", o.as_str().to_string()));
        }
        if let Some(s) = p.size {
            query.push(("size", s.as_str().to_string()));
        }
        Self::push_opt(&mut query, "color", p.color);
        Self::push_opt(&mut query, "locale", p.locale);
        Self::push_opt(&mut query, "page", p.page);
        Self::push_opt(&mut query, "per_page", p.per_page);

        match self
            .client
            .get::<PhotosResponse>("/v1/search", &query)
            .await
        {
            Ok(resp) => Ok(CallToolResult::success(vec![Content::text(
                resp.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "Get a curated set of high-quality photos hand-picked by Pexels.")]
    async fn curated_photos(
        &self,
        Parameters(p): Parameters<CuratedPhotosParams>,
    ) -> Result<CallToolResult, McpError> {
        Self::validate_per_page(p.per_page)?;
        let mut query: Vec<(&str, String)> = Vec::new();
        Self::push_opt(&mut query, "page", p.page);
        Self::push_opt(&mut query, "per_page", p.per_page);

        match self
            .client
            .get::<PhotosResponse>("/v1/curated", &query)
            .await
        {
            Ok(resp) => Ok(CallToolResult::success(vec![Content::text(
                resp.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "Retrieve a single photo by its Pexels ID.")]
    async fn get_photo(
        &self,
        Parameters(p): Parameters<GetPhotoParams>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/v1/photos/{}", p.id);
        match self.client.get::<Photo>(&path, &[]).await {
            Ok(photo) => Ok(CallToolResult::success(vec![Content::text(
                photo.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Search Pexels videos by query, with optional filters for orientation, \
                       size, and locale."
    )]
    async fn search_videos(
        &self,
        Parameters(p): Parameters<SearchVideosParams>,
    ) -> Result<CallToolResult, McpError> {
        debug!(query = %p.query, "search_videos");
        Self::validate_per_page(p.per_page)?;

        let mut query: Vec<(&str, String)> = vec![("query", p.query)];
        if let Some(o) = p.orientation {
            query.push(("orientation", o.as_str().to_string()));
        }
        if let Some(s) = p.size {
            query.push(("size", s.as_str().to_string()));
        }
        Self::push_opt(&mut query, "locale", p.locale);
        Self::push_opt(&mut query, "page", p.page);
        Self::push_opt(&mut query, "per_page", p.per_page);

        match self
            .client
            .get::<VideosResponse>("/videos/search", &query)
            .await
        {
            Ok(resp) => Ok(CallToolResult::success(vec![Content::text(
                resp.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Get popular Pexels videos, with optional dimension and duration filters."
    )]
    async fn popular_videos(
        &self,
        Parameters(p): Parameters<PopularVideosParams>,
    ) -> Result<CallToolResult, McpError> {
        Self::validate_per_page(p.per_page)?;

        let mut query: Vec<(&str, String)> = Vec::new();
        Self::push_opt(&mut query, "min_width", p.min_width);
        Self::push_opt(&mut query, "max_width", p.max_width);
        Self::push_opt(&mut query, "min_height", p.min_height);
        Self::push_opt(&mut query, "max_height", p.max_height);
        Self::push_opt(&mut query, "min_duration", p.min_duration);
        Self::push_opt(&mut query, "max_duration", p.max_duration);
        Self::push_opt(&mut query, "page", p.page);
        Self::push_opt(&mut query, "per_page", p.per_page);

        match self
            .client
            .get::<VideosResponse>("/videos/popular", &query)
            .await
        {
            Ok(resp) => Ok(CallToolResult::success(vec![Content::text(
                resp.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "Retrieve a single video by its Pexels ID.")]
    async fn get_video(
        &self,
        Parameters(p): Parameters<GetVideoParams>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/videos/videos/{}", p.id);
        match self.client.get::<Video>(&path, &[]).await {
            Ok(video) => Ok(CallToolResult::success(vec![Content::text(
                video.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "List Pexels featured collections (curated themed sets of media).")]
    async fn featured_collections(
        &self,
        Parameters(p): Parameters<FeaturedCollectionsParams>,
    ) -> Result<CallToolResult, McpError> {
        Self::validate_per_page(p.per_page)?;
        let mut query: Vec<(&str, String)> = Vec::new();
        Self::push_opt(&mut query, "page", p.page);
        Self::push_opt(&mut query, "per_page", p.per_page);

        match self
            .client
            .get::<CollectionsResponse>("/v1/collections/featured", &query)
            .await
        {
            Ok(resp) => Ok(CallToolResult::success(vec![Content::text(
                resp.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Get the photos and/or videos in a specific collection by ID. \
                       Filter with media_type=photos or media_type=videos."
    )]
    async fn collection_media(
        &self,
        Parameters(p): Parameters<CollectionMediaParams>,
    ) -> Result<CallToolResult, McpError> {
        Self::validate_per_page(p.per_page)?;

        let mut query: Vec<(&str, String)> = Vec::new();
        if let Some(t) = p.media_type {
            query.push(("type", t.as_str().to_string()));
        }
        Self::push_opt(&mut query, "page", p.page);
        Self::push_opt(&mut query, "per_page", p.per_page);

        let path = format!("/v1/collections/{}", p.id);
        match self
            .client
            .get::<CollectionMediaResponse>(&path, &query)
            .await
        {
            Ok(resp) => Ok(CallToolResult::success(vec![Content::text(
                resp.to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }
}

#[tool_handler]
impl ServerHandler for PexelsServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "mcp-server-pexels",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(
                "Pexels MCP server. Tools: search_photos, curated_photos, get_photo, \
                 search_videos, popular_videos, get_video, featured_collections, \
                 collection_media. Provides stock photo & video search via the Pexels API.",
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_per_page_ok() {
        assert!(PexelsServer::validate_per_page(None).is_ok());
        assert!(PexelsServer::validate_per_page(Some(1)).is_ok());
        assert!(PexelsServer::validate_per_page(Some(15)).is_ok());
        assert!(PexelsServer::validate_per_page(Some(80)).is_ok());
    }

    #[test]
    fn validate_per_page_rejects_zero_and_over_80() {
        assert!(PexelsServer::validate_per_page(Some(0)).is_err());
        assert!(PexelsServer::validate_per_page(Some(81)).is_err());
        assert!(PexelsServer::validate_per_page(Some(1000)).is_err());
    }
}
