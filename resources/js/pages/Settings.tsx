import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Check, Copy, Cpu, KeyRound, Link2, Palette, Play, Shield, Terminal, Trash2, Unlink } from 'lucide-react';
import { useState } from 'react';
import { AppLayout } from '../layouts/AppLayout';
import { formatFullDate, getXsrfToken } from '../lib/format';
import type { ApiToken, SharedProps, SocialAccount, ThemeMode, UserCard } from '../types';

const SAMPLE_TOOLS = [
    { name: 'get_me', args: '{}' },
    { name: 'get_timeline', args: '{"feed": "for_you", "limit": 5}' },
    { name: 'get_trending', args: '{"limit": 8}' },
    { name: 'get_analytics', args: '{}' },
    { name: 'search_gifs', args: '{"query": "ship", "limit": 5}' },
    { name: 'create_post', args: '{"body": "Posted live from the Oxidize MCP Playground! #LaravelRust #MCP"}' },
    { name: 'list_notifications', args: '{"limit": 10}' },
];

export default function Settings({
    api_tokens,
    social_accounts,
    enabled_providers,
    blocked_users,
    muted_users,
    app_url,
    has_password,
}: {
    api_tokens: ApiToken[];
    social_accounts: SocialAccount[];
    enabled_providers: string[];
    blocked_users: UserCard[];
    muted_users: UserCard[];
    app_url: string;
    has_password: boolean;
}) {
    const page = usePage<SharedProps>();
    const user = page.props.auth?.user;
    const flash = (page.flash ?? {}) as Record<string, unknown>;
    const newToken = typeof flash.new_token === 'string' ? flash.new_token : null;

    const [activeSection, setActiveSection] = useState<'mcp' | 'social' | 'appearance' | 'security' | 'safety'>('mcp');
    const [copiedKey, setCopiedKey] = useState<string | null>(null);
    const [selectedTool, setSelectedTool] = useState(SAMPLE_TOOLS[0].name);
    const [toolArgs, setToolArgs] = useState(SAMPLE_TOOLS[0].args);
    const [toolOutput, setToolOutput] = useState<string>('');
    const [runningTool, setRunningTool] = useState(false);

    const tokenForm = useForm({ name: '', abilities: '*' });
    const passwordForm = useForm({ password: '', password_confirmation: '' });

    function copyText(key: string, value: string) {
        void navigator.clipboard?.writeText(value);
        setCopiedKey(key);
        setTimeout(() => setCopiedKey(null), 1800);
    }

    async function runMcpTool() {
        setRunningTool(true);
        try {
            const parsedArgs = JSON.parse(toolArgs || '{}') as Record<string, unknown>;
            const res = await fetch('/settings/mcp/invoke', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    'X-XSRF-TOKEN': getXsrfToken(),
                    Accept: 'application/json',
                },
                body: JSON.stringify({
                    jsonrpc: '2.0',
                    id: Date.now(),
                    method: 'tools/call',
                    params: { name: selectedTool, arguments: parsedArgs },
                }),
            });
            const json = (await res.json()) as unknown;
            setToolOutput(JSON.stringify(json, null, 2));
        } catch (err) {
            setToolOutput(`Error: ${String(err)}`);
        } finally {
            setRunningTool(false);
        }
    }

    const remoteConfig = JSON.stringify(
        {
            mcpServers: {
                oxidize: {
                    url: `${app_url.replace(/\/$/, '')}/api/mcp`,
                    headers: {
                        Authorization: `Bearer ${newToken ?? 'ox_YOUR_TOKEN_HERE'}`,
                    },
                },
            },
        },
        null,
        2,
    );

    const stdioConfig = JSON.stringify(
        {
            mcpServers: {
                'oxidize-local': {
                    command: 'laravel',
                    args: ['mcp:serve', '--user', user?.handle ?? 'ferris'],
                },
            },
        },
        null,
        2,
    );

    const sections = [
        { id: 'mcp' as const, label: 'MCP & Tokens', icon: Cpu },
        { id: 'social' as const, label: 'Social Logins', icon: Link2 },
        { id: 'appearance' as const, label: 'Appearance', icon: Palette },
        { id: 'security' as const, label: 'Password', icon: KeyRound },
        { id: 'safety' as const, label: 'Safety', icon: Shield },
    ];

    return (
        <AppLayout hideRightSidebar>
            <div className="sticky top-0 z-20 border-b border-[var(--border)] bg-[var(--bg)]/85 px-4 py-3 backdrop-blur-md sm:px-5 sm:py-3.5">
                <h1 className="text-lg font-black sm:text-xl">Settings &amp; MCP Control Center</h1>
                <p className="text-xs text-[var(--text-muted)]">
                    Manage personal MCP tokens, social OAuth accounts, themes, and safety
                </p>
            </div>

            <div className="no-scrollbar flex overflow-x-auto border-b border-[var(--border)]">
                {sections.map((sec) => {
                    const Icon = sec.icon;
                    return (
                        <button
                            key={sec.id}
                            type="button"
                            onClick={() => setActiveSection(sec.id)}
                            className={`relative flex shrink-0 items-center gap-2 px-3.5 py-3 text-sm font-semibold transition hover:bg-[var(--bg-hover)] sm:px-5 sm:py-3.5 ${
                                activeSection === sec.id ? 'font-bold text-[var(--text)]' : 'text-[var(--text-muted)]'
                            }`}
                        >
                            <Icon className="h-4 w-4" />
                            <span>{sec.label}</span>
                            {activeSection === sec.id && (
                                <span className="absolute inset-x-3 bottom-0 h-1 rounded-full bg-[#F53003] sm:inset-x-4" />
                            )}
                        </button>
                    );
                })}
            </div>

            <div className="p-4 sm:p-5">
                {activeSection === 'mcp' && (
                    <div className="flex flex-col gap-6">
                        {newToken && (
                            <div className="rounded-2xl border border-emerald-500/50 bg-emerald-500/10 p-4">
                                <p className="text-sm font-bold text-emerald-400">
                                    Copy your new MCP / API Bearer token now — it won&apos;t be shown again!
                                </p>
                                <div className="mt-2 flex items-center gap-2">
                                    <code className="flex-1 overflow-x-auto rounded-lg bg-black/50 px-3 py-2 font-mono text-xs text-emerald-200">
                                        {newToken}
                                    </code>
                                    <button
                                        type="button"
                                        onClick={() => copyText('token', newToken)}
                                        className="rounded-lg bg-emerald-500 px-3 py-2 text-xs font-bold text-black"
                                    >
                                        {copiedKey === 'token' ? 'Copied!' : 'Copy'}
                                    </button>
                                </div>
                            </div>
                        )}

                        <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                            <h2 className="text-base font-extrabold">Create Personal Access Token (MCP / API)</h2>
                            <form
                                onSubmit={(e) => {
                                    e.preventDefault();
                                    tokenForm.post('/settings/tokens', {
                                        preserveScroll: true,
                                        onSuccess: () => tokenForm.reset('name'),
                                    });
                                }}
                                className="mt-3 flex flex-wrap gap-2"
                            >
                                <input
                                    type="text"
                                    required
                                    value={tokenForm.data.name}
                                    onChange={(e) => tokenForm.setData('name', e.target.value)}
                                    placeholder="Token label (e.g. Claude Code, Cursor, T3 Code)"
                                    className="w-full min-w-0 flex-1 rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none focus:border-[#1D9BF0] sm:min-w-[220px] sm:text-sm"
                                />
                                <button
                                    type="submit"
                                    disabled={tokenForm.processing}
                                    className="rounded-xl bg-[#F53003] px-5 py-2 text-sm font-bold text-white"
                                >
                                    Generate Token
                                </button>
                            </form>

                            {api_tokens.length > 0 && (
                                <div className="mt-4 divide-y divide-[var(--border)] rounded-xl border border-[var(--border)]">
                                    {api_tokens.map((tok) => (
                                        <div
                                            key={tok.id}
                                            className="flex items-center justify-between gap-3 px-3.5 py-2.5 text-sm"
                                        >
                                            <div>
                                                <p className="font-bold">{tok.name}</p>
                                                <p className="font-mono text-xs text-[var(--text-muted)]">
                                                    {tok.token_prefix}•••••••• ·{' '}
                                                    {tok.last_used_at
                                                        ? `Last used ${formatFullDate(tok.last_used_at)}`
                                                        : 'Never used'}
                                                </p>
                                            </div>
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.delete(`/settings/tokens/${tok.id}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                                className="rounded-full p-2 text-rose-400 hover:bg-rose-500/10"
                                                title="Revoke token"
                                            >
                                                <Trash2 className="h-4 w-4" />
                                            </button>
                                        </div>
                                    ))}
                                </div>
                            )}
                        </div>

                        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                            <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                                <div className="flex items-center justify-between">
                                    <h3 className="flex items-center gap-2 text-sm font-bold">
                                        <Cpu className="h-4 w-4 text-[#F53003]" />
                                        Remote HTTP MCP (Coolify / Production)
                                    </h3>
                                    <button
                                        type="button"
                                        onClick={() => copyText('remote', remoteConfig)}
                                        className="flex items-center gap-1 text-xs text-[#1D9BF0]"
                                    >
                                        {copiedKey === 'remote' ? (
                                            <Check className="h-3.5 w-3.5" />
                                        ) : (
                                            <Copy className="h-3.5 w-3.5" />
                                        )}
                                        {copiedKey === 'remote' ? 'Copied' : 'Copy'}
                                    </button>
                                </div>
                                <pre className="mt-2.5 overflow-x-auto rounded-xl bg-black/50 p-3 font-mono text-xs text-zinc-200">
                                    {remoteConfig}
                                </pre>
                            </div>

                            <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                                <div className="flex items-center justify-between">
                                    <h3 className="flex items-center gap-2 text-sm font-bold">
                                        <Terminal className="h-4 w-4 text-[#1D9BF0]" />
                                        Local Stdio MCP (`laravel mcp:serve`)
                                    </h3>
                                    <button
                                        type="button"
                                        onClick={() => copyText('stdio', stdioConfig)}
                                        className="flex items-center gap-1 text-xs text-[#1D9BF0]"
                                    >
                                        {copiedKey === 'stdio' ? (
                                            <Check className="h-3.5 w-3.5" />
                                        ) : (
                                            <Copy className="h-3.5 w-3.5" />
                                        )}
                                        {copiedKey === 'stdio' ? 'Copied' : 'Copy'}
                                    </button>
                                </div>
                                <pre className="mt-2.5 overflow-x-auto rounded-xl bg-black/50 p-3 font-mono text-xs text-zinc-200">
                                    {stdioConfig}
                                </pre>
                            </div>
                        </div>

                        <div className="rounded-2xl border border-[#F53003]/40 bg-[var(--bg-card)] p-4">
                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <div>
                                    <h3 className="text-base font-extrabold">Live MCP Tool Playground</h3>
                                    <p className="text-xs text-[var(--text-muted)]">
                                        Test any of the 28 Oxidize MCP tools live over JSON-RPC 2.0
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    disabled={runningTool}
                                    onClick={() => void runMcpTool()}
                                    className="flex items-center gap-1.5 rounded-full bg-[#F53003] px-4 py-1.5 text-xs font-bold text-white"
                                >
                                    <Play className="h-3.5 w-3.5" />
                                    {runningTool ? 'Running...' : 'Run MCP Tool'}
                                </button>
                            </div>

                            <div className="mt-3 flex flex-wrap gap-1.5">
                                {SAMPLE_TOOLS.map((sample) => (
                                    <button
                                        key={sample.name}
                                        type="button"
                                        onClick={() => {
                                            setSelectedTool(sample.name);
                                            setToolArgs(sample.args);
                                        }}
                                        className={`rounded-full px-3 py-1 font-mono text-xs ${
                                            selectedTool === sample.name
                                                ? 'bg-[#1D9BF0] font-bold text-white'
                                                : 'border border-[var(--border)] hover:bg-[var(--bg-hover)]'
                                        }`}
                                    >
                                        {sample.name}
                                    </button>
                                ))}
                            </div>

                            <div className="mt-3 grid grid-cols-1 gap-3 lg:grid-cols-2">
                                <div className="flex flex-col gap-2">
                                    <input
                                        type="text"
                                        value={selectedTool}
                                        onChange={(e) => setSelectedTool(e.target.value)}
                                        placeholder="Tool name"
                                        className="rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3 py-2 font-mono text-base outline-none sm:text-xs"
                                    />
                                    <textarea
                                        rows={5}
                                        value={toolArgs}
                                        onChange={(e) => setToolArgs(e.target.value)}
                                        className="rounded-xl border border-[var(--border)] bg-[var(--bg)] p-3 font-mono text-base outline-none sm:text-xs"
                                    />
                                </div>
                                <pre className="max-h-56 overflow-auto rounded-xl border border-[var(--border)] bg-black/60 p-3 font-mono text-[11px] text-emerald-300">
                                    {toolOutput || '// Click "Run MCP Tool" to inspect the live JSON-RPC response'}
                                </pre>
                            </div>
                        </div>
                    </div>
                )}

                {activeSection === 'social' && (
                    <div className="flex flex-col gap-4">
                        <p className="text-sm text-[var(--text-muted)]">
                            Connect OAuth 2.0 providers powered by{' '}
                            <code className="font-mono">laravel::auth::social</code> (Google, GitHub, Microsoft, and
                            custom Discord driver). Configure client credentials in your Coolify environment variables
                            to activate each provider.
                        </p>
                        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                            {(['google', 'github', 'microsoft', 'discord'] as const).map((provider) => {
                                const linked = social_accounts.find((a) => a.provider === provider);
                                const configured = enabled_providers.includes(provider);
                                return (
                                    <div
                                        key={provider}
                                        className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4"
                                    >
                                        <div>
                                            <p className="font-bold capitalize">{provider}</p>
                                            <p className="text-xs text-[var(--text-muted)]">
                                                {linked
                                                    ? `Connected${linked.provider_nickname ? ` as @${linked.provider_nickname}` : ''}`
                                                    : configured
                                                      ? 'Ready to connect'
                                                      : 'Set CLIENT_ID & CLIENT_SECRET in .env'}
                                            </p>
                                        </div>
                                        {linked ? (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.delete(`/settings/social/${provider}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                                className="flex items-center gap-1 rounded-full border border-rose-500/40 px-3 py-1.5 text-xs font-bold text-rose-400"
                                            >
                                                <Unlink className="h-3.5 w-3.5" />
                                                Disconnect
                                            </button>
                                        ) : configured ? (
                                            <Link
                                                href={`/auth/${provider}/redirect`}
                                                className="rounded-full bg-[#1D9BF0] px-4 py-1.5 text-xs font-bold text-white"
                                            >
                                                Connect
                                            </Link>
                                        ) : (
                                            <span className="rounded-full border border-[var(--border)] px-3 py-1 text-[11px] text-[var(--text-muted)]">
                                                Not configured
                                            </span>
                                        )}
                                    </div>
                                );
                            })}
                        </div>
                    </div>
                )}

                {activeSection === 'appearance' && (
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                        {(
                            [
                                { id: 'lights_out', label: 'Lights out', bg: '#000000', fg: '#ffffff' },
                                { id: 'dim', label: 'Dim', bg: '#15202b', fg: '#f7f9f9' },
                                { id: 'light', label: 'Default Light', bg: '#ffffff', fg: '#0f1419' },
                            ] as { id: ThemeMode; label: string; bg: string; fg: string }[]
                        ).map((opt) => (
                            <button
                                key={opt.id}
                                type="button"
                                onClick={() =>
                                    router.post('/settings/theme', { theme: opt.id }, { preserveScroll: true })
                                }
                                style={{ backgroundColor: opt.bg, color: opt.fg }}
                                className={`flex flex-col items-center justify-center gap-2 rounded-2xl border-2 p-6 font-bold transition ${
                                    user?.theme === opt.id ? 'border-[#F53003]' : 'border-[var(--border)]'
                                }`}
                            >
                                <span>{opt.label}</span>
                                {user?.theme === opt.id && (
                                    <span className="rounded-full bg-[#F53003] px-2.5 py-0.5 text-[11px] text-white">
                                        Active
                                    </span>
                                )}
                            </button>
                        ))}
                    </div>
                )}

                {activeSection === 'security' && (
                    <form
                        onSubmit={(e) => {
                            e.preventDefault();
                            passwordForm.post('/settings/password', {
                                preserveScroll: true,
                                onSuccess: () => passwordForm.reset(),
                            });
                        }}
                        className="max-w-md rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-5"
                    >
                        <h2 className="text-base font-bold">{has_password ? 'Change password' : 'Set a password'}</h2>
                        <p className="mt-1 text-xs text-[var(--text-muted)]">
                            Updating your password signs out other active sessions automatically.
                        </p>
                        <div className="mt-4 flex flex-col gap-3">
                            <input
                                type="password"
                                required
                                value={passwordForm.data.password}
                                onChange={(e) => passwordForm.setData('password', e.target.value)}
                                placeholder="New password (min 8 chars)"
                                className="rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none sm:text-sm"
                            />
                            {passwordForm.errors.password && (
                                <p className="text-xs text-rose-400">{passwordForm.errors.password}</p>
                            )}
                            <input
                                type="password"
                                required
                                value={passwordForm.data.password_confirmation}
                                onChange={(e) => passwordForm.setData('password_confirmation', e.target.value)}
                                placeholder="Confirm new password"
                                className="rounded-xl border border-[var(--border)] bg-[var(--bg)] px-3.5 py-2 text-base outline-none sm:text-sm"
                            />
                            <button
                                type="submit"
                                disabled={passwordForm.processing}
                                className="rounded-full bg-[#F53003] py-2 text-sm font-bold text-white"
                            >
                                Update password
                            </button>
                        </div>
                    </form>
                )}

                {activeSection === 'safety' && (
                    <div className="grid grid-cols-1 gap-6 md:grid-cols-2">
                        <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                            <h3 className="font-bold">Blocked accounts ({blocked_users.length})</h3>
                            <div className="mt-3 flex flex-col gap-2">
                                {blocked_users.length === 0 ? (
                                    <p className="text-xs text-[var(--text-muted)]">No blocked accounts.</p>
                                ) : (
                                    blocked_users.map((u) => (
                                        <div key={u.id} className="flex items-center justify-between text-sm">
                                            <span>@{u.handle}</span>
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.post(`/users/${u.id}/block`, {}, { preserveScroll: true })
                                                }
                                                className="rounded-full border border-[var(--border)] px-3 py-1 text-xs font-semibold"
                                            >
                                                Unblock
                                            </button>
                                        </div>
                                    ))
                                )}
                            </div>
                        </div>

                        <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-card)] p-4">
                            <h3 className="font-bold">Muted accounts ({muted_users.length})</h3>
                            <div className="mt-3 flex flex-col gap-2">
                                {muted_users.length === 0 ? (
                                    <p className="text-xs text-[var(--text-muted)]">No muted accounts.</p>
                                ) : (
                                    muted_users.map((u) => (
                                        <div key={u.id} className="flex items-center justify-between text-sm">
                                            <span>@{u.handle}</span>
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.post(`/users/${u.id}/mute`, {}, { preserveScroll: true })
                                                }
                                                className="rounded-full border border-[var(--border)] px-3 py-1 text-xs font-semibold"
                                            >
                                                Unmute
                                            </button>
                                        </div>
                                    ))
                                )}
                            </div>
                        </div>
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
