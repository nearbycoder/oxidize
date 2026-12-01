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
    Search,
    Settings,
    User as UserIcon,
    X,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import type { SharedProps, TrendingTag, UserCard } from '../types';
import { Avatar } from '../components/Avatar';
import { PostComposer } from '../components/PostComposer';
import { RightSidebar } from '../components/RightSidebar';

export function AppLayout({
    children,
    trends,
    suggestions,
    hideRightSidebar = false,
}: {
    children: React.ReactNode;
    trends?: TrendingTag[];
    suggestions?: UserCard[];
    hideRightSidebar?: boolean;
}) {
    const page = usePage<SharedProps>();
    const { auth, counts, status } = page.props;
    const flash = (page.flash ?? {}) as Record<string, unknown>;
    const toast = typeof flash.toast === 'string' ? flash.toast : status;
    const user = auth?.user ?? null;

    const [composeOpen, setComposeOpen] = useState(false);
    const [visibleToast, setVisibleToast] = useState<string | null>(null);

    useEffect(() => {
        const theme = user?.theme ?? 'lights_out';
        document.documentElement.setAttribute('data-theme', theme);
    }, [user?.theme]);

    useEffect(() => {
        if (!toast) return;
        setVisibleToast(toast);
        const timer = setTimeout(() => setVisibleToast(null), 3800);
        return () => clearTimeout(timer);
    }, [toast]);

    useEffect(() => {
        function onKeyDown(e: KeyboardEvent) {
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

    const currentUrl = page.url;

    const navItems = [
        {
            label: 'Home',
            href: '/',
            icon: Home,
            active: currentUrl === '/' || currentUrl.startsWith('/home') || currentUrl.startsWith('/?'),
        },
        {
            label: 'Explore',
            href: '/explore',
            icon: Search,
            active:
                currentUrl.startsWith('/explore') ||
                currentUrl.startsWith('/search') ||
                currentUrl.startsWith('/hashtag'),
        },
        ...(user
            ? [
                  {
                      label: 'Notifications',
                      href: '/notifications',
                      icon: Bell,
                      badge: counts?.notifications ?? 0,
                      active: currentUrl.startsWith('/notifications'),
                  },
                  {
                      label: 'Messages',
                      href: '/messages',
                      icon: Mail,
                      badge: counts?.messages ?? 0,
                      active: currentUrl.startsWith('/messages'),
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

    return (
        <div className="mx-auto flex min-h-screen w-full max-w-[1210px] justify-center sm:justify-start">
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
                className={`min-h-screen w-full border-x border-[var(--border)] pb-16 sm:pb-0 ${
                    hideRightSidebar ? 'flex-1 max-w-[950px]' : 'max-w-[600px]'
                }`}
            >
                {children}
            </main>

            {!hideRightSidebar && <RightSidebar trends={trends} suggestions={suggestions} />}

            {/* Mobile bottom bar */}
            <nav className="fixed inset-x-0 bottom-0 z-40 flex items-center justify-around border-t border-[var(--border)] bg-[var(--bg)]/95 py-2 backdrop-blur-md sm:hidden">
                <Link href="/" className="p-2">
                    <Home className="h-6 w-6" />
                </Link>
                <Link href="/explore" className="p-2">
                    <Search className="h-6 w-6" />
                </Link>
                {user && (
                    <>
                        <button
                            type="button"
                            onClick={() => setComposeOpen(true)}
                            className="rounded-full bg-[#F53003] p-2.5 text-white"
                            aria-label="New post"
                        >
                            <Feather className="h-5 w-5" />
                        </button>
                        <Link href="/notifications" className="relative p-2">
                            <Bell className="h-6 w-6" />
                            {(counts?.notifications ?? 0) > 0 && (
                                <span className="absolute right-1 top-1 h-2 w-2 rounded-full bg-[#F53003]" />
                            )}
                        </Link>
                        <Link href="/messages" className="p-2">
                            <Mail className="h-6 w-6" />
                        </Link>
                    </>
                )}
                {!user && (
                    <Link href="/login" className="rounded-full bg-[#F53003] px-4 py-1.5 text-xs font-bold text-white">
                        Sign in
                    </Link>
                )}
            </nav>

            {visibleToast && (
                <div
                    role="status"
                    className="fixed bottom-16 left-1/2 z-50 -translate-x-1/2 rounded-full bg-[#F53003] px-5 py-2.5 text-sm font-semibold text-white shadow-xl sm:bottom-6"
                >
                    {visibleToast}
                </div>
            )}

            {composeOpen && user && (
                <div
                    onClick={() => setComposeOpen(false)}
                    className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 px-4 pt-14 backdrop-blur-sm"
                >
                    <div
                        onClick={(e) => e.stopPropagation()}
                        className="w-full max-w-xl overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg)] shadow-2xl"
                    >
                        <div className="flex items-center justify-between border-b border-[var(--border)] px-4 py-2.5">
                            <button
                                type="button"
                                onClick={() => setComposeOpen(false)}
                                className="rounded-full p-1 hover:bg-[var(--bg-hover)]"
                                aria-label="Close composer"
                            >
                                <X className="h-5 w-5" />
                            </button>
                            <span className="text-xs text-[var(--text-muted)]">Shortcut: N</span>
                        </div>
                        <PostComposer autoFocus onSuccess={() => setComposeOpen(false)} />
                    </div>
                </div>
            )}
        </div>
    );
}
