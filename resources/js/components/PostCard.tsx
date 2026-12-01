import { Link, router, usePage } from '@inertiajs/react';
import {
    BarChart3,
    Bookmark,
    ExternalLink,
    Heart,
    Link2,
    MessageCircle,
    MoreHorizontal,
    Pencil,
    Pin,
    Quote,
    Repeat2,
    Trash2,
    UserX,
    VolumeX,
    X,
} from 'lucide-react';
import { useState } from 'react';
import { formatCompact, formatFullDate, formatRelativeTime } from '../lib/format';
import type { PostView, SharedProps } from '../types';
import { Avatar, VerifiedBadge } from './Avatar';
import { MediaGrid } from './MediaGrid';
import { PollCard } from './PollCard';
import { PostComposer } from './PostComposer';
import { RichText } from './RichText';

export function PostCard({
    post,
    isDetail = false,
    showThreadLine = false,
}: {
    post: PostView;
    isDetail?: boolean;
    showThreadLine?: boolean;
}) {
    const { auth } = usePage<SharedProps>().props;
    const viewer = auth?.user;

    const [menuOpen, setMenuOpen] = useState(false);
    const [repostMenuOpen, setRepostMenuOpen] = useState(false);
    const [replyModalOpen, setReplyModalOpen] = useState(false);
    const [quoteModalOpen, setQuoteModalOpen] = useState(false);
    const [editModalOpen, setEditModalOpen] = useState(false);
    const [analyticsOpen, setAnalyticsOpen] = useState(false);
    const [editBody, setEditBody] = useState(post.body);
    const [copied, setCopied] = useState(false);

    function requireAuth(action: () => void) {
        if (!viewer) {
            router.visit('/login');
            return;
        }
        action();
    }

    function toggleLike(e: React.MouseEvent) {
        e.stopPropagation();
        requireAuth(() => router.post(`/posts/${post.id}/like`, {}, { preserveScroll: true }));
    }

    function toggleRepost(e: React.MouseEvent) {
        e.stopPropagation();
        setRepostMenuOpen(false);
        requireAuth(() => router.post(`/posts/${post.id}/repost`, {}, { preserveScroll: true }));
    }

    function toggleBookmark(e: React.MouseEvent) {
        e.stopPropagation();
        requireAuth(() => router.post(`/posts/${post.id}/bookmark`, {}, { preserveScroll: true }));
    }

    function copyLink(e: React.MouseEvent) {
        e.stopPropagation();
        const url = `${window.location.origin}/posts/${post.id}`;
        void navigator.clipboard?.writeText(url);
        setCopied(true);
        setMenuOpen(false);
        setTimeout(() => setCopied(false), 1800);
    }

    function submitEdit(e: React.FormEvent) {
        e.preventDefault();
        router.patch(
            `/posts/${post.id}`,
            { body: editBody },
            {
                preserveScroll: true,
                onSuccess: () => setEditModalOpen(false),
            },
        );
    }

    const displayTime = post.published_at ?? post.created_at;

    return (
        <article
            onClick={() => {
                if (!isDetail) router.visit(`/posts/${post.id}`);
            }}
            className={`relative border-b border-[var(--border)] px-3.5 py-3 transition sm:px-4 ${
                isDetail ? '' : 'cursor-pointer hover:bg-[var(--bg-hover)]'
            }`}
        >
            {post.is_pinned && (
                <div className="mb-1 flex items-center gap-2 pl-7 text-xs font-semibold text-[var(--text-muted)]">
                    <Pin className="h-3.5 w-3.5" />
                    <span>Pinned</span>
                </div>
            )}

            {post.reposted_by && (
                <div className="mb-1 flex items-center gap-2 pl-7 text-xs font-semibold text-[var(--text-muted)]">
                    <Repeat2 className="h-3.5 w-3.5" />
                    <Link
                        href={`/@${post.reposted_by.handle}`}
                        onClick={(e) => e.stopPropagation()}
                        className="hover:underline"
                    >
                        {post.reposted_by.name} reposted
                    </Link>
                </div>
            )}

            <div className="flex gap-3">
                <div className="flex flex-col items-center">
                    <Link href={`/@${post.author.handle}`} onClick={(e) => e.stopPropagation()} prefetch>
                        <Avatar
                            name={post.author.name}
                            handle={post.author.handle}
                            avatarUrl={post.author.avatar_url}
                            size="md"
                        />
                    </Link>
                    {showThreadLine && <div className="mt-1.5 w-0.5 flex-1 rounded-full bg-[var(--border)]" />}
                </div>

                <div className="min-w-0 flex-1">
                    <div className="flex items-start justify-between gap-2">
                        <div className="flex min-w-0 flex-wrap items-center gap-x-1 text-[15px]">
                            <Link
                                href={`/@${post.author.handle}`}
                                onClick={(e) => e.stopPropagation()}
                                prefetch
                                className="truncate font-bold hover:underline"
                            >
                                {post.author.name}
                            </Link>
                            <VerifiedBadge kind={post.author.verified_kind} />
                            <Link
                                href={`/@${post.author.handle}`}
                                onClick={(e) => e.stopPropagation()}
                                className="truncate text-[var(--text-muted)]"
                            >
                                @{post.author.handle}
                            </Link>
                            <span className="text-[var(--text-muted)]">·</span>
                            <Link
                                href={`/posts/${post.id}`}
                                onClick={(e) => e.stopPropagation()}
                                title={formatFullDate(displayTime)}
                                className="text-sm text-[var(--text-muted)] hover:underline"
                            >
                                {formatRelativeTime(displayTime)}
                            </Link>
                            {post.edited_at && <span className="text-xs text-[var(--text-muted)]">(edited)</span>}
                        </div>

                        <div className="relative" onClick={(e) => e.stopPropagation()}>
                            <button
                                type="button"
                                onClick={() => setMenuOpen((prev) => !prev)}
                                className="rounded-full p-1.5 text-[var(--text-muted)] hover:bg-[#1D9BF0]/10 hover:text-[#1D9BF0]"
                                aria-label="Post options"
                            >
                                <MoreHorizontal className="h-4 w-4" />
                            </button>

                            {menuOpen && (
                                <div className="absolute right-0 z-30 mt-1 w-48 overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg)] py-1 shadow-xl">
                                    <button
                                        type="button"
                                        onClick={copyLink}
                                        className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm hover:bg-[var(--bg-hover)]"
                                    >
                                        <Link2 className="h-4 w-4" />
                                        <span>Copy link</span>
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => {
                                            setMenuOpen(false);
                                            setAnalyticsOpen(true);
                                        }}
                                        className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm hover:bg-[var(--bg-hover)]"
                                    >
                                        <BarChart3 className="h-4 w-4" />
                                        <span>View post analytics</span>
                                    </button>
                                    {post.can_edit && (
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setMenuOpen(false);
                                                setEditBody(post.body);
                                                setEditModalOpen(true);
                                            }}
                                            className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm hover:bg-[var(--bg-hover)]"
                                        >
                                            <Pencil className="h-4 w-4" />
                                            <span>Edit post</span>
                                        </button>
                                    )}
                                    {post.can_delete && (
                                        <>
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    setMenuOpen(false);
                                                    router.post(`/posts/${post.id}/pin`, {}, { preserveScroll: true });
                                                }}
                                                className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm hover:bg-[var(--bg-hover)]"
                                            >
                                                <Pin className="h-4 w-4" />
                                                <span>{post.is_pinned ? 'Unpin' : 'Pin to profile'}</span>
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    setMenuOpen(false);
                                                    router.delete(`/posts/${post.id}`, { preserveScroll: true });
                                                }}
                                                className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm text-rose-500 hover:bg-rose-500/10"
                                            >
                                                <Trash2 className="h-4 w-4" />
                                                <span>Delete</span>
                                            </button>
                                        </>
                                    )}
                                    {viewer && viewer.id !== post.author.id && (
                                        <>
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    setMenuOpen(false);
                                                    router.post(
                                                        `/users/${post.author.id}/mute`,
                                                        {},
                                                        { preserveScroll: true },
                                                    );
                                                }}
                                                className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm hover:bg-[var(--bg-hover)]"
                                            >
                                                <VolumeX className="h-4 w-4" />
                                                <span>Mute @{post.author.handle}</span>
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    setMenuOpen(false);
                                                    router.post(
                                                        `/users/${post.author.id}/block`,
                                                        {},
                                                        { preserveScroll: true },
                                                    );
                                                }}
                                                className="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-sm text-rose-500 hover:bg-rose-500/10"
                                            >
                                                <UserX className="h-4 w-4" />
                                                <span>Block @{post.author.handle}</span>
                                            </button>
                                        </>
                                    )}
                                </div>
                            )}
                        </div>
                    </div>

                    {post.reply_to_handle && (
                        <p className="mt-0.5 text-xs text-[var(--text-muted)]">
                            Replying to{' '}
                            <Link
                                href={`/@${post.reply_to_handle}`}
                                onClick={(e) => e.stopPropagation()}
                                className="text-[#1D9BF0] hover:underline"
                            >
                                @{post.reply_to_handle}
                            </Link>
                        </p>
                    )}

                    {post.body && (
                        <div className={`mt-1 break-words leading-relaxed ${isDetail ? 'text-[17px]' : 'text-[15px]'}`}>
                            <RichText text={post.body} />
                        </div>
                    )}

                    <MediaGrid media={post.media} isSensitive={post.is_sensitive} />

                    {post.poll && <PollCard poll={post.poll} />}

                    {post.link_preview && post.media.length === 0 && !post.quoted_post && (
                        <a
                            href={post.link_preview.url}
                            target="_blank"
                            rel="noreferrer"
                            onClick={(e) => e.stopPropagation()}
                            className="mt-3 flex items-center justify-between gap-3 rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] px-3.5 py-2.5 transition hover:border-[#1D9BF0]/50"
                        >
                            <div className="min-w-0">
                                <p className="truncate text-xs text-[var(--text-muted)]">{post.link_preview.host}</p>
                                <p className="truncate text-sm font-semibold">{post.link_preview.title}</p>
                                <p className="truncate text-xs text-[var(--text-muted)]">
                                    {post.link_preview.description}
                                </p>
                            </div>
                            <ExternalLink className="h-4 w-4 shrink-0 text-[var(--text-muted)]" />
                        </a>
                    )}

                    {post.quoted_post && (
                        <Link
                            href={`/posts/${post.quoted_post.id}`}
                            onClick={(e) => e.stopPropagation()}
                            className="mt-3 block rounded-2xl border border-[var(--border)] p-3 transition hover:bg-[var(--bg-hover)]"
                        >
                            <div className="flex items-center gap-1.5 text-xs">
                                <Avatar
                                    name={post.quoted_post.author.name}
                                    handle={post.quoted_post.author.handle}
                                    avatarUrl={post.quoted_post.author.avatar_url}
                                    size="xs"
                                />
                                <span className="font-bold">{post.quoted_post.author.name}</span>
                                <VerifiedBadge kind={post.quoted_post.author.verified_kind} className="h-3.5 w-3.5" />
                                <span className="text-[var(--text-muted)]">
                                    @{post.quoted_post.author.handle} ·{' '}
                                    {formatRelativeTime(post.quoted_post.published_at ?? post.quoted_post.created_at)}
                                </span>
                            </div>
                            {post.quoted_post.body && (
                                <p className="mt-1.5 break-words text-sm leading-snug">{post.quoted_post.body}</p>
                            )}
                            {post.quoted_post.media.length > 0 && (
                                <img
                                    src={post.quoted_post.media[0].url}
                                    alt={post.quoted_post.media[0].alt_text}
                                    className="mt-2 max-h-56 w-full rounded-xl object-cover"
                                />
                            )}
                        </Link>
                    )}

                    {isDetail && (
                        <div className="mt-3 border-b border-[var(--border)] pb-3 text-sm text-[var(--text-muted)]">
                            {formatFullDate(displayTime)} ·{' '}
                            <strong className="text-[var(--text)]">{formatCompact(post.views_count)}</strong> Views
                        </div>
                    )}

                    <div
                        onClick={(e) => e.stopPropagation()}
                        className="mt-2.5 flex max-w-md items-center justify-between text-[var(--text-muted)]"
                    >
                        <button
                            type="button"
                            onClick={() => requireAuth(() => setReplyModalOpen(true))}
                            className="group flex items-center gap-1.5 text-xs transition hover:text-[#1D9BF0]"
                        >
                            <span className="rounded-full p-1.5 group-hover:bg-[#1D9BF0]/10">
                                <MessageCircle className="h-[17px] w-[17px]" />
                            </span>
                            <span>{post.replies_count > 0 ? formatCompact(post.replies_count) : ''}</span>
                        </button>

                        <div className="relative">
                            <button
                                type="button"
                                onClick={() => setRepostMenuOpen((prev) => !prev)}
                                className={`group flex items-center gap-1.5 text-xs transition ${
                                    post.is_reposted ? 'text-emerald-500' : 'hover:text-emerald-500'
                                }`}
                            >
                                <span className="rounded-full p-1.5 group-hover:bg-emerald-500/10">
                                    <Repeat2 className="h-[17px] w-[17px]" />
                                </span>
                                <span>
                                    {post.reposts_count + post.quotes_count > 0
                                        ? formatCompact(post.reposts_count + post.quotes_count)
                                        : ''}
                                </span>
                            </button>

                            {repostMenuOpen && (
                                <div className="absolute left-0 top-8 z-30 w-36 overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg)] py-1 shadow-xl">
                                    <button
                                        type="button"
                                        onClick={toggleRepost}
                                        className="flex w-full items-center gap-2 px-3 py-2 text-left text-xs font-semibold hover:bg-[var(--bg-hover)]"
                                    >
                                        <Repeat2 className="h-4 w-4 text-emerald-500" />
                                        <span>{post.is_reposted ? 'Undo repost' : 'Repost'}</span>
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => {
                                            setRepostMenuOpen(false);
                                            requireAuth(() => setQuoteModalOpen(true));
                                        }}
                                        className="flex w-full items-center gap-2 px-3 py-2 text-left text-xs font-semibold hover:bg-[var(--bg-hover)]"
                                    >
                                        <Quote className="h-4 w-4 text-[#1D9BF0]" />
                                        <span>Quote post</span>
                                    </button>
                                </div>
                            )}
                        </div>

                        <button
                            type="button"
                            onClick={toggleLike}
                            className={`group flex items-center gap-1.5 text-xs transition ${
                                post.is_liked ? 'text-rose-500' : 'hover:text-rose-500'
                            }`}
                        >
                            <span className="rounded-full p-1.5 group-hover:bg-rose-500/10">
                                <Heart className={`h-[17px] w-[17px] ${post.is_liked ? 'fill-rose-500' : ''}`} />
                            </span>
                            <span>{post.likes_count > 0 ? formatCompact(post.likes_count) : ''}</span>
                        </button>

                        <button
                            type="button"
                            onClick={() => setAnalyticsOpen(true)}
                            className="group flex items-center gap-1.5 text-xs transition hover:text-[#1D9BF0]"
                        >
                            <span className="rounded-full p-1.5 group-hover:bg-[#1D9BF0]/10">
                                <BarChart3 className="h-[17px] w-[17px]" />
                            </span>
                            <span>{post.views_count > 0 ? formatCompact(post.views_count) : ''}</span>
                        </button>

                        <div className="flex items-center gap-1">
                            <button
                                type="button"
                                onClick={toggleBookmark}
                                className={`rounded-full p-1.5 transition ${
                                    post.is_bookmarked ? 'text-[#1D9BF0]' : 'hover:bg-[#1D9BF0]/10 hover:text-[#1D9BF0]'
                                }`}
                                title="Bookmark"
                            >
                                <Bookmark
                                    className={`h-[17px] w-[17px] ${post.is_bookmarked ? 'fill-[#1D9BF0]' : ''}`}
                                />
                            </button>
                            <button
                                type="button"
                                onClick={copyLink}
                                className="rounded-full p-1.5 transition hover:bg-[#1D9BF0]/10 hover:text-[#1D9BF0]"
                                title={copied ? 'Copied!' : 'Copy link'}
                            >
                                <Link2 className="h-[17px] w-[17px]" />
                            </button>
                        </div>
                    </div>
                </div>
            </div>

            {replyModalOpen && (
                <ModalShell title="Reply" onClose={() => setReplyModalOpen(false)}>
                    <div className="border-b border-[var(--border)] px-4 py-3 text-sm">
                        <div className="flex items-center gap-2">
                            <Avatar
                                name={post.author.name}
                                handle={post.author.handle}
                                avatarUrl={post.author.avatar_url}
                                size="sm"
                            />
                            <span className="font-bold">{post.author.name}</span>
                            <span className="text-[var(--text-muted)]">@{post.author.handle}</span>
                        </div>
                        <p className="mt-2 pl-10 text-[var(--text)]">{post.body}</p>
                    </div>
                    <PostComposer
                        replyTo={post}
                        placeholder="Post your reply"
                        submitLabel="Reply"
                        autoFocus
                        onSuccess={() => setReplyModalOpen(false)}
                    />
                </ModalShell>
            )}

            {quoteModalOpen && (
                <ModalShell title="Quote post" onClose={() => setQuoteModalOpen(false)}>
                    <PostComposer
                        quoteOf={post}
                        placeholder="Add your commentary..."
                        submitLabel="Quote"
                        autoFocus
                        onSuccess={() => setQuoteModalOpen(false)}
                    />
                </ModalShell>
            )}

            {editModalOpen && (
                <ModalShell title="Edit post" onClose={() => setEditModalOpen(false)}>
                    <form onSubmit={submitEdit} className="p-4">
                        <textarea
                            value={editBody}
                            onChange={(e) => setEditBody(e.target.value)}
                            rows={4}
                            autoFocus
                            className="w-full rounded-xl border border-[var(--border)] bg-transparent p-3 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                        <div className="mt-3 flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setEditModalOpen(false)}
                                className="rounded-full border border-[var(--border)] px-4 py-1.5 text-sm font-semibold"
                            >
                                Cancel
                            </button>
                            <button
                                type="submit"
                                className="rounded-full bg-[#F53003] px-4 py-1.5 text-sm font-bold text-white"
                            >
                                Save changes
                            </button>
                        </div>
                    </form>
                </ModalShell>
            )}

            {analyticsOpen && (
                <ModalShell title="Post Analytics" onClose={() => setAnalyticsOpen(false)}>
                    <div className="p-5">
                        <p className="line-clamp-3 rounded-xl border border-[var(--border)] bg-[var(--bg-card)] p-3 text-sm">
                            {post.body || '(Media post)'}
                        </p>
                        <div className="mt-4 grid grid-cols-3 gap-3">
                            {[
                                ['Views', post.views_count],
                                ['Likes', post.likes_count],
                                ['Reposts', post.reposts_count],
                                ['Replies', post.replies_count],
                                ['Quotes', post.quotes_count],
                                ['Bookmarks', post.bookmarks_count],
                            ].map(([label, val]) => (
                                <div
                                    key={String(label)}
                                    className="rounded-xl border border-[var(--border)] p-3 text-center"
                                >
                                    <p className="text-xl font-bold">{formatCompact(Number(val))}</p>
                                    <p className="text-xs text-[var(--text-muted)]">{label}</p>
                                </div>
                            ))}
                        </div>
                    </div>
                </ModalShell>
            )}
        </article>
    );
}

function ModalShell({ title, onClose, children }: { title: string; onClose: () => void; children: React.ReactNode }) {
    return (
        <div
            onClick={(e) => {
                e.stopPropagation();
                onClose();
            }}
            className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 px-3 pt-6 backdrop-blur-sm sm:px-4 sm:pt-16"
        >
            <div
                onClick={(e) => e.stopPropagation()}
                className="max-h-[90dvh] w-full max-w-xl overflow-y-auto rounded-2xl border border-[var(--border)] bg-[var(--bg)] shadow-2xl"
            >
                <div className="sticky top-0 z-10 flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg)] px-4 py-3">
                    <h2 className="text-base font-bold">{title}</h2>
                    <button
                        type="button"
                        onClick={onClose}
                        className="rounded-full p-1 hover:bg-[var(--bg-hover)]"
                        aria-label="Close modal"
                    >
                        <X className="h-5 w-5" />
                    </button>
                </div>
                {children}
            </div>
        </div>
    );
}
