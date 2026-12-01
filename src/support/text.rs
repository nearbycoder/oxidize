use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkPreview {
    pub url: String,
    pub host: String,
    pub title: String,
    pub description: String,
}

pub fn extract_hashtags(body: &str) -> Vec<String> {
    let mut tags = BTreeSet::new();
    let bytes = body.as_bytes();
    let mut idx = 0;

    while idx < bytes.len() {
        if bytes[idx] == b'#' && (idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric()) {
            let start = idx + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end > start {
                let tag = body[start..end].to_lowercase();
                if tag.len() <= 64 && tag.chars().any(|c| c.is_ascii_alphabetic()) {
                    tags.insert(tag);
                }
            }
            idx = end;
        } else {
            idx += 1;
        }
    }

    tags.into_iter().collect()
}

pub fn extract_mentions(body: &str) -> Vec<String> {
    let mut mentions = BTreeSet::new();
    let bytes = body.as_bytes();
    let mut idx = 0;

    while idx < bytes.len() {
        if bytes[idx] == b'@' && (idx == 0 || !(bytes[idx - 1].is_ascii_alphanumeric() || bytes[idx - 1] == b'_')) {
            let start = idx + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end > start {
                let handle = body[start..end].to_lowercase();
                if handle.len() <= 32 {
                    mentions.insert(handle);
                }
            }
            idx = end;
        } else {
            idx += 1;
        }
    }

    mentions.into_iter().collect()
}

pub fn extract_first_url(body: &str) -> Option<String> {
    for token in body.split_whitespace() {
        let candidate =
            token.trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | '"' | '\'' | ',' | '.'));
        if candidate.starts_with("https://") || candidate.starts_with("http://") {
            return Some(candidate.to_owned());
        }
    }

    None
}

pub fn build_link_preview(body: &str) -> Option<LinkPreview> {
    let url = extract_first_url(body)?;
    let without_scheme = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let host = without_scheme.split('/').next()?.to_owned();
    let path = without_scheme.strip_prefix(&host).unwrap_or("").trim_matches('/');

    let title = if path.is_empty() {
        host.clone()
    } else {
        path.split('/').next_back().unwrap_or(&host).replace(['-', '_'], " ")
    };

    Some(LinkPreview {
        url,
        host: host.clone(),
        title,
        description: format!("External link on {host}"),
    })
}
