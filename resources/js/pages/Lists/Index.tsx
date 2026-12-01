import { Link, useForm, usePage } from '@inertiajs/react';
import { List as ListIcon, Lock, Plus, Users } from 'lucide-react';
import { useState } from 'react';
import { AppLayout } from '../../layouts/AppLayout';
import type { SharedProps, TrendingTag, UserCard, UserList } from '../../types';

export default function ListsIndex({
    own_lists,
    public_lists,
    trends,
    suggestions,
}: {
    own_lists: UserList[];
    public_lists: UserList[];
    trends?: TrendingTag[];
    suggestions?: UserCard[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const [showCreate, setShowCreate] = useState(false);

    const form = useForm({
        name: '',
        description: '',
        is_private: false,
    });

    function createList(e: React.FormEvent) {
        e.preventDefault();
        form.post('/lists', {
            onSuccess: () => {
                form.reset();
                setShowCreate(false);
            },
        });
    }

    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-3 backdrop-blur-md">
                <h1 className="text-xl font-black">Lists</h1>
                {auth?.user && (
                    <button
                        type="button"
                        onClick={() => setShowCreate((prev) => !prev)}
                        className="flex items-center gap-1.5 rounded-full bg-[#F53003] px-3.5 py-1.5 text-xs font-bold text-white"
                    >
                        <Plus className="h-4 w-4" />
                        New List
                    </button>
                )}
            </div>

            {showCreate && (
                <form
                    onSubmit={createList}
                    className="flex flex-col gap-3 border-b border-[var(--border)] bg-[var(--bg-card)] p-4"
                >
                    <input
                        type="text"
                        value={form.data.name}
                        onChange={(e) => form.setData('name', e.target.value)}
                        placeholder="List name (e.g. Rust Core Team)"
                        required
                        className="rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                    />
                    <input
                        type="text"
                        value={form.data.description}
                        onChange={(e) => form.setData('description', e.target.value)}
                        placeholder="Short description..."
                        className="rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                    />
                    <label className="flex items-center gap-2 text-xs text-[var(--text-muted)]">
                        <input
                            type="checkbox"
                            checked={form.data.is_private}
                            onChange={(e) => form.setData('is_private', e.target.checked)}
                        />
                        Make private (only visible to you)
                    </label>
                    <div className="flex justify-end gap-2">
                        <button
                            type="button"
                            onClick={() => setShowCreate(false)}
                            className="rounded-full border border-[var(--border)] px-4 py-1.5 text-xs font-bold"
                        >
                            Cancel
                        </button>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-full bg-[#F53003] px-4 py-1.5 text-xs font-bold text-white"
                        >
                            Create List
                        </button>
                    </div>
                </form>
            )}

            {own_lists.length > 0 && (
                <section className="border-b border-[var(--border)]">
                    <h2 className="px-4 pt-3.5 text-base font-extrabold">Your Lists</h2>
                    {own_lists.map((list) => (
                        <ListRow key={list.id} list={list} />
                    ))}
                </section>
            )}

            <section>
                <h2 className="px-4 pt-3.5 text-base font-extrabold">Discover Lists</h2>
                {public_lists.length === 0 ? (
                    <div className="px-6 py-12 text-center text-sm text-[var(--text-muted)]">
                        No public lists yet. Create one to curate your favorite accounts!
                    </div>
                ) : (
                    public_lists.map((list) => <ListRow key={list.id} list={list} />)
                )}
            </section>
        </AppLayout>
    );
}

function ListRow({ list }: { list: UserList }) {
    return (
        <Link
            href={`/lists/${list.id}`}
            className="flex items-center justify-between gap-3 border-b border-[var(--border)]/60 px-4 py-3.5 transition hover:bg-[var(--bg-hover)]"
        >
            <div className="flex min-w-0 items-center gap-3">
                <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-[#F53003]/25 to-[#1D9BF0]/25 text-[#F53003]">
                    <ListIcon className="h-5 w-5" />
                </div>
                <div className="min-w-0">
                    <p className="flex items-center gap-1.5 font-bold">
                        <span className="truncate">{list.name}</span>
                        {list.is_private && <Lock className="h-3.5 w-3.5 text-[var(--text-muted)]" />}
                    </p>
                    {list.description && (
                        <p className="truncate text-xs text-[var(--text-muted)]">{list.description}</p>
                    )}
                    <p className="mt-0.5 flex items-center gap-1 text-xs text-[var(--text-muted)]">
                        <Users className="h-3 w-3" />
                        {list.members_count} {list.members_count === 1 ? 'member' : 'members'}
                    </p>
                </div>
            </div>
        </Link>
    );
}
