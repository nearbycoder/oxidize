use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{messages, posts::AuthorSummary};
use crate::models::{Conversation, ConversationPolicy, User};
use crate::support::media;

#[laravel::input]
#[validate(authenticated)]
pub struct StartConversationInput {
    #[validate(required, max_length(64))]
    pub handle: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SendMessageInput {
    #[validate(max_length(2000))]
    pub body: Option<String>,
    #[validate(image, max_kilobytes(10240))]
    pub media: Option<UploadedFile>,
    pub gif_url: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let conversations = messages::list_conversations_for(user.id).await?;
    let active_conversation_id = conversations.first().map(|c| c.id);
    let (active_peer, thread) = if let Some(cid) = active_conversation_id {
        let conv = Conversation::find_or_fail(cid).await?;
        let peer = User::find_or_fail(conv.peer_id(user.id)).await?;
        let msgs = messages::load_conversation_messages(&conv, user.id, true).await?;
        (Some(AuthorSummary::from(&peer)), msgs)
    } else {
        (None, Vec::new())
    };

    Ok(inertia::render(
        "Messages/Index",
        props! {
            conversations,
            active_conversation_id,
            active_peer,
            messages => thread,
        },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, conversation: Conversation) -> laravel::Result<Page> {
    user.authorize(ConversationPolicy::view, &conversation).await?;

    let conversations = messages::list_conversations_for(user.id).await?;
    let peer = User::find_or_fail(conversation.peer_id(user.id)).await?;
    let thread = messages::load_conversation_messages(&conversation, user.id, true).await?;

    Ok(inertia::render(
        "Messages/Index",
        props! {
            conversations,
            active_conversation_id => Some(conversation.id),
            active_peer => Some(AuthorSummary::from(&peer)),
            messages => thread,
        },
    ))
}

pub async fn start(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StartConversationInput>,
) -> laravel::Result<Redirect> {
    let handle = input.handle.trim().trim_start_matches('@').to_lowercase();
    let Some(target) = User::first_where(User::handle.eq(&handle)).await? else {
        inertia::flash("toast", format!("No user found for @{handle}"))?;
        return Ok(Redirect::back());
    };

    let conv = messages::find_or_create_conversation(user.id, target.id).await?;
    Ok(redirect!(show, &conv))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    conversation: Conversation,
    Valid(input): Valid<SendMessageInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ConversationPolicy::send, &conversation).await?;

    let (media_url, media_kind) = if let Some(file) = input.media {
        let stored = media::store_uploaded_media(user.id, file, String::new(), "dm").await?;
        let kind = format!("{:?}", stored.kind).to_lowercase();
        (Some(stored.url), Some(kind))
    } else if let Some(gif) = input.gif_url.as_deref().filter(|s| !s.is_empty()) {
        (Some(gif.to_owned()), Some("gif".to_owned()))
    } else {
        (None, None)
    };

    messages::send_message(
        &user,
        conversation,
        input.body.as_deref().unwrap_or(""),
        media_url,
        media_kind,
    )
    .await?;
    Ok(Redirect::back())
}
