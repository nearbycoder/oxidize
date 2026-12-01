import { Link, router } from '@inertiajs/react';
import { AtSign, CheckCheck, Heart, Mail, MessageCircle, Quote, Repeat2, UserPlus } from 'lucide-react';
import { Avatar } from '../components/Avatar';
import { AppLayout } from '../layouts/AppLayout';
import { formatRelativeTime } from '../lib/format';
import type { NotificationKind, NotificationView, TrendingTag, UserCard } from '../types';

function kindIcon(kind: NotificationKind) {
    switch (kind) {
        case 'like':
            return <Heart className="h-5 w-5 fill-rose-500 text-rose-500" />;
        case 'repost':
            return <Repeat2 className="h-5 w-5 text-emerald-500" />;
        case 'quote':
            return <Quote className="h-5 w-5 text-[#1D9BF0]" />;
        case 'reply':
            return <MessageCircle className="h-5 w-5 text-[#1D9BF0]" />;
        case 'mention':
            return <AtSign className="h-5 w-5 text-[#F53003]" />;
        case 'follow':
            return <UserPlus className="h-5 w-5 text-[#1D9BF0]" />;
        case 'dm':
            return <Mail className="h-5 w-5 text-violet-400" />;
    }
}

export default function Notifications({
    tab,
    notifications,
    trends,
    suggestions,
}: {
    tab: string;
    notifications: NotificationView[];
    trends?: TrendingTag[];
    suggestions?: UserCard[];
}) {
    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 border-b border-[var(--border)] bg-[var(--bg)]/85 backdrop-blur-md">
                <div className="flex items-center justify-between px-4 py-3">
                    <h1 className="text-xl font-black">Notifications</h1>
                    <button
                        type="button"
                        onClick={() => router.post('/notifications/read', {}, { preserveScroll: true })}
                        className="flex items-center gap-1.5 rounded-full border border-[var(--border)] px-3 py-1 text-xs font-semibold hover:bg-[var(--bg-hover)]"
                    >
                        <CheckCheck className="h-3.5 w-3.5" />
                        Mark all read
                    </button>
                </div>
                <div className="flex">
                    {[
                        { id: 'all', label: 'All' },
                        { id: 'mentions', label: 'Mentions' },
                    ].map((item) => (
                        <Link
                            key={item.id}
                            href={item.id === 'all' ? '/notifications' : '/notifications?tab=mentions'}
                            className="relative flex flex-1 items-center justify-center py-3 text-sm font-semibold hover:bg-[var(--bg-hover)]"
                        >
                            <span className={tab === item.id ? 'font-bold' : 'text-[var(--text-muted)]'}>
                                {item.label}
                            </span>
                            {tab === item.id && (
                                <span className="absolute bottom-0 h-1 w-14 rounded-full bg-[#F53003]" />
                            )}
                        </Link>
                    ))}
                </div>
            </div>

            {notifications.length === 0 ? (
                <div className="px-6 py-16 text-center text-sm text-[var(--text-muted)]">
                    Nothing here yet — engage with posts to start getting notifications.
                </div>
            ) : (
                notifications.map((n) => {
                    const href = n.post_id
                        ? `/posts/${n.post_id}`
                        : n.kind === 'dm'
                          ? '/messages'
                          : n.actor
                            ? `/@${n.actor.handle}`
                            : '/';

                    return (
                        <Link
                            key={n.id}
                            href={href}
                            className={`flex gap-3.5 border-b border-[var(--border)] px-4 py-3.5 transition hover:bg-[var(--bg-hover)] ${
                                n.read_at ? '' : 'bg-[#1D9BF0]/6'
                            }`}
                        >
                            <div className="mt-1 shrink-0">{kindIcon(n.kind)}</div>
                            <div className="min-w-0 flex-1">
                                <div className="flex items-center justify-between gap-2">
                                    {n.actor && (
                                        <Avatar
                                            name={n.actor.name}
                                            handle={n.actor.handle}
                                            avatarUrl={n.actor.avatar_url}
                                            size="sm"
                                        />
                                    )}
                                    <span className="text-xs text-[var(--text-muted)]">
                                        {formatRelativeTime(n.created_at)}
                                    </span>
                                </div>
                                <p className="mt-1.5 text-sm font-medium">{n.message}</p>
                                {n.post_excerpt && (
                                    <p className="mt-1 line-clamp-2 text-xs text-[var(--text-muted)]">
                                        {n.post_excerpt}
                                    </p>
                                )}
                            </div>
                        </Link>
                    );
                })
            )}
        </AppLayout>
    );
}
