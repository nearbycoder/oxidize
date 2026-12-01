use laravel::queue::Queueable;
use laravel::time::Timestamp;
use laravel::workflow::{Run, workflow};

use crate::actions::posts;

#[derive(Queueable)]
pub struct PublishScheduledPost {
    pub post_id: i64,
    pub scheduled_at: Timestamp,
}

#[workflow(name = "posts.publish_scheduled")]
impl PublishScheduledPost {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        if self.scheduled_at > laravel::now().into() {
            run.sleep_until(self.scheduled_at).await?;
        }

        let post_id = self.post_id;
        run.step("publish scheduled post", async move {
            posts::publish_scheduled_post(post_id).await
        })
        .await?;

        Ok(())
    }
}
