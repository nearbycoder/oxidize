import { Search, Upload, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { GifResult } from '../types';

export function GifPickerModal({
    open,
    onClose,
    onSelectGif,
    onUploadGifFile,
}: {
    open: boolean;
    onClose: () => void;
    onSelectGif: (gif: GifResult) => void;
    onUploadGifFile?: (file: File) => void;
}) {
    const [query, setQuery] = useState('');
    const [gifs, setGifs] = useState<GifResult[]>([]);
    const [loading, setLoading] = useState(false);

    useEffect(() => {
        if (!open) return;
        let cancelled = false;
        const timer = setTimeout(async () => {
            setLoading(true);
            try {
                const res = await fetch(`/gifs/search?q=${encodeURIComponent(query)}&limit=12`);
                if (res.ok) {
                    const data = (await res.json()) as { gifs: GifResult[] };
                    if (!cancelled) setGifs(data.gifs ?? []);
                }
            } finally {
                if (!cancelled) setLoading(false);
            }
        }, 160);

        return () => {
            cancelled = true;
            clearTimeout(timer);
        };
    }, [open, query]);

    if (!open) return null;

    return (
        <div
            onClick={onClose}
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-3 backdrop-blur-sm sm:p-4"
        >
            <div
                onClick={(e) => e.stopPropagation()}
                className="flex max-h-[86dvh] w-full max-w-lg flex-col overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg)] shadow-2xl"
            >
                <div className="flex items-center gap-2 border-b border-[var(--border)] px-3 py-3 sm:gap-3 sm:px-4">
                    <button
                        type="button"
                        onClick={onClose}
                        className="rounded-full p-1.5 hover:bg-[var(--bg-hover)]"
                        aria-label="Close GIF picker"
                    >
                        <X className="h-5 w-5" />
                    </button>
                    <div className="relative min-w-0 flex-1">
                        <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--text-muted)]" />
                        <input
                            type="search"
                            value={query}
                            onChange={(e) => setQuery(e.target.value)}
                            placeholder="Search animated GIFs..."
                            autoFocus
                            className="w-full rounded-full border border-[var(--border)] bg-[var(--bg-card)] py-2 pl-9 pr-3 text-base outline-none focus:border-[#1D9BF0] sm:pr-4 sm:text-sm"
                        />
                    </div>
                    {onUploadGifFile && (
                        <label className="flex shrink-0 cursor-pointer items-center gap-1.5 rounded-full bg-[#1D9BF0]/15 px-3 py-1.5 text-xs font-semibold text-[#1D9BF0] hover:bg-[#1D9BF0]/25">
                            <Upload className="h-3.5 w-3.5" />
                            <span className="hidden sm:inline">Upload .gif</span>
                            <span className="sm:hidden">.gif</span>
                            <input
                                type="file"
                                accept="image/gif"
                                className="hidden"
                                onChange={(e) => {
                                    const file = e.target.files?.[0];
                                    if (file) {
                                        onUploadGifFile(file);
                                        onClose();
                                    }
                                }}
                            />
                        </label>
                    )}
                </div>

                <div className="grid grid-cols-2 gap-2 overflow-y-auto p-3">
                    {loading && gifs.length === 0 ? (
                        <div className="col-span-2 py-12 text-center text-sm text-[var(--text-muted)]">
                            Loading GIFs...
                        </div>
                    ) : (
                        gifs.map((gif) => (
                            <button
                                key={gif.id}
                                type="button"
                                onClick={() => {
                                    onSelectGif(gif);
                                    onClose();
                                }}
                                className="group relative overflow-hidden rounded-xl border border-[var(--border)] bg-black text-left"
                            >
                                <img
                                    src={gif.preview_url}
                                    alt={gif.title}
                                    className="h-32 w-full object-cover transition group-hover:scale-105"
                                />
                                <div className="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/90 to-transparent px-2 py-1.5">
                                    <p className="truncate text-[11px] font-semibold text-white">{gif.title}</p>
                                </div>
                            </button>
                        ))
                    )}
                </div>
            </div>
        </div>
    );
}
