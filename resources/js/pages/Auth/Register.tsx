import { Link, useForm } from '@inertiajs/react';
import { Flame } from 'lucide-react';

const PROVIDER_LABELS: Record<string, string> = {
    google: 'Sign up with Google',
    github: 'Sign up with GitHub',
    microsoft: 'Sign up with Microsoft',
    discord: 'Sign up with Discord',
};

export default function Register({ providers }: { providers: string[] }) {
    const form = useForm({
        name: '',
        handle: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post('/register');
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

                <h1 className="mt-6 text-center text-2xl font-black">Create your account</h1>

                {providers.length > 0 && (
                    <div className="mt-5 flex flex-col gap-2">
                        {providers.map((provider) => (
                            <Link
                                key={provider}
                                href={`/auth/${provider}/redirect`}
                                className="flex w-full items-center justify-center rounded-full border border-[var(--border)] bg-[var(--bg)] px-4 py-2.5 text-sm font-bold hover:bg-[var(--bg-hover)]"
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

                <form onSubmit={submit} className="mt-5 flex flex-col gap-3">
                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Display name</label>
                        <input
                            type="text"
                            required
                            autoFocus
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            placeholder="Ferris the Crab"
                            className="mt-1 w-full rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                        {form.errors.name && <p className="mt-1 text-xs text-rose-400">{form.errors.name}</p>}
                    </div>

                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Handle</label>
                        <div className="mt-1 flex items-center rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 focus-within:border-[#1D9BF0]">
                            <span className="text-sm text-[var(--text-muted)]">@</span>
                            <input
                                type="text"
                                required
                                value={form.data.handle}
                                onChange={(e) => form.setData('handle', e.target.value)}
                                placeholder="ferris"
                                className="w-full bg-transparent py-2 pl-1 text-base outline-none sm:text-sm"
                            />
                        </div>
                        {form.errors.handle && <p className="mt-1 text-xs text-rose-400">{form.errors.handle}</p>}
                    </div>

                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Email</label>
                        <input
                            type="email"
                            required
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                            placeholder="you@example.com"
                            className="mt-1 w-full rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                        {form.errors.email && <p className="mt-1 text-xs text-rose-400">{form.errors.email}</p>}
                    </div>

                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Password</label>
                        <input
                            type="password"
                            required
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                            placeholder="At least 8 characters"
                            className="mt-1 w-full rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                        {form.errors.password && <p className="mt-1 text-xs text-rose-400">{form.errors.password}</p>}
                    </div>

                    <div>
                        <label className="text-xs font-semibold text-[var(--text-muted)]">Confirm password</label>
                        <input
                            type="password"
                            required
                            value={form.data.password_confirmation}
                            onChange={(e) => form.setData('password_confirmation', e.target.value)}
                            className="mt-1 w-full rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:text-sm"
                        />
                    </div>

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-2 w-full rounded-full bg-[#F53003] py-2.5 text-sm font-bold text-white transition hover:bg-[#df2900] disabled:opacity-50"
                    >
                        {form.processing ? 'Creating account...' : 'Create account'}
                    </button>
                </form>

                <p className="mt-6 text-center text-sm text-[var(--text-muted)]">
                    Already have an account?{' '}
                    <Link href="/login" className="font-bold text-[#1D9BF0] hover:underline">
                        Sign in
                    </Link>
                </p>
            </div>
        </div>
    );
}
