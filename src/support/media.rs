use std::io::Cursor;

use base64::Engine as _;
use image::ImageReader;
use laravel::http::{UploadedFile, client};
use laravel::model::create;
use laravel::storage;
use serde::{Deserialize, Serialize};

use crate::config::services::MediaConfig;
use crate::models::{MediaAttachment, MediaKind};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GifResult {
    pub id: String,
    pub title: String,
    pub url: String,
    pub preview_url: String,
    pub width: i32,
    pub height: i32,
    pub source: String,
}

pub fn active_media_disk() -> String {
    let disk = laravel::config().section::<MediaConfig>().disk.clone();
    if disk.is_empty() { "public".to_owned() } else { disk }
}

pub struct DetectedImageMeta {
    pub ext: &'static str,
    pub mime: &'static str,
    pub kind: MediaKind,
    pub width: Option<i32>,
    pub height: Option<i32>,
}

pub fn detect_image_meta(bytes: &[u8]) -> Option<DetectedImageMeta> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let format = reader.format()?;

    let (ext, mime, kind) = match format {
        image::ImageFormat::Gif => ("gif", "image/gif", MediaKind::Gif),
        image::ImageFormat::Png => ("png", "image/png", MediaKind::Image),
        image::ImageFormat::Jpeg => ("jpg", "image/jpeg", MediaKind::Image),
        image::ImageFormat::WebP => ("webp", "image/webp", MediaKind::Image),
        _ => return None,
    };

    let (width, height) = reader
        .into_dimensions()
        .ok()
        .map(|(w, h)| (Some(w as i32), Some(h as i32)))
        .unwrap_or((None, None));

    Some(DetectedImageMeta {
        ext,
        mime,
        kind,
        width,
        height,
    })
}

pub async fn store_uploaded_media(
    user_id: i64,
    file: UploadedFile,
    alt_text: String,
    folder: &str,
) -> laravel::Result<MediaAttachment> {
    let bytes = file.bytes().await?;
    store_raw_media(user_id, &bytes, alt_text, folder).await
}

pub async fn store_base64_media(
    user_id: i64,
    data_base64: &str,
    alt_text: String,
    folder: &str,
) -> laravel::Result<MediaAttachment> {
    let trimmed = data_base64
        .split_once("base64,")
        .map(|(_, rest)| rest)
        .unwrap_or(data_base64)
        .trim();

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(trimmed)
        .map_err(|_| laravel::abort(422))?;

    store_raw_media(user_id, &bytes, alt_text, folder).await
}

pub async fn store_raw_media(
    user_id: i64,
    bytes: &[u8],
    alt_text: String,
    folder: &str,
) -> laravel::Result<MediaAttachment> {
    if bytes.is_empty() || bytes.len() > 15 * 1024 * 1024 {
        return Err(laravel::abort(422));
    }

    let Some(DetectedImageMeta {
        ext,
        mime,
        kind,
        width,
        height,
    }) = detect_image_meta(bytes)
    else {
        return Err(laravel::abort(422));
    };

    let disk_name = active_media_disk();
    let filename = format!("{}.{ext}", laravel::str::ulid());
    let path = format!("{folder}/{filename}");
    let disk = storage::disk(&disk_name)?;
    disk.put(&path, bytes).await?;

    let url = if disk_name == "public" {
        format!("/storage/{path}")
    } else {
        disk.url(&path).await.unwrap_or_else(|_| format!("/storage/{path}"))
    };

    create!(MediaAttachment {
        user_id,
        disk: disk_name,
        path,
        url,
        kind,
        mime_type: mime,
        size_bytes: bytes.len() as i64,
        width,
        height,
        alt_text: alt_text.chars().take(1000).collect::<String>(),
    })
    .await
}

pub async fn store_external_gif(
    user_id: i64,
    gif_url: &str,
    alt_text: String,
    width: Option<i32>,
    height: Option<i32>,
) -> laravel::Result<MediaAttachment> {
    if !(gif_url.starts_with("https://")
        || gif_url.starts_with("http://")
        || gif_url.starts_with("/storage/")
        || gif_url.starts_with("/gifs/"))
    {
        return Err(laravel::abort(422));
    }

    create!(MediaAttachment {
        user_id,
        disk: "external",
        path: gif_url,
        url: gif_url,
        kind: MediaKind::Gif,
        mime_type: "image/gif",
        size_bytes: 0,
        width,
        height,
        alt_text: alt_text.chars().take(1000).collect::<String>(),
    })
    .await
}

pub async fn search_gifs(query: &str, limit: usize) -> Vec<GifResult> {
    let config = laravel::config().section::<MediaConfig>().clone();
    let limit = limit.clamp(1, 24);

    if !config.tenor_api_key.is_empty()
        && let Ok(results) = search_tenor(&config.tenor_api_key, query, limit).await
        && !results.is_empty()
    {
        return results;
    }

    if !config.giphy_api_key.is_empty()
        && let Ok(results) = search_giphy(&config.giphy_api_key, query, limit).await
        && !results.is_empty()
    {
        return results;
    }

    builtin_gif_catalog(query, limit)
}

async fn search_tenor(api_key: &str, query: &str, limit: usize) -> laravel::Result<Vec<GifResult>> {
    let endpoint = if query.trim().is_empty() {
        format!("https://tenor.googleapis.com/v2/featured?key={api_key}&limit={limit}&media_filter=gif,tinygif")
    } else {
        format!(
            "https://tenor.googleapis.com/v2/search?q={}&key={api_key}&limit={limit}&media_filter=gif,tinygif",
            urlencoding_simple(query)
        )
    };

    let response: serde_json::Value = client::get(&endpoint).ensure_successful().await?.json()?;

    let results = response["results"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let gif = &item["media_formats"]["gif"];
            let preview = &item["media_formats"]["tinygif"];
            let url = gif["url"].as_str()?.to_owned();
            let preview_url = preview["url"].as_str().unwrap_or(&url).to_owned();
            let dims = gif["dims"].as_array();
            let width = dims.and_then(|d| d.first()).and_then(|v| v.as_i64()).unwrap_or(480) as i32;
            let height = dims.and_then(|d| d.get(1)).and_then(|v| v.as_i64()).unwrap_or(270) as i32;

            Some(GifResult {
                id: item["id"].as_str().unwrap_or_default().to_owned(),
                title: item["content_description"].as_str().unwrap_or("GIF").to_owned(),
                url,
                preview_url,
                width,
                height,
                source: "tenor".to_owned(),
            })
        })
        .collect();

    Ok(results)
}

async fn search_giphy(api_key: &str, query: &str, limit: usize) -> laravel::Result<Vec<GifResult>> {
    let endpoint = if query.trim().is_empty() {
        format!("https://api.giphy.com/v1/gifs/trending?api_key={api_key}&limit={limit}&rating=pg-13")
    } else {
        format!(
            "https://api.giphy.com/v1/gifs/search?api_key={api_key}&q={}&limit={limit}&rating=pg-13",
            urlencoding_simple(query)
        )
    };

    let response: serde_json::Value = client::get(&endpoint).ensure_successful().await?.json()?;

    let results = response["data"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let original = &item["images"]["original"];
            let preview = &item["images"]["fixed_width"];
            let url = original["url"].as_str()?.to_owned();
            let preview_url = preview["url"].as_str().unwrap_or(&url).to_owned();
            let width = original["width"].as_str().and_then(|v| v.parse().ok()).unwrap_or(480);
            let height = original["height"].as_str().and_then(|v| v.parse().ok()).unwrap_or(270);

            Some(GifResult {
                id: item["id"].as_str().unwrap_or_default().to_owned(),
                title: item["title"].as_str().unwrap_or("GIF").to_owned(),
                url,
                preview_url,
                width,
                height,
                source: "giphy".to_owned(),
            })
        })
        .collect();

    Ok(results)
}

pub fn builtin_gif_catalog(query: &str, limit: usize) -> Vec<GifResult> {
    let all = vec![
        GifResult {
            id: "ferris-ship".into(),
            title: "Ship it! Ferris launch celebration".into(),
            url: "/gifs/ship-it.gif".into(),
            preview_url: "/gifs/ship-it.gif".into(),
            width: 320,
            height: 200,
            source: "oxidize".into(),
        },
        GifResult {
            id: "blazing-fast".into(),
            title: "Blazingly fast Rust compile".into(),
            url: "/gifs/blazing-fast.gif".into(),
            preview_url: "/gifs/blazing-fast.gif".into(),
            width: 320,
            height: 200,
            source: "oxidize".into(),
        },
        GifResult {
            id: "mind-blown".into(),
            title: "Mind blown reaction pulse".into(),
            url: "/gifs/mind-blown.gif".into(),
            preview_url: "/gifs/mind-blown.gif".into(),
            width: 320,
            height: 200,
            source: "oxidize".into(),
        },
        GifResult {
            id: "party-parrot".into(),
            title: "Party deploy celebration confetti".into(),
            url: "/gifs/party-deploy.gif".into(),
            preview_url: "/gifs/party-deploy.gif".into(),
            width: 320,
            height: 200,
            source: "oxidize".into(),
        },
        GifResult {
            id: "coffee-code".into(),
            title: "Coffee and coding midnight hack".into(),
            url: "/gifs/coffee-code.gif".into(),
            preview_url: "/gifs/coffee-code.gif".into(),
            width: 320,
            height: 200,
            source: "oxidize".into(),
        },
        GifResult {
            id: "zero-downtime".into(),
            title: "Zero downtime Coolify push green check".into(),
            url: "/gifs/zero-downtime.gif".into(),
            preview_url: "/gifs/zero-downtime.gif".into(),
            width: 320,
            height: 200,
            source: "oxidize".into(),
        },
    ];

    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return all.into_iter().take(limit).collect();
    }

    let filtered: Vec<GifResult> = all
        .iter()
        .filter(|g| g.title.to_lowercase().contains(&q) || g.id.contains(&q))
        .take(limit)
        .cloned()
        .collect();

    if filtered.is_empty() {
        all.into_iter().take(limit).collect()
    } else {
        filtered
    }
}

fn urlencoding_simple(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push_str("%20"),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}
