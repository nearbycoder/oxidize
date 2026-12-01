use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::support::{hot_cache, media};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadMediaInput {
    #[validate(image, max_kilobytes(15360))]
    pub file: Option<UploadedFile>,
    pub gif_url: Option<String>,
    #[validate(max_length(1000))]
    pub alt_text: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
}

#[laravel::query]
pub struct GifSearchQuery {
    #[default]
    pub q: String,
    #[default = 12]
    pub limit: usize,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<UploadMediaInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let alt_text = input.alt_text.unwrap_or_default();
    let attachment = if let Some(file) = input.file {
        media::store_uploaded_media(user.id, file, alt_text, "media").await?
    } else if let Some(gif_url) = input.gif_url.as_deref().filter(|s| !s.is_empty()) {
        media::store_external_gif(user.id, gif_url, alt_text, input.width, input.height).await?
    } else {
        return Err(laravel::abort(422));
    };

    Ok(Json(json!({ "media": attachment })))
}

pub async fn search_gifs(Query(query): Query<GifSearchQuery>) -> Json<serde_json::Value> {
    let gifs = media::search_gifs(&query.q, query.limit).await;
    Json(json!({ "gifs": gifs }))
}

pub async fn serve_gif(Params(name): Params<String>) -> laravel::Result<Response> {
    let bytes = hot_cache::get_static_gif(&name).or_abort(404)?;
    Ok(Response::new(bytes)
        .with_header("content-type", "image/gif")
        .with_header("cache-control", "public, max-age=31536000, immutable"))
}
