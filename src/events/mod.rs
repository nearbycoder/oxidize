use laravel::event::Event;

#[derive(Event)]
#[event(broadcast(public = "timeline"))]
pub struct PostCreated {
    pub post_id: i64,
    pub user_id: i64,
    pub author_handle: String,
    pub is_reply: bool,
    pub is_repost: bool,
}

#[derive(Event)]
#[event(broadcast(private = "users.{user_id}"))]
pub struct NotificationCreated {
    pub notification_id: i64,
    pub user_id: i64,
    pub kind: String,
    pub message: String,
    pub unread_count: i64,
}

#[derive(Event)]
#[event(broadcast(private = "conversations.{conversation_id}", private = "users.{recipient_id}"))]
pub struct DirectMessageCreated {
    pub message_id: i64,
    pub conversation_id: i64,
    pub sender_id: i64,
    pub sender_handle: String,
    pub recipient_id: i64,
    pub body: String,
    pub media_url: Option<String>,
    pub media_kind: Option<String>,
}
