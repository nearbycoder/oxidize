import { Link, router, usePage } from '@inertiajs/react';
import { CalendarClock, Sparkles } from 'lucide-react';
import { useEffect, useState } from 'react';
import { PostCard } from '../components/PostCard';
import { PostComposer } from '../components/PostComposer';
import { AppLayout } from '../layouts/AppLayout';
import type { PostView, SharedProps, TrendingTag, UserCard } from '../types';

export default function Home({
    tab,
    posts,
    scheduled_count,
    max_chars,
    trends,
    suggestions,
}: {
    tab: string;
    posts: PostView[];
    scheduled_count: number;
    max_chars: number;
    trends?: TrendingTag[];
    suggestions?: UserCard[];
}) {
    const { auth, realtime } = usePage<SharedProps>().props;
    const user = auth?.user;
    const [pendingNew, setPendingNew] = useState(0);

    useEffect(() => {
        if (!realtime?.enabled) return;
        let cancelled = false;
        let leaveFn: (() => void) | undefined;

        void import('@laravel/echo-react')
            .then(({ echo }) => {
                if (cancelled) return;
                const channel = echo().channel('timeline');
                channel.listen('PostCreated', () => {
                    setPendingNew((count) => count + 1);
                });
                leaveFn = () => echo().leaveChannel('timeline');
            })
            .catch(() => {});

        return () => {
            cancelled = true;
            leaveFn?.();
        };
    }, [realtime?.enabled]);

    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 flex border-b border-[var(--border)] bg-[var(--bg)]/85 backdrop-blur-md">
                {[{ id: 'for_you', label: 'For you' }, ...(user ? [{ id: 'following', label: 'Following' }] : [])].map(
                    (item) => (
                        <Link
                            key={item.id}
                            href={item.id === 'for_you' ? '/' : '/?tab=following'}
                            className="relative flex flex-1 items-center justify-center py-3.5 text-sm font-semibold transition hover:bg-[var(--bg-hover)]"
                        >
                            <span
                                className={
                                    tab === item.id ? 'font-bold text-[var(--text)]' : 'text-[var(--text-muted)]'
                                }
                            >
                                {item.label}
                            </span>
                            {tab === item.id && (
                                <span className="absolute bottom-0 h-1 w-16 rounded-full bg-[#F53003]" />
                            )}
                        </Link>
                    ),
                )}
            </div>

            {user ? (
                <>
                    <PostComposer maxChars={max_chars} />
                    {scheduled_count > 0 && (
                        <Link
                            href="/scheduled"
                            className="flex items-center justify-between border-b border-[var(--border)] bg-[#F53003]/10 px-4 py-2 text-xs font-semibold text-[#F53003] hover:bg-[#F53003]/15"
                        >
                            <span className="flex items-center gap-2">
                                <CalendarClock className="h-4 w-4" />
                                {scheduled_count} scheduled {scheduled_count === 1 ? 'post' : 'posts'} waiting in
                                durable workflows
                            </span>
                            <span>Manage →</span>
                        </Link>
                    )}
                </>
            ) : (
                <div className="border-b border-[var(--border)] bg-gradient-to-r from-[#F53003]/15 via-transparent to-[#1D9BF0]/15 px-5 py-6">
                    <h1 className="text-2xl font-black tracking-tight">Happening now on Oxidize</h1>
                    <p className="mt-1 text-sm text-[var(--text-muted)]">
                        Full-stack Twitter / X microblogging powered by Laravel for Rust, Inertia v3, Reverb WebSockets,
                        and a 28-tool MCP server.
                    </p>
                    <div className="mt-4 flex flex-wrap gap-2.5">
                        <Link
                            href="/register"
                            className="rounded-full bg-[#F53003] px-5 py-2 text-sm font-bold text-white hover:bg-[#df2900]"
                        >
                            Create account
                        </Link>
                        <Link
                            href="/login"
                            className="rounded-full border border-[var(--border)] px-5 py-2 text-sm font-bold hover:bg-[var(--bg-hover)]"
                        >
                            Sign in
                        </Link>
                    </div>
                </div>
            )}

            {pendingNew > 0 && (
                <button
                    type="button"
                    onClick={() => {
                        setPendingNew(0);
                        router.reload({ only: ['posts'] });
                    }}
                    className="flex w-full items-center justify-center gap-2 border-b border-[var(--border)] py-3 text-sm font-semibold text-[#1D9BF0] hover:bg-[var(--bg-hover)]"
                >
                    <Sparkles className="h-4 w-4" />
                    Show {pendingNew} new {pendingNew === 1 ? 'post' : 'posts'}
                </button>
            )}

            {posts.length === 0 ? (
                <div className="px-6 py-16 text-center">
                    <p className="text-lg font-bold">Your timeline is quiet</p>
                    <p className="mt-1 text-sm text-[var(--text-muted)]">
                        {tab === 'following'
                            ? 'Follow people in Explore to populate your Following timeline.'
                            : 'Be the first to publish a post with images, GIFs, or a poll!'}
                    </p>
                    <Link
                        href="/explore"
                        className="mt-4 inline-block rounded-full bg-[#1D9BF0] px-5 py-2 text-sm font-bold text-white"
                    >
                        Explore Oxidize
                    </Link>
                </div>
            ) : (
                posts.map((post) => <PostCard key={`${post.repost_wrapper_id ?? 'p'}-${post.id}`} post={post} />)
            )}
        </AppLayout>
    );
}
