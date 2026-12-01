import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useId, useRef, useState } from 'react';

export interface CustomSelectOption<T extends string | number> {
    value: T;
    label: string;
    description?: string;
    icon?: React.ReactNode;
}

export function CustomSelect<T extends string | number>({
    value,
    onChange,
    options,
    label,
    leadingIcon,
    variant = 'field',
    align = 'left',
    menuWidthClass = 'min-w-[180px]',
}: {
    value: T;
    onChange: (value: T) => void;
    options: CustomSelectOption<T>[];
    label: string;
    leadingIcon?: React.ReactNode;
    variant?: 'pill' | 'field';
    align?: 'left' | 'right';
    menuWidthClass?: string;
}) {
    const [open, setOpen] = useState(false);
    const rootRef = useRef<HTMLDivElement | null>(null);
    const listboxId = useId();

    const selected = options.find((opt) => opt.value === value) ?? options[0];

    useEffect(() => {
        if (!open) return;

        function handlePointerDown(event: MouseEvent | TouchEvent) {
            if (rootRef.current && !rootRef.current.contains(event.target as Node)) {
                setOpen(false);
            }
        }

        function handleKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                setOpen(false);
            } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                const currentIdx = options.findIndex((o) => o.value === value);
                const delta = event.key === 'ArrowDown' ? 1 : -1;
                const nextIdx = (currentIdx + delta + options.length) % options.length;
                onChange(options[nextIdx].value);
            } else if (event.key === 'Enter') {
                setOpen(false);
            }
        }

        document.addEventListener('mousedown', handlePointerDown);
        document.addEventListener('touchstart', handlePointerDown);
        document.addEventListener('keydown', handleKeyDown);

        return () => {
            document.removeEventListener('mousedown', handlePointerDown);
            document.removeEventListener('touchstart', handlePointerDown);
            document.removeEventListener('keydown', handleKeyDown);
        };
    }, [open, options, value, onChange]);

    const triggerClasses =
        variant === 'pill'
            ? 'inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-semibold text-[#1D9BF0] transition hover:bg-[#1D9BF0]/10'
            : 'inline-flex items-center justify-between gap-2 rounded-xl border border-[var(--border)] bg-[var(--bg-card)] px-3 py-1.5 text-xs font-semibold text-[var(--text)] transition hover:border-[#1D9BF0]/60';

    return (
        <div ref={rootRef} className="relative inline-block">
            <button
                type="button"
                aria-label={label}
                aria-haspopup="listbox"
                aria-expanded={open}
                aria-controls={listboxId}
                onClick={() => setOpen((prev) => !prev)}
                className={triggerClasses}
            >
                {leadingIcon && <span className="shrink-0">{leadingIcon}</span>}
                <span className="truncate">{selected?.label}</span>
                <ChevronDown
                    className={`h-3.5 w-3.5 shrink-0 opacity-75 transition-transform duration-150 ${
                        open ? 'rotate-180' : ''
                    }`}
                />
            </button>

            {open && (
                <div
                    id={listboxId}
                    role="listbox"
                    aria-label={label}
                    className={`absolute top-full z-40 mt-1.5 ${menuWidthClass} ${
                        align === 'right' ? 'right-0' : 'left-0'
                    } overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg-elevated)] py-1.5 shadow-2xl`}
                >
                    {options.map((opt) => {
                        const isSelected = opt.value === value;
                        return (
                            <button
                                key={String(opt.value)}
                                type="button"
                                role="option"
                                aria-selected={isSelected}
                                onClick={() => {
                                    onChange(opt.value);
                                    setOpen(false);
                                }}
                                className={`flex w-full items-center justify-between gap-3 px-3.5 py-2.5 text-left transition hover:bg-[var(--bg-hover)] ${
                                    isSelected ? 'bg-[var(--bg-hover)]/70' : ''
                                }`}
                            >
                                <span className="flex min-w-0 items-center gap-2.5">
                                    {opt.icon && (
                                        <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-[#1D9BF0]/15 text-[#1D9BF0]">
                                            {opt.icon}
                                        </span>
                                    )}
                                    <span className="min-w-0">
                                        <span className="block truncate text-sm font-semibold text-[var(--text)]">
                                            {opt.label}
                                        </span>
                                        {opt.description && (
                                            <span className="block text-[11px] leading-tight text-[var(--text-muted)]">
                                                {opt.description}
                                            </span>
                                        )}
                                    </span>
                                </span>
                                {isSelected && <Check className="h-4 w-4 shrink-0 text-[#F53003]" />}
                            </button>
                        );
                    })}
                </div>
            )}
        </div>
    );
}
