use laravel::console::{Console, command};

use crate::jobs::{PublishScheduledPosts, RefreshTrendingTopics};

/// Recompute trending hashtags and publish any due scheduled posts.
#[command("trends:refresh")]
pub async fn refresh_trends_cmd(console: &mut Console) -> laravel::Result<()> {
    RefreshTrendingTopics.handle().await?;
    PublishScheduledPosts.handle().await?;
    console.success("Trending hashtags refreshed and due scheduled posts published.");
    Ok(())
}
