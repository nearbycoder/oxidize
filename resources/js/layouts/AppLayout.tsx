import { Link, router, usePage } from '@inertiajs/react';
import {
    Bell,
    Bookmark,
    CalendarClock,
    Feather,
    Flame,
    Home,
    List as ListIcon,
    LogIn,
    LogOut,
    Mail,
    Menu,
    Search,
    Settings,
    User as UserIcon,
    X,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import { Avatar } from '../components/Avatar';
import { PostComposer } from '../components/PostComposer';
import { RightSidebar } from '../components/RightSidebar';
import { formatCompact } from '../lib/format';
import type { SharedProps, ThemeMode, TrendingTag, UserCard } from '../types';

const THEME_COLORS: Record<ThemeMode, string> = {
    lights_out: '#000000',
    dim: '#15202b',
    light: '#ffffff',
};

export function AppLayout({
    children,
    trends,
    suggestions,
    hideRightSidebar = false,
    hideMobileHeader = false,
    hideMobileNav = false,
}: {
    children: React.ReactNode;
    trends?: TrendingTag[];
    suggestions?: UserCard[];
    hideRightSidebar?: boolean;
    hideMobileHeader?: boolean;
    hideMobileNav?: boolean;
}) {
    const page = usePage<SharedProps>();
    const { auth, counts, status } = page.props;
    const flash = (page.flash ?? {}) as Record<string, unknown>;
    const toast = typeof flash.toast === 'string' ? flash.toast : status;
    const user = auth?.user ?? null;

    const [composeOpen, setComposeOpen] = useState(false);
    const [drawerOpen, setDrawerOpen] = useState(false);
    const [visibleToast, setVisibleToast] = useState<string | null>(null);

    const currentUrl = page.url;

    useEffect(() => {
        const theme: ThemeMode = user?.theme ?? 'lights_out';
        document.documentElement.setAttribute('data-theme', theme);
        const meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
        if (meta) {
            meta.content = THEME_COLORS[theme];
        }
    }, [user?.theme]);

    useEffect(() => {
        setDrawerOpen(false);
    }, [currentUrl]);

    useEffect(() => {
        if (!toast) return;
        setVisibleToast(toast);
        const timer = setTimeout(() => setVisibleToast(null), 3800);
        return () => clearTimeout(timer);
    }, [toast]);

    useEffect(() => {
        function onKeyDown(e: KeyboardEvent) {
            if (e.key === 'Escape') {
                setDrawerOpen(false);
                setComposeOpen(false);
                return;
            }
            const target = e.target as HTMLElement | null;
            if (
                target &&
                (target.tagName === 'INPUT' ||
                    target.tagName === 'TEXTAREA' ||
                    target.tagName === 'SELECT' ||
                    target.isContentEditable)
            ) {
                return;
            }
            if (e.key === 'n' && user) {
                e.preventDefault();
                setComposeOpen(true);
            } else if (e.key === '/') {
                const search = document.getElementById('global-search-input');
                if (search) {
                    e.preventDefault();
                    search.focus();
                }
            }
        }

        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, [user]);

    const isHomeActive = currentUrl === '/' || currentUrl.startsWith('/home') || currentUrl.startsWith('/?');
    const isExploreActive =
        currentUrl.startsWith('/explore') || currentUrl.startsWith('/search') || currentUrl.startsWith('/hashtag');
    const isNotificationsActive = currentUrl.startsWith('/notifications');
    const isMessagesActive = currentUrl.startsWith('/messages');

    const navItems = [
        {
            label: 'Home',
            href: '/',
            icon: Home,
            active: isHomeActive,
        },
        {
            label: 'Explore',
            href: '/explore',
            icon: Search,
            active: isExploreActive,
        },
        ...(user
            ? [
                  {
                      label: 'Notifications',
                      href: '/notifications',
                      icon: Bell,
                      badge: counts?.notifications ?? 0,
                      active: isNotificationsActive,
                  },
                  {
                      label: 'Messages',
                      href: '/messages',
                      icon: Mail,
                      badge: counts?.messages ?? 0,
                      active: isMessagesActive,
                  },
                  {
                      label: 'Bookmarks',
                      href: '/bookmarks',
                      icon: Bookmark,
                      active: currentUrl.startsWith('/bookmarks'),
                  },
                  {
                      label: 'Lists',
                      href: '/lists',
                      icon: ListIcon,
                      active: currentUrl.startsWith('/lists'),
                  },
                  {
                      label: 'Scheduled',
                      href: '/scheduled',
                      icon: CalendarClock,
                      active: currentUrl.startsWith('/scheduled'),
                  },
                  {
                      label: 'Profile',
                      href: `/@${user.handle}`,
                      icon: UserIcon,
                      active: currentUrl === `/@${user.handle}`,
                  },
                  {
                      label: 'Settings & MCP',
                      href: '/settings',
                      icon: Settings,
                      active: currentUrl.startsWith('/settings'),
                  },
              ]
            : [
                  {
                      label: 'Lists',
                      href: '/lists',
                      icon: ListIcon,
                      active: currentUrl.startsWith('/lists'),
                  },
              ]),
    ];

    const notifCount = counts?.notifications ?? 0;
    const messageCount = counts?.messages ?? 0;

    return (
        <div className="mx-auto flex min-h-dvh w-full max-w-[1210px] justify-center sm:justify-start">
            <header className="sticky top-0 hidden h-screen w-[72px] shrink-0 flex-col justify-between px-2 py-3 sm:flex lg:w-[260px] lg:px-3">
                <div className="flex flex-col items-center gap-1 lg:items-stretch">
                    <Link
                        href="/"
                        className="mb-1 flex h-12 w-12 items-center justify-center gap-2.5 rounded-full transition hover:bg-[var(--bg-hover)] lg:w-fit lg:px-3"
                    >
                        <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-[#F53003] to-[#FF7A45] text-white shadow-md shadow-[#F53003]/30">
                            <Flame className="h-5 w-5" />
                        </span>
                        <span className="hidden text-xl font-black tracking-tight lg:inline">Oxidize</span>
                    </Link>

                    <nav className="flex flex-col gap-0.5">
                        {navItems.map((item) => {
                            const Icon = item.icon;
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    prefetch
                                    className={`flex items-center gap-4 rounded-full px-3 py-2.5 text-[18px] transition hover:bg-[var(--bg-hover)] ${
                                        item.active ? 'font-bold' : 'font-normal'
                                    }`}
                                >
                                    <span className="relative">
                                        <Icon className={`h-6 w-6 ${item.active ? 'stroke-[2.5]' : 'stroke-[1.9]'}`} />
                                        {item.badge != null && item.badge > 0 && (
                                            <span className="absolute -right-2 -top-1.5 flex h-[18px] min-w-[18px] items-center justify-center rounded-full bg-[#F53003] px-1 text-[10px] font-bold text-white">
                                                {item.badge > 99 ? '99+' : item.badge}
                                            </span>
                                        )}
                                    </span>
                                    <span className="hidden lg:inline">{item.label}</span>
                                </Link>
                            );
                        })}
                    </nav>

                    {user ? (
                        <button
                            type="button"
                            onClick={() => setComposeOpen(true)}
                            className="mt-4 flex h-12 w-12 items-center justify-center rounded-full bg-[#F53003] font-bold text-white shadow-lg shadow-[#F53003]/25 transition hover:bg-[#df2900] lg:w-full"
                        >
                            <Feather className="h-5 w-5 lg:hidden" />
                            <span className="hidden text-[16px] lg:inline">Post</span>
                        </button>
                    ) : (
                        <div className="mt-4 flex flex-col gap-2">
                            <Link
                                href="/login"
                                className="flex h-11 items-center justify-center gap-2 rounded-full bg-[#F53003] px-4 text-sm font-bold text-white hover:bg-[#df2900]"
                            >
                                <LogIn className="h-4 w-4" />
                                <span className="hidden lg:inline">Sign in</span>
                            </Link>
                            <Link
                                href="/register"
                                className="hidden h-10 items-center justify-center rounded-full border border-[var(--border)] px-4 text-sm font-bold hover:bg-[var(--bg-hover)] lg:flex"
                            >
                                Create account
                            </Link>
                        </div>
                    )}
                </div>

                {user && (
                    <div className="flex items-center justify-between gap-2 rounded-full p-2 transition hover:bg-[var(--bg-hover)]">
                        <Link href={`/@${user.handle}`} className="flex min-w-0 items-center gap-2.5">
                            <Avatar name={user.name} handle={user.handle} avatarUrl={user.avatar_url} size="md" />
                            <div className="hidden min-w-0 lg:block">
                                <p className="truncate text-sm font-bold">{user.name}</p>
                                <p className="truncate text-xs text-[var(--text-muted)]">@{user.handle}</p>
                            </div>
                        </Link>
                        <button
                            type="button"
                            onClick={() => router.post('/logout')}
                            className="hidden rounded-full p-2 text-[var(--text-muted)] hover:bg-rose-500/10 hover:text-rose-500 lg:inline-flex"
                            title="Log out"
                        >
                            <LogOut className="h-4 w-4" />
                        </button>
                    </div>
                )}
            </header>

            <main
                className={`min-h-dvh w-full min-w-0 border-x-0 border-[var(--border)] sm:border-x ${
                    hideMobileNav ? 'pb-0' : 'pb-[calc(4.5rem+env(safe-area-inset-bottom))]'
                } sm:pb-0 ${hideRightSidebar ? 'flex-1 max-w-[950px]' : 'max-w-[600px]'}`}
            >
                {!hideMobileHeader && (
                    <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg)] px-3.5 pb-2.5 pt-[max(0.625rem,env(safe-area-inset-top))] sm:hidden">
                        <button
                            type="button"
                            onClick={() => setDrawerOpen(true)}
                            className="flex h-9 w-9 items-center justify-center rounded-full transition active:scale-95"
                            aria-label="Open navigation menu"
                        >
                            {user ? (
                                <Avatar name={user.name} handle={user.handle} avatarUrl={user.avatar_url} size="sm" />
                            ) : (
                                <Menu className="h-5 w-5 text-[var(--text)]" />
                            )}
                        </button>

                        <Link href="/" className="flex items-center gap-2" aria-label="Oxidize Home">
                            <span className="flex h-7 w-7 items-center justify-center rounded-lg bg-gradient-to-br from-[#F53003] to-[#FF7A45] text-white shadow-sm shadow-[#F53003]/30">
                                <Flame className="h-4 w-4" />
                            </span>
                            <span className="text-[17px] font-black tracking-tight">Oxidize</span>
                        </Link>

                        {user ? (
                            <Link
                                href="/settings"
                                className="flex h-9 w-9 items-center justify-center rounded-full text-[var(--text-muted)] transition hover:bg-[var(--bg-hover)] hover:text-[var(--text)]"
                                aria-label="Settings & MCP"
                            >
                                <Settings className="h-5 w-5" />
                            </Link>
                        ) : (
                            <Link
                                href="/login"
                                className="rounded-full bg-[#F53003] px-3 py-1.5 text-xs font-bold text-white"
                            >
                                Sign in
                            </Link>
                        )}
                    </div>
                )}

                {children}
            </main>

            {!hideRightSidebar && <RightSidebar trends={trends} suggestions={suggestions} />}

            {/* Mobile bottom bar */}
            {!hideMobileNav && (
                <nav
                    aria-label="Primary mobile navigation"
                    className="fixed inset-x-0 bottom-0 z-40 flex items-center justify-around border-t border-[var(--border)] bg-[var(--bg)]/95 px-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] pt-1.5 backdrop-blur-md sm:hidden"
                >
                    <Link
                        href="/"
                        aria-label="Home"
                        className={`flex h-11 w-11 items-center justify-center rounded-full transition active:scale-95 ${
                            isHomeActive ? 'text-[var(--text)]' : 'text-[var(--text-muted)]'
                        }`}
                    >
                        <Home className={`h-6 w-6 ${isHomeActive ? 'stroke-[2.5]' : 'stroke-[1.9]'}`} />
                    </Link>
                    <Link
                        href="/explore"
                        aria-label="Explore"
                        className={`flex h-11 w-11 items-center justify-center rounded-full transition active:scale-95 ${
                            isExploreActive ? 'text-[var(--text)]' : 'text-[var(--text-muted)]'
                        }`}
                    >
                        <Search className={`h-6 w-6 ${isExploreActive ? 'stroke-[2.5]' : 'stroke-[1.9]'}`} />
                    </Link>
                    {user && (
                        <>
                            <button
                                type="button"
                                onClick={() => setComposeOpen(true)}
                                className="flex h-11 w-11 items-center justify-center rounded-full bg-[#F53003] text-white shadow-md shadow-[#F53003]/30 transition active:scale-95"
                                aria-label="New post"
                            >
                                <Feather className="h-5 w-5" />
                            </button>
                            <Link
                                href="/notifications"
                                aria-label="Notifications"
                                className={`relative flex h-11 w-11 items-center justify-center rounded-full transition active:scale-95 ${
                                    isNotificationsActive ? 'text-[var(--text)]' : 'text-[var(--text-muted)]'
                                }`}
                            >
                                <Bell
                                    className={`h-6 w-6 ${isNotificationsActive ? 'stroke-[2.5]' : 'stroke-[1.9]'}`}
                                />
                                {notifCount > 0 && (
                                    <span className="absolute right-1 top-1 flex h-[17px] min-w-[17px] items-center justify-center rounded-full bg-[#F53003] px-1 text-[10px] font-bold text-white">
                                        {notifCount > 99 ? '99+' : notifCount}
                                    </span>
                                )}
                            </Link>
                            <Link
                                href="/messages"
                                aria-label="Messages"
                                className={`relative flex h-11 w-11 items-center justify-center rounded-full transition active:scale-95 ${
                                    isMessagesActive ? 'text-[var(--text)]' : 'text-[var(--text-muted)]'
                                }`}
                            >
                                <Mail className={`h-6 w-6 ${isMessagesActive ? 'stroke-[2.5]' : 'stroke-[1.9]'}`} />
                                {messageCount > 0 && (
                                    <span className="absolute right-1 top-1 flex h-[17px] min-w-[17px] items-center justify-center rounded-full bg-[#F53003] px-1 text-[10px] font-bold text-white">
                                        {messageCount > 99 ? '99+' : messageCount}
                                    </span>
                                )}
                            </Link>
                        </>
                    )}
                    {!user && (
                        <Link
                            href="/login"
                            className="rounded-full bg-[#F53003] px-4 py-2 text-xs font-bold text-white"
                        >
                            Sign in
                        </Link>
                    )}
                </nav>
            )}

            {/* Mobile slide-over navigation drawer */}
            {drawerOpen && (
                <div
                    onClick={() => setDrawerOpen(false)}
                    className="fixed inset-0 z-50 flex bg-black/65 backdrop-blur-xs sm:hidden"
                >
                    <aside
                        onClick={(e) => e.stopPropagation()}
                        className="flex h-full w-[290px] max-w-[85vw] flex-col justify-between overflow-y-auto border-r border-[var(--border)] bg-[var(--bg)] pb-[max(1rem,env(safe-area-inset-bottom))] pt-[max(1rem,env(safe-area-inset-top))] shadow-2xl"
                    >
                        <div>
                            <div className="flex items-start justify-between border-b border-[var(--border)] px-4 pb-4">
                                {user ? (
                                    <div className="min-w-0 flex-1">
                                        <Link href={`/@${user.handle}`} className="inline-block">
                                            <Avatar
                                                name={user.name}
                                                handle={user.handle}
                                                avatarUrl={user.avatar_url}
                                                size="lg"
                                            />
                                        </Link>
                                        <Link href={`/@${user.handle}`} className="mt-2.5 block">
                                            <p className="truncate text-base font-extrabold">{user.name}</p>
                                            <p className="truncate text-xs text-[var(--text-muted)]">@{user.handle}</p>
                                        </Link>
                                        <div className="mt-3 flex items-center gap-4 text-xs">
                                            <Link href={`/@${user.handle}/following`} className="hover:underline">
                                                <strong className="text-[var(--text)]">
                                                    {formatCompact(user.following_count)}
                                                </strong>{' '}
                                                <span className="text-[var(--text-muted)]">Following</span>
                                            </Link>
                                            <Link href={`/@${user.handle}/followers`} className="hover:underline">
                                                <strong className="text-[var(--text)]">
                                                    {formatCompact(user.followers_count)}
                                                </strong>{' '}
                                                <span className="text-[var(--text-muted)]">Followers</span>
                                            </Link>
                                        </div>
                                    </div>
                                ) : (
                                    <div className="flex items-center gap-2.5">
                                        <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-[#F53003] to-[#FF7A45] text-white">
                                            <Flame className="h-5 w-5" />
                                        </span>
                                        <span className="text-lg font-black">Oxidize</span>
                                    </div>
                                )}
                                <button
                                    type="button"
                                    onClick={() => setDrawerOpen(false)}
                                    className="rounded-full p-1.5 text-[var(--text-muted)] hover:bg-[var(--bg-hover)]"
                                    aria-label="Close navigation menu"
                                >
                                    <X className="h-5 w-5" />
                                </button>
                            </div>

                            <nav className="flex flex-col gap-0.5 px-2 py-3">
                                {navItems.map((item) => {
                                    const Icon = item.icon;
                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            className={`flex items-center justify-between rounded-xl px-3 py-3 text-[16px] transition hover:bg-[var(--bg-hover)] ${
                                                item.active ? 'bg-[var(--bg-hover)] font-bold' : 'font-medium'
                                            }`}
                                        >
                                            <span className="flex items-center gap-3.5">
                                                <Icon
                                                    className={`h-5 w-5 ${item.active ? 'stroke-[2.5]' : 'stroke-[1.9]'}`}
                                                />
                                                <span>{item.label}</span>
                                            </span>
                                            {item.badge != null && item.badge > 0 && (
                                                <span className="flex h-5 min-w-5 items-center justify-center rounded-full bg-[#F53003] px-1.5 text-[11px] font-bold text-white">
                                                    {item.badge > 99 ? '99+' : item.badge}
                                                </span>
                                            )}
                                        </Link>
                                    );
                                })}
                            </nav>
                        </div>

                        <div className="border-t border-[var(--border)] px-4 pt-3">
                            {user ? (
                                <div className="flex flex-col gap-3">
                                    <div className="grid grid-cols-3 gap-1.5 rounded-xl border border-[var(--border)] bg-[var(--bg-card)] p-1 text-xs">
                                        {(
                                            [
                                                { id: 'lights_out', label: 'Dark' },
                                                { id: 'dim', label: 'Dim' },
                                                { id: 'light', label: 'Light' },
                                            ] as { id: ThemeMode; label: string }[]
                                        ).map((opt) => (
                                            <button
                                                key={opt.id}
                                                type="button"
                                                onClick={() =>
                                                    router.post(
                                                        '/settings/theme',
                                                        { theme: opt.id },
                                                        { preserveScroll: true },
                                                    )
                                                }
                                                className={`rounded-lg py-1.5 font-semibold transition ${
                                                    user.theme === opt.id
                                                        ? 'bg-[#F53003] text-white'
                                                        : 'text-[var(--text-muted)]'
                                                }`}
                                            >
                                                {opt.label}
                                            </button>
                                        ))}
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() => router.post('/logout')}
                                        className="flex w-full items-center justify-center gap-2 rounded-full border border-rose-500/40 py-2.5 text-sm font-bold text-rose-400 hover:bg-rose-500/10"
                                    >
                                        <LogOut className="h-4 w-4" />
                                        Log out @{user.handle}
                                    </button>
                                </div>
                            ) : (
                                <div className="flex flex-col gap-2">
                                    <Link
                                        href="/register"
                                        className="flex w-full items-center justify-center rounded-full bg-[#F53003] py-2.5 text-sm font-bold text-white"
                                    >
                                        Create account
                                    </Link>
                                    <Link
                                        href="/login"
                                        className="flex w-full items-center justify-center rounded-full border border-[var(--border)] py-2.5 text-sm font-bold"
                                    >
                                        Sign in
                                    </Link>
                                </div>
                            )}
                        </div>
                    </aside>
                </div>
            )}

            {visibleToast && (
                <div
                    role="status"
                    className="fixed bottom-[calc(4.5rem+env(safe-area-inset-bottom))] left-1/2 z-50 max-w-[calc(100vw-2rem)] -translate-x-1/2 rounded-full bg-[#F53003] px-5 py-2.5 text-center text-sm font-semibold text-white shadow-xl sm:bottom-6"
                >
                    {visibleToast}
                </div>
            )}

            {composeOpen && user && (
                <div
                    onClick={() => setComposeOpen(false)}
                    className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 px-3 pt-4 backdrop-blur-sm sm:px-4 sm:pt-14"
                >
                    <div
                        onClick={(e) => e.stopPropagation()}
                        className="max-h-[90dvh] w-full max-w-xl overflow-y-auto rounded-2xl border border-[var(--border)] bg-[var(--bg)] shadow-2xl"
                    >
                        <div className="sticky top-0 z-10 flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg)] px-4 py-2.5">
                            <button
                                type="button"
                                onClick={() => setComposeOpen(false)}
                                className="rounded-full p-1 hover:bg-[var(--bg-hover)]"
                                aria-label="Close composer"
                            >
                                <X className="h-5 w-5" />
                            </button>
                            <span className="hidden text-xs text-[var(--text-muted)] sm:inline">Shortcut: N</span>
                            <span className="text-sm font-bold sm:hidden">New post</span>
                            <span className="w-7 sm:hidden" />
                        </div>
                        <PostComposer autoFocus onSuccess={() => setComposeOpen(false)} />
                    </div>
                </div>
            )}
        </div>
    );
}
