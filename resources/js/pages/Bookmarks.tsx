import { Bookmark } from 'lucide-react';
import { PostCard } from '../components/PostCard';
import { AppLayout } from '../layouts/AppLayout';
import type { PostView, TrendingTag, UserCard } from '../types';

export default function Bookmarks({
    posts,
    trends,
    suggestions,
}: {
    posts: PostView[];
    trends?: TrendingTag[];
    suggestions?: UserCard[];
}) {
    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-3 backdrop-blur-md">
                <h1 className="text-xl font-black">Bookmarks</h1>
                <p className="text-xs text-[var(--text-muted)]">Private posts you saved for later</p>
            </div>

            {posts.length === 0 ? (
                <div className="flex flex-col items-center px-6 py-20 text-center">
                    <Bookmark className="h-10 w-10 text-[var(--text-muted)]" />
                    <p className="mt-3 text-lg font-bold">Save posts for later</p>
                    <p className="mt-1 max-w-xs text-sm text-[var(--text-muted)]">
                        Bookmark any post in the timeline or via the MCP `toggle_bookmark` tool to keep it here.
                    </p>
                </div>
            ) : (
                posts.map((post) => <PostCard key={post.id} post={post} />)
            )}
        </AppLayout>
    );
}
