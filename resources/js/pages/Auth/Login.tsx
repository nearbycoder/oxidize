import { Link, useForm, usePage } from '@inertiajs/react';
import { Flame } from 'lucide-react';
import type { SharedProps } from '../../types';

const PROVIDER_LABELS: Record<string, string> = {
    google: 'Continue with Google',
    github: 'Continue with GitHub',
    microsoft: 'Continue with Microsoft',
    discord: 'Continue with Discord',
};

export default function Login({ providers }: { providers: string[] }) {
    const { status } = usePage<SharedProps>().props;
    const form = useForm({
        identifier: '',
        password: '',
        remember: true,
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/login');
    }

    return (
        <div className="flex min-h-dvh flex-col items-center justify-center bg-[var(--bg)] px-4 py-8 sm:py-12">
            <div className="w-full max-w-md rounded-3xl border border-[var(--border)] bg-[var(--bg-card)] p-5 shadow-2xl sm:p-8">
                <Link href="/" className="mx-auto flex w-fit items-center gap-2.5">
                    <span className="flex h-11 w-11 items-center justify-center rounded-2xl bg-gradient-to-br from-[#F53003] to-[#FF7A45] text-white">
                        <Flame className="h-6 w-6" />
                    </span>
                    <span className="text-2xl font-black tracking-tight">Oxidize</span>
                </Link>

                <h1 className="mt-6 text-center text-2xl font-black">Sign in to Oxidize</h1>
                <p className="mt-1 text-center text-xs text-[var(--text-muted)]">
                    Demo account after seeding: <code className="font-mono">@ferris</code> /{' '}
                    <code className="font-mono">password</code>
                </p>

                {status && (
                    <div className="mt-4 rounded-xl border border-amber-500/40 bg-amber-500/10 px-3.5 py-2.5 text-xs text-amber-300">
                        {status}
                    </div>
                )}

                {providers.length > 0 && (
                    <div className="mt-6 flex flex-col gap-2.5">
                        {providers.map((provider) => (
                            <Link
                                key={provider}
                                href={`/auth/${provider}/redirect`}
                                className="flex w-full items-center justify-center rounded-full border border-[var(--border)] bg-[var(--bg)] px-4 py-2.5 text-sm font-bold transition hover:bg-[var(--bg-hover)]"
                            >
                                {PROVIDER_LABELS[provider] ?? `Continue with ${provider}`}
                            </Link>
                        ))}
                        <div className="my-2 flex items-center gap-3 text-xs text-[var(--text-muted)]">
                            <span className="h-px flex-1 bg-[var(--border)]" />
                            <span>or</span>
                            <span className="h-px flex-1 bg-[var(--border)]" />
                        </div>
                    </div>
                )}

                <form onSubmit={submit} className="mt-5 flex flex-col gap-3.5">
                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Email or @handle</label>
                        <input
                            type="text"
                            required
                            autoFocus
                            value={form.data.identifier}
                            onChange={(e) => form.setData('identifier', e.target.value)}
                            placeholder="ferris or ferris@oxidize.dev"
                            className="mt-1 w-full rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2.5 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                        {form.errors.identifier && (
                            <p className="mt-1 text-xs text-rose-400">{form.errors.identifier}</p>
                        )}
                    </div>

                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Password</label>
                        <input
                            type="password"
                            required
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                            className="mt-1 w-full rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2.5 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                    </div>

                    <label className="flex items-center gap-2 text-xs text-[var(--text-muted)]">
                        <input
                            type="checkbox"
                            checked={form.data.remember}
                            onChange={(e) => form.setData('remember', e.target.checked)}
                        />
                        Keep me signed in
                    </label>

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-2 w-full rounded-full bg-[#F53003] py-2.5 text-sm font-bold text-white transition hover:bg-[#df2900] disabled:opacity-50"
                    >
                        {form.processing ? 'Signing in...' : 'Sign in'}
                    </button>
                </form>

                <p className="mt-6 text-center text-sm text-[var(--text-muted)]">
                    Don&apos;t have an account?{' '}
                    <Link href="/register" className="font-bold text-[#1D9BF0] hover:underline">
                        Sign up
                    </Link>
                </p>
            </div>
        </div>
    );
}
