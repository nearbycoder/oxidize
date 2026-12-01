import { Link } from '@inertiajs/react';

const TOKEN_RE = /(https?:\/\/[^\s]+|#[A-Za-z0-9_]+|@[A-Za-z0-9_]+)/g;

export function RichText({ text, className = '' }: { text: string; className?: string }) {
    const parts = text.split(TOKEN_RE);

    return (
        <span className={`whitespace-pre-wrap break-words ${className}`}>
            {parts.map((part, idx) => {
                if (!part) return null;

                if (part.startsWith('#') && part.length > 1) {
                    const tag = part.slice(1).toLowerCase();
                    return (
                        <Link
                            key={`${idx}-${part}`}
                            href={`/hashtag/${encodeURIComponent(tag)}`}
                            onClick={(e) => e.stopPropagation()}
                            className="text-[#1D9BF0] hover:underline"
                        >
                            {part}
                        </Link>
                    );
                }

                if (part.startsWith('@') && part.length > 1) {
                    const handle = part.slice(1).toLowerCase();
                    return (
                        <Link
                            key={`${idx}-${part}`}
                            href={`/@${encodeURIComponent(handle)}`}
                            onClick={(e) => e.stopPropagation()}
                            className="text-[#1D9BF0] hover:underline"
                        >
                            {part}
                        </Link>
                    );
                }

                if (part.startsWith('http://') || part.startsWith('https://')) {
                    const display = part.replace(/^https?:\/\//, '').slice(0, 42);
                    return (
                        <a
                            key={`${idx}-${part}`}
                            href={part}
                            target="_blank"
                            rel="noreferrer"
                            onClick={(e) => e.stopPropagation()}
                            className="text-[#1D9BF0] hover:underline"
                        >
                            {display}
                            {part.length > 50 ? '…' : ''}
                        </a>
                    );
                }

                return <span key={idx}>{part}</span>;
            })}
        </span>
    );
}
