import { Link, router, usePage } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { Avatar, VerifiedBadge } from '../../components/Avatar';
import { AppLayout } from '../../layouts/AppLayout';
import type { SharedProps, User, UserCard } from '../../types';

export default function ProfileConnections({
    profile,
    kind,
    users,
}: {
    profile: User;
    kind: string;
    users: UserCard[];
}) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <AppLayout>
            <div className="sticky top-0 z-20 border-b border-[var(--border)] bg-[var(--bg)]/85 backdrop-blur-md">
                <div className="flex items-center gap-4 px-4 py-3">
                    <Link href={`/@${profile.handle}`} className="rounded-full p-1.5 hover:bg-[var(--bg-hover)]">
                        <ArrowLeft className="h-5 w-5" />
                    </Link>
                    <div>
                        <h1 className="text-lg font-extrabold">{profile.name}</h1>
                        <p className="text-xs text-[var(--text-muted)]">@{profile.handle}</p>
                    </div>
                </div>
                <div className="flex">
                    {['followers', 'following'].map((tab) => (
                        <Link
                            key={tab}
                            href={`/@${profile.handle}/${tab}`}
                            className="relative flex flex-1 items-center justify-center py-3 text-sm font-semibold capitalize hover:bg-[var(--bg-hover)]"
                        >
                            <span className={kind === tab ? 'font-bold' : 'text-[var(--text-muted)]'}>{tab}</span>
                            {kind === tab && <span className="absolute bottom-0 h-1 w-16 rounded-full bg-[#F53003]" />}
                        </Link>
                    ))}
                </div>
            </div>

            {users.length === 0 ? (
                <div className="px-6 py-16 text-center text-sm text-[var(--text-muted)]">No {kind} yet.</div>
            ) : (
                users.map((person) => (
                    <div
                        key={person.id}
                        className="flex items-start justify-between gap-3 border-b border-[var(--border)] px-4 py-3.5 hover:bg-[var(--bg-hover)]"
                    >
                        <Link href={`/@${person.handle}`} className="flex min-w-0 gap-3">
                            <Avatar name={person.name} handle={person.handle} avatarUrl={person.avatar_url} size="md" />
                            <div className="min-w-0">
                                <p className="flex items-center gap-1 font-bold hover:underline">
                                    <span className="truncate">{person.name}</span>
                                    <VerifiedBadge kind={person.verified_kind} />
                                </p>
                                <p className="text-xs text-[var(--text-muted)]">@{person.handle}</p>
                                {person.bio && <p className="mt-1 text-sm">{person.bio}</p>}
                            </div>
                        </Link>
                        {auth?.user && auth.user.id !== person.id && (
                            <button
                                type="button"
                                onClick={() => router.post(`/users/${person.id}/follow`, {}, { preserveScroll: true })}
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
                ))
            )}
        </AppLayout>
    );
}
