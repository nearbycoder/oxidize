use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, Instant};

use laravel::storage::Bytes;
use serde::Serialize;

use crate::actions::feeds::AccountAnalytics;
use crate::actions::posts::PostView;
use crate::actions::social_graph::{TrendingTag, UserCard};
use crate::models::User;

static FEED_EPOCH: AtomicU64 = AtomicU64::new(1);
static AUTH_EPOCH: AtomicU64 = AtomicU64::new(1);

type FeedKey = (u8, Option<i64>, usize, usize);
type PageKey = (String, String, Option<i64>);
type SuggestionsKey = (Option<i64>, usize);

static FEED_CACHE: OnceLock<HotMap<FeedKey, Vec<PostView>>> = OnceLock::new();
static PROFILE_CACHE: OnceLock<HotMap<PageKey, CachedProfilePage>> = OnceLock::new();
static EXPLORE_CACHE: OnceLock<HotMap<PageKey, CachedExplorePage>> = OnceLock::new();
static TRENDING_CACHE: OnceLock<HotMap<usize, Vec<TrendingTag>>> = OnceLock::new();
static MCP_TRENDING_CACHE: OnceLock<HotMap<usize, serde_json::Value>> = OnceLock::new();
static SUGGESTIONS_CACHE: OnceLock<HotMap<SuggestionsKey, Vec<UserCard>>> = OnceLock::new();
static API_TOKEN_CACHE: OnceLock<HotMap<String, CachedApiToken>> = OnceLock::new();
static STATIC_GIFS: OnceLock<RwLock<HashMap<String, Bytes>>> = OnceLock::new();

/// Zero-copy `Arc` wrapper that serializes directly without deep-cloning cached collections.
#[derive(Debug)]
pub struct Shared<T>(pub Arc<T>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T> std::ops::Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Serialize> Serialize for Shared<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.as_ref().serialize(serializer)
    }
}

pub fn is_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("APP_ENV").map(|v| v != "testing").unwrap_or(true))
}

pub fn feed_epoch() -> u64 {
    FEED_EPOCH.load(Ordering::Acquire)
}

pub fn bump_feed_epoch() {
    FEED_EPOCH.fetch_add(1, Ordering::AcqRel);
}

pub fn bump_auth_epoch() {
    AUTH_EPOCH.fetch_add(1, Ordering::AcqRel);
}

struct Entry<T> {
    epoch: u64,
    expires_at: Instant,
    value: Arc<T>,
}

struct HotMap<K, V> {
    ttl: Duration,
    max_entries: usize,
    inner: RwLock<HashMap<K, Entry<V>>>,
}

impl<K: Eq + Hash, V> HotMap<K, V> {
    fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            ttl,
            max_entries,
            inner: RwLock::new(HashMap::with_capacity(128)),
        }
    }

    fn get<Q>(&self, key: &Q, epoch: u64) -> Option<Arc<V>>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if !is_enabled() {
            return None;
        }
        let guard = self.inner.read().ok()?;
        let entry = guard.get(key)?;
        if entry.epoch == epoch && Instant::now() < entry.expires_at {
            Some(Arc::clone(&entry.value))
        } else {
            None
        }
    }

    fn insert(&self, key: K, epoch: u64, value: Arc<V>) {
        if !is_enabled() {
            return;
        }
        if let Ok(mut guard) = self.inner.write() {
            if guard.len() >= self.max_entries {
                let now = Instant::now();
                guard.retain(|_, v| v.epoch == epoch && now < v.expires_at);
                if guard.len() >= self.max_entries {
                    guard.clear();
                }
            }
            guard.insert(
                key,
                Entry {
                    epoch,
                    expires_at: Instant::now() + self.ttl,
                    value,
                },
            );
        }
    }
}

pub fn get_feed(key: &FeedKey) -> Option<Shared<Vec<PostView>>> {
    FEED_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(15), 2048))
        .get(key, feed_epoch())
        .map(Shared)
}

pub fn put_feed(key: FeedKey, posts: Vec<PostView>) -> Shared<Vec<PostView>> {
    let arc = Arc::new(posts);
    FEED_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(15), 2048))
        .insert(key, feed_epoch(), Arc::clone(&arc));
    Shared(arc)
}

#[derive(Clone)]
pub struct CachedProfilePage {
    pub profile: Shared<User>,
    pub relationship: Shared<UserCard>,
    pub posts: Shared<Vec<PostView>>,
    pub analytics: Option<Shared<AccountAnalytics>>,
    pub blocked: bool,
}

pub fn get_profile(key: &PageKey) -> Option<Arc<CachedProfilePage>> {
    PROFILE_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(15), 2048))
        .get(key, feed_epoch())
}

pub fn put_profile(key: PageKey, page: CachedProfilePage) -> Arc<CachedProfilePage> {
    let arc = Arc::new(page);
    PROFILE_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(15), 2048))
        .insert(key, feed_epoch(), Arc::clone(&arc));
    arc
}

#[derive(Clone)]
pub struct CachedExplorePage {
    pub posts: Shared<Vec<PostView>>,
    pub users: Shared<Vec<UserCard>>,
}

pub fn get_explore(key: &PageKey) -> Option<Arc<CachedExplorePage>> {
    EXPLORE_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(15), 2048))
        .get(key, feed_epoch())
}

pub fn put_explore(key: PageKey, page: CachedExplorePage) -> Arc<CachedExplorePage> {
    let arc = Arc::new(page);
    EXPLORE_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(15), 2048))
        .insert(key, feed_epoch(), Arc::clone(&arc));
    arc
}

pub fn get_trending(limit: usize) -> Option<Shared<Vec<TrendingTag>>> {
    TRENDING_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(30), 32))
        .get(&limit, feed_epoch())
        .map(Shared)
}

pub fn put_trending(limit: usize, tags: Vec<TrendingTag>) -> Shared<Vec<TrendingTag>> {
    let arc = Arc::new(tags);
    TRENDING_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(30), 32))
        .insert(limit, feed_epoch(), Arc::clone(&arc));
    Shared(arc)
}

pub fn get_mcp_trending(limit: usize) -> Option<Arc<serde_json::Value>> {
    MCP_TRENDING_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(30), 32))
        .get(&limit, feed_epoch())
}

pub fn put_mcp_trending(limit: usize, value: serde_json::Value) -> Arc<serde_json::Value> {
    let arc = Arc::new(value);
    MCP_TRENDING_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(30), 32))
        .insert(limit, feed_epoch(), Arc::clone(&arc));
    arc
}

pub fn get_suggestions(viewer_id: Option<i64>, limit: usize) -> Option<Shared<Vec<UserCard>>> {
    SUGGESTIONS_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(30), 2048))
        .get(&(viewer_id, limit), feed_epoch())
        .map(Shared)
}

pub fn put_suggestions(viewer_id: Option<i64>, limit: usize, users: Vec<UserCard>) -> Shared<Vec<UserCard>> {
    let arc = Arc::new(users);
    SUGGESTIONS_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(30), 2048))
        .insert((viewer_id, limit), feed_epoch(), Arc::clone(&arc));
    Shared(arc)
}

#[derive(Clone)]
pub struct CachedApiToken {
    pub token_id: i64,
    pub user: User,
    pub expires_at: Option<laravel::time::Timestamp>,
    pub last_db_touch: Instant,
}

pub fn get_api_token(hash: &str) -> Option<Arc<CachedApiToken>> {
    API_TOKEN_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(60), 4096))
        .get(hash, AUTH_EPOCH.load(Ordering::Acquire))
}

pub fn put_api_token(hash: String, entry: CachedApiToken) {
    API_TOKEN_CACHE
        .get_or_init(|| HotMap::new(Duration::from_secs(60), 4096))
        .insert(hash, AUTH_EPOCH.load(Ordering::Acquire), Arc::new(entry));
}

pub fn get_static_gif(name: &str) -> Option<Bytes> {
    let map = STATIC_GIFS.get_or_init(|| RwLock::new(HashMap::new()));

    if let Ok(guard) = map.read()
        && let Some(bytes) = guard.get(name)
    {
        return Some(bytes.clone());
    }

    if name.contains('/') || name.contains('\\') || name.contains("..") || !name.ends_with(".gif") {
        return None;
    }

    let path = std::path::Path::new("public/gifs").join(name);
    let data = std::fs::read(path).ok()?;
    let bytes = Bytes::from(data);

    if let Ok(mut guard) = map.write() {
        guard.insert(name.to_owned(), bytes.clone());
    }

    Some(bytes)
}
