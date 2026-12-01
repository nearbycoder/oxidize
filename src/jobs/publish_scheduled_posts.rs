use laravel::queue::{Queueable, job};

use crate::actions::posts;
use crate::models::{Post, PostStatus};

#[derive(Queueable)]
pub struct PublishScheduledPosts;

#[job]
impl PublishScheduledPosts {
    pub async fn handle(self) -> laravel::Result<()> {
        let now = laravel::now();
        let due_posts = Post::query()
            .filter(Post::status.eq(PostStatus::Scheduled))
            .filter(Post::scheduled_at.le(now))
            .order_by(Post::scheduled_at.asc())
            .limit(100)
            .get()
            .await?;

        for post in due_posts {
            posts::publish_scheduled_post(post.id).await?;
        }

        Ok(())
    }
}
