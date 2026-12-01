import { BadgeCheck, Flame, ShieldCheck } from 'lucide-react';
import type { VerifiedKind } from '../types';

const PALETTES = [
    'from-[#F53003] to-[#FF7A45]',
    'from-[#1D9BF0] to-[#6366F1]',
    'from-[#10B981] to-[#0EA5E9]',
    'from-[#A855F7] to-[#EC4899]',
    'from-[#F59E0B] to-[#EF4444]',
    'from-[#06B6D4] to-[#3B82F6]',
];

function paletteFor(seed: string): string {
    let hash = 0;
    for (let i = 0; i < seed.length; i += 1) {
        hash = (hash * 31 + seed.charCodeAt(i)) | 0;
    }
    return PALETTES[Math.abs(hash) % PALETTES.length];
}

export function Avatar({
    name,
    handle,
    avatarUrl,
    size = 'md',
    className = '',
}: {
    name: string;
    handle: string;
    avatarUrl: string | null;
    size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
    className?: string;
}) {
    const dims = {
        xs: 'h-6 w-6 text-[10px]',
        sm: 'h-8 w-8 text-xs',
        md: 'h-10 w-10 text-sm',
        lg: 'h-12 w-12 text-base',
        xl: 'h-20 w-20 text-2xl sm:h-28 sm:w-28 sm:text-3xl',
    }[size];

    const initials = name
        .split(' ')
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('');

    if (avatarUrl) {
        return (
            <img
                src={avatarUrl}
                alt={name}
                className={`${dims} shrink-0 rounded-full object-cover bg-zinc-800 ${className}`}
                loading="lazy"
            />
        );
    }

    return (
        <div
            className={`${dims} shrink-0 rounded-full bg-gradient-to-br ${paletteFor(handle)} flex items-center justify-center font-bold text-white select-none ${className}`}
            aria-label={name}
        >
            {initials || handle.slice(0, 2).toUpperCase()}
        </div>
    );
}

export function VerifiedBadge({ kind, className = 'h-4 w-4' }: { kind: VerifiedKind; className?: string }) {
    if (kind === 'none') return null;
    if (kind === 'gold') {
        return (
            <ShieldCheck
                className={`${className} inline-block shrink-0 text-amber-400`}
                aria-label="Verified Organization"
            />
        );
    }
    if (kind === 'dev') {
        return <Flame className={`${className} inline-block shrink-0 text-[#F53003]`} aria-label="Oxidize Rust Core" />;
    }
    return <BadgeCheck className={`${className} inline-block shrink-0 text-[#1D9BF0]`} aria-label="Verified" />;
}
