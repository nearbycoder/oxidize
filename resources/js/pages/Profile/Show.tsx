import { Link, router, useForm, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    BarChart3,
    Calendar,
    Camera,
    Link as LinkIcon,
    Lock,
    Mail,
    MapPin,
    UserX,
    VolumeX,
    X,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import { Avatar, VerifiedBadge } from '../../components/Avatar';
import { PostCard } from '../../components/PostCard';
import { AppLayout } from '../../layouts/AppLayout';
import { formatCompact } from '../../lib/format';
import type { AccountAnalytics, PostView, SharedProps, TrendingTag, User, UserCard } from '../../types';

export default function ProfileShow({
    profile,
    relationship,
    tab,
    posts,
    blocked,
    analytics,
    trends,
    suggestions,
}: {
    profile: User;
    relationship: UserCard;
    tab: string;
    posts: PostView[];
    blocked: boolean;
    analytics: AccountAnalytics | null;
    trends?: TrendingTag[];
    suggestions?: UserCard[];
}) {
    const { auth } = usePage<SharedProps>().props;
    const isMe = auth?.user?.id === profile.id;
    const [editOpen, setEditOpen] = useState(false);
    const [avatarPreview, setAvatarPreview] = useState<string | null>(null);
    const [bannerPreview, setBannerPreview] = useState<string | null>(null);

    const form = useForm<{
        name: string;
        bio: string;
        location: string;
        website: string;
        is_protected: boolean;
        avatar: File | null;
        banner: File | null;
    }>({
        name: profile.name,
        bio: profile.bio,
        location: profile.location,
        website: profile.website,
        is_protected: profile.is_protected,
        avatar: null,
        banner: null,
    });

    useEffect(() => {
        if (!form.data.avatar) {
            setAvatarPreview(null);
            return;
        }
        const url = URL.createObjectURL(form.data.avatar);
        setAvatarPreview(url);
        return () => URL.revokeObjectURL(url);
    }, [form.data.avatar]);

    useEffect(() => {
        if (!form.data.banner) {
            setBannerPreview(null);
            return;
        }
        const url = URL.createObjectURL(form.data.banner);
        setBannerPreview(url);
        return () => URL.revokeObjectURL(url);
    }, [form.data.banner]);

    function openEditModal() {
        form.clearErrors();
        form.setData({
            name: profile.name,
            bio: profile.bio,
            location: profile.location,
            website: profile.website,
            is_protected: profile.is_protected,
            avatar: null,
            banner: null,
        });
        setEditOpen(true);
    }

    function saveProfile(e: React.FormEvent) {
        e.preventDefault();
        form.transform((data) => {
            const payload: Record<string, string | boolean | File> = {
                name: data.name,
                bio: data.bio,
                location: data.location,
                website: data.website,
                is_protected: data.is_protected,
            };
            if (data.avatar) payload.avatar = data.avatar;
            if (data.banner) payload.banner = data.banner;
            return payload;
        });
        form.post('/profile', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                form.setData('avatar', null);
                form.setData('banner', null);
                setEditOpen(false);
            },
        });
    }

    const joined = new Date(profile.created_at).toLocaleDateString('en-US', {
        month: 'long',
        year: 'numeric',
    });

    const tabs = [
        { id: 'posts', label: 'Posts' },
        { id: 'replies', label: 'Replies' },
        { id: 'media', label: 'Media' },
        { id: 'likes', label: 'Likes' },
    ];

    return (
        <AppLayout trends={trends} suggestions={suggestions}>
            <div className="sticky top-0 z-20 flex items-center gap-4 border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-2 backdrop-blur-md">
                <Link href="/" className="rounded-full p-1.5 hover:bg-[var(--bg-hover)]">
                    <ArrowLeft className="h-5 w-5" />
                </Link>
                <div className="min-w-0">
                    <h1 className="flex items-center gap-1 truncate text-lg font-extrabold">
                        <span className="truncate">{profile.name}</span>
                        <VerifiedBadge kind={profile.verified_kind} />
                    </h1>
                    <p className="text-xs text-[var(--text-muted)]">
                        {formatCompact(profile.posts_count)} {profile.posts_count === 1 ? 'post' : 'posts'}
                    </p>
                </div>
            </div>

            <div className="relative z-0 h-32 w-full overflow-hidden bg-gradient-to-r from-[#F53003]/40 via-zinc-900 to-[#1D9BF0]/40 sm:h-44">
                {profile.banner_url && (
                    <img
                        src={profile.banner_url}
                        alt={`${profile.name} banner`}
                        className="h-full w-full object-cover"
                    />
                )}
            </div>

            <div className="px-4 pb-4">
                <div className="relative z-10 -mt-10 flex items-end justify-between gap-2 sm:-mt-14">
                    <div className="rounded-full border-4 border-[var(--bg)] bg-[var(--bg)] shadow-lg">
                        <Avatar name={profile.name} handle={profile.handle} avatarUrl={profile.avatar_url} size="xl" />
                    </div>

                    <div className="flex flex-wrap items-center gap-2 pb-1">
                        {isMe ? (
                            <button
                                type="button"
                                onClick={openEditModal}
                                className="rounded-full border border-[var(--border)] px-4 py-1.5 text-sm font-bold transition hover:bg-[var(--bg-hover)]"
                            >
                                Edit profile
                            </button>
                        ) : (
                            <>
                                {auth?.user && (
                                    <>
                                        <button
                                            type="button"
                                            onClick={() => router.post('/messages/start', { handle: profile.handle })}
                                            className="rounded-full border border-[var(--border)] p-2 hover:bg-[var(--bg-hover)]"
                                            title="Message"
                                        >
                                            <Mail className="h-4 w-4" />
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(`/users/${profile.id}/mute`, {}, { preserveScroll: true })
                                            }
                                            className={`rounded-full border p-2 ${
                                                relationship.is_muted
                                                    ? 'border-amber-500 text-amber-400'
                                                    : 'border-[var(--border)] hover:bg-[var(--bg-hover)]'
                                            }`}
                                            title={relationship.is_muted ? 'Unmute' : 'Mute'}
                                        >
                                            <VolumeX className="h-4 w-4" />
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.post(`/users/${profile.id}/block`, {}, { preserveScroll: true })
                                            }
                                            className={`rounded-full border p-2 ${
                                                relationship.is_blocked
                                                    ? 'border-rose-500 text-rose-500'
                                                    : 'border-[var(--border)] hover:bg-[var(--bg-hover)]'
                                            }`}
                                            title={relationship.is_blocked ? 'Unblock' : 'Block'}
                                        >
                                            <UserX className="h-4 w-4" />
                                        </button>
                                    </>
                                )}
                                <button
                                    type="button"
                                    onClick={() => {
                                        if (!auth?.user) {
                                            router.visit('/login');
                                            return;
                                        }
                                        router.post(`/users/${profile.id}/follow`, {}, { preserveScroll: true });
                                    }}
                                    className={`rounded-full px-5 py-1.5 text-sm font-bold transition ${
                                        relationship.is_following
                                            ? 'border border-[var(--border)] hover:border-rose-500 hover:text-rose-500'
                                            : 'bg-[var(--text)] text-[var(--bg)] hover:opacity-90'
                                    }`}
                                >
                                    {relationship.is_following ? 'Following' : 'Follow'}
                                </button>
                            </>
                        )}
                    </div>
                </div>

                <div className="mt-3">
                    <h2 className="flex items-center gap-1.5 text-xl font-black">
                        <span>{profile.name}</span>
                        <VerifiedBadge kind={profile.verified_kind} className="h-5 w-5" />
                        {profile.is_protected && <Lock className="h-4 w-4 text-[var(--text-muted)]" />}
                    </h2>
                    <div className="flex items-center gap-2 text-sm text-[var(--text-muted)]">
                        <span>@{profile.handle}</span>
                        {relationship.follows_viewer && (
                            <span className="rounded bg-[var(--bg-card)] px-1.5 py-0.5 text-[11px]">Follows you</span>
                        )}
                    </div>

                    {profile.bio && <p className="mt-2.5 whitespace-pre-wrap text-[15px]">{profile.bio}</p>}

                    <div className="mt-2.5 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-[var(--text-muted)]">
                        {profile.location && (
                            <span className="flex items-center gap-1">
                                <MapPin className="h-3.5 w-3.5" />
                                {profile.location}
                            </span>
                        )}
                        {profile.website && (
                            <a
                                href={
                                    profile.website.startsWith('http') ? profile.website : `https://${profile.website}`
                                }
                                target="_blank"
                                rel="noreferrer"
                                className="flex items-center gap-1 text-[#1D9BF0] hover:underline"
                            >
                                <LinkIcon className="h-3.5 w-3.5" />
                                {profile.website.replace(/^https?:\/\//, '')}
                            </a>
                        )}
                        <span className="flex items-center gap-1">
                            <Calendar className="h-3.5 w-3.5" />
                            Joined {joined}
                        </span>
                    </div>

                    <div className="mt-3 flex items-center gap-4 text-sm">
                        <Link href={`/@${profile.handle}/following`} className="hover:underline">
                            <strong>{formatCompact(profile.following_count)}</strong>{' '}
                            <span className="text-[var(--text-muted)]">Following</span>
                        </Link>
                        <Link href={`/@${profile.handle}/followers`} className="hover:underline">
                            <strong>{formatCompact(profile.followers_count)}</strong>{' '}
                            <span className="text-[var(--text-muted)]">Followers</span>
                        </Link>
                    </div>
                </div>

                {analytics && (
                    <div className="mt-4 grid grid-cols-4 gap-2 rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-3 text-center">
                        <div>
                            <p className="text-sm font-extrabold">{formatCompact(analytics.total_views)}</p>
                            <p className="text-[11px] text-[var(--text-muted)]">Views</p>
                        </div>
                        <div>
                            <p className="text-sm font-extrabold">{formatCompact(analytics.total_likes)}</p>
                            <p className="text-[11px] text-[var(--text-muted)]">Likes</p>
                        </div>
                        <div>
                            <p className="text-sm font-extrabold">{formatCompact(analytics.total_reposts)}</p>
                            <p className="text-[11px] text-[var(--text-muted)]">Reposts</p>
                        </div>
                        <div>
                            <p className="flex items-center justify-center gap-1 text-sm font-extrabold text-emerald-400">
                                <BarChart3 className="h-3.5 w-3.5" />
                                {analytics.engagement_rate}%
                            </p>
                            <p className="text-[11px] text-[var(--text-muted)]">Engage</p>
                        </div>
                    </div>
                )}
            </div>

            <div className="flex border-b border-[var(--border)]">
                {tabs.map((item) => (
                    <Link
                        key={item.id}
                        href={`/@${profile.handle}?tab=${item.id}`}
                        className="relative flex flex-1 items-center justify-center py-3 text-sm font-semibold hover:bg-[var(--bg-hover)]"
                    >
                        <span className={tab === item.id ? 'font-bold text-[var(--text)]' : 'text-[var(--text-muted)]'}>
                            {item.label}
                        </span>
                        {tab === item.id && <span className="absolute bottom-0 h-1 w-14 rounded-full bg-[#F53003]" />}
                    </Link>
                ))}
            </div>

            {blocked ? (
                <div className="px-6 py-16 text-center">
                    <p className="text-lg font-bold">Posts are hidden</p>
                    <p className="mt-1 text-sm text-[var(--text-muted)]">
                        You have blocked @{profile.handle} or they have blocked you.
                    </p>
                </div>
            ) : posts.length === 0 ? (
                <div className="px-6 py-16 text-center text-sm text-[var(--text-muted)]">No {tab} yet.</div>
            ) : (
                posts.map((post) => <PostCard key={`${post.repost_wrapper_id ?? 'p'}-${post.id}`} post={post} />)
            )}

            {editOpen && (
                <div
                    onClick={() => setEditOpen(false)}
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-3 backdrop-blur-sm sm:p-4"
                >
                    <form
                        onSubmit={saveProfile}
                        onClick={(e) => e.stopPropagation()}
                        className="flex max-h-[90dvh] w-full max-w-lg flex-col overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg)] shadow-2xl"
                    >
                        <div className="flex shrink-0 items-center justify-between border-b border-[var(--border)] px-4 py-3">
                            <div className="flex items-center gap-3">
                                <button
                                    type="button"
                                    onClick={() => setEditOpen(false)}
                                    className="rounded-full p-1 hover:bg-[var(--bg-hover)]"
                                >
                                    <X className="h-5 w-5" />
                                </button>
                                <h2 className="font-bold">Edit profile</h2>
                            </div>
                            <button
                                type="submit"
                                disabled={form.processing}
                                className="rounded-full bg-[var(--text)] px-4 py-1.5 text-xs font-bold text-[var(--bg)]"
                            >
                                {form.processing ? 'Saving...' : 'Save'}
                            </button>
                        </div>

                        <div className="flex flex-1 flex-col gap-3.5 overflow-y-auto p-4">
                            {Object.keys(form.errors).length > 0 && (
                                <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-400">
                                    {Object.entries(form.errors).map(([field, msg]) => (
                                        <p key={field}>{msg}</p>
                                    ))}
                                </div>
                            )}
                            <div className="grid grid-cols-2 gap-3">
                                <label className="flex cursor-pointer flex-col items-center justify-center gap-1.5 rounded-xl border border-dashed border-[var(--border)] p-3 text-xs text-[var(--text-muted)] hover:border-[#1D9BF0]">
                                    {avatarPreview ? (
                                        <img
                                            src={avatarPreview}
                                            alt="Avatar preview"
                                            className="h-12 w-12 rounded-full object-cover"
                                        />
                                    ) : (
                                        <Camera className="h-5 w-5" />
                                    )}
                                    <span className="max-w-full truncate">
                                        {form.data.avatar ? form.data.avatar.name : 'Upload avatar'}
                                    </span>
                                    <input
                                        type="file"
                                        accept="image/png,image/jpeg,image/webp,image/gif"
                                        className="hidden"
                                        onChange={(e) => form.setData('avatar', e.target.files?.[0] ?? null)}
                                    />
                                </label>
                                <label className="flex cursor-pointer flex-col items-center justify-center gap-1.5 rounded-xl border border-dashed border-[var(--border)] p-3 text-xs text-[var(--text-muted)] hover:border-[#1D9BF0]">
                                    {bannerPreview ? (
                                        <img
                                            src={bannerPreview}
                                            alt="Banner preview"
                                            className="h-12 w-full rounded-lg object-cover"
                                        />
                                    ) : (
                                        <Camera className="h-5 w-5" />
                                    )}
                                    <span className="max-w-full truncate">
                                        {form.data.banner ? form.data.banner.name : 'Upload banner'}
                                    </span>
                                    <input
                                        type="file"
                                        accept="image/png,image/jpeg,image/webp,image/gif"
                                        className="hidden"
                                        onChange={(e) => form.setData('banner', e.target.files?.[0] ?? null)}
                                    />
                                </label>
                            </div>

                            <div>
                                <label className="text-xs text-[var(--text-muted)]">Display name</label>
                                <input
                                    type="text"
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    className="mt-1 w-full rounded-xl border border-[var(--border)] bg-transparent px-3 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                                />
                            </div>

                            <div>
                                <label className="text-xs text-[var(--text-muted)]">Bio</label>
                                <textarea
                                    rows={3}
                                    value={form.data.bio}
                                    onChange={(e) => form.setData('bio', e.target.value)}
                                    className="mt-1 w-full rounded-xl border border-[var(--border)] bg-transparent px-3 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                                />
                            </div>

                            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                <div>
                                    <label className="text-xs text-[var(--text-muted)]">Location</label>
                                    <input
                                        type="text"
                                        value={form.data.location}
                                        onChange={(e) => form.setData('location', e.target.value)}
                                        className="mt-1 w-full rounded-xl border border-[var(--border)] bg-transparent px-3 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                                    />
                                </div>
                                <div>
                                    <label className="text-xs text-[var(--text-muted)]">Website</label>
                                    <input
                                        type="text"
                                        value={form.data.website}
                                        onChange={(e) => form.setData('website', e.target.value)}
                                        className="mt-1 w-full rounded-xl border border-[var(--border)] bg-transparent px-3 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                                    />
                                </div>
                            </div>

                            <label className="flex items-center gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    checked={form.data.is_protected}
                                    onChange={(e) => form.setData('is_protected', e.target.checked)}
                                />
                                <span>Protect my posts (private account badge)</span>
                            </label>
                        </div>
                    </form>
                </div>
            )}
        </AppLayout>
    );
}
