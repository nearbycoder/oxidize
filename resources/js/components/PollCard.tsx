import { router, usePage } from '@inertiajs/react';
import { CheckCircle2 } from 'lucide-react';
import { timeRemaining } from '../lib/format';
import type { PollView, SharedProps } from '../types';

export function PollCard({ poll }: { poll: PollView }) {
    const { auth } = usePage<SharedProps>().props;
    const showResults = poll.is_expired || poll.viewer_vote_option_id !== null;

    function vote(optionId: number) {
        if (!auth?.user) {
            router.visit('/login');
            return;
        }
        router.post(`/polls/${poll.id}/vote`, { option_id: optionId }, { preserveScroll: true });
    }

    return (
        <div
            onClick={(e) => e.stopPropagation()}
            className="mt-3 flex flex-col gap-2 rounded-2xl border border-[var(--border)] p-3"
        >
            {poll.options.map((opt) => {
                const isMine = poll.viewer_vote_option_id === opt.id;
                const isWinner =
                    showResults &&
                    poll.total_votes > 0 &&
                    opt.votes_count === Math.max(...poll.options.map((o) => o.votes_count));

                if (!showResults) {
                    return (
                        <button
                            key={opt.id}
                            type="button"
                            onClick={() => vote(opt.id)}
                            className="w-full rounded-full border border-[#1D9BF0]/60 px-4 py-2 text-center text-sm font-semibold text-[#1D9BF0] transition hover:bg-[#1D9BF0]/10"
                        >
                            {opt.label}
                        </button>
                    );
                }

                return (
                    <div
                        key={opt.id}
                        className="relative overflow-hidden rounded-lg bg-[var(--bg-hover)] px-3 py-2 text-sm"
                    >
                        <div
                            className={`absolute inset-y-0 left-0 rounded-lg transition-all ${
                                isWinner ? 'bg-[#1D9BF0]/30' : 'bg-[var(--border)]/70'
                            }`}
                            style={{ width: `${Math.max(opt.percentage, 2)}%` }}
                        />
                        <div className="relative flex items-center justify-between gap-2">
                            <span className={`flex items-center gap-1.5 ${isWinner ? 'font-bold' : ''}`}>
                                {opt.label}
                                {isMine && <CheckCircle2 className="h-4 w-4 text-[#1D9BF0]" />}
                            </span>
                            <span className="font-mono text-xs font-semibold">
                                {opt.percentage.toFixed(opt.percentage % 1 === 0 ? 0 : 1)}%
                            </span>
                        </div>
                    </div>
                );
            })}

            <div className="flex items-center gap-1.5 pt-1 text-xs text-[var(--text-muted)]">
                <span>
                    {poll.total_votes} {poll.total_votes === 1 ? 'vote' : 'votes'}
                </span>
                <span>·</span>
                <span>{timeRemaining(poll.expires_at)}</span>
            </div>
        </div>
    );
}
