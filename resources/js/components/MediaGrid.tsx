import { EyeOff, X } from 'lucide-react';
import { useState } from 'react';
import type { MediaView } from '../types';

export function MediaGrid({ media, isSensitive = false }: { media: MediaView[]; isSensitive?: boolean }) {
    const [revealed, setRevealed] = useState(!isSensitive);
    const [lightbox, setLightbox] = useState<MediaView | null>(null);
    const [activeAlt, setActiveAlt] = useState<number | null>(null);

    if (media.length === 0) return null;

    const gridClass = media.length === 1 ? 'grid-cols-1' : media.length === 2 ? 'grid-cols-2' : 'grid-cols-2';

    return (
        <div className="relative mt-3 overflow-hidden rounded-2xl border border-[var(--border)]">
            <div className={`grid ${gridClass} gap-0.5 bg-[var(--border)]`}>
                {media.slice(0, 4).map((item, index) => {
                    const spanFull = media.length === 3 && index === 0 ? 'row-span-2 h-full' : '';
                    const heightClass =
                        media.length === 1
                            ? 'max-h-[480px] w-full'
                            : media.length === 2
                              ? 'h-64 w-full'
                              : 'h-44 w-full';

                    return (
                        <div key={item.id} className={`relative overflow-hidden bg-black ${spanFull}`}>
                            <button
                                type="button"
                                onClick={(e) => {
                                    e.stopPropagation();
                                    if (revealed) setLightbox(item);
                                }}
                                className="block h-full w-full text-left"
                            >
                                <img
                                    src={item.url}
                                    alt={item.alt_text || 'Uploaded media'}
                                    loading="lazy"
                                    className={`${heightClass} object-cover transition duration-200 ${
                                        revealed ? 'hover:brightness-95' : 'scale-110 blur-2xl'
                                    }`}
                                />
                            </button>

                            {item.kind === 'gif' && revealed && (
                                <span className="pointer-events-none absolute bottom-2 left-2 rounded bg-black/80 px-1.5 py-0.5 text-[11px] font-bold tracking-wider text-white">
                                    GIF
                                </span>
                            )}

                            {item.alt_text && revealed && (
                                <button
                                    type="button"
                                    onClick={(e) => {
                                        e.stopPropagation();
                                        setActiveAlt(activeAlt === item.id ? null : item.id);
                                    }}
                                    className="absolute bottom-2 right-2 rounded bg-black/80 px-1.5 py-0.5 text-[11px] font-bold text-white hover:bg-black"
                                >
                                    ALT
                                </button>
                            )}

                            {activeAlt === item.id && item.alt_text && (
                                <div
                                    onClick={(e) => e.stopPropagation()}
                                    className="absolute inset-x-2 bottom-9 rounded-lg bg-black/90 p-2 text-xs text-white shadow-lg"
                                >
                                    {item.alt_text}
                                </div>
                            )}
                        </div>
                    );
                })}
            </div>

            {!revealed && (
                <div
                    onClick={(e) => e.stopPropagation()}
                    className="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-black/75 p-4 text-center backdrop-blur-md"
                >
                    <EyeOff className="h-6 w-6 text-white/80" />
                    <p className="text-sm font-semibold text-white">Sensitive content</p>
                    <p className="text-xs text-zinc-300">The author marked this media as sensitive.</p>
                    <button
                        type="button"
                        onClick={() => setRevealed(true)}
                        className="mt-1 rounded-full bg-white px-4 py-1.5 text-xs font-bold text-black hover:bg-zinc-200"
                    >
                        Show media
                    </button>
                </div>
            )}

            {lightbox && (
                <div
                    onClick={(e) => {
                        e.stopPropagation();
                        setLightbox(null);
                    }}
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/90 p-4 backdrop-blur-sm"
                >
                    <button
                        type="button"
                        onClick={() => setLightbox(null)}
                        className="absolute right-4 top-4 rounded-full bg-zinc-900/90 p-2 text-white hover:bg-zinc-800"
                        aria-label="Close media"
                    >
                        <X className="h-5 w-5" />
                    </button>
                    <div
                        onClick={(e) => e.stopPropagation()}
                        className="flex max-h-[90vh] max-w-4xl flex-col items-center gap-3"
                    >
                        <img
                            src={lightbox.url}
                            alt={lightbox.alt_text || 'Media preview'}
                            className="max-h-[82vh] max-w-full rounded-xl object-contain"
                        />
                        {lightbox.alt_text && (
                            <p className="rounded-lg bg-zinc-900/90 px-3 py-1.5 text-xs text-zinc-200">
                                {lightbox.alt_text}
                            </p>
                        )}
                    </div>
                </div>
            )}
        </div>
    );
}
