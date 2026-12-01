import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Film, Image as ImageIcon, MailPlus, Send, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { Avatar, VerifiedBadge } from '../../components/Avatar';
import { GifPickerModal } from '../../components/GifPickerModal';
import { AppLayout } from '../../layouts/AppLayout';
import { formatRelativeTime } from '../../lib/format';
import type { AuthorSummary, ConversationSummary, DirectMessageView, GifResult, SharedProps } from '../../types';

export default function MessagesIndex({
    conversations,
    active_conversation_id,
    active_peer,
    messages,
}: {
    conversations: ConversationSummary[];
    active_conversation_id: number | null;
    active_peer: AuthorSummary | null;
    messages: DirectMessageView[];
}) {
    const { auth, realtime } = usePage<SharedProps>().props;
    const me = auth?.user;

    const [newModalOpen, setNewModalOpen] = useState(false);
    const [newHandle, setNewHandle] = useState('');
    const [gifOpen, setGifOpen] = useState(false);
    const [typingPeer, setTypingPeer] = useState<string | null>(null);
    const bottomRef = useRef<HTMLDivElement | null>(null);

    const form = useForm<{ body: string; media: File | null; gif_url: string }>({
        body: '',
        media: null,
        gif_url: '',
    });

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

    function startConversation(e: React.FormEvent) {
        e.preventDefault();
        if (!newHandle.trim()) return;
        router.post(
            '/messages/start',
            { handle: newHandle.trim() },
            {
                onSuccess: () => {
                    setNewHandle('');
                    setNewModalOpen(false);
                },
            },
        );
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

    return (
        <AppLayout hideRightSidebar>
            <div className="grid h-[calc(100dvh-4rem)] grid-cols-1 overflow-hidden sm:h-dvh md:grid-cols-[320px_1fr]">
                <section className="flex min-h-0 flex-col border-r border-[var(--border)]">
                    <div className="flex items-center justify-between border-b border-[var(--border)] px-4 py-3.5">
                        <h1 className="text-xl font-black">Messages</h1>
                        <button
                            type="button"
                            onClick={() => setNewModalOpen(true)}
                            className="rounded-full p-2 hover:bg-[var(--bg-hover)]"
                            title="New message"
                        >
                            <MailPlus className="h-5 w-5" />
                        </button>
                    </div>

                    <div className="flex-1 overflow-y-auto">
                        {conversations.length === 0 ? (
                            <div className="px-5 py-14 text-center text-sm text-[var(--text-muted)]">
                                <p className="font-bold text-[var(--text)]">Welcome to your inbox!</p>
                                <p className="mt-1">
                                    Start a direct conversation with any @handle, including images and animated GIFs.
                                </p>
                                <button
                                    type="button"
                                    onClick={() => setNewModalOpen(true)}
                                    className="mt-4 rounded-full bg-[#F53003] px-4 py-2 text-xs font-bold text-white"
                                >
                                    Write a message
                                </button>
                            </div>
                        ) : (
                            conversations.map((conv) => (
                                <Link
                                    key={conv.id}
                                    href={`/messages/${conv.id}`}
                                    className={`flex items-center gap-3 border-b border-[var(--border)]/60 px-4 py-3 transition hover:bg-[var(--bg-hover)] ${
                                        active_conversation_id === conv.id ? 'bg-[var(--bg-hover)]' : ''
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
                                            <p className="flex items-center gap-1 truncate text-sm font-bold">
                                                <span className="truncate">{conv.peer.name}</span>
                                                <VerifiedBadge kind={conv.peer.verified_kind} className="h-3.5 w-3.5" />
                                            </p>
                                            <span className="shrink-0 text-[11px] text-[var(--text-muted)]">
                                                {formatRelativeTime(conv.last_message_at)}
                                            </span>
                                        </div>
                                        <div className="flex items-center justify-between gap-2">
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

                <section className="flex min-h-0 flex-col overflow-hidden">
                    {active_peer && active_conversation_id ? (
                        <>
                            <div className="flex items-center gap-3 border-b border-[var(--border)] px-4 py-3">
                                <Link href={`/@${active_peer.handle}`} className="flex items-center gap-3">
                                    <Avatar
                                        name={active_peer.name}
                                        handle={active_peer.handle}
                                        avatarUrl={active_peer.avatar_url}
                                        size="sm"
                                    />
                                    <div>
                                        <p className="flex items-center gap-1 text-sm font-bold">
                                            <span>{active_peer.name}</span>
                                            <VerifiedBadge kind={active_peer.verified_kind} className="h-3.5 w-3.5" />
                                        </p>
                                        <p className="text-xs text-[var(--text-muted)]">@{active_peer.handle}</p>
                                    </div>
                                </Link>
                            </div>

                            <div className="flex flex-1 flex-col gap-2.5 overflow-y-auto p-4">
                                {messages.map((msg) => {
                                    const mine = msg.sender_id === me?.id;
                                    return (
                                        <div
                                            key={msg.id}
                                            className={`flex flex-col ${mine ? 'items-end' : 'items-start'}`}
                                        >
                                            <div
                                                className={`max-w-[78%] rounded-2xl px-3.5 py-2 text-sm ${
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
                                })}
                                {typingPeer && (
                                    <p className="text-xs italic text-[var(--text-muted)]">
                                        @{typingPeer} is typing...
                                    </p>
                                )}
                                <div ref={bottomRef} />
                            </div>

                            <form onSubmit={sendMessage} className="border-t border-[var(--border)] p-3">
                                {(form.data.media || form.data.gif_url) && (
                                    <div className="mb-2 flex items-center justify-between rounded-xl border border-[var(--border)] bg-[var(--bg-card)] px-3 py-1.5 text-xs">
                                        <span>Attached: {form.data.media ? form.data.media.name : 'Animated GIF'}</span>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                form.setData('media', null);
                                                form.setData('gif_url', '');
                                            }}
                                            className="text-rose-400"
                                        >
                                            <X className="h-4 w-4" />
                                        </button>
                                    </div>
                                )}

                                <div className="flex items-center gap-2 rounded-full border border-[var(--border)] bg-[var(--bg-card)] px-3 py-1.5">
                                    <label className="cursor-pointer rounded-full p-1.5 text-[#1D9BF0] hover:bg-[#1D9BF0]/10">
                                        <ImageIcon className="h-4 w-4" />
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
                                        className="rounded-full p-1.5 text-[#1D9BF0] hover:bg-[#1D9BF0]/10"
                                    >
                                        <Film className="h-4 w-4" />
                                    </button>
                                    <input
                                        type="text"
                                        value={form.data.body}
                                        onChange={(e) => {
                                            form.setData('body', e.target.value);
                                            sendTypingWhisper();
                                        }}
                                        placeholder="Start a new message"
                                        className="flex-1 bg-transparent text-sm outline-none"
                                    />
                                    <button
                                        type="submit"
                                        disabled={form.processing}
                                        className="rounded-full bg-[#1D9BF0] p-1.5 text-white hover:opacity-90 disabled:opacity-40"
                                        aria-label="Send message"
                                    >
                                        <Send className="h-4 w-4" />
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
                        </div>
                    )}
                </section>
            </div>

            {newModalOpen && (
                <div
                    onClick={() => setNewModalOpen(false)}
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm"
                >
                    <form
                        onSubmit={startConversation}
                        onClick={(e) => e.stopPropagation()}
                        className="w-full max-w-md rounded-2xl border border-[var(--border)] bg-[var(--bg)] p-5 shadow-2xl"
                    >
                        <div className="flex items-center justify-between">
                            <h2 className="text-base font-bold">New direct message</h2>
                            <button type="button" onClick={() => setNewModalOpen(false)}>
                                <X className="h-5 w-5" />
                            </button>
                        </div>
                        <input
                            type="text"
                            value={newHandle}
                            onChange={(e) => setNewHandle(e.target.value)}
                            placeholder="Enter @handle (e.g. ferris)"
                            autoFocus
                            className="mt-4 w-full rounded-xl border border-[var(--border)] bg-transparent px-3.5 py-2.5 text-sm outline-none focus:border-[#1D9BF0]"
                        />
                        <div className="mt-4 flex justify-end">
                            <button
                                type="submit"
                                className="rounded-full bg-[#F53003] px-5 py-2 text-sm font-bold text-white"
                            >
                                Start chat
                            </button>
                        </div>
                    </form>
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
