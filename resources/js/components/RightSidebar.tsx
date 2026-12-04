import { Link, router, usePage } from '@inertiajs/react';
import { Coffee, Cpu, Flame, Search } from 'lucide-react';
import { useState } from 'react';
import { formatCompact } from '../lib/format';
import type { SharedProps, TrendingTag, UserCard } from '../types';
import { Avatar, VerifiedBadge } from './Avatar';

let cachedTrends: TrendingTag[] | undefined;
let cachedSuggestions: UserCard[] | undefined;

export function RightSidebar({ trends, suggestions }: { trends?: TrendingTag[]; suggestions?: UserCard[] }) {
    const { auth } = usePage<SharedProps>().props;
    const [searchText, setSearchText] = useState('');

    if (trends !== undefined) {
        cachedTrends = trends;
    }
    if (suggestions !== undefined) {
        cachedSuggestions = suggestions;
    }

    const activeTrends = trends ?? cachedTrends;
    const activeSuggestions = suggestions ?? cachedSuggestions;

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        if (!searchText.trim()) return;
        router.visit(`/explore?q=${encodeURIComponent(searchText.trim())}`);
    }

    return (
        <aside className="sticky top-0 hidden h-screen w-[350px] shrink-0 flex-col gap-4 overflow-y-auto px-5 py-3 xl:flex">
            <form onSubmit={submitSearch} className="relative">
                <Search className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--text-muted)]" />
                <input
                    id="global-search-input"
                    type="text"
                    value={searchText}
                    onChange={(e) => setSearchText(e.target.value)}
                    placeholder="Search Oxidize"
                    className="w-full rounded-full border border-[var(--border)] bg-[var(--bg-card)] py-2.5 pl-10 pr-4 text-sm outline-none transition focus:border-[#1D9BF0] focus:bg-[var(--bg)]"
                />
            </form>

            <div className="rounded-2xl border border-[#F53003]/30 bg-gradient-to-br from-[#F53003]/15 via-[var(--bg-card)] to-[var(--bg-card)] p-4">
                <div className="flex items-center gap-2 text-sm font-bold">
                    <Cpu className="h-4 w-4 text-[#F53003]" />
                    <span>MCP Server + Laravel Rust</span>
                </div>
                <p className="mt-1.5 text-xs leading-relaxed text-[var(--text-muted)]">
                    Control your timeline, upload images &amp; GIFs, schedule durable workflow threads, and run 28 MCP
                    tools from any AI agent.
                </p>
                <Link
                    href={auth?.user ? '/settings' : '/register'}
                    className="mt-3 inline-flex items-center gap-1.5 rounded-full bg-[#F53003] px-3.5 py-1.5 text-xs font-bold text-white transition hover:bg-[#df2900]"
                >
                    <Flame className="h-3.5 w-3.5" />
                    <span>{auth?.user ? 'Open MCP Playground' : 'Join Oxidize'}</span>
                </Link>
            </div>

            <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                <h2 className="text-lg font-extrabold tracking-tight">What&apos;s happening</h2>
                <div className="mt-3 flex flex-col gap-3">
                    {activeTrends === undefined ? (
                        <div className="flex flex-col gap-2.5">
                            {[1, 2, 3, 4].map((i) => (
                                <div key={i} className="h-10 animate-pulse rounded-lg bg-[var(--bg-hover)]" />
                            ))}
                        </div>
                    ) : activeTrends.length === 0 ? (
                        <p className="text-xs text-[var(--text-muted)]">
                            Post with #hashtags to spark trending topics!
                        </p>
                    ) : (
                        activeTrends.slice(0, 6).map((item) => (
                            <Link
                                key={item.tag}
                                href={`/hashtag/${encodeURIComponent(item.tag)}`}
                                className="-mx-2 flex flex-col rounded-xl px-2 py-1.5 transition hover:bg-[var(--bg-hover)]"
                            >
                                <span className="text-[11px] text-[var(--text-muted)]">Trending on Oxidize</span>
                                <span className="text-sm font-bold">#{item.tag}</span>
                                <span className="text-xs text-[var(--text-muted)]">
                                    {formatCompact(item.posts_count)} {item.posts_count === 1 ? 'post' : 'posts'}
                                </span>
                            </Link>
                        ))
                    )}
                </div>
                <Link href="/explore" className="mt-3 inline-block text-xs font-medium text-[#1D9BF0] hover:underline">
                    Show more
                </Link>
            </div>

            <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                <h2 className="text-lg font-extrabold tracking-tight">Who to follow</h2>
                <div className="mt-3 flex flex-col gap-3">
                    {activeSuggestions === undefined ? (
                        <div className="flex flex-col gap-2.5">
                            {[1, 2, 3].map((i) => (
                                <div key={i} className="h-11 animate-pulse rounded-lg bg-[var(--bg-hover)]" />
                            ))}
                        </div>
                    ) : activeSuggestions.length === 0 ? (
                        <p className="text-xs text-[var(--text-muted)]">No suggestions right now.</p>
                    ) : (
                        activeSuggestions.map((person) => (
                            <div key={person.id} className="flex items-center justify-between gap-2.5">
                                <Link
                                    href={`/@${person.handle}`}
                                    prefetch
                                    className="flex min-w-0 items-center gap-2.5"
                                >
                                    <Avatar
                                        name={person.name}
                                        handle={person.handle}
                                        avatarUrl={person.avatar_url}
                                        size="md"
                                    />
                                    <div className="min-w-0">
                                        <p className="flex items-center gap-1 truncate text-sm font-bold hover:underline">
                                            <span className="truncate">{person.name}</span>
                                            <VerifiedBadge kind={person.verified_kind} className="h-3.5 w-3.5" />
                                        </p>
                                        <p className="truncate text-xs text-[var(--text-muted)]">@{person.handle}</p>
                                    </div>
                                </Link>
                                <button
                                    type="button"
                                    onClick={() => {
                                        if (!auth?.user) {
                                            router.visit('/login');
                                            return;
                                        }
                                        router.post(`/users/${person.id}/follow`, {}, { preserveScroll: true });
                                    }}
                                    className={`shrink-0 rounded-full px-3.5 py-1.5 text-xs font-bold transition ${
                                        person.is_following
                                            ? 'border border-[var(--border)] text-[var(--text)] hover:border-rose-500 hover:text-rose-500'
                                            : 'bg-[var(--text)] text-[var(--bg)] hover:opacity-90'
                                    }`}
                                >
                                    {person.is_following ? 'Following' : 'Follow'}
                                </button>
                            </div>
                        ))
                    )}
                </div>
            </div>

            <footer className="px-2 pb-6 text-[11px] leading-relaxed text-[var(--text-muted)]">
                Built with Laravel for Rust · Inertia v3 · Reverb WebSockets · Durable Workflows · MCP 2025-03-26 ·{' '}
                <a
                    href="https://buymeacoffee.com/nearbycoder"
                    target="_blank"
                    rel="noreferrer"
                    className="whitespace-nowrap hover:underline"
                >
                    <Coffee size={12} className="inline align-[-2px]" aria-hidden="true" /> Buy me a coffee
                </a>
            </footer>
        </aside>
    );
}
