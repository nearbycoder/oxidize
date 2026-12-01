import { Link, router, useForm, usePage } from '@inertiajs/react';
import { ArrowLeft, AtSign, Film, Image as ImageIcon, Loader2, MailPlus, Search, Send, Users, X } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { Avatar, VerifiedBadge } from '../../components/Avatar';
import { GifPickerModal } from '../../components/GifPickerModal';
import { AppLayout } from '../../layouts/AppLayout';
import { formatRelativeTime } from '../../lib/format';
import type {
    AuthorSummary,
    ConversationSummary,
    DirectMessageView,
    DmRecipient,
    DmRelation,
    GifResult,
    SharedProps,
} from '../../types';

type ContactFilter = 'all' | 'following' | 'mutual' | 'follower';

function RelationBadge({ relation }: { relation: DmRelation }) {
    if (relation === 'mutual') {
        return (
            <span className="shrink-0 rounded-full bg-emerald-500/15 px-2 py-0.5 text-[10px] font-bold text-emerald-400">
                Mutual
            </span>
        );
    }
    if (relation === 'following') {
        return (
            <span className="shrink-0 rounded-full bg-[#1D9BF0]/15 px-2 py-0.5 text-[10px] font-bold text-[#1D9BF0]">
                Following
            </span>
        );
    }
    if (relation === 'follower') {
        return (
            <span className="shrink-0 rounded-full border border-[var(--border)] px-2 py-0.5 text-[10px] font-semibold text-[var(--text-muted)]">
                Follows you
            </span>
        );
    }
    return null;
}

export default function MessagesIndex({
    conversations,
    contacts = [],
    active_conversation_id,
    active_peer,
    messages,
    is_thread_view = false,
}: {
    conversations: ConversationSummary[];
    contacts?: DmRecipient[];
    active_conversation_id: number | null;
    active_peer: AuthorSummary | null;
    messages: DirectMessageView[];
    is_thread_view?: boolean;
}) {
    const { auth, realtime } = usePage<SharedProps>().props;
    const me = auth?.user;

    const [newModalOpen, setNewModalOpen] = useState(false);
    const [recipientQuery, setRecipientQuery] = useState('');
    const [contactFilter, setContactFilter] = useState<ContactFilter>('all');
    const [remoteResults, setRemoteResults] = useState<DmRecipient[]>([]);
    const [searchingRemote, setSearchingRemote] = useState(false);
    const [startingHandle, setStartingHandle] = useState<string | null>(null);
    const [gifOpen, setGifOpen] = useState(false);
    const [typingPeer, setTypingPeer] = useState<string | null>(null);
    const bottomRef = useRef<HTMLDivElement | null>(null);

    const form = useForm<{ body: string; media: File | null; gif_url: string }>({
        body: '',
        media: null,
        gif_url: '',
    });

    const showMobileThread = Boolean(is_thread_view && active_conversation_id && active_peer);

    useEffect(() => {
        bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
    }, [messages.length, active_conversation_id]);

    useEffect(() => {
        if (!realtime?.enabled || !active_conversation_id) return;
        let cancelled = false;
        let leaveFn: (() => void) | undefined;

        void import('@laravel/echo-react')
            .then(({ echo }) => {
                if (cancelled) return;
                const channel = echo().private(`conversations.${active_conversation_id}`);
                channel.listen('DirectMessageCreated', () => {
                    router.reload({ only: ['messages', 'conversations'] });
                });
                channel.listenForWhisper('typing', (event: { handle?: string }) => {
                    setTypingPeer(event.handle ?? 'Someone');
                    setTimeout(() => setTypingPeer(null), 2500);
                });
                leaveFn = () => echo().leaveChannel(`private-conversations.${active_conversation_id}`);
            })
            .catch(() => {});

        return () => {
            cancelled = true;
            leaveFn?.();
        };
    }, [realtime?.enabled, active_conversation_id]);

    const cleanedQuery = recipientQuery.trim().replace(/^@+/, '');
    const normalizedQuery = cleanedQuery.toLowerCase();

    useEffect(() => {
        if (!newModalOpen) return;
        if (!cleanedQuery) {
            setRemoteResults([]);
            setSearchingRemote(false);
            return;
        }

        let cancelled = false;
        const timer = setTimeout(async () => {
            setSearchingRemote(true);
            try {
                const res = await fetch(`/messages/recipients?q=${encodeURIComponent(cleanedQuery)}`, {
                    headers: { Accept: 'application/json' },
                });
                if (res.ok) {
                    const data = (await res.json()) as { recipients?: DmRecipient[] };
                    if (!cancelled) {
                        setRemoteResults(data.recipients ?? []);
                    }
                }
            } finally {
                if (!cancelled) {
                    setSearchingRemote(false);
                }
            }
        }, 160);

        return () => {
            cancelled = true;
            clearTimeout(timer);
        };
    }, [newModalOpen, cleanedQuery]);

    const localContactMatches = useMemo(() => {
        return contacts.filter((person) => {
            if (!normalizedQuery) {
                if (contactFilter === 'following') {
                    return person.relation === 'following' || person.relation === 'mutual';
                }
                if (contactFilter === 'mutual') {
                    return person.relation === 'mutual';
                }
                if (contactFilter === 'follower') {
                    return person.relation === 'follower' || person.relation === 'mutual';
                }
                return true;
            }
            return (
                person.handle.toLowerCase().includes(normalizedQuery) ||
                person.name.toLowerCase().includes(normalizedQuery)
            );
        });
    }, [contacts, contactFilter, normalizedQuery]);

    const otherPeopleMatches = useMemo(() => {
        if (!normalizedQuery) return [];
        const localIds = new Set(localContactMatches.map((c) => c.id));
        return remoteResults.filter((r) => !localIds.has(r.id));
    }, [localContactMatches, remoteResults, normalizedQuery]);

    const isDirectHandleCandidate = /^[a-zA-Z0-9_.-]{1,64}$/.test(cleanedQuery);
    const hasExactHandleMatch = useMemo(() => {
        if (!normalizedQuery) return false;
        return (
            localContactMatches.some((p) => p.handle.toLowerCase() === normalizedQuery) ||
            otherPeopleMatches.some((p) => p.handle.toLowerCase() === normalizedQuery)
        );
    }, [localContactMatches, otherPeopleMatches, normalizedQuery]);

    function closeNewModal() {
        setNewModalOpen(false);
        setRecipientQuery('');
        setContactFilter('all');
        setRemoteResults([]);
        setStartingHandle(null);
    }

    function startWithHandle(rawHandle: string) {
        const cleaned = rawHandle.trim().replace(/^@+/, '');
        if (!cleaned || startingHandle) return;
        setStartingHandle(cleaned.toLowerCase());
        router.post(
            '/messages/start',
            { handle: cleaned },
            {
                onSuccess: () => {
                    closeNewModal();
                },
                onFinish: () => {
                    setStartingHandle(null);
                },
            },
        );
    }

    function submitQuickSearch(e: React.FormEvent) {
        e.preventDefault();
        if (!cleanedQuery) return;
        const exact =
            localContactMatches.find((p) => p.handle.toLowerCase() === normalizedQuery) ??
            otherPeopleMatches.find((p) => p.handle.toLowerCase() === normalizedQuery);
        if (exact) {
            startWithHandle(exact.handle);
            return;
        }
        if (isDirectHandleCandidate) {
            startWithHandle(cleanedQuery);
            return;
        }
        const firstMatch = localContactMatches[0] ?? otherPeopleMatches[0];
        if (firstMatch) {
            startWithHandle(firstMatch.handle);
        }
    }

    function sendMessage(e: React.FormEvent) {
        e.preventDefault();
        if (!active_conversation_id) return;
        if (!form.data.body.trim() && !form.data.media && !form.data.gif_url) return;

        form.transform((data) => {
            const payload: Record<string, string | File> = { body: data.body };
            if (data.media) payload.media = data.media;
            if (data.gif_url) payload.gif_url = data.gif_url;
            return payload;
        });
        form.post(`/messages/${active_conversation_id}`, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
            },
        });
    }

    function sendTypingWhisper() {
        if (!realtime?.enabled || !active_conversation_id || !me) return;
        void import('@laravel/echo-react')
            .then(({ echo }) => {
                echo().private(`conversations.${active_conversation_id}`).whisper('typing', { handle: me.handle });
            })
            .catch(() => {});
    }

    const followingCount = useMemo(
        () => contacts.filter((c) => c.relation === 'following' || c.relation === 'mutual').length,
        [contacts],
    );
    const mutualCount = useMemo(() => contacts.filter((c) => c.relation === 'mutual').length, [contacts]);
    const followerCount = useMemo(
        () => contacts.filter((c) => c.relation === 'follower' || c.relation === 'mutual').length,
        [contacts],
    );

    return (
        <AppLayout hideRightSidebar hideMobileHeader={showMobileThread} hideMobileNav={showMobileThread}>
            <div className="md:grid md:h-dvh md:grid-cols-[320px_1fr] md:overflow-hidden">
                {/* Inbox / Conversation list */}
                <section
                    className={`${
                        showMobileThread ? 'hidden md:flex' : 'flex'
                    } min-h-0 flex-col md:border-r md:border-[var(--border)]`}
                >
                    <div className="sticky top-0 z-20 flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg)]/90 px-4 py-3 backdrop-blur-md md:static md:bg-[var(--bg)]">
                        <h1 className="text-xl font-black">Messages</h1>
                        <button
                            type="button"
                            onClick={() => setNewModalOpen(true)}
                            className="flex items-center gap-1.5 rounded-full bg-[#F53003]/12 px-3 py-1.5 text-xs font-bold text-[#F53003] transition hover:bg-[#F53003]/20 md:bg-transparent md:p-2 md:text-[var(--text)] md:hover:bg-[var(--bg-hover)]"
                            title="New message"
                        >
                            <MailPlus className="h-4 w-4 md:h-5 md:w-5" />
                            <span className="md:hidden">New DM</span>
                        </button>
                    </div>

                    <div className="flex-1 md:overflow-y-auto">
                        {conversations.length === 0 ? (
                            <div className="px-5 py-14 text-center text-sm text-[var(--text-muted)]">
                                <p className="font-bold text-[var(--text)]">Welcome to your inbox!</p>
                                <p className="mt-1">
                                    Quick-search anyone you follow or message any @handle directly with images and
                                    animated GIFs.
                                </p>
                                <button
                                    type="button"
                                    onClick={() => setNewModalOpen(true)}
                                    className="mt-4 rounded-full bg-[#F53003] px-5 py-2.5 text-xs font-bold text-white"
                                >
                                    Write a message
                                </button>
                            </div>
                        ) : (
                            conversations.map((conv) => (
                                <Link
                                    key={conv.id}
                                    href={`/messages/${conv.id}`}
                                    className={`flex items-center gap-3 border-b border-[var(--border)]/60 px-4 py-3.5 transition hover:bg-[var(--bg-hover)] active:bg-[var(--bg-hover)] md:py-3 ${
                                        active_conversation_id === conv.id ? 'md:bg-[var(--bg-hover)]' : ''
                                    }`}
                                >
                                    <Avatar
                                        name={conv.peer.name}
                                        handle={conv.peer.handle}
                                        avatarUrl={conv.peer.avatar_url}
                                        size="md"
                                    />
                                    <div className="min-w-0 flex-1">
                                        <div className="flex items-center justify-between gap-2">
                                            <p className="flex min-w-0 items-center gap-1 truncate text-sm font-bold">
                                                <span className="truncate">{conv.peer.name}</span>
                                                <VerifiedBadge kind={conv.peer.verified_kind} className="h-3.5 w-3.5" />
                                            </p>
                                            <span className="shrink-0 text-[11px] text-[var(--text-muted)]">
                                                {formatRelativeTime(conv.last_message_at)}
                                            </span>
                                        </div>
                                        <div className="mt-0.5 flex items-center justify-between gap-2">
                                            <p className="truncate text-xs text-[var(--text-muted)]">
                                                {conv.last_message?.body ||
                                                    (conv.last_message?.media_url
                                                        ? 'Sent media'
                                                        : `@${conv.peer.handle}`)}
                                            </p>
                                            {conv.unread_count > 0 && (
                                                <span className="flex h-4 min-w-4 items-center justify-center rounded-full bg-[#F53003] px-1 text-[10px] font-bold text-white">
                                                    {conv.unread_count}
                                                </span>
                                            )}
                                        </div>
                                    </div>
                                </Link>
                            ))
                        )}
                    </div>
                </section>

                {/* Active chat thread */}
                <section
                    className={`${
                        showMobileThread
                            ? 'fixed inset-0 z-30 flex bg-[var(--bg)] md:static md:inset-auto md:z-auto'
                            : 'hidden md:flex'
                    } min-h-0 flex-col overflow-hidden`}
                >
                    {active_peer && active_conversation_id ? (
                        <>
                            <div className="flex items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--bg)]/95 px-3 pb-2.5 pt-[max(0.625rem,env(safe-area-inset-top))] backdrop-blur-md md:px-4 md:py-3">
                                <div className="flex min-w-0 items-center gap-2">
                                    <Link
                                        href="/messages"
                                        className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full hover:bg-[var(--bg-hover)] md:hidden"
                                        aria-label="Back to messages"
                                    >
                                        <ArrowLeft className="h-5 w-5" />
                                    </Link>
                                    <Link
                                        href={`/@${active_peer.handle}`}
                                        className="flex min-w-0 items-center gap-2.5"
                                    >
                                        <Avatar
                                            name={active_peer.name}
                                            handle={active_peer.handle}
                                            avatarUrl={active_peer.avatar_url}
                                            size="sm"
                                        />
                                        <div className="min-w-0">
                                            <p className="flex items-center gap-1 truncate text-sm font-bold">
                                                <span className="truncate">{active_peer.name}</span>
                                                <VerifiedBadge
                                                    kind={active_peer.verified_kind}
                                                    className="h-3.5 w-3.5"
                                                />
                                            </p>
                                            <p className="truncate text-xs text-[var(--text-muted)]">
                                                @{active_peer.handle}
                                            </p>
                                        </div>
                                    </Link>
                                </div>

                                <button
                                    type="button"
                                    onClick={() => setNewModalOpen(true)}
                                    className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full text-[var(--text-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--text)] md:hidden"
                                    aria-label="New message"
                                >
                                    <MailPlus className="h-5 w-5" />
                                </button>
                            </div>

                            <div className="flex flex-1 flex-col gap-2.5 overflow-y-auto overscroll-contain p-3.5 sm:p-4">
                                {messages.length === 0 ? (
                                    <div className="my-auto py-8 text-center">
                                        <p className="text-sm font-bold">Say hello to {active_peer.name}</p>
                                        <p className="mt-1 text-xs text-[var(--text-muted)]">
                                            Send a message, image, or animated GIF to @{active_peer.handle}.
                                        </p>
                                    </div>
                                ) : (
                                    messages.map((msg) => {
                                        const mine = msg.sender_id === me?.id;
                                        return (
                                            <div
                                                key={msg.id}
                                                className={`flex flex-col ${mine ? 'items-end' : 'items-start'}`}
                                            >
                                                <div
                                                    className={`max-w-[84%] break-words rounded-2xl px-3.5 py-2 text-[15px] leading-snug sm:max-w-[78%] sm:text-sm ${
                                                        mine
                                                            ? 'bg-[#1D9BF0] text-white'
                                                            : 'bg-[var(--bg-card)] text-[var(--text)]'
                                                    }`}
                                                >
                                                    {msg.media_url && (
                                                        <img
                                                            src={msg.media_url}
                                                            alt="Message attachment"
                                                            className="mb-1.5 max-h-60 rounded-xl object-cover"
                                                        />
                                                    )}
                                                    {msg.body && <p className="whitespace-pre-wrap">{msg.body}</p>}
                                                </div>
                                                <span className="mt-0.5 px-1 text-[10px] text-[var(--text-muted)]">
                                                    {formatRelativeTime(msg.created_at)}
                                                </span>
                                            </div>
                                        );
                                    })
                                )}
                                {typingPeer && (
                                    <p className="text-xs italic text-[var(--text-muted)]">
                                        @{typingPeer} is typing...
                                    </p>
                                )}
                                <div ref={bottomRef} />
                            </div>

                            <form
                                onSubmit={sendMessage}
                                className="border-t border-[var(--border)] bg-[var(--bg)] px-3 pb-[max(0.75rem,env(safe-area-inset-bottom))] pt-2.5 md:p-3"
                            >
                                {(form.data.media || form.data.gif_url) && (
                                    <div className="mb-2 flex items-center justify-between rounded-xl border border-[var(--border)] bg-[var(--bg-card)] px-3 py-1.5 text-xs">
                                        <span className="truncate">
                                            Attached: {form.data.media ? form.data.media.name : 'Animated GIF'}
                                        </span>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                form.setData('media', null);
                                                form.setData('gif_url', '');
                                            }}
                                            className="ml-2 shrink-0 text-rose-400"
                                        >
                                            <X className="h-4 w-4" />
                                        </button>
                                    </div>
                                )}

                                <div className="flex items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-card)] px-2.5 py-1.5 sm:gap-2 sm:px-3">
                                    <label className="cursor-pointer rounded-full p-2 text-[#1D9BF0] hover:bg-[#1D9BF0]/10 sm:p-1.5">
                                        <ImageIcon className="h-[18px] w-[18px] sm:h-4 sm:w-4" />
                                        <input
                                            type="file"
                                            accept="image/png,image/jpeg,image/webp,image/gif"
                                            className="hidden"
                                            onChange={(e) => form.setData('media', e.target.files?.[0] ?? null)}
                                        />
                                    </label>
                                    <button
                                        type="button"
                                        onClick={() => setGifOpen(true)}
                                        className="rounded-full p-2 text-[#1D9BF0] hover:bg-[#1D9BF0]/10 sm:p-1.5"
                                        aria-label="Pick GIF"
                                    >
                                        <Film className="h-[18px] w-[18px] sm:h-4 sm:w-4" />
                                    </button>
                                    <input
                                        type="text"
                                        enterKeyHint="send"
                                        value={form.data.body}
                                        onChange={(e) => {
                                            form.setData('body', e.target.value);
                                            sendTypingWhisper();
                                        }}
                                        placeholder="Start a new message"
                                        className="min-w-0 flex-1 bg-transparent text-base outline-none sm:text-sm"
                                    />
                                    <button
                                        type="submit"
                                        disabled={form.processing}
                                        className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#1D9BF0] text-white hover:opacity-90 disabled:opacity-40 sm:h-7 sm:w-7"
                                        aria-label="Send message"
                                    >
                                        <Send className="h-4 w-4 sm:h-3.5 sm:w-3.5" />
                                    </button>
                                </div>
                            </form>
                        </>
                    ) : (
                        <div className="flex flex-1 flex-col items-center justify-center p-8 text-center">
                            <p className="text-xl font-black">Select a message</p>
                            <p className="mt-1 max-w-xs text-sm text-[var(--text-muted)]">
                                Choose from your existing conversations or start a new one.
                            </p>
                            <button
                                type="button"
                                onClick={() => setNewModalOpen(true)}
                                className="mt-4 rounded-full bg-[#F53003] px-5 py-2 text-sm font-bold text-white"
                            >
                                New message
                            </button>
                        </div>
                    )}
                </section>
            </div>

            {newModalOpen && (
                <div
                    onClick={closeNewModal}
                    className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 px-3 pt-4 backdrop-blur-sm sm:items-center sm:p-4"
                >
                    <div
                        onClick={(e) => e.stopPropagation()}
                        className="flex max-h-[88dvh] w-full max-w-md flex-col overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg)] shadow-2xl"
                    >
                        <div className="flex items-center justify-between border-b border-[var(--border)] px-4 py-3">
                            <div>
                                <h2 className="text-base font-extrabold">New direct message</h2>
                                <p className="text-[11px] text-[var(--text-muted)]">
                                    Quick-search people you follow or message any @handle
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={closeNewModal}
                                className="rounded-full p-1.5 hover:bg-[var(--bg-hover)]"
                                aria-label="Close new message dialog"
                            >
                                <X className="h-5 w-5" />
                            </button>
                        </div>

                        <form onSubmit={submitQuickSearch} className="border-b border-[var(--border)] p-3">
                            <div className="relative flex items-center">
                                <Search className="pointer-events-none absolute left-3.5 h-4 w-4 text-[var(--text-muted)]" />
                                <input
                                    type="text"
                                    inputMode="search"
                                    enterKeyHint="go"
                                    value={recipientQuery}
                                    onChange={(e) => setRecipientQuery(e.target.value)}
                                    placeholder="Search people or @handle..."
                                    autoFocus
                                    className="w-full rounded-full border border-[var(--border)] bg-[var(--bg-card)] py-2.5 pl-10 pr-9 text-base outline-none focus:border-[#1D9BF0] sm:py-2 sm:text-sm"
                                />
                                {recipientQuery && (
                                    <button
                                        type="button"
                                        onClick={() => setRecipientQuery('')}
                                        className="absolute right-2.5 rounded-full p-1 text-[var(--text-muted)] hover:bg-[var(--bg-hover)]"
                                        aria-label="Clear search"
                                    >
                                        <X className="h-4 w-4" />
                                    </button>
                                )}
                            </div>

                            {!normalizedQuery && contacts.length > 0 && (
                                <div className="no-scrollbar mt-2.5 flex gap-1.5 overflow-x-auto">
                                    {(
                                        [
                                            { id: 'all', label: `All (${contacts.length})` },
                                            { id: 'following', label: `Following (${followingCount})` },
                                            { id: 'mutual', label: `Mutual (${mutualCount})` },
                                            { id: 'follower', label: `Followers (${followerCount})` },
                                        ] as { id: ContactFilter; label: string }[]
                                    ).map((chip) => (
                                        <button
                                            key={chip.id}
                                            type="button"
                                            onClick={() => setContactFilter(chip.id)}
                                            className={`shrink-0 rounded-full px-2.5 py-1 text-[11px] font-semibold transition sm:px-3 sm:text-xs ${
                                                contactFilter === chip.id
                                                    ? 'bg-[#F53003] text-white'
                                                    : 'border border-[var(--border)] text-[var(--text-muted)] hover:bg-[var(--bg-hover)]'
                                            }`}
                                        >
                                            {chip.label}
                                        </button>
                                    ))}
                                </div>
                            )}
                        </form>

                        <div className="flex-1 overflow-y-auto overscroll-contain">
                            {/* Direct random @handle row whenever user types a handle */}
                            {isDirectHandleCandidate && !hasExactHandleMatch && (
                                <button
                                    type="button"
                                    disabled={startingHandle !== null}
                                    onClick={() => startWithHandle(cleanedQuery)}
                                    className="flex w-full items-center justify-between gap-3 border-b border-[var(--border)] bg-[#F53003]/8 px-4 py-3 text-left transition hover:bg-[#F53003]/15 disabled:opacity-50"
                                >
                                    <div className="flex min-w-0 items-center gap-3">
                                        <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-[#F53003]/20 text-[#F53003]">
                                            <AtSign className="h-5 w-5" />
                                        </span>
                                        <div className="min-w-0">
                                            <p className="truncate text-sm font-bold">
                                                Message <span className="text-[#F53003]">@{cleanedQuery}</span>
                                            </p>
                                            <p className="text-xs text-[var(--text-muted)]">
                                                Start a direct chat with any handle on Oxidize
                                            </p>
                                        </div>
                                    </div>
                                    {startingHandle === normalizedQuery ? (
                                        <Loader2 className="h-4 w-4 shrink-0 animate-spin text-[#F53003]" />
                                    ) : (
                                        <span className="shrink-0 rounded-full bg-[#F53003] px-3 py-1 text-xs font-bold text-white">
                                            Chat
                                        </span>
                                    )}
                                </button>
                            )}

                            {/* Preloaded Following & Followers */}
                            {localContactMatches.length > 0 && (
                                <div>
                                    <div className="flex items-center gap-1.5 bg-[var(--bg-card)]/60 px-4 py-1.5 text-[11px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
                                        <Users className="h-3.5 w-3.5" />
                                        <span>
                                            {normalizedQuery ? 'Matching following & followers' : 'Your network'}
                                        </span>
                                    </div>
                                    {localContactMatches.map((person) => (
                                        <button
                                            key={person.id}
                                            type="button"
                                            disabled={startingHandle !== null}
                                            onClick={() => startWithHandle(person.handle)}
                                            className="flex w-full items-center justify-between gap-3 border-b border-[var(--border)]/50 px-4 py-3 text-left transition hover:bg-[var(--bg-hover)] active:bg-[var(--bg-hover)] disabled:opacity-50"
                                        >
                                            <div className="flex min-w-0 items-center gap-3">
                                                <Avatar
                                                    name={person.name}
                                                    handle={person.handle}
                                                    avatarUrl={person.avatar_url}
                                                    size="md"
                                                />
                                                <div className="min-w-0">
                                                    <p className="flex items-center gap-1 truncate text-sm font-bold">
                                                        <span className="truncate">{person.name}</span>
                                                        <VerifiedBadge
                                                            kind={person.verified_kind}
                                                            className="h-3.5 w-3.5"
                                                        />
                                                    </p>
                                                    <p className="truncate text-xs text-[var(--text-muted)]">
                                                        @{person.handle}
                                                    </p>
                                                </div>
                                            </div>
                                            <div className="flex shrink-0 items-center gap-2">
                                                <RelationBadge relation={person.relation} />
                                                {startingHandle === person.handle.toLowerCase() && (
                                                    <Loader2 className="h-4 w-4 animate-spin text-[#F53003]" />
                                                )}
                                            </div>
                                        </button>
                                    ))}
                                </div>
                            )}

                            {/* Live search across all other Oxidize users */}
                            {normalizedQuery && (searchingRemote || otherPeopleMatches.length > 0) && (
                                <div>
                                    <div className="flex items-center justify-between bg-[var(--bg-card)]/60 px-4 py-1.5 text-[11px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
                                        <span>More people on Oxidize</span>
                                        {searchingRemote && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                                    </div>
                                    {otherPeopleMatches.map((person) => (
                                        <button
                                            key={person.id}
                                            type="button"
                                            disabled={startingHandle !== null}
                                            onClick={() => startWithHandle(person.handle)}
                                            className="flex w-full items-center justify-between gap-3 border-b border-[var(--border)]/50 px-4 py-3 text-left transition hover:bg-[var(--bg-hover)] active:bg-[var(--bg-hover)] disabled:opacity-50"
                                        >
                                            <div className="flex min-w-0 items-center gap-3">
                                                <Avatar
                                                    name={person.name}
                                                    handle={person.handle}
                                                    avatarUrl={person.avatar_url}
                                                    size="md"
                                                />
                                                <div className="min-w-0">
                                                    <p className="flex items-center gap-1 truncate text-sm font-bold">
                                                        <span className="truncate">{person.name}</span>
                                                        <VerifiedBadge
                                                            kind={person.verified_kind}
                                                            className="h-3.5 w-3.5"
                                                        />
                                                    </p>
                                                    <p className="truncate text-xs text-[var(--text-muted)]">
                                                        @{person.handle}
                                                    </p>
                                                </div>
                                            </div>
                                            {startingHandle === person.handle.toLowerCase() && (
                                                <Loader2 className="h-4 w-4 shrink-0 animate-spin text-[#F53003]" />
                                            )}
                                        </button>
                                    ))}
                                </div>
                            )}

                            {!normalizedQuery && localContactMatches.length === 0 && (
                                <div className="px-6 py-10 text-center text-sm text-[var(--text-muted)]">
                                    <p className="font-semibold text-[var(--text)]">
                                        {contacts.length === 0
                                            ? 'No followers or following yet'
                                            : 'No matches in this filter'}
                                    </p>
                                    <p className="mt-1 text-xs">
                                        Type any name or @handle above to search Oxidize or message someone directly.
                                    </p>
                                </div>
                            )}

                            {normalizedQuery &&
                                !searchingRemote &&
                                localContactMatches.length === 0 &&
                                otherPeopleMatches.length === 0 &&
                                !isDirectHandleCandidate && (
                                    <div className="px-6 py-10 text-center text-sm text-[var(--text-muted)]">
                                        No matching accounts for &ldquo;{recipientQuery}&rdquo;.
                                    </div>
                                )}
                        </div>
                    </div>
                </div>
            )}

            <GifPickerModal
                open={gifOpen}
                onClose={() => setGifOpen(false)}
                onSelectGif={(gif: GifResult) => form.setData('gif_url', gif.url)}
                onUploadGifFile={(file) => form.setData('media', file)}
            />
        </AppLayout>
    );
}
