import { Link, router, usePage } from '@inertiajs/react';
import { Flame, Search } from 'lucide-react';
import { useState } from 'react';
import { Avatar, VerifiedBadge } from '../components/Avatar';
import { PostCard } from '../components/PostCard';
import { AppLayout } from '../layouts/AppLayout';
import { formatCompact } from '../lib/format';
import type { PostView, SharedProps, TrendingTag, UserCard } from '../types';

export default function Explore({
    query,
    tab,
    posts,
    users,
    trends,
    suggestions,
}: {
    query: string;
    tab: string;
    posts: PostView[];
    users: UserCard[];
    trends: TrendingTag[];
    suggestions: UserCard[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const [searchInput, setSearchInput] = useState(query);

    function submit(e: React.FormEvent) {
        e.preventDefault();
        router.visit(`/explore?q=${encodeURIComponent(searchInput.trim())}&tab=${tab}`);
    }

    const tabs = [
        { id: 'top', label: 'Top' },
        { id: 'latest', label: 'Latest' },
        { id: 'people', label: 'People' },
        { id: 'media', label: 'Media' },
    ];

    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 border-b border-[var(--border)] bg-[var(--bg)]/85 backdrop-blur-md">
                <form onSubmit={submit} className="px-4 py-2.5">
                    <div className="relative">
                        <Search className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--text-muted)]" />
                        <input
                            type="search"
                            enterKeyHint="search"
                            value={searchInput}
                            onChange={(e) => setSearchInput(e.target.value)}
                            placeholder="Search posts, #hashtags, or @people..."
                            className="w-full rounded-full border border-[var(--border)] bg-[var(--bg-card)] py-2 pl-10 pr-4 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                    </div>
                </form>

                {query && (
                    <div className="flex">
                        {tabs.map((item) => (
                            <Link
                                key={item.id}
                                href={`/explore?q=${encodeURIComponent(query)}&tab=${item.id}`}
                                className="relative flex flex-1 items-center justify-center py-3 text-sm font-semibold hover:bg-[var(--bg-hover)]"
                            >
                                <span
                                    className={
                                        tab === item.id ? 'font-bold text-[var(--text)]' : 'text-[var(--text-muted)]'
                                    }
                                >
                                    {item.label}
                                </span>
                                {tab === item.id && (
                                    <span className="absolute bottom-0 h-1 w-14 rounded-full bg-[#F53003]" />
                                )}
                            </Link>
                        ))}
                    </div>
                )}
            </div>

            {!query && trends.length > 0 && (
                <section className="border-b border-[var(--border)] px-4 py-4">
                    <h2 className="flex items-center gap-2 text-lg font-extrabold">
                        <Flame className="h-5 w-5 text-[#F53003]" />
                        Trending now
                    </h2>
                    <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
                        {trends.slice(0, 8).map((tag, idx) => (
                            <Link
                                key={tag.tag}
                                href={`/hashtag/${encodeURIComponent(tag.tag)}`}
                                className="flex flex-col rounded-xl border border-[var(--border)] bg-[var(--bg-card)] px-3.5 py-2.5 transition hover:border-[#F53003]/50"
                            >
                                <span className="text-[11px] text-[var(--text-muted)]">#{idx + 1} · Trending</span>
                                <span className="text-sm font-bold">#{tag.tag}</span>
                                <span className="text-xs text-[var(--text-muted)]">
                                    {formatCompact(tag.posts_count)} {tag.posts_count === 1 ? 'post' : 'posts'}
                                </span>
                            </Link>
                        ))}
                    </div>
                </section>
            )}

            {(tab === 'people' || (query && users.length > 0 && tab === 'top')) && users.length > 0 && (
                <section className="border-b border-[var(--border)]">
                    <h3 className="px-4 pt-3 text-base font-extrabold">People</h3>
                    {users.map((person) => (
                        <div
                            key={person.id}
                            className="flex items-start justify-between gap-3 border-b border-[var(--border)]/60 px-4 py-3 last:border-b-0 hover:bg-[var(--bg-hover)]"
                        >
                            <Link href={`/@${person.handle}`} className="flex min-w-0 gap-3">
                                <Avatar
                                    name={person.name}
                                    handle={person.handle}
                                    avatarUrl={person.avatar_url}
                                    size="md"
                                />
                                <div className="min-w-0">
                                    <p className="flex items-center gap-1 font-bold hover:underline">
                                        <span className="truncate">{person.name}</span>
                                        <VerifiedBadge kind={person.verified_kind} />
                                    </p>
                                    <p className="text-xs text-[var(--text-muted)]">@{person.handle}</p>
                                    {person.bio && <p className="mt-1 line-clamp-2 text-sm">{person.bio}</p>}
                                </div>
                            </Link>
                            {auth?.user?.id !== person.id && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        if (!auth?.user) {
                                            router.visit('/login');
                                            return;
                                        }
                                        router.post(`/users/${person.id}/follow`, {}, { preserveScroll: true });
                                    }}
                                    className={`shrink-0 rounded-full px-4 py-1.5 text-xs font-bold ${
                                        person.is_following
                                            ? 'border border-[var(--border)]'
                                            : 'bg-[var(--text)] text-[var(--bg)]'
                                    }`}
                                >
                                    {person.is_following ? 'Following' : 'Follow'}
                                </button>
                            )}
                        </div>
                    ))}
                </section>
            )}

            {tab !== 'people' && (
                <div>
                    {posts.length === 0 ? (
                        <div className="px-6 py-16 text-center text-sm text-[var(--text-muted)]">
                            No posts matched &ldquo;{query}&rdquo;.
                        </div>
                    ) : (
                        posts.map((post) => <PostCard key={post.id} post={post} />)
                    )}
                </div>
            )}
        </AppLayout>
    );
}
