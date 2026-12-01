use laravel::cache;
use laravel::db;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::actions::social_graph::TrendingTag;

#[derive(Queueable)]
pub struct RefreshTrendingTopics;

#[job]
impl RefreshTrendingTopics {
    pub async fn handle(self) -> laravel::Result<()> {
        let cutoff = laravel::now() - 48.hours();

        let rows = db::query!(
            "SELECT h.id, COUNT(ph.id) AS recent_total
             FROM hashtags h
             LEFT JOIN post_hashtags ph ON ph.hashtag_id = h.id
             LEFT JOIN posts p ON p.id = ph.post_id AND p.status = 'published' AND p.published_at >= {cutoff}
             GROUP BY h.id"
        )
        .select()
        .await?;

        for row in rows {
            let id: i64 = row.try_get("id")?;
            let recent: i64 = row.try_get("recent_total").unwrap_or(0);
            db::query!("UPDATE hashtags SET recent_count = {recent} WHERE id = {id}")
                .update()
                .await?;
        }

        let _ = cache::forget("trending:hashtags").await;
        let _ = crate::actions::social_graph::trending_hashtags(10).await;

        Ok(())
    }
}

pub fn _keep_import(_: Option<TrendingTag>) {}
