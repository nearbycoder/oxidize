import { Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, Lock, Trash2, UserMinus, UserPlus } from 'lucide-react';
import { Avatar } from '../../components/Avatar';
import { PostCard } from '../../components/PostCard';
import { AppLayout } from '../../layouts/AppLayout';
import type { PostView, User, UserCard, UserList } from '../../types';

export default function ListShow({
    list,
    owner,
    members,
    posts,
    is_owner,
}: {
    list: UserList;
    owner: User;
    members: UserCard[];
    posts: PostView[];
    is_owner: boolean;
}) {
    const addForm = useForm({ handle: '' });

    function addMember(e: React.FormEvent) {
        e.preventDefault();
        addForm.post(`/lists/${list.id}/members`, {
            preserveScroll: true,
            onSuccess: () => addForm.reset(),
        });
    }

    return (
        <AppLayout>
            <div className="sticky top-0 z-20 flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-3 backdrop-blur-md">
                <div className="flex items-center gap-3">
                    <Link href="/lists" className="rounded-full p-1.5 hover:bg-[var(--bg-hover)]">
                        <ArrowLeft className="h-5 w-5" />
                    </Link>
                    <div>
                        <h1 className="flex items-center gap-1.5 text-lg font-extrabold">
                            <span>{list.name}</span>
                            {list.is_private && <Lock className="h-4 w-4 text-[var(--text-muted)]" />}
                        </h1>
                        <p className="text-xs text-[var(--text-muted)]">
                            Curated by @{owner.handle} · {members.length} members
                        </p>
                    </div>
                </div>
                {is_owner && (
                    <button
                        type="button"
                        onClick={() => router.delete(`/lists/${list.id}`)}
                        className="rounded-full p-2 text-rose-500 hover:bg-rose-500/10"
                        title="Delete list"
                    >
                        <Trash2 className="h-4 w-4" />
                    </button>
                )}
            </div>

            {list.description && (
                <p className="border-b border-[var(--border)] px-4 py-3 text-sm text-[var(--text-muted)]">
                    {list.description}
                </p>
            )}

            {is_owner && (
                <form
                    onSubmit={addMember}
                    className="flex items-center gap-2 border-b border-[var(--border)] px-4 py-3"
                >
                    <input
                        type="text"
                        value={addForm.data.handle}
                        onChange={(e) => addForm.setData('handle', e.target.value)}
                        placeholder="Add @handle to this list..."
                        className="min-w-0 flex-1 rounded-full border border-[var(--border)] bg-[var(--bg-card)] px-3.5 py-1.5 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                    />
                    <button
                        type="submit"
                        disabled={addForm.processing}
                        className="flex items-center gap-1.5 rounded-full bg-[#1D9BF0] px-4 py-1.5 text-xs font-bold text-white"
                    >
                        <UserPlus className="h-3.5 w-3.5" />
                        Add
                    </button>
                </form>
            )}

            {members.length > 0 && (
                <div className="flex flex-wrap gap-2 border-b border-[var(--border)] px-4 py-3">
                    {members.map((m) => (
                        <div
                            key={m.id}
                            className="flex items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-card)] py-1 pl-1.5 pr-2.5 text-xs"
                        >
                            <Link href={`/@${m.handle}`} className="flex items-center gap-1.5 hover:underline">
                                <Avatar name={m.name} handle={m.handle} avatarUrl={m.avatar_url} size="xs" />
                                <span className="font-semibold">@{m.handle}</span>
                            </Link>
                            {is_owner && (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.delete(`/lists/${list.id}/members/${m.id}`, {
                                            preserveScroll: true,
                                        })
                                    }
                                    className="text-[var(--text-muted)] hover:text-rose-400"
                                    title="Remove"
                                >
                                    <UserMinus className="h-3.5 w-3.5" />
                                </button>
                            )}
                        </div>
                    ))}
                </div>
            )}

            {posts.length === 0 ? (
                <div className="px-6 py-16 text-center text-sm text-[var(--text-muted)]">
                    No posts from list members yet.
                </div>
            ) : (
                posts.map((post) => <PostCard key={post.id} post={post} />)
            )}
        </AppLayout>
    );
}
