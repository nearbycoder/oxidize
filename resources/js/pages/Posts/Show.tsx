import { Link, usePage } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { PostCard } from '../../components/PostCard';
import { PostComposer } from '../../components/PostComposer';
import { AppLayout } from '../../layouts/AppLayout';
import type { PostView, SharedProps, TrendingTag, UserCard } from '../../types';

export default function PostShow({
    post,
    ancestors,
    replies,
    trends,
    suggestions,
}: {
    post: PostView;
    ancestors: PostView[];
    replies: PostView[];
    trends?: TrendingTag[];
    suggestions?: UserCard[];
}) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 flex items-center gap-4 border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-3 backdrop-blur-md">
                <Link
                    href="/"
                    className="rounded-full p-1.5 transition hover:bg-[var(--bg-hover)]"
                    aria-label="Back to timeline"
                >
                    <ArrowLeft className="h-5 w-5" />
                </Link>
                <h1 className="text-lg font-extrabold">Post</h1>
            </div>

            {ancestors.map((parent) => (
                <PostCard key={parent.id} post={parent} showThreadLine />
            ))}

            <PostCard post={post} isDetail />

            {auth?.user ? (
                <PostComposer
                    replyTo={post}
                    placeholder={`Reply to @${post.author.handle}...`}
                    submitLabel="Reply"
                    compact
                />
            ) : (
                <div className="border-b border-[var(--border)] px-4 py-4 text-center text-sm text-[var(--text-muted)]">
                    <Link href="/login" className="font-bold text-[#1D9BF0] hover:underline">
                        Sign in
                    </Link>{' '}
                    to reply to this conversation.
                </div>
            )}

            {replies.length === 0 ? (
                <div className="px-6 py-12 text-center text-sm text-[var(--text-muted)]">
                    No replies yet. Start the conversation!
                </div>
            ) : (
                replies.map((reply) => <PostCard key={reply.id} post={reply} />)
            )}
        </AppLayout>
    );
}
