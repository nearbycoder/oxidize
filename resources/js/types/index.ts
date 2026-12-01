export type VerifiedKind = 'none' | 'blue' | 'gold' | 'dev';
export type ThemeMode = 'light' | 'dim' | 'lights_out';
export type ReplyPolicy = 'everyone' | 'following' | 'mentioned';
export type PostStatus = 'published' | 'scheduled' | 'draft';
export type MediaKind = 'image' | 'gif';
export type NotificationKind = 'like' | 'reply' | 'repost' | 'quote' | 'mention' | 'follow' | 'dm';
export type DmRelation = 'mutual' | 'following' | 'follower' | 'other';

export interface User {
    id: number;
    name: string;
    handle: string;
    email: string;
    bio: string;
    location: string;
    website: string;
    avatar_url: string | null;
    banner_url: string | null;
    verified_kind: VerifiedKind;
    is_protected: boolean;
    pinned_post_id: number | null;
    followers_count: number;
    following_count: number;
    posts_count: number;
    theme: ThemeMode;
    created_at: string;
    updated_at: string;
}

export interface AuthorSummary {
    id: number;
    name: string;
    handle: string;
    avatar_url: string | null;
    verified_kind: VerifiedKind;
    bio: string;
    followers_count: number;
    following_count: number;
}

export interface UserCard {
    id: number;
    name: string;
    handle: string;
    bio: string;
    avatar_url: string | null;
    verified_kind: VerifiedKind;
    is_protected: boolean;
    followers_count: number;
    following_count: number;
    posts_count: number;
    is_following: boolean;
    follows_viewer: boolean;
    is_blocked: boolean;
    is_muted: boolean;
}

export interface MediaView {
    id: number;
    url: string;
    kind: MediaKind;
    mime_type: string;
    width: number | null;
    height: number | null;
    alt_text: string;
}

export interface PollOptionView {
    id: number;
    label: string;
    votes_count: number;
    percentage: number;
}

export interface PollView {
    id: number;
    expires_at: string;
    is_expired: boolean;
    total_votes: number;
    viewer_vote_option_id: number | null;
    options: PollOptionView[];
}

export interface LinkPreview {
    url: string;
    host: string;
    title: string;
    description: string;
}

export interface EmbeddedPostView {
    id: number;
    body: string;
    author: AuthorSummary;
    media: MediaView[];
    published_at: string | null;
    created_at: string;
    is_sensitive: boolean;
}

export interface PostView {
    id: number;
    body: string;
    author: AuthorSummary;
    reply_to_id: number | null;
    reply_to_handle: string | null;
    thread_root_id: number | null;
    reposted_by: AuthorSummary | null;
    repost_wrapper_id: number | null;
    quoted_post: EmbeddedPostView | null;
    media: MediaView[];
    poll: PollView | null;
    link_preview: LinkPreview | null;
    reply_policy: ReplyPolicy;
    is_sensitive: boolean;
    status: PostStatus;
    scheduled_at: string | null;
    published_at: string | null;
    edited_at: string | null;
    created_at: string;
    likes_count: number;
    reposts_count: number;
    replies_count: number;
    quotes_count: number;
    bookmarks_count: number;
    views_count: number;
    is_liked: boolean;
    is_reposted: boolean;
    is_bookmarked: boolean;
    is_pinned: boolean;
    can_edit: boolean;
    can_delete: boolean;
}

export interface TrendingTag {
    tag: string;
    posts_count: number;
    recent_count: number;
}

export interface NotificationView {
    id: number;
    kind: NotificationKind;
    message: string;
    post_id: number | null;
    post_excerpt: string | null;
    actor: AuthorSummary | null;
    read_at: string | null;
    created_at: string;
}

export interface DirectMessageView {
    id: number;
    conversation_id: number;
    sender_id: number;
    sender_handle: string;
    body: string;
    media_url: string | null;
    media_kind: string | null;
    read_at: string | null;
    created_at: string;
}

export interface ConversationSummary {
    id: number;
    peer: AuthorSummary;
    last_message: DirectMessageView | null;
    unread_count: number;
    last_message_at: string | null;
}

export interface DmRecipient {
    id: number;
    name: string;
    handle: string;
    avatar_url: string | null;
    verified_kind: VerifiedKind;
    relation: DmRelation;
}

export interface UserList {
    id: number;
    owner_id: number;
    name: string;
    description: string;
    is_private: boolean;
    banner_url: string | null;
    members_count: number;
    created_at: string;
}

export interface ApiToken {
    id: number;
    name: string;
    token_prefix: string;
    abilities: string;
    last_used_at: string | null;
    expires_at: string | null;
    created_at: string;
}

export interface SocialAccount {
    id: number;
    provider: string;
    provider_id: string;
    provider_nickname: string | null;
    provider_avatar: string | null;
    created_at: string;
}

export interface AccountAnalytics {
    posts_count: number;
    followers_count: number;
    following_count: number;
    total_likes: number;
    total_reposts: number;
    total_replies: number;
    total_views: number;
    total_bookmarks: number;
    engagement_rate: number;
    top_posts: PostView[];
}

export interface GifResult {
    id: string;
    title: string;
    url: string;
    preview_url: string;
    width: number;
    height: number;
    source: string;
}

export interface SharedProps {
    name?: string;
    auth?: {
        user: User | null;
    };
    counts?: {
        notifications: number;
        messages: number;
    };
    realtime?: {
        enabled: boolean;
    };
    status?: string | null;
    [key: string]: unknown;
}
