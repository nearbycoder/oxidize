import { router, usePage } from '@inertiajs/react';
import {
    AtSign,
    BarChart2,
    CalendarClock,
    Clock,
    EyeOff,
    Film,
    Globe2,
    Image as ImageIcon,
    Plus,
    Smile,
    Sparkles,
    Trash2,
    UserCheck,
    X,
} from 'lucide-react';
import { useRef, useState } from 'react';
import { getXsrfToken } from '../lib/format';
import type { GifResult, MediaView, PostView, ReplyPolicy, SharedProps } from '../types';
import { Avatar } from './Avatar';
import { CustomSelect, type CustomSelectOption } from './CustomSelect';
import { GifPickerModal } from './GifPickerModal';

const QUICK_EMOJIS = ['🔥', '🦀', '🚀', '✨', '😂', '❤️', '👀', '💯', '⚡', '🎉', '🙏', '🤯'];

const POLL_DURATION_OPTIONS: CustomSelectOption<number>[] = [
    { value: 60, label: '1 hour' },
    { value: 360, label: '6 hours' },
    { value: 1440, label: '1 day' },
    { value: 4320, label: '3 days' },
    { value: 10080, label: '7 days' },
];

const REPLY_POLICY_OPTIONS: CustomSelectOption<ReplyPolicy>[] = [
    {
        value: 'everyone',
        label: 'Everyone can reply',
        description: 'Anyone on Oxidize can reply',
        icon: <Globe2 className="h-3.5 w-3.5" />,
    },
    {
        value: 'following',
        label: 'People you follow',
        description: 'Only accounts you follow can reply',
        icon: <UserCheck className="h-3.5 w-3.5" />,
    },
    {
        value: 'mentioned',
        label: 'Only mentioned',
        description: 'Only @accounts mentioned can reply',
        icon: <AtSign className="h-3.5 w-3.5" />,
    },
];

interface DraftItem {
    body: string;
    media: MediaView[];
    isSensitive: boolean;
}

export function PostComposer({
    replyTo,
    quoteOf,
    maxChars = 280,
    placeholder = "What's happening?",
    submitLabel = 'Post',
    onSuccess,
    autoFocus = false,
    compact = false,
}: {
    replyTo?: PostView | null;
    quoteOf?: PostView | null;
    maxChars?: number;
    placeholder?: string;
    submitLabel?: string;
    onSuccess?: () => void;
    autoFocus?: boolean;
    compact?: boolean;
}) {
    const { auth } = usePage<SharedProps>().props;
    const user = auth?.user;

    const [body, setBody] = useState('');
    const [media, setMedia] = useState<MediaView[]>([]);
    const [threadItems, setThreadItems] = useState<DraftItem[]>([]);
    const [showPoll, setShowPoll] = useState(false);
    const [pollOptions, setPollOptions] = useState<string[]>(['', '']);
    const [pollDuration, setPollDuration] = useState(1440);
    const [showSchedule, setShowSchedule] = useState(false);
    const [scheduledAt, setScheduledAt] = useState('');
    const [replyPolicy, setReplyPolicy] = useState<ReplyPolicy>('everyone');
    const [isSensitive, setIsSensitive] = useState(false);
    const [showEmoji, setShowEmoji] = useState(false);
    const [gifPickerFor, setGifPickerFor] = useState<number | null>(null);
    const [uploading, setUploading] = useState(false);
    const [submitting, setSubmitting] = useState(false);
    const [uploadError, setUploadError] = useState<string | null>(null);
    const fileInputRef = useRef<HTMLInputElement | null>(null);
    const activeUploadTargetRef = useRef<number>(-1);

    if (!user) return null;

    const remaining = maxChars - body.length;
    const isOverLimit = remaining < 0;
    const hasContent =
        body.trim().length > 0 ||
        media.length > 0 ||
        quoteOf != null ||
        threadItems.some((t) => t.body.trim().length > 0 || t.media.length > 0);

    async function uploadFile(file: File, targetIdx: number) {
        setUploading(true);
        setUploadError(null);
        try {
            const formData = new FormData();
            formData.append('file', file);
            formData.append('alt_text', '');

            const res = await fetch('/media', {
                method: 'POST',
                headers: {
                    'X-XSRF-TOKEN': getXsrfToken(),
                    Accept: 'application/json',
                },
                body: formData,
            });

            if (!res.ok) {
                setUploadError('Upload failed (supported: PNG, JPEG, WebP, animated GIF up to 15MB).');
                return;
            }

            const data = (await res.json()) as { media: MediaView };
            attachMedia(data.media, targetIdx);
        } catch {
            setUploadError('Network error while uploading media.');
        } finally {
            setUploading(false);
        }
    }

    async function attachGifFromPicker(gif: GifResult, targetIdx: number) {
        setUploading(true);
        setUploadError(null);
        try {
            const res = await fetch('/media', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    'X-XSRF-TOKEN': getXsrfToken(),
                    Accept: 'application/json',
                },
                body: JSON.stringify({
                    gif_url: gif.url,
                    alt_text: gif.title,
                    width: gif.width,
                    height: gif.height,
                }),
            });

            if (res.ok) {
                const data = (await res.json()) as { media: MediaView };
                attachMedia(data.media, targetIdx);
            }
        } finally {
            setUploading(false);
        }
    }

    function attachMedia(item: MediaView, targetIdx: number) {
        if (targetIdx === -1) {
            setMedia((prev) => [...prev, item].slice(0, 4));
        } else {
            setThreadItems((prev) =>
                prev.map((entry, idx) =>
                    idx === targetIdx ? { ...entry, media: [...entry.media, item].slice(0, 4) } : entry,
                ),
            );
        }
    }

    function removeMedia(mediaId: number, targetIdx: number) {
        if (targetIdx === -1) {
            setMedia((prev) => prev.filter((m) => m.id !== mediaId));
        } else {
            setThreadItems((prev) =>
                prev.map((entry, idx) =>
                    idx === targetIdx ? { ...entry, media: entry.media.filter((m) => m.id !== mediaId) } : entry,
                ),
            );
        }
    }

    function handleSubmit(e: React.FormEvent) {
        e.preventDefault();
        if (!hasContent || isOverLimit || submitting || uploading) return;

        setSubmitting(true);
        const payload = {
            body,
            reply_to_id: replyTo?.id ?? null,
            quote_of_id: quoteOf?.id ?? null,
            media_ids: media.map((m) => m.id),
            poll_options: showPoll ? pollOptions.map((o) => o.trim()).filter(Boolean) : [],
            poll_duration_minutes: showPoll ? pollDuration : null,
            reply_policy: replyPolicy,
            is_sensitive: isSensitive,
            scheduled_at: showSchedule && scheduledAt ? new Date(scheduledAt).toISOString() : null,
            thread: threadItems.map((item) => ({
                body: item.body,
                media_ids: item.media.map((m) => m.id),
                poll_options: [],
                poll_duration_minutes: null,
                is_sensitive: item.isSensitive,
            })),
        };

        router.post('/posts', payload, {
            preserveScroll: true,
            onSuccess: () => {
                setBody('');
                setMedia([]);
                setThreadItems([]);
                setShowPoll(false);
                setPollOptions(['', '']);
                setShowSchedule(false);
                setScheduledAt('');
                setIsSensitive(false);
                setShowEmoji(false);
                onSuccess?.();
            },
            onFinish: () => setSubmitting(false),
        });
    }

    const ringPercent = Math.min(100, Math.round((body.length / maxChars) * 100));

    return (
        <form
            onSubmit={handleSubmit}
            className={`border-b border-[var(--border)] ${compact ? 'px-3.5 py-3 sm:px-4' : 'px-3.5 py-3.5 sm:px-4'}`}
        >
            <input
                ref={fileInputRef}
                type="file"
                accept="image/png,image/jpeg,image/webp,image/gif"
                multiple
                className="hidden"
                onChange={(e) => {
                    const files = Array.from(e.target.files ?? []);
                    const target = activeUploadTargetRef.current;
                    for (const file of files.slice(0, 4)) {
                        void uploadFile(file, target);
                    }
                    e.target.value = '';
                }}
            />

            {replyTo && (
                <p className="mb-2 pl-12 text-xs text-[var(--text-muted)]">
                    Replying to <span className="text-[#1D9BF0]">@{replyTo.author.handle}</span>
                </p>
            )}

            <div className="flex gap-3">
                <div className="flex flex-col items-center">
                    <Avatar name={user.name} handle={user.handle} avatarUrl={user.avatar_url} size="md" />
                    {threadItems.length > 0 && <div className="mt-2 w-0.5 flex-1 rounded-full bg-[var(--border)]" />}
                </div>

                <div className="min-w-0 flex-1">
                    <textarea
                        value={body}
                        onChange={(e) => setBody(e.target.value)}
                        placeholder={placeholder}
                        autoFocus={autoFocus}
                        rows={compact ? 2 : 3}
                        className="w-full resize-none bg-transparent text-[17px] leading-snug outline-none placeholder:text-[var(--text-muted)]"
                    />

                    {media.length > 0 && (
                        <div className="mt-2 grid grid-cols-2 gap-2">
                            {media.map((item) => (
                                <div
                                    key={item.id}
                                    className="relative overflow-hidden rounded-xl border border-[var(--border)] bg-black"
                                >
                                    <img
                                        src={item.url}
                                        alt={item.alt_text || 'Attachment'}
                                        className="h-36 w-full object-cover"
                                    />
                                    {item.kind === 'gif' && (
                                        <span className="absolute bottom-1.5 left-1.5 rounded bg-black/80 px-1.5 py-0.5 text-[10px] font-bold text-white">
                                            GIF
                                        </span>
                                    )}
                                    <button
                                        type="button"
                                        onClick={() => removeMedia(item.id, -1)}
                                        className="absolute right-1.5 top-1.5 rounded-full bg-black/80 p-1 text-white hover:bg-black"
                                        aria-label="Remove attachment"
                                    >
                                        <X className="h-3.5 w-3.5" />
                                    </button>
                                </div>
                            ))}
                        </div>
                    )}

                    {quoteOf && (
                        <div className="mt-2 rounded-2xl border border-[var(--border)] p-3 text-sm">
                            <div className="flex items-center gap-1.5 text-xs text-[var(--text-muted)]">
                                <Avatar
                                    name={quoteOf.author.name}
                                    handle={quoteOf.author.handle}
                                    avatarUrl={quoteOf.author.avatar_url}
                                    size="xs"
                                />
                                <span className="font-bold text-[var(--text)]">{quoteOf.author.name}</span>
                                <span>@{quoteOf.author.handle}</span>
                            </div>
                            <p className="mt-1 line-clamp-3 text-[var(--text)]">{quoteOf.body}</p>
                        </div>
                    )}

                    {showPoll && (
                        <div className="mt-3 rounded-2xl border border-[var(--border)] p-3">
                            <div className="mb-2 flex items-center justify-between">
                                <span className="text-xs font-semibold text-[#1D9BF0]">Poll options</span>
                                <button
                                    type="button"
                                    onClick={() => setShowPoll(false)}
                                    className="text-xs text-rose-400 hover:underline"
                                >
                                    Remove poll
                                </button>
                            </div>
                            <div className="flex flex-col gap-2">
                                {pollOptions.map((opt, idx) => (
                                    <div key={idx} className="flex items-center gap-2">
                                        <input
                                            type="text"
                                            value={opt}
                                            maxLength={80}
                                            placeholder={`Choice ${idx + 1}${idx > 1 ? ' (optional)' : ''}`}
                                            onChange={(e) =>
                                                setPollOptions((prev) =>
                                                    prev.map((v, i) => (i === idx ? e.target.value : v)),
                                                )
                                            }
                                            className="flex-1 rounded-lg border border-[var(--border)] bg-transparent px-3 py-1.5 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                                        />
                                        {pollOptions.length > 2 && (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    setPollOptions((prev) => prev.filter((_, i) => i !== idx))
                                                }
                                                className="rounded-full p-1 text-[var(--text-muted)] hover:text-rose-400"
                                            >
                                                <Trash2 className="h-4 w-4" />
                                            </button>
                                        )}
                                    </div>
                                ))}
                            </div>
                            <div className="mt-2.5 flex items-center justify-between gap-2">
                                {pollOptions.length < 4 ? (
                                    <button
                                        type="button"
                                        onClick={() => setPollOptions((prev) => [...prev, ''])}
                                        className="text-xs font-semibold text-[#1D9BF0] hover:underline"
                                    >
                                        + Add choice
                                    </button>
                                ) : (
                                    <span />
                                )}
                                <CustomSelect
                                    value={pollDuration}
                                    onChange={setPollDuration}
                                    options={POLL_DURATION_OPTIONS}
                                    label="Poll duration"
                                    leadingIcon={<Clock className="h-3.5 w-3.5 text-[var(--text-muted)]" />}
                                    variant="field"
                                    align="right"
                                    menuWidthClass="min-w-[140px]"
                                />
                            </div>
                        </div>
                    )}

                    {showSchedule && (
                        <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[#F53003]/40 bg-[#F53003]/10 px-3 py-2 text-xs">
                            <div className="flex items-center gap-2">
                                <CalendarClock className="h-4 w-4 text-[#F53003]" />
                                <span className="font-semibold">Schedule via Laravel Workflow</span>
                            </div>
                            <div className="flex items-center gap-2">
                                <input
                                    type="datetime-local"
                                    value={scheduledAt}
                                    onChange={(e) => setScheduledAt(e.target.value)}
                                    className="rounded-lg border border-[var(--border)] bg-[var(--bg)] px-2 py-1 text-base outline-none sm:text-xs"
                                />
                                <button
                                    type="button"
                                    onClick={() => {
                                        setShowSchedule(false);
                                        setScheduledAt('');
                                    }}
                                    className="text-[var(--text-muted)] hover:text-rose-400"
                                >
                                    <X className="h-4 w-4" />
                                </button>
                            </div>
                        </div>
                    )}

                    {showEmoji && (
                        <div className="mt-2 flex flex-wrap gap-1 rounded-xl border border-[var(--border)] bg-[var(--bg-card)] p-2">
                            {QUICK_EMOJIS.map((emoji) => (
                                <button
                                    key={emoji}
                                    type="button"
                                    onClick={() => setBody((prev) => prev + emoji)}
                                    className="rounded-lg px-2 py-1 text-lg hover:bg-[var(--bg-hover)]"
                                >
                                    {emoji}
                                </button>
                            ))}
                        </div>
                    )}

                    {uploadError && <p className="mt-2 text-xs text-rose-400">{uploadError}</p>}
                </div>
            </div>

            {threadItems.map((item, idx) => (
                <div key={idx} className="mt-3 flex gap-3">
                    <div className="flex flex-col items-center">
                        <Avatar name={user.name} handle={user.handle} avatarUrl={user.avatar_url} size="md" />
                        {idx < threadItems.length - 1 && (
                            <div className="mt-2 w-0.5 flex-1 rounded-full bg-[var(--border)]" />
                        )}
                    </div>
                    <div className="min-w-0 flex-1 rounded-xl border border-[var(--border)]/60 p-2.5">
                        <div className="mb-1 flex items-center justify-between text-xs text-[var(--text-muted)]">
                            <span>Thread post #{idx + 2}</span>
                            <button
                                type="button"
                                onClick={() => setThreadItems((prev) => prev.filter((_, i) => i !== idx))}
                                className="hover:text-rose-400"
                            >
                                Remove
                            </button>
                        </div>
                        <textarea
                            value={item.body}
                            onChange={(e) =>
                                setThreadItems((prev) =>
                                    prev.map((entry, i) => (i === idx ? { ...entry, body: e.target.value } : entry)),
                                )
                            }
                            placeholder="Add another post to your thread..."
                            rows={2}
                            className="w-full resize-none bg-transparent text-base outline-none placeholder:text-[var(--text-muted)] sm:text-sm"
                        />
                        {item.media.length > 0 && (
                            <div className="mt-2 flex flex-wrap gap-2">
                                {item.media.map((m) => (
                                    <div key={m.id} className="relative h-20 w-24 overflow-hidden rounded-lg">
                                        <img src={m.url} alt="" className="h-full w-full object-cover" />
                                        <button
                                            type="button"
                                            onClick={() => removeMedia(m.id, idx)}
                                            className="absolute right-1 top-1 rounded-full bg-black/80 p-0.5 text-white"
                                        >
                                            <X className="h-3 w-3" />
                                        </button>
                                    </div>
                                ))}
                            </div>
                        )}
                        <div className="mt-1.5 flex items-center gap-2 text-[#1D9BF0]">
                            <button
                                type="button"
                                onClick={() => {
                                    activeUploadTargetRef.current = idx;
                                    fileInputRef.current?.click();
                                }}
                                className="rounded-full p-1 hover:bg-[#1D9BF0]/10"
                                title="Attach image or GIF"
                            >
                                <ImageIcon className="h-4 w-4" />
                            </button>
                            <button
                                type="button"
                                onClick={() => setGifPickerFor(idx)}
                                className="rounded-full p-1 hover:bg-[#1D9BF0]/10"
                                title="Pick GIF"
                            >
                                <Film className="h-4 w-4" />
                            </button>
                        </div>
                    </div>
                </div>
            ))}

            <div className="mt-2 pl-0 sm:pl-12">
                <CustomSelect
                    value={replyPolicy}
                    onChange={setReplyPolicy}
                    options={REPLY_POLICY_OPTIONS}
                    label="Who can reply"
                    leadingIcon={
                        replyPolicy === 'everyone' ? (
                            <Globe2 className="h-3.5 w-3.5" />
                        ) : replyPolicy === 'following' ? (
                            <UserCheck className="h-3.5 w-3.5" />
                        ) : (
                            <AtSign className="h-3.5 w-3.5" />
                        )
                    }
                    variant="pill"
                    align="left"
                    menuWidthClass="w-[260px]"
                />
            </div>

            <div className="mt-2 flex items-center justify-between gap-2 border-t border-[var(--border)]/70 pl-0 pt-2.5 sm:pl-12">
                <div className="flex items-center gap-0.5 text-[#1D9BF0]">
                    <button
                        type="button"
                        disabled={media.length >= 4 || uploading}
                        onClick={() => {
                            activeUploadTargetRef.current = -1;
                            fileInputRef.current?.click();
                        }}
                        className="rounded-full p-2 transition hover:bg-[#1D9BF0]/10 disabled:opacity-40"
                        title="Upload image or animated GIF"
                    >
                        <ImageIcon className="h-[18px] w-[18px]" />
                    </button>

                    <button
                        type="button"
                        disabled={media.length >= 4 || uploading}
                        onClick={() => setGifPickerFor(-1)}
                        className="rounded-full p-2 transition hover:bg-[#1D9BF0]/10 disabled:opacity-40"
                        title="Add animated GIF"
                    >
                        <Film className="h-[18px] w-[18px]" />
                    </button>

                    {!replyTo && (
                        <button
                            type="button"
                            onClick={() => setShowPoll((prev) => !prev)}
                            className={`rounded-full p-2 transition hover:bg-[#1D9BF0]/10 ${
                                showPoll ? 'bg-[#1D9BF0]/15' : ''
                            }`}
                            title="Add poll"
                        >
                            <BarChart2 className="h-[18px] w-[18px]" />
                        </button>
                    )}

                    <button
                        type="button"
                        onClick={() => setShowEmoji((prev) => !prev)}
                        className="rounded-full p-2 transition hover:bg-[#1D9BF0]/10"
                        title="Add emoji"
                    >
                        <Smile className="h-[18px] w-[18px]" />
                    </button>

                    {!replyTo && (
                        <button
                            type="button"
                            onClick={() => setShowSchedule((prev) => !prev)}
                            className={`rounded-full p-2 transition hover:bg-[#1D9BF0]/10 ${
                                showSchedule ? 'bg-[#F53003]/20 text-[#F53003]' : ''
                            }`}
                            title="Schedule post (Durable Workflow)"
                        >
                            <CalendarClock className="h-[18px] w-[18px]" />
                        </button>
                    )}

                    <button
                        type="button"
                        onClick={() => setIsSensitive((prev) => !prev)}
                        className={`rounded-full p-2 transition hover:bg-[#1D9BF0]/10 ${
                            isSensitive ? 'bg-amber-500/20 text-amber-400' : ''
                        }`}
                        title="Mark media sensitive"
                    >
                        <EyeOff className="h-[18px] w-[18px]" />
                    </button>

                    {!replyTo && (
                        <button
                            type="button"
                            onClick={() =>
                                setThreadItems((prev) => [...prev, { body: '', media: [], isSensitive: false }])
                            }
                            className="rounded-full p-2 transition hover:bg-[#1D9BF0]/10"
                            title="Add post to thread"
                        >
                            <Plus className="h-[18px] w-[18px]" />
                        </button>
                    )}
                </div>

                <div className="flex shrink-0 items-center gap-2.5 sm:gap-3">
                    {uploading && (
                        <span className="flex items-center gap-1 text-xs text-[var(--text-muted)]">
                            <Sparkles className="h-3.5 w-3.5 animate-spin" />
                            Uploading...
                        </span>
                    )}

                    {body.length > 0 && (
                        <div className="flex items-center gap-1.5">
                            <div
                                className="h-5 w-5 rounded-full"
                                style={{
                                    background: `conic-gradient(${
                                        isOverLimit ? '#f43f5e' : remaining <= 20 ? '#f59e0b' : '#1D9BF0'
                                    } ${ringPercent}%, var(--border) 0)`,
                                    padding: '2px',
                                }}
                            >
                                <div className="h-full w-full rounded-full bg-[var(--bg)]" />
                            </div>
                            {(remaining <= 25 || maxChars > 280) && (
                                <span
                                    className={`font-mono text-xs ${
                                        isOverLimit ? 'font-bold text-rose-500' : 'text-[var(--text-muted)]'
                                    }`}
                                >
                                    {remaining}
                                </span>
                            )}
                        </div>
                    )}

                    <button
                        type="submit"
                        disabled={!hasContent || isOverLimit || submitting || uploading}
                        className="rounded-full bg-[#F53003] px-4 py-1.5 text-sm font-bold text-white transition hover:bg-[#df2900] disabled:cursor-not-allowed disabled:opacity-45"
                    >
                        {submitting
                            ? 'Sending...'
                            : showSchedule && scheduledAt
                              ? 'Schedule'
                              : threadItems.length > 0
                                ? `Post all (${threadItems.length + 1})`
                                : submitLabel}
                    </button>
                </div>
            </div>

            <GifPickerModal
                open={gifPickerFor !== null}
                onClose={() => setGifPickerFor(null)}
                onSelectGif={(gif) => {
                    if (gifPickerFor !== null) {
                        void attachGifFromPicker(gif, gifPickerFor);
                    }
                }}
                onUploadGifFile={(file) => {
                    if (gifPickerFor !== null) {
                        void uploadFile(file, gifPickerFor);
                    }
                }}
            />
        </form>
    );
}
