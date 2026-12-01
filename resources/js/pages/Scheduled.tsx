import { router } from '@inertiajs/react';
import { CalendarClock, Send, Trash2 } from 'lucide-react';
import { AppLayout } from '../layouts/AppLayout';
import { formatFullDate } from '../lib/format';
import type { PostView } from '../types';

export default function Scheduled({ scheduled }: { scheduled: PostView[] }) {
    return (
        <AppLayout>
            <div className="sticky top-0 z-20 border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-3 backdrop-blur-md">
                <h1 className="text-xl font-black">Scheduled Posts</h1>
                <p className="text-xs text-[var(--text-muted)]">
                    Powered by Laravel Rust Durable Workflows (survives restarts &amp; deploys)
                </p>
            </div>

            {scheduled.length === 0 ? (
                <div className="flex flex-col items-center px-6 py-20 text-center">
                    <CalendarClock className="h-10 w-10 text-[var(--text-muted)]" />
                    <p className="mt-3 text-lg font-bold">No scheduled posts</p>
                    <p className="mt-1 max-w-xs text-sm text-[var(--text-muted)]">
                        Click the calendar icon in the composer (or pass `scheduled_at` to the MCP `create_post` tool)
                        to schedule a post.
                    </p>
                </div>
            ) : (
                scheduled.map((post) => (
                    <div key={post.id} className="flex flex-col gap-2.5 border-b border-[var(--border)] px-4 py-4">
                        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-[#F53003]">
                            <span className="flex items-center gap-1.5 font-semibold">
                                <CalendarClock className="h-4 w-4" />
                                Scheduled for {formatFullDate(post.scheduled_at)}
                            </span>
                            <div className="flex items-center gap-2">
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post(`/scheduled/${post.id}/publish`, {}, { preserveScroll: true })
                                    }
                                    className="flex items-center gap-1 rounded-full bg-[#1D9BF0] px-3 py-1 text-xs font-bold text-white"
                                >
                                    <Send className="h-3 w-3" />
                                    Publish now
                                </button>
                                <button
                                    type="button"
                                    onClick={() => router.delete(`/scheduled/${post.id}`, { preserveScroll: true })}
                                    className="rounded-full border border-[var(--border)] p-1.5 text-rose-400 hover:bg-rose-500/10"
                                    title="Cancel scheduled post"
                                >
                                    <Trash2 className="h-3.5 w-3.5" />
                                </button>
                            </div>
                        </div>
                        <p className="whitespace-pre-wrap text-sm">{post.body}</p>
                        {post.media.length > 0 && (
                            <div className="flex gap-2">
                                {post.media.map((m) => (
                                    <img
                                        key={m.id}
                                        src={m.url}
                                        alt={m.alt_text}
                                        className="h-20 w-24 rounded-lg object-cover"
                                    />
                                ))}
                            </div>
                        )}
                    </div>
                ))
            )}
        </AppLayout>
    );
}
