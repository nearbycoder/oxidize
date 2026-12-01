mod mcp_serve;
mod tokens;
mod trends;

use laravel::schedule::{self, Schedule};

use crate::jobs::{PublishScheduledPosts, RefreshTrendingTopics};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.job(PublishScheduledPosts).every_minute();
    schedule.job(RefreshTrendingTopics).every_fifteen_minutes();
}
